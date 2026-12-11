// evani-block mod: feature = "wk16-palette"
//! The 48-material palette's surfaces for games and composed blocks, in
//! every art style (DECISIONS.md, 2026-12-07): Gothic Hand-Drawn (`WK16`,
//! the palette's home style) draws the authored blocks and the folded
//! Gothic sources; any other style draws the same material converted by
//! that style's treatment (`evani_material_recipes::wk16::Material::in_style`)
//! on the same source's mapping (uv, scale, card, blend).

use evani_material_recipes::wk16::{Material, Palette};
use evani_procedural::surface::{Surface, Uv};
use std::sync::OnceLock;

fn palette() -> Result<&'static Palette, String> {
    static PALETTE: OnceLock<Result<Palette, String>> = OnceLock::new();
    PALETTE.get_or_init(Palette::bundled).as_ref().map_err(Clone::clone)
}

fn source(m: &Material) -> Option<Surface> {
    match m.source.as_deref()? {
        "rock.limestone" => Some(crate::limestone::surface()),
        "bark.oak" => Some(crate::oak_bark_gothic::surface()),
        "bark.pine" => Some(crate::pine_bark::gothic::surface(crate::pine_bark::gothic::SEED)),
        "metal.steel.brushed" => Some(crate::steel_rail::surface(crate::steel_rail::SEED)),
        "ground.soil.loam" => Some(crate::soil::gothic::ground()),
        "leaf.oak" => Some(crate::oak_leaves_gothic::leaves(crate::oak_leaves_gothic::SEED)),
        // The modeled twig has its needles in the mesh. The standalone
        // finish reuses that paint with strand detail on any UV surface.
        "needle.pine" => Some(crate::pine_needles::gothic::needles(crate::pine_needles::gothic::SEED).variant(1)),
        "water.pool.clear" => Some(crate::clear_pool::finish()),
        _ => None,
    }
}

/// Resolve one palette surface in art style `style` (a `WK` id, a style
/// name or the Commons tab's id; `None` for an unknown style) by the
/// material's catalogue id (with or without its `wk16.` prefix). Overrides
/// are in the recipe's own units.
/// The caller lists the chosen recipe, and the blend pass for glass and water,
/// in its usual `[materials]` modules.
pub fn surface(style: &str, id: &str, values: &[(&str, f32)]) -> Result<Option<Surface>, String> {
    let m = if id.starts_with("wk16.") {
        palette()?.resolve(style, id)
    } else {
        palette()?.resolve(style, &format!("wk16.{id}"))
    };
    let Some(m) = m else { return Ok(None) };
    let m = &m;
    let block = m.tuned(values)?;
    let value = |name, default| {
        values.iter().find(|&&(id, _)| id == name).map(|&(_, value)| value)
            .or_else(|| m.controls.iter().find(|c| c.id == name).map(|c| m.value(c)))
            .unwrap_or(default)
    };
    let mut surface = source(m).unwrap_or(Surface {
        block: m.block.0, roughness: value("rough", 0.64), metallic: value("metal", 0.0),
        uv: Uv::Box, scale: m.scale, card: false, blend: m.blend,
    });
    surface.block = block.0;
    for &(id, v) in values {
        match id {
            "rough" => surface.roughness = v,
            "metal" => surface.metallic = v,
            _ => {}
        }
    }
    Ok(Some(surface))
}

/// The palette surface made from catalogue material `source`
/// (`rock.limestone`), in art style `style`; `None` when no palette
/// material is made from it or the style is unknown.
pub fn by_source(style: &str, source: &str) -> Option<Surface> {
    let m = palette().ok()?.materials.iter().find(|m| m.source.as_deref() == Some(source))?;
    surface(style, &m.id, &[]).ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wk16_catalogue_and_composition_surface_agree() {
        let all = palette().unwrap();
        for m in &all.materials {
            let surface = super::surface("gothic", &m.id, &[]).unwrap().unwrap();
            assert_eq!(surface.block, m.block.0);
            assert_eq!(surface.blend, m.blend);
            let key = format!("material:{}", m.id);
            assert_eq!(crate::linked::surface(&key, "WK16"), Some(surface));
            // Every style draws the palette, in its own look.
            let ink = super::surface("WK15", &m.id, &[]).unwrap().unwrap();
            assert_eq!(crate::linked::surface(&key, "WK15"), Some(ink));
            assert_eq!(ink.block[..4], surface.block[..4]);
            assert_eq!(ink.block[13..], surface.block[13..]);
            assert_eq!((ink.uv, ink.scale, ink.card, ink.blend), (surface.uv, surface.scale, surface.card, surface.blend));
            assert_eq!(super::surface("WK99", &m.id, &[]).unwrap(), None);
            if let Some(original) = source(m) {
                assert_eq!(surface, original, "{} changes the folded source default", m.id);
                assert_eq!(m.scale, original.scale);
            }
        }
    }
}
