//! Reconstruct the existing vertex stream once before the first consumer.
//! The forward, depth, shadow, decal and view-model pipelines remain identical.

use super::{Gpu, InstanceRaw};
use crate::ResidentInstances;
use crate::resident::{GROUP, History, MAX_ROWS, Update, eligible};

const STRIDE: u64 = size_of::<InstanceRaw>() as u64;

pub(super) struct Resident {
    pipe: wgpu::ComputePipeline,
    history: History,
    bank: Option<Bank>,
}

impl Resident {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let label = Some("evani.instance_gather");
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label,
            source: wgpu::ShaderSource::Wgsl(include_str!("../instance_gather.wgsl").into()),
        });
        let pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label,
            layout: None,
            module: &module,
            entry_point: Some("gather"),
            compilation_options: Default::default(),
            cache: None,
        });
        Self {
            pipe,
            history: History::default(),
            bank: None,
        }
    }
}

fn vertices(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("evani.resident_instances"),
        size,
        usage: wgpu::BufferUsages::VERTEX
            | wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

// The source survives destination growth. A new source or device gets a
// new bank. The bind group holds the destination only while it is current.
struct Bank {
    owner: ResidentInstances,
    records: wgpu::Buffer,
    binding: Option<Binding>,
}

struct Binding {
    edits: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Bank {
    fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        owner: &ResidentInstances,
        scratch: &mut Vec<InstanceRaw>,
    ) -> Self {
        // The visibility list and literal payload are complete. All CPU
        // readers, including lamp casters, have finished using staging.
        scratch.clear();
        scratch.extend(owner.as_slice().iter().map(crate::shaders::instance_raw));
        let records = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("evani.scenery"),
            size: scratch.len() as u64 * STRIDE,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&records, 0, bytemuck::cast_slice(scratch));
        Self {
            owner: owner.clone(),
            records,
            binding: None,
        }
    }

    fn bind(
        &mut self,
        device: &wgpu::Device,
        pipe: &wgpu::ComputePipeline,
        output: &wgpu::Buffer,
    ) -> &Binding {
        self.binding.get_or_insert_with(|| {
            let edits = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("evani.instance_edits"),
                size: output.size() / 4,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("evani.instance_gather"),
                layout: &pipe.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.records.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: edits.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: output.as_entire_binding(),
                    },
                ],
            });
            Binding { edits, group }
        })
    }
}

impl Gpu {
    pub(super) fn upload_instances(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        source: Option<&ResidentInstances>,
    ) {
        let stream = &mut self.instances;
        let cache = &mut self.resident;
        let n = stream.staging.len();
        // Keep the old source alive until the identity comparison. Address
        // reuse after dropping a collection cannot masquerade as a match.
        if cache
            .bank
            .as_ref()
            .is_some_and(|bank| !source.is_some_and(|s| bank.owner.same_source(s)))
        {
            cache.bank = None;
            cache.history.invalidate();
        }
        let Some(source) = source.filter(|s| {
            (1..=MAX_ROWS).contains(&s.as_slice().len())
                && eligible(n, (stream.cap / STRIDE) as usize)
        }) else {
            cache.history.invalidate();
            if n as u64 * STRIDE > stream.cap
                && let Some(bank) = &mut cache.bank
            {
                bank.binding = None;
            }
            stream.upload(&self.device, &self.queue);
            return;
        };
        let size = n as u64 * STRIDE;
        let grow = size > stream.cap || !stream.buf.usage().contains(wgpu::BufferUsages::STORAGE);
        if grow {
            cache.history.invalidate();
            if let Some(bank) = &mut cache.bank {
                bank.binding = None;
            }
        }
        let ids = self.view_lists.origins();
        match cache
            .history
            .plan(&stream.staging, ids, source.as_slice().len())
        {
            Update::Keep => {}
            Update::Write(range) => {
                if range.len() == n {
                    stream.upload(&self.device, &self.queue);
                } else {
                    self.queue.write_buffer(
                        &stream.buf,
                        range.start as u64 * STRIDE,
                        bytemuck::cast_slice(&stream.staging[range]),
                    );
                }
            }
            Update::Gather => {
                if grow {
                    stream.cap = size.next_power_of_two();
                    stream.buf = vertices(&self.device, stream.cap);
                }
                let bank = cache.bank.get_or_insert_with(|| {
                    Bank::new(&self.device, &self.queue, source, &mut stream.staging)
                });
                let binding = bank.bind(&self.device, &cache.pipe, &stream.buf);
                self.queue.write_buffer(
                    &binding.edits,
                    0,
                    bytemuck::cast_slice(&cache.history.patch),
                );
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("evani.instance_gather"),
                    timestamp_writes: self.timer.compute_pass("instance_gather"),
                });
                pass.set_pipeline(&cache.pipe);
                pass.set_bind_group(0, &binding.group, &[]);
                pass.dispatch_workgroups(n.div_ceil(GROUP) as u32, 1, 1);
            }
        }
    }
}
