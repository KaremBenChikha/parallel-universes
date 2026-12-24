//! results/*.json -> site/data/. Keeps the dashboard under the web server's 2 MB limit and says so if it cannot.
use crate::value::Value::{self, *};
use std::{fs, path::Path};

pub fn write(p: &Path, text: &str) -> Result<(), String> {
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, p)).map_err(|e| format!("{}: {e}", p.display()))
}
fn size(p: &Path) -> u64 {
    fs::read_dir(p).into_iter().flatten().flatten().map(|f| if f.path().is_dir() { size(&f.path()) } else { f.metadata().map_or(0, |m| m.len()) }).sum()
}
/// The clearest effect worth showing: beyond chance and at least 5% of the control.
fn top(d: &Value) -> Value {
    let x = |m: &Value, i: usize| m.items().get(i).map_or(0.0, Value::num);
    let share = |m: &Value| (x(m, 3) / x(m, 1)).abs();
    let mut best: Option<&Value> = None;
    for m in d.get("metrics").map_or(&[][..], Value::items) {
        let name = m.items().first().map_or("", Value::str);
        if x(m, 3).abs() > x(m, 4) && x(m, 1) != 0.0 && share(m) >= 0.05 && !["repairs", "scripts"].contains(&name) && best.is_none_or(|b| share(m) > share(b)) { best = Some(m) }
    }
    Arr(best.cloned().into_iter().collect())
}

pub fn build(root: &Path) -> Result<String, String> {
    let (from, out) = (root.join("results"), root.join("site/data"));
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = fs::read_dir(&from).map_err(|e| format!("{}: {e}", from.display()))?.flatten()
        .filter_map(|f| f.file_name().into_string().ok()?.strip_suffix(".json").map(String::from)).filter(|n| !n.starts_with('.')).collect();
    names.sort();
    let mut index = vec![];
    for n in &names {
        let text = fs::read_to_string(from.join(format!("{n}.json"))).map_err(|e| format!("{n}: {e}"))?;
        let mut d = Value::read(&text).map_err(|e| format!("results/{n}.json: {e}"))?;
        let kind = d.get("kind").map_or("report", Value::str).to_string();
        d.put("file", Str(n.clone()));
        if kind == "played" {
            if let Some(Arr(e)) = d.get_mut("history").and_then(|h| h.get_mut("e")) { e.retain(|e| e.items().get(1).map_or("", Value::str) != "repair") }
        }
        let mut row = Obj(vec![]);
        let copy = |row: &mut Value, keys: &[&str]| for k in keys { if let Some(v) = d.get(k) { row.put(k, v.clone()) } };
        copy(&mut row, &["file", "name", "change", "guess", "made", "years"]);
        row.put("kind", Str(kind.clone()));
        if kind == "report" {
            copy(&mut row, &["pairs", "predict", "control"]);
            row.put("top", top(&d));
        } else {
            let peak = d.get("metrics").and_then(|m| m.items().get(1)?.items().get(1).cloned());
            row.put("people", peak.ok_or(format!("results/{n}.json: no peak"))?);
            copy(&mut row, &["seconds", "mb"]);
        }
        index.push(row);
        write(&out.join(format!("{n}.json")), &d.write())?;
    }
    write(&out.join("index.json"), &Arr(index).write())?;
    let mut stale: Vec<String> = fs::read_dir(&out).into_iter().flatten().flatten().filter_map(|f| f.file_name().into_string().ok())
        .filter(|f| f != "index.json" && !f.strip_suffix(".json").is_some_and(|f| names.iter().any(|n| n == f))).collect();
    stale.sort();
    let bytes = size(&root.join("site"));
    let note = if stale.is_empty() { String::new() } else { format!(", not in results: {}", stale.join(" ")) };
    if bytes > 2 * 1024 * 1024 { return Err(format!("dashboard: {:.2} MB is too big, the web server will keep showing the previous version", bytes as f64 / 1e6)) }
    Ok(format!("dashboard: {} results, {:.2} of 2.09 MB{note}", names.len(), bytes as f64 / 1e6))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn with(tag: &str, pad: usize) -> (std::path::PathBuf, Result<String, String>) {
        let d = std::env::temp_dir().join(format!("pu-site-{tag}-{}", std::process::id()));
        fs::create_dir_all(d.join("results")).unwrap();
        let r = format!(r#"{{"id":"x","name":"X","change":"c","guess":"g","made":1,"years":10,"pairs":5,"control":"C","predict":[["craft","up","right"]],"metrics":[["wars",10,10.1,0.1,0.01],["craft",10,20,10,1],["repairs",1,90,89,1]],"pad":"{}"}}"#, "a".repeat(pad));
        fs::write(d.join("results/x.json"), r).unwrap();
        fs::write(d.join("results/y.led.json"), r#"{"name":"Y","kind":"played","metrics":[["pop",5],["peak",7]],"history":{"e":[[1,"repair"],[2,"war"]]}}"#).unwrap();
        let r = build(&d);
        (d, r)
    }
    #[test] fn index_has_verdict_and_biggest_real_effect() {
        let (d, r) = with("ok", 0);
        r.unwrap();
        let i = Value::read(&fs::read_to_string(d.join("site/data/index.json")).unwrap()).unwrap();
        assert_eq!(i.items()[0].get("predict").unwrap().write(), r#"[["craft","up","right"]]"#);
        assert_eq!(i.items()[0].get("top").unwrap().write(), r#"[["craft",10,20,10,1]]"#);
        assert_eq!(i.items()[1].get("people").unwrap().num(), 7.0);
        let y = fs::read_to_string(d.join("site/data/y.led.json")).unwrap();
        assert!(!y.contains("repair") && y.contains("war"));
        fs::remove_dir_all(d).unwrap();
    }
    #[test] fn too_big_is_an_error_not_silence() {
        let (d, r) = with("big", 2_200_000);
        assert!(r.is_err());
        fs::remove_dir_all(d).unwrap();
    }
}
