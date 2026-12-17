//! Prepare the next column or corner while walking towards it. These
//! are CPU-only meshes. They neither collide nor draw until installed.
use super::*;

pub(super) struct Ready {
    pub grid: Grid,
    pub meshes: BTreeMap<usize, Mesh>,
}
impl Ready {
    pub fn from(mut grid: Grid, region: &Region) -> Self {
        grid.populate(&region.parcels, &region.models);
        let meshes = terrain::build(&grid, &region.palette);
        Self { grid, meshes }
    }
}
#[derive(Default)]
pub(super) struct Queue {
    pub focus: Option<Key>,
    pub sampling: Option<Grid>,
    pub ready: BTreeMap<Key, Ready>,
}

pub(super) fn window(centre: Key, halo: i64) -> impl Iterator<Item = Key> {
    let d = SIDE / 2 + halo;
    (centre[0] - d..centre[0] + d)
        .flat_map(move |x| (centre[1] - d..centre[1] + d).map(move |z| [x, z]))
}
pub(super) fn inside(point: Key, centre: Key, halo: i64) -> bool {
    let d = SIDE / 2 + halo;
    (centre[0] - d..centre[0] + d).contains(&point[0])
        && (centre[1] - d..centre[1] + d).contains(&point[1])
}

impl Region {
    fn trim(&mut self, centre: Key) {
        self.parcels.retain(|p, _| inside(*p, centre, 1));
        self.pending.ready.retain(|p, _| inside(*p, centre, 0));
    }
    /// Run one piece of generation per fixed tick. Even on a diagonal the
    /// queue holds at most seven replacement tiles, one of them incomplete.
    pub(super) fn prepare(&mut self, w: &Definition, delta: [f64; 2]) {
        let target = std::array::from_fn(|i| {
            self.centre[i]
                + if delta[i].abs() > TILE * 0.344 {
                    delta[i].signum() as i64
                } else {
                    0
                }
        });
        if target == self.centre {
            return;
        }
        if self.pending.focus != Some(target) {
            self.trim(target);
            self.pending.sampling = None;
            self.pending.focus = Some(target);
        }
        // A lot next door can contribute part of its garden walk.
        for key in window(target, 1) {
            if let std::collections::btree_map::Entry::Vacant(slot) = self.parcels.entry(key) {
                slot.insert(self.survey.sites(key[0], key[1]));
                return;
            }
        }
        for key in window(target, 0) {
            if self.pages.contains_key(&key) || self.pending.ready.contains_key(&key) {
                continue;
            }
            let mut grid = self
                .pending
                .sampling
                .take()
                .unwrap_or_else(|| Grid::blank(w, key, self.voxel));
            if grid.extend(w, self.survey, 12) {
                let ready = Ready::from(grid, self);
                self.pending.ready.insert(key, ready);
            } else {
                self.pending.sampling = Some(grid);
            }
            return;
        }
        let mut horizon = std::mem::take(&mut self.horizon);
        horizon.prepare(w, self, target);
        self.horizon = horizon;
    }
    /// A preview of the next join must read the same edge heights as the
    /// eventual committed page, including any snapped voxel steps.
    pub(super) fn joining_height(&self, x: f64, z: f64) -> Option<f32> {
        let key = survey::key(x, z);
        self.pages
            .get(&key)
            .map(|p| &p.grid)
            .or_else(|| self.pending.ready.get(&key).map(|p| &p.grid))
            .map(|g| g.surface(x, z))
    }

    /// Release outgoing IDs before publishing incoming terrain. Interrupted
    /// prefetches are harmless: the same pure survey finishes the rest here.
    pub(super) fn sync(
        &mut self,
        lib: &mut MeshLibrary,
        w: &Definition,
        point: P,
    ) -> Result<(), String> {
        let [x, _, z] = self.absolute(point);
        let delta = [
            x - self.centre[0] as f64 * TILE,
            z - self.centre[1] as f64 * TILE,
        ];
        if !self.pages.is_empty() && delta.iter().all(|v| v.abs() < TILE * 0.57) {
            self.prepare(w, delta);
            return Ok(());
        }
        let centre = [(x / TILE).round() as i64, (z / TILE).round() as i64];
        self.trim(centre);
        for [i, j] in window(centre, 1) {
            self.parcels
                .entry([i, j])
                .or_insert_with(|| self.survey.sites(i, j));
        }
        let old: Vec<_> = self
            .pages
            .keys()
            .copied()
            .filter(|k| !inside(*k, centre, 0))
            .collect();
        for key in old {
            if let Some(page) = self.pages.remove(&key) {
                page.release(lib);
            }
        }
        for key in window(centre, 0) {
            if self.pages.contains_key(&key) {
                continue;
            }
            let incoming = if let Some(ready) = self.pending.ready.remove(&key) {
                self.prepared += 1;
                ready
            } else {
                let mut grid = Grid::blank(w, key, self.voxel);
                grid.extend(w, self.survey, usize::MAX);
                Ready::from(grid, self)
            };
            let page = Page::new(incoming, lib, &self.palette)?;
            self.pages.insert(key, page);
            self.generated += 1;
        }
        self.pending = Queue::default();
        let mut horizon = std::mem::take(&mut self.horizon);
        let result = horizon.refresh(lib, w, self, centre);
        self.horizon = horizon;
        result?;
        self.centre = centre;
        Ok(())
    }
}
