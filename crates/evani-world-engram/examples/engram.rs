//! Development-only search over the Commons catalogue and typed scene recipes.
use evani_world_engram::Definition;
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

fn catalog() -> Result<Value, String> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../catalog/procedural/library.json");
    serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn search(args: &[String]) -> Result<Value, String> {
    let word = args.first().map_or("", String::as_str).to_lowercase();
    let style = args.get(1).map_or("*", String::as_str);
    let level = args
        .get(2)
        .map_or(Ok(1), |s| s.parse::<usize>())
        .map_err(|_| "bad detail level")?;
    let category = args.get(3).map_or("*", String::as_str);
    if !(1..=4).contains(&level) {
        return Err("detail must be 1..=4".into());
    }
    if style != "*" && !evani_procedural::style::is_style(style) {
        return Err(format!("unknown style {style}"));
    }
    let catalog = catalog()?;
    let mut results = Vec::new();
    for cat in catalog["categories"]
        .as_array()
        .ok_or("no Commons categories")?
    {
        if category != "*" && cat["id"] != category {
            continue;
        }
        for item in cat["assets"].as_array().ok_or("no assets")? {
            let recipe = &item["world_recipe"];
            let keys = format!(
                "{} {} {}",
                item["feature"], item["name"], recipe["keywords"]
            )
            .to_lowercase();
            if !keys.contains(&word) {
                continue;
            }
            let supports = |field: &Value| {
                field
                    .as_array()
                    .is_some_and(|s| s.iter().any(|id| id == style))
            };
            if style != "*" && !supports(&recipe["styles"]) && !supports(&item["styles"]) {
                continue;
            }
            let mut row = json!({"id":item["feature"],"name":item["name"],"category":cat["id"],
                "source_status":item["status"],"world":recipe["status"]});
            if level >= 2 {
                row["parameters"] = recipe["parameters"].clone();
                row["module"] = recipe["module"].clone();
                row["outputs"] = recipe["outputs"].clone();
                row["placement"] = recipe["placement"].clone();
                row["live_prefix"] = item["param_prefix"].clone();
            }
            if level >= 3 {
                row["styles"] = recipe["styles"].clone();
                row["related"] = recipe["related"].clone();
                row["example"] = recipe["example"].clone();
                row["limitations"] = recipe["limitations"].clone();
            }
            if level == 4 {
                row["record"] = item.clone();
            }
            results.push(row);
        }
    }
    Ok(json!({"query":word,"style":style,"missing":results.is_empty(),"results":results}))
}

fn main_result() -> Result<Value, String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("search")=>search(&args[1..]),
        Some("validate"|"plan"|"compose")=>{
            let file=args.get(1).ok_or("give the world JSON path")?;
            let src=fs::read_to_string(file).map_err(|e|e.to_string())?;
            let json:Value=serde_json::from_str(&src).map_err(|e|e.to_string())?;
            let mut world=Definition::parse(&src,json["style"].as_str().ok_or("style required")?)?;
            if args[0]=="compose" {
                let edit:Value=serde_json::from_str(args.get(2).ok_or("give an override object")?).map_err(|e|e.to_string())?;
                let mut v=serde_json::to_value(&world).map_err(|e|e.to_string())?;
                for (key,value) in edit.as_object().ok_or("overrides must be an object")? {
                    if value.is_object() && v[key].is_object() {
                        for (k,v2) in value.as_object().ok_or("invalid overrides")? {v[key][k]=v2.clone();}
                    } else {v[key]=value.clone();}
                }
                world=Definition::parse(&v.to_string(),v["style"].as_str().ok_or("style required")?)?;
                return serde_json::to_string(&world).and_then(|s|serde_json::from_str(&s)).map_err(|e|e.to_string());
            }
            let bridge=world.crossing();
            let mut out=json!({"valid":true,"name":world.name,"style":world.style,"seed":world.seed});
            if args[0]=="plan" {
                out["crossing"]=json!({"family":bridge.spec.family,"banks":bridge.banks,"deck":bridge.deck().collect::<Vec<_>>(),"members":bridge.members().len()});
                out["buildings"]=serde_json::to_value(world.buildings).map_err(|e|e.to_string())?;
            }
            Ok(out)
        }
        _=>Err("engram search TERM [WKnn|*] [1..4] [CATEGORY] | validate FILE | plan FILE | compose FILE OVERRIDES".into()),
    }
}

fn main() {
    match main_result() {
        Ok(v) => println!("{v}"),
        Err(e) => {
            eprintln!("{}", json!({"error":e}));
            std::process::exit(2);
        }
    }
}
