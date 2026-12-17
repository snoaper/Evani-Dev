use evani_core::{
    App,
    ecs::{Stage, SystemDesc},
    time::Time,
};
use evani_kit_watercolour_isles::Player;

pub fn install(app: &mut App) {
    let Some(status) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("trail-status"))
    else {
        return;
    };
    let mut latest = u64::MAX;
    let mut label = String::new();
    app.context("watercolour-isles").system(SystemDesc::new(
        "watercolour_isles.status",
        Stage::Frame,
        move |world| {
            let tick = world.res::<Time>().tick / 4;
            if tick == latest {
                return;
            }
            latest = tick;
            let player = world.res::<Player>();
            let region = world.res::<evani_kit_watercolour_isles::gallery::Region>();
            let point = if player.driving {
                player.kart.pos
            } else {
                player.pos
            };
            let [x, y, z] = region.absolute(point);
            let zone = if player.driving || (x > 15.0 && z < 17.0) {
                "Sunbend"
            } else if x > 5.0 && z > 22.0 {
                "Market Square"
            } else if z > 14.0 && z < 22.0 {
                "River Crossing"
            } else {
                "Valley Trail"
            };
            let coins = player
                .coins
                .into_iter()
                .filter(|collected| *collected)
                .count();
            let next = if player.paused {
                "Paused · Esc to resume".to_string()
            } else if player.driving {
                let place = region
                    .location(point, player.kart.yaw)
                    .unwrap_or_else(|| "Sunbend · east exit by the bend".to_owned());
                format!(
                    "{place} · {:.0} km/h · Space skid · E park",
                    player.kart.speed * 3.6
                )
            } else {
                if let Some(label) = region.location(point, player.yaw) {
                    format!("{label} · {coins}/{}", player.coins.len())
                } else {
                    format!("{zone} · {coins} of {} crystals", player.coins.len())
                }
            };
            if label != next {
                status.set_text_content(Some(&next));
                label = next;
            }
            #[cfg(feature = "live")]
            {
                let yaw = if player.driving {
                    player.kart.yaw
                } else {
                    player.yaw
                };
                let value = format!(
                    "{x:.3},{y:.3},{z:.3},{yaw:.3},{},{},{:.3},{:.3}",
                    player.driving as u8,
                    coins,
                    region.absolute(player.kart.pos)[0],
                    region.absolute(player.kart.pos)[2]
                );
                let _ = status.set_attribute("data-playtest", &value);
                let _ = status.set_attribute(
                    "data-drive",
                    &format!(
                        "{:.3},{:?},{},{},{},{}",
                        player.kart.speed,
                        player.dynamics.suspension.surface,
                        region.generated(),
                        region.origin()[0],
                        region.origin()[1],
                        player.dynamics.marks.len()
                    ),
                );
            }
            #[cfg(not(feature = "live"))]
            let _ = y;
        },
    ));
}
