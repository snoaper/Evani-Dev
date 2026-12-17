//! Dense, frozen camera diagnostic. The game's own test runs the sampler
//! inside the binary so neither the CLI nor the cache clones the meshes.

use super::{cache, png, render, zfight};
use crate::{Args, load_config, rel};
use evani_geocheck::{
    image::Image,
    report::{Check, Issue},
    scene::Config,
    tags::Tag,
    zfight::DepthSetup,
};
use serde_json::{Value, json};
use std::{
    path::Path,
    process::{Command, Stdio},
};

const SIZE: [u32; 2] = [1260, 700];
const CAMERAS: usize = 8;
const SCOPE: &str = "PARTIAL native geometry diagnostic. Only the two nearest mesh or decal hits per pixel centre are compared. Clusters use four-connected pixels from the same draw pair. Equal material and colour with same-facing normals are skipped. This can miss subpixel overlap, deeper ties, other cameras, animation and shader effects. Opaque geometry is assumed. The masks are annotations for matching captures. No GPU capture, flicker test, full mesh validation or visual acceptance.";

fn request(cfg: &Config, sample: Option<usize>) -> Value {
    let pick = cache::sample(CAMERAS, sample.unwrap_or(CAMERAS), cache::SAMPLE_SEED);
    let shots: Vec<_> = pick
        .into_iter()
        .map(|n| {
            let pose = n % 4;
            let offset = if n < 4 { 0.0 } else { 0.6 };
            json!({"id":format!("{}-{offset:.1}",["A","B","C","D"][pose]),"pose":pose,"offset":offset})
        })
        .collect();
    json!({"shots":shots, "size":SIZE, "thresholds":{
        "view_distance":cfg.view_distance, "zfight_px":cfg.zfight_px, "zfight_angle":cfg.zfight_angle
    }})
}

fn record(root: &Path, request: &Value) -> Result<Value, String> {
    eprintln!("geocheck: scanning WK24 draw lists natively (PARTIAL, no GPU)");
    let output = Command::new(env!("CARGO"))
        .args([
            "test",
            "--locked",
            "-q",
            "-p",
            "evani-cinematic-isles",
            "geometry_check::wk24_depth_capture",
            "--",
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env("EVANI_WK24_SCAN", request.to_string())
        .current_dir(root)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("run WK24 adapter: {e}"))?;
    if !output.status.success() {
        return Err(format!("WK24 depth capture failed ({})", output.status));
    }
    let text = std::str::from_utf8(&output.stdout).map_err(|e| e.to_string())?;
    text.lines()
        .filter_map(|line| line.split_once("EVANI_WK24_CAPTURE="))
        .map(|(_, payload)| serde_json::from_str(payload).map_err(|e| format!("invalid WK24 scan: {e}")))
        .collect::<Result<Vec<_>, _>>()
        .map(Value::Array)
}

fn validate(capture: &Value, request: &Value) -> Result<(), String> {
    let views = capture.as_array().ok_or("invalid WK24 capture")?;
    let expected = request["shots"].as_array().ok_or("no WK24 shots")?;
    if views.is_empty() || views.len() != expected.len() {
        return Err("wrong number of WK24 shots".into());
    }
    for (view, shot) in views.iter().zip(expected) {
        let scan = &view["scan"];
        if view["shot"] != *shot
            || scan["triangles"].as_u64().unwrap_or(0) == 0
            || scan["covered_pixels"].as_u64().unwrap_or(0) == 0
            || !scan["camera"].is_object()
            || !scan["issues"].is_array()
            || !scan["region_pixels"].is_array()
        {
            return Err(format!("missing or incomplete WK24 shot {shot}"));
        }
    }
    Ok(())
}

pub fn run(args: &Args, root: &Path) -> Result<i32, String> {
    if !args.zfight {
        return Err("cinematic-isles supports only --zfight (PARTIAL native depth samples, no full geometry adapter)".into());
    }
    if let Some(flag) = std::env::args().find(|f| {
        matches!(
            f.as_str(),
            "--title-s" | "--race-s" | "--every" | "--port" | "--highlights" | "--keep-raw"
        )
    }) {
        return Err(format!("{flag} does not apply to frozen native WK24 scans"));
    }
    let mut notes = vec![SCOPE.to_string()];
    let mut cfg = Config::default();
    let tags = load_config(root, &args.app, &mut cfg, &mut notes)?;
    let req = request(&cfg, args.sample);
    let key = cache::Key::compute(
        root,
        &args.app,
        &format!("WK24; {:?}", cfg),
        &format!("frozen {:?}; sample {:?}; seed {}", req["shots"], args.sample, cache::SAMPLE_SEED),
        &format!(
            "native pixel pairs v1; {:?}; {:?}; {}",
            SIZE,
            DepthSetup::engine(),
            env!("CARGO_PKG_VERSION")
        ),
    )?;
    let app_cache = cache::cache_root(root).join(&args.app);
    let entry = app_cache.join(&key.key);
    let load = || -> Result<Value, String> {
        let data = cache::load_json(&entry)?;
        if data["key"] != key.key {
            return Err("mismatched WK24 cache key".into());
        }
        validate(&data["views"], &req)?;
        Ok(data)
    };
    let mut data = match load() {
        Ok(data) => {
            eprintln!("geocheck: used the cached capture {} (PARTIAL, no scan)", key.key);
            data
        }
        Err(why) if args.report_only => {
            let suffix = args.sample.map_or(String::new(), |n| format!(" --sample {n}"));
            let rerun = format!("cargo xtask geocheck {} --zfight{suffix}", args.app);
            return Err(cache::explain_missing(&app_cache, &args.app, &key, &why, &rerun));
        }
        Err(_) => {
            let views = record(root, &req)?;
            validate(&views, &req)?;
            let mut payload = json!({"key":key.key});
            payload["views"] = views;
            cache::save(&entry, &key, &payload)?;
            drop(payload);
            eprintln!("geocheck: saved the capture as {}", key.key);
            load()?
        }
    };
    let out = render::out_dir(root, &args.app).join(zfight::dir_name(true));
    let untagged = write(&out, &mut data, &req, notes, &tags)?;
    eprintln!(
        "geocheck: PARTIAL native depth samples, {untagged} untagged candidate(s) -> {}",
        rel(root, &out.join("zfight.md"))
    );
    Ok(i32::from(untagged > 0))
}

/// Keep the outgoing report beside its masks, including legacy unkeyed
/// captures. Identical replays need no additional archive.
fn preserve_previous(out: &Path, next: &str) -> std::io::Result<()> {
    let active = out.join("zfight.md");
    if active.try_exists()? {
        let previous = std::fs::read(&active)?;
        if previous != next.as_bytes() {
            let digest = cache::sha_hex(&previous);
            for ext in ["md", "json"] {
                let src = out.join(format!("zfight.{ext}"));
                let dst = out.join(format!("zfight-{}.{ext}", &digest[..16]));
                if src.try_exists()? && !dst.try_exists()? {
                    std::fs::copy(src, dst)?;
                }
            }
        }
    }
    Ok(())
}

/// Report every region in JSON. The human view rolls up the thousands of
/// tiny reversed leaf faces by drawing slots without suppressing any pair.
fn write(out: &Path, data: &mut Value, req: &Value, notes: Vec<String>, tags: &[Tag]) -> Result<usize, String> {
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let key = data["key"].as_str().ok_or("missing capture key")?.to_owned();
    let views = data["views"].as_array_mut().ok_or("missing views")?;
    let [w, h] = SIZE;
    let mut md = format!(
        "# WK24 depth samples (PARTIAL, {} of {CAMERAS} views)\n\n{SCOPE}\n\n{w} × {h}, scale 1. Overlay each transparent PNG on the matching frozen shot. Amber marks opposed faces within one batch. Magenta marks different draws. Cyan boxes locate the largest region for each pair. The table shows its top-left pixel box and one real sample. JSON retains every region, its triangle IDs and depth measurements.\n\n",
        views.len()
    );
    let mut issues = Vec::new();
    let mut group_list = Vec::new();
    let mut untagged = 0;
    for view in views.iter_mut() {
        let id = view["shot"]["id"].as_str().ok_or("missing shot ID")?.to_owned();
        let scan = &mut view["scan"];
        let pixels: Vec<u32> = serde_json::from_value(scan["region_pixels"].take()).map_err(|e| e.to_string())?;
        let mut mask = Image::new(w, h);
        let Value::Array(rows) = scan["issues"].take() else {
            return Err("missing regions".into());
        };
        let mut groups = std::collections::BTreeMap::new();
        let mut marks = vec![];
        let mut offset = 0;
        let mut opposed = 0;
        let count = rows.len();
        for mut row in rows {
            let at = serde_json::from_value(row["at"].clone()).map_err(|e| e.to_string())?;
            let mut issue = Issue::new(Check::ZFight, "sampled pair", at);
            issue.objects = serde_json::from_value(row["objects"].clone()).map_err(|e| e.to_string())?;
            let reason = tags.iter().find(|tag| tag.matches(&issue)).map(|t| t.reason.as_str());
            if reason.is_none() {
                untagged += 1;
            }
            row["tagged"] = json!(reason);
            row["camera"] = json!(id);
            let mut pair: [usize; 2] = serde_json::from_value(row["items"].clone()).map_err(|e| e.to_string())?;
            pair.sort();
            let n = row["measure"].as_f64().ok_or("missing pixel count")? as usize;
            if n == 0 || n > (w * h) as usize {
                return Err("invalid region size".into());
            }
            let color = if pair[0] == pair[1] {
                opposed += n;
                [255, 170, 0, 180]
            } else {
                [255, 0, 255, 255]
            };
            marks.push((offset..offset + n, color));
            offset += n;
            let (total, rows, largest, index) = groups.entry(pair).or_insert_with(|| (0, Vec::new(), 0, 0));
            *total += n;
            rows.push(issues.len() + 1);
            if n > *largest {
                *largest = n;
                *index = issues.len();
            }
            issues.push(row);
        }
        if offset != pixels.len() {
            return Err("unexpected pixels in scan".into());
        }
        let name = format!("depth-{key}-{id}.png");
        md.push_str(&format!("## [{id}]({name})\n\n{} drawn triangles, {} covered centres, {} with two hits, {} within tolerance before clustering. {count} regions meet the threshold, with {opposed} pixels within a draw and {} across draws.\n\n",
            scan["triangles"],scan["covered_pixels"],scan["paired_pixels"],scan["candidate_pixels"],pixels.len()-opposed));
        if !groups.is_empty() {
            md.push_str(
                "| Draw pair | Pixels | Regions | Largest x,y,w,h | Sample XYZ | Depth delta / epsilon |\n|---|---:|---:|---|---|---|\n",
            );
        }
        let mut groups: Vec<_> = groups.into_iter().collect();
        groups.sort_by_key(|(pair, g)| (pair[0] == pair[1], std::cmp::Reverse(g.0)));
        for (items, (total, rows, _, index)) in groups {
            let row = &issues[index];
            let regions = rows.len();
            group_list.push(json!({"camera":id,"items":items,"pixels":total,"rows":rows,"largest_row":index+1}));
            let [x, y, bw, bh]: [u32; 4] = serde_json::from_value(row["pixels"].clone()).map_err(|e| e.to_string())?;
            zfight::draw_box(
                &mut mask,
                [
                    f64::from(x) - 4.,
                    f64::from(y) - 4.,
                    f64::from(x) + f64::from(bw) + 3.,
                    f64::from(y) + f64::from(bh) + 3.,
                ],
                [0, 255, 255, 255],
            );
            let objects: [String; 2] = serde_json::from_value(row["objects"].clone()).map_err(|e| e.to_string())?;
            let pair = if objects[0] == objects[1] {
                format!("{} opposed", objects[0])
            } else {
                objects.join(" ↔ ")
            };
            let [wx, wy, wz]: [f64; 3] = serde_json::from_value(row["at"].clone()).map_err(|e| e.to_string())?;
            md.push_str(&format!(
                "| {pair} | {total} | {regions} | {x},{y},{bw},{bh} | {wx:.3}, {wy:.3}, {wz:.3} | {:.3e} / {:.3e} |\n",
                row["data"]["depth_delta"].as_f64().ok_or("missing depth delta")?,
                row["data"]["depth_epsilon"].as_f64().ok_or("missing epsilon")?
            ));
        }
        // Paint samples last: an adjacent group's box must never cover a hit.
        for (range, color) in marks {
            for &p in pixels.get(range).ok_or("incomplete pixel map")? {
                if p >= w * h {
                    return Err("bad sample index".into());
                }
                mask.set(p % w, p / w, color);
            }
        }
        std::fs::write(out.join(&name), png::encode(&mask)).map_err(|e| e.to_string())?;
        let summary = scan.as_object_mut().ok_or("bad WK24 view")?;
        summary.remove("issues");
        summary.remove("region_pixels");
        summary.insert("overlay".into(), json!(name));
        summary.insert("within_draw_pixels".into(), json!(opposed));
        summary.insert("between_draw_pixels".into(), json!(pixels.len() - opposed));
        summary.insert("regions".into(), json!(count));
        md.push('\n');
    }
    md.push_str(&format!("{untagged} untagged candidates. Inspect both layers in motion before changing a mesh. Check for back-to-back duplicates within foliage or overlapping surfaces between batches. See JSON for tag reasons.\n"));
    let set = DepthSetup::engine();
    let mut report = json!({
        "app":"cinematic-isles","check":"zfight","partial":true,"cameras":views.len(),"cameras_total":CAMERAS,
        "size":SIZE,"thresholds":req["thresholds"],"ran":SCOPE,"notes":notes,"views":views,
        "depth":{"format":set.format.name(),"near":set.near,"far":set.far,"reversed":set.reversed,
                 "a":set.a,"b":set.b,"decal_offset":set.decal_offset,"subpixel_bits":set.subpixel_bits,"unit_roundoff":set.unit_roundoff},
        "formula":zfight::FORMULA,"total":issues.len(),"untagged":untagged,"cache_key":key
    });
    report["issues"] = Value::Array(issues);
    report["groups"] = Value::Array(group_list);
    preserve_previous(out, &md).map_err(|e| format!("preserve prior WK24 report: {e}"))?;
    let file = std::fs::File::create(out.join("zfight.json")).map_err(|e| e.to_string())?;
    let mut writer = std::io::BufWriter::new(file);
    serde_json::to_writer(&mut writer, &report).map_err(|e| e.to_string())?;
    std::io::Write::flush(&mut writer).map_err(|e| e.to_string())?;
    std::fs::write(out.join("zfight.md"), md).map_err(|e| e.to_string())?;
    Ok(untagged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_subsets_preserves_previous_masks_and_replays_exact_links() {
        let out = std::env::temp_dir().join(format!("wk24-overlay-replay-{}", std::process::id()));
        std::fs::create_dir(&out).unwrap();
        let render = |n, key: &str| {
            let req = request(&Config::default(), Some(n));
            let shots = req["shots"].as_array().unwrap();
            let scans: Vec<_> = shots.iter().map(|shot| json!({"shot": shot, "scan":{
                "triangles":2, "covered_pixels":4, "paired_pixels":0, "candidate_pixels":0, "camera":{}, "issues":[], "region_pixels":[]
            }})).collect();
            let mut data = json!({"key":key, "views":scans});
            write(&out, &mut data, &req, vec![], &[]).unwrap();
            let md = std::fs::read_to_string(out.join("zfight.md")).unwrap();
            let raw = std::fs::read(out.join("zfight.json")).unwrap();
            let report: Value = serde_json::from_slice(&raw).unwrap();
            assert_eq!(report["cache_key"], key);
            assert_eq!(report["views"].as_array().unwrap().len(), n);
            assert_eq!(md.matches(".png)").count(), n);
            for (i, shot) in shots.iter().enumerate() {
                let id = shot["id"].as_str().unwrap();
                let name = format!("depth-{key}-{id}.png");
                assert_eq!(report["views"][i]["scan"]["overlay"], name);
                assert!(md.contains(&format!("[{id}]({name})")));
                assert!(out.join(name).is_file());
            }
            (md, raw)
        };
        let first = render(2, "0123456789abcdef");
        let archived = &cache::sha_hex(first.0.as_bytes())[..16];
        let second = render(1, "fedcba9876543210");
        assert!(!second.0.contains("0123456789abcdef"));
        assert_eq!(std::fs::read_to_string(out.join(format!("zfight-{archived}.md"))).unwrap(), first.0);
        assert_eq!(std::fs::read(out.join(format!("zfight-{archived}.json"))).unwrap(), first.1);
        assert_eq!(render(2, "0123456789abcdef"), first);
        assert_eq!(
            std::fs::read_dir(&out)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|f| f.path().extension().is_some_and(|e| e == "png"))
                .count(),
            3
        );
        std::fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn seeded_requests_are_repeatable_and_incomplete_views_are_refused() {
        let cfg = Config::default();
        let all = request(&cfg, None);
        let req = request(&cfg, Some(2));
        assert_eq!(req, request(&cfg, Some(2)));
        assert_eq!(req["shots"].as_array().unwrap().len(), 2);
        assert_eq!(all["shots"][0]["id"], "A-0.0");
        assert_eq!(all["shots"][7]["id"], "D-0.6");
        let mut views = Value::Array(
            req["shots"]
                .as_array()
                .unwrap()
                .iter()
                .map(|shot| json!({"shot":shot,"scan":{"triangles":2,"covered_pixels":4,"camera":{},"issues":[],"region_pixels":[]}}))
                .collect(),
        );
        assert!(validate(&views, &req).is_ok());
        assert!(validate(&views, &all).is_err());
        views[0]["scan"]["covered_pixels"] = json!(0);
        assert!(validate(&views, &req).is_err());
    }
}
