//! Plays a whole history with Claude through the `claude` command: needs `claude auth login` once, or an API key later.
//! Every answer is kept in minds/NAME.SEED.tsv. Stop any time, run again to continue.
use crate::{value::Value, Pu};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Model text -> one safe answer line. An error when a valley is missing.
pub fn clean(year: &str, text: &str, valleys: &[&str]) -> Result<String, String> {
    let line = text.lines().find(|l| l.contains('=')).unwrap_or("").replace("\\t", "\t");
    let mut out = year.to_string();
    for v in valleys {
        let found = line.split('\t').filter_map(|p| p.split_once('=')).filter(|p| p.0.trim() == *v).filter_map(|p| p.1.split_once(':')).last();
        let (act, why) = found.ok_or(format!("no decision for {v}"))?;
        let why: String = why.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect();
        out += &format!("\t{v}={}: {why}", act.trim().to_lowercase());
    }
    Ok(out)
}

fn think(pu: &Pu, ask: &str, model: &str) -> Result<String, String> {
    let role = std::fs::read_to_string(pu.root.join("tools/prompt.md")).map_err(|e| format!("tools/prompt.md: {e}"))?;
    let empty = std::env::temp_dir().join(format!("pu-mind-{}", std::process::id()));
    std::fs::create_dir_all(&empty).map_err(|e| e.to_string())?;
    let exe = std::env::var("PU_CLAUDE").unwrap_or("claude".into());
    let mut c = Command::new(&exe).args(["-p", "--model", model, "--tools", "", "--setting-sources", "", "--strict-mcp-config", "--disable-slash-commands",
        "--no-session-persistence", "--output-format", "json", "--system-prompt", &role])
        .current_dir(&empty).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| format!("{exe}: {e}"))?;
    let _ = c.stdin.take().unwrap().write_all(ask.as_bytes());
    let mut pipe = c.stdout.take().unwrap();
    let reader = std::thread::spawn(move || { let mut s = String::new(); let _ = pipe.read_to_string(&mut s); s });
    let t = Instant::now();
    while c.try_wait().map_err(|e| e.to_string())?.is_none() {
        if t.elapsed() > Duration::from_secs(180) { let _ = c.kill(); let _ = c.wait(); return Err("Claude took over 3 minutes, stopped".into()) }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = std::fs::remove_dir(&empty);
    let text = reader.join().unwrap_or_default();
    let d = Value::read(&text).map_err(|_| "Claude did not answer".to_string())?;
    let result = d.get("result").map_or("", Value::str);
    if result.is_empty() || d.get("is_error").is_some_and(|v| v.write() == "true") { return Err(format!("Claude did not answer: {:.300}", result)) }
    Ok(result.into())
}

pub fn play(pu: &Pu, name: &str, seed: &str, model: &str, max_calls: usize) -> Result<(), String> {
    let mut asked = Some(pu.ask(name, seed)?).filter(|s| s.starts_with("{\"ask\""));
    let mut calls = 0;
    while let Some(text) = asked {
        let d = Value::read(text.trim())?;
        let ask = d.get("ask").ok_or("no question")?;
        let year = ask.get("year").ok_or("no year")?.write();
        let valleys: Vec<&str> = ask.get("valleys").map_or(&[][..], Value::items).iter().filter_map(|v| v.get("valley")).map(Value::str).collect();
        let mut line = None;
        for _ in 0..3 {
            if calls >= max_calls { return Err(format!("stopped at year {year} after {calls} calls; run again to continue")) }
            calls += 1;
            match clean(&year, &think(pu, &ask.write(), model)?, &valleys) { Ok(l) => { line = Some(l); break } Err(e) => eprintln!("asking again: {e}") }
        }
        let line = line.ok_or("three unusable answers, stopped")?;
        println!("{line}");
        asked = pu.answer(name, seed, &line)?;
    }
    println!("finished after {calls} calls");
    Ok(())
}

#[test] fn good_answer_is_kept() {
    assert_eq!(clean("10", "Sure:\n10\tAru=Teach: the  young\tBenn=raid: now", &["Aru", "Benn"]).unwrap(), "10\tAru=teach: the young\tBenn=raid: now");
    assert_eq!(clean("10", "10\\tAru=teach: x", &["Aru"]).unwrap(), "10\tAru=teach: x");
}
#[test] fn missing_valley_is_refused() { assert!(clean("10", "10\tAru=teach: x", &["Aru", "Benn"]).is_err()) }
