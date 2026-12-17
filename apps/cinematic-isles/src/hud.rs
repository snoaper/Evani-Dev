use evani_core::{
    App,
    ecs::{Stage, SystemDesc},
    time::Time,
};
use evani_kit_cinematic_isles::Player;
pub fn install(app: &mut App) {
    let Some(doc) = web_sys::window().and_then(|v| v.document()) else {
        return;
    };
    let (Some(label), Some(status)) = (
        doc.get_element_by_id("area"),
        doc.get_element_by_id("trail-status"),
    ) else {
        return;
    };
    {
        let map = app.world.res::<evani_kit_cinematic_isles::Layout>();
        if let Some(seed) = doc.get_element_by_id("world-seed") {
            seed.set_text_content(Some(&map.world.seed.to_string()));
        }
        #[cfg(feature = "live")]
        {
            if let Some(land) = map.country.as_ref() {
                let _ = status.set_attribute("data-north", &format!("{:?}", land.route));
                let _ = status.set_attribute("data-sites", &land.houses.len().to_string());
            }
            let _ = status.set_attribute("data-seed", &map.world.seed.to_string());
            let route: Vec<[f32; 2]> = map
                .track
                .samples
                .iter()
                .step_by(4)
                .map(|p| [p.pos[0], p.pos[2]])
                .collect();
            let _ = status.set_attribute("data-course", &format!("{route:?}"));
        }
    }
    let stops: Vec<_> = (0..4)
        .filter_map(|i| doc.get_element_by_id(&format!("place{i}")))
        .collect();
    let mut last = u64::MAX;
    let mut area = usize::MAX;
    let mut caption = String::new();
    app.context("cinematic-isles").system(SystemDesc::new(
        "valdora.status",
        Stage::Frame,
        move |w| {
            let tick = w.res::<Time>().tick / 2;
            if tick == last {
                return;
            }
            last = tick;
            let p = w.res::<Player>();
            let [east,south]=p.absolute();
            let far= !(-192. ..=192.).contains(&east)||!(-256. ..=192.).contains(&south);
            let zone = if far {7} else if p.driving{1} else if p.location()[2] < -140. && p.location()[0] > 64. {
                6
            } else if p.location()[2] < -120. {
                5
            } else if p.location()[2] < -15. && p.location()[0] < 36. {
                4
            } else {
                p.zone()
            };
            if area != zone {
                label.set_text_content(Some(
                    [
                        "Cambria Overlook",
                        "Lakeside Pass",
                        "The Mill Race",
                        "Bell Yard",
                        "Cambria Orchards",
                        "Three Arches",
                        "San Vero",
                        "The High Country",
                    ][zone],
                ));
                for (i, s) in stops.iter().enumerate() {
                    let _ =
                        s.set_attribute("aria-current", if i == zone { "true" } else { "false" });
                }
                area = zone;
            }
            let text = if p.paused {
                "Paused · P or click to resume".into()
            } else if p.driving {
                format!(
                    "{}{:.0} km/h · {:?} · S brake, tap again to reverse · Space handbrake · E leave",
                    if p.car.speed < -0.05 {"R "}else{""},p.car.speed.abs() * 3.6,p.drive.suspension.surface
                )
            } else if p.near_car() {
                "Press E to drive the touring car.".into()
            } else if p.side_on() && p.pos[0] < 0. {
                "Hold W and jump with Space near the edge.".into()
            } else if p.side_on() {
                "Follow the timber deck east to Bell Yard.".into()
            } else if far {
                format!("Eastern highway · {:.0} m {} of Cambria · {:.0} m {}",east.abs(),if east>=0.{"east"}else{"west"},south.abs(),if south>=0.{"south"}else{"north"})
            } else if zone == 6 {
                "Follow the lane to the hilltop belfry.".into()
            } else if zone == 4 || zone == 5 {
                let map = w.res::<evani_kit_cinematic_isles::Layout>();
                let [x, _, z] = p.location();
                let Some(land) = map.country.as_ref() else {
                    return;
                };
                let route = &land.route;
                let near = route
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        (a[0] - x)
                            .hypot(a[1] - z)
                            .total_cmp(&(b[0] - x).hypot(b[1] - z))
                    })
                    .map_or(0, |(i, _)| i);
                let next = route[(near + 1).min(route.len() - 1)];
                let angle = (next[0] - x).atan2(next[1] - z) - p.heading();
                let delta = angle.sin().atan2(angle.cos());
                let guide = if delta.abs() < 0.27 {
                    "Straight ahead"
                } else if delta > 0. {
                    "Bear left"
                } else {
                    "Bear right"
                };
                let (name, metres) = if x < 12.5 {
                    ("Three Arches", (x - 8.).hypot(z + 151.))
                } else {
                    ("San Vero", (x - 86.4).hypot(z + 167.5))
                };
                format!("{guide} · {name} {:.0} m", metres)
            } else if zone == 3 {
                "Explore the inn, well and steps to the belfry.".into()
            } else if p.drove {
                "Cross the saddle and approach the mill from the west.".into()
            } else {
                if cfg!(feature = "sculpt") {
                    "Downhill to Three Arches · east to the lakeside road."
                } else {
                    "Follow the east trail to the lakeside road."
                }
                .into()
            };
            if caption != text {
                status.set_text_content(Some(&text));
                caption = text
            }
            #[cfg(feature = "live")]
            {
                let [_, y, _]=p.location();
                let [x,z]=p.absolute();
                #[cfg(feature="sculpt")]
                {
                    if let Some(range)=&w.res::<evani_kit_cinematic_isles::Layout>().range {
                        let window=w.res::<crate::countryside::Window>();
                        let slope=range.region.street(x+8.15);
                        let _=status.set_attribute("data-range",&format!("{},{},{},{},{},{:.4},{:.4},{:.4}",p.origin[0],p.origin[1],window.resident(),window.total,window.recycled,slope,range.region.street(x),range.region.street(x+14.)));
                    }
                }
                let trace = format!(
                    "{x:.4},{y:.4},{z:.4},{:.4},{},{},{:.3},{:.3},{},{},{},{},{:.3}",
                    p.heading(),
                    u8::from(p.driving),
                    u8::from(p.jumped),
                    p.car.pos[0],
                    p.car.pos[2],
                    p.visited,
                    p.falls,
                    u8::from(p.drove),
                    u8::from(p.grounded),
                    p.car.speed
                );
                let _ = status.set_attribute("data-playtest", &trace);
                let tiers=w.res::<evani_core::tiers::Tiers>();
                let tier=tiers.active();
                let _=status.set_attribute("data-fidelity",&format!("{},{:.2},{}",tier.id,tier.render_scale.unwrap_or(1.),tier.msaa));
                let d=&p.drive;
                let _ = status.set_attribute("data-touring", &format!("{:?},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{},{},{:.4},{:.4},{:.4},{}",d.suspension.surface,d.suspension.steering,d.turn_rate,d.lateral,d.suspension.pitch,d.suspension.roll,d.slip,d.marks.len(),u8::from(d.impact),p.orbit,p.orbit_pitch,p.pitch,u8::from(evani_core::pointer_lock::locked(w))));
            }
        },
    ));
}
