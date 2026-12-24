#![forbid(unsafe_code)]
mod json;
mod sim;
mod spec;
mod sweep;
use json::{arr, n, q};
use sim::{parse_answers, valley_name, Stats, Universe, KEYS};
use spec::Spec;
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
use std::time::{Instant, SystemTime};

fn load(p: &str) -> Result<Spec, String> {
    Spec::parse(&std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?).map_err(|e| format!("{p}: {e}"))
}
fn file(dir: &str, name: &str) -> Result<String, String> {
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') { return Err(format!("'{name}': use a-z, 0-9 and -")) }
    Ok(format!("{dir}/{name}.txt"))
}

fn many(s: &Spec, first: u64, runs: usize, threads: usize) -> Vec<Stats> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![None; runs]));
    std::thread::scope(|sc| for _ in 0..threads {
        sc.spawn(|| loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= runs { break }
            let mut u = Universe::new(s, first + i as u64, 1, false);
            u.play();
            out.lock().unwrap()[i] = Some(u.st);
        });
    });
    out.into_inner().unwrap().into_iter().flatten().collect()
}

fn mean_ci(x: &[f64]) -> (f64, f64) {
    let k = x.len() as f64;
    let m = x.iter().sum::<f64>() / k;
    let var = x.iter().map(|a| (a - m).powi(2)).sum::<f64>() / (k - 1.0).max(1.0);
    (m, 1.96 * (var / k).sqrt())
}
struct Row { key: &'static str, a: f64, b: f64, d: f64, ci: f64 }
fn rows(p: &[Stats], x: &[Stats]) -> Vec<Row> {
    KEYS.iter().enumerate().map(|(k, key)| {
        let col = |r: &[Stats]| mean_ci(&r.iter().map(|s| s.v[k]).collect::<Vec<_>>()).0;
        let (d, ci) = mean_ci(&p.iter().zip(x).map(|(a, b)| b.v[k] - a.v[k]).collect::<Vec<_>>());
        Row { key, a: col(p), b: col(x), d, ci }
    }).collect()
}
/// A difference counts when it is clear of chance AND at least 5% of the control.
fn verdict(r: &Row, dir: &str) -> &'static str {
    let floor = 0.05 * r.a.abs().max(1e-9);
    let (lo, hi) = (r.d - r.ci, r.d + r.ci);
    if dir == "same" { return if lo > -floor && hi < floor { "right" } else if lo > 0.0 || hi < 0.0 { "wrong" } else { "unclear" } }
    let s = if dir == "up" { 1.0 } else { -1.0 };
    let (lo, hi, d) = if s > 0.0 { (lo, hi, r.d) } else { (-hi, -lo, -r.d) };
    if lo > 0.0 { if d >= floor { "right" } else { "too small to matter" } } else if hi < floor { "wrong" } else { "unclear" }
}

fn peak_mb() -> f64 {
    std::fs::read_to_string("/proc/self/status").ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmHWM"))?.split_whitespace().nth(1)?.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0
}
fn now() -> u64 { SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

fn history(u: &Universe, seed: u64, w: u8) -> String {
    let f = arr(u.frames.iter().map(|(y, vs)| format!("[{y},{}]", arr(vs.iter().map(|v| arr(v.iter().map(|x| n(*x))))))));
    let e = arr(u.events.iter().filter(|e| e.w >= w).map(|e| format!("[{},{},{},{},{}]", e.y, q(e.k), if e.v == u32::MAX { "-1".into() } else { e.v.to_string() }, q(&e.t), e.w)));
    format!("{{\"seed\":{seed},\"f\":{f},\"e\":{e}}}")
}
fn mean_series(r: &[Stats]) -> String {
    let len = r.iter().map(|s| s.series.len()).max().unwrap_or(0);
    arr((0..len).map(|i| {
        let mut m = [0.0; 7];
        for s in r { let p = s.series.get(i).copied().unwrap_or_else(|| { let l = s.series[s.series.len() - 1]; [l[0], 0.0, 0.0, 0.0, 0.0, l[5], l[6]] }); for k in 0..7 { m[k] += p[k] / r.len() as f64; } }
        m[0] = r.iter().filter_map(|s| s.series.get(i)).map(|p| p[0]).fold(0.0, f64::max);
        arr(m.iter().map(|x| n(*x)))
    }))
}
fn head(name: &str, s: &Spec) -> String {
    format!("\"id\":{},\"name\":{},\"change\":{},\"guess\":{},\"made\":{}", q(name), q(&s.name), q(&s.change), q(&s.guess), now())
}

const HELP: &str = "engine check DIR NAME | report DIR NAME PAIRS THREADS | world DIR NAME THREADS [key=value ...] | play DIR NAME SEED ANSWERS | stats DIR NAME RUNS THREADS | sweep DIR NAME THREADS";

fn go(a: &[String]) -> Result<(), String> {
    let int = |s: &str| s.parse::<usize>().ok().filter(|x| *x > 0).ok_or(HELP.to_string());
    match a.iter().map(|s| s.as_str()).collect::<Vec<_>>()[..] {
        ["check", dir, name] => {
            let s = load(&file(dir, name)?)?;
            load(&file(dir, &s.control)?)?;
            if s.control != name && (s.guess.is_empty() || s.predict.is_empty()) { return Err(format!("{name}: write guess and predict before running")) }
            println!("ok: {} against {} ({})", s.name, s.control, if spec::is_group(&s.law) { "the law is a group" } else { "the law is NOT a group" });
        }
        ["report", dir, name, pairs, threads] => {
            let (x, pairs, threads) = (load(&file(dir, name)?)?, int(pairs)?, int(threads)?);
            let c = load(&file(dir, &x.control)?)?;
            let t = Instant::now();
            let (p, r) = (many(&c, x.first_seed, pairs, threads), many(&x, x.first_seed, pairs, threads));
            let secs = t.elapsed().as_secs_f64();
            let rs = rows(&p, &r);
            for r in &rs { eprintln!("{:16}{:10.1}{:10.1}{:10.1} +- {:.1}{}", r.key, r.a, r.b, r.d, r.ci, if r.d.abs() > r.ci { "  *" } else { "" }); }
            let pred = arr(x.predict.iter().map(|(m, d)| { let v = verdict(rs.iter().find(|r| r.key == m).unwrap(), d); eprintln!("guess: {m} {d} -> {v}"); arr([q(m), q(d), q(v)]) }));
            let ex = |r: &[Stats]| r.iter().filter(|s| s.extinct.is_some()).count();
            let diff = arr(c.settings().iter().zip(x.settings()).filter(|(a, b)| a.1 != b.1).map(|(a, b)| arr([q(a.0), q(&a.1), q(&b.1)])));
            let sample = |s: &Spec| { let mut u = Universe::new(s, x.first_seed, 1, true); u.play(); history(&u, x.first_seed, 1) };
            println!("{{{},\"control\":{},\"pairs\":{pairs},\"first_seed\":{},\"years\":{},\"seconds\":{},\"mb\":{},\"settings\":{},\"diff\":{diff},\"predict\":{pred},\"metrics\":{},\"extinct\":[{},{}],\"series\":[{},{}],\"sample\":[{},{}]}}",
                head(name, &x), q(&c.name), x.first_seed, x.years, n(secs), n(peak_mb()), arr(x.settings().iter().map(|s| arr([q(s.0), q(&s.1)]))),
                arr(rs.iter().map(|r| arr([q(r.key), n(r.a), n(r.b), n(r.d), n(r.ci)]))), ex(&p), ex(&r), mean_series(&p), mean_series(&r), sample(&c), sample(&x));
        }
        ["sweep", dir, name, threads] => {
            let (x, threads) = (load(&file(dir, name)?)?, int(threads)?);
            let c = load(&file(dir, &x.control)?)?;
            let f = file(dir, name)?.replace(".txt", ".sweep");
            let plan = sweep::Plan::parse(&std::fs::read_to_string(&f).map_err(|e| format!("{f}: {e}"))?, &c, &x).map_err(|e| format!("{f}: {e}"))?;
            let (t, total) = (Instant::now(), plan.rows.len());
            let mut out = vec![];
            for (i, w) in plan.rows.iter().enumerate() {
                let (p, r) = (many(&w.control, plan.first_seed, plan.pairs, threads), many(&w.world, plan.first_seed, plan.pairs, threads));
                let rs = rows(&p, &r);
                let m = rs.iter().find(|r| r.key == plan.metric).unwrap();
                let v = verdict(m, &plan.dir);
                let ex = |r: &[Stats]| r.iter().filter(|s| s.extinct.is_some()).count();
                eprintln!("{}/{total} {:.0} s  {:.1} -> {:.1}  {v}  {}", i + 1, t.elapsed().as_secs_f64(), m.a, m.b, w.label);
                out.push(arr([q(&w.label), n(m.a), n(m.b), n(m.d), n(m.ci), q(v), arr([ex(&p).to_string(), ex(&r).to_string()])]));
            }
            println!("{{{},\"kind\":\"sweep\",\"control\":{},\"pairs\":{},\"first_seed\":{},\"metric\":{},\"direction\":{},\"seconds\":{},\"rows\":{}}}",
                head(name, &x), q(&c.name), plan.pairs, plan.first_seed, q(&plan.metric), q(&plan.dir), n(t.elapsed().as_secs_f64()), arr(out));
        }
        ["stats", dir, name, runs, threads] => {
            let r = many(&load(&file(dir, name)?)?, 1, int(runs)?, int(threads)?);
            for (k, name) in KEYS.iter().enumerate() { let (m, ci) = mean_ci(&r.iter().map(|s| s.v[k]).collect::<Vec<_>>()); println!("{name} {m} {ci}"); }
        }
        ["world", dir, name, threads, ..] => {
            let mut s = load(&file(dir, name)?)?;
            for kv in &a[4..] { let (k, v) = kv.split_once('=').ok_or(HELP)?; s.set(k, v)?; }
            let threads = int(threads)?;
            let t = Instant::now();
            let mut u = Universe::new(&s, 1, threads, true);
            let mut said = Instant::now();
            while u.year < s.years && u.pop() > 0 {
                u.step();
                if said.elapsed().as_secs() >= 10 { said = Instant::now(); eprintln!("year {} people {} {:.0} s {:.0} MB", u.year, u.pop(), t.elapsed().as_secs_f64(), peak_mb()); }
            }
            u.finish();
            let secs = t.elapsed().as_secs_f64();
            eprintln!("done: year {} peak {} people, {secs:.1} s, {:.0} MB, {:.1} M person-years/s", u.year, u.st.v[1], peak_mb(), u.st.person_years as f64 / secs / 1e6);
            println!("{{{},\"kind\":\"world\",\"years\":{},\"threads\":{threads},\"seconds\":{},\"mb\":{},\"person_years\":{},\"settings\":{},\"metrics\":{},\"series\":{},\"firsts\":{}}}",
                head(name, &s), u.year, n(secs), n(peak_mb()), u.st.person_years, arr(s.settings().iter().map(|s| arr([q(s.0), q(&s.1)]))),
                arr(KEYS.iter().zip(u.st.v).map(|(k, v)| arr([q(k), n(v)]))), arr(u.st.series.iter().map(|p| arr(p.iter().map(|x| n(*x))))),
                arr(u.events.iter().filter(|e| e.k == "discovery").map(|e| arr([e.y.to_string(), q(&e.t)]))));
        }
        ["play", dir, name, seed, answers] => {
            let (s, seed) = (load(&file(dir, name)?)?, int(seed)? as u64);
            let mut u = Universe::new(&s, seed, 1, true).led_by(parse_answers(&std::fs::read_to_string(answers).unwrap_or_default()));
            if u.play() {
                println!("{{{},\"kind\":\"played\",\"years\":{},\"valleys\":{},\"metrics\":{},\"series\":{},\"history\":{}}}", head(name, &s), u.year,
                    arr((0..s.valleys).map(|i| q(&valley_name(i)))), arr(KEYS.iter().zip(u.st.v).map(|(k, v)| arr([q(k), n(v)]))),
                    arr(u.st.series.iter().map(|p| arr(p.iter().map(|x| n(*x))))), history(&u, seed, 0));
            } else { println!("{{\"ask\":{}}}", u.ask()); }
        }
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn main() {
    // The command that started us holds our standard input: when it dies, stop instead of heating the machine unwatched.
    if std::env::var_os("PU_TIED").is_some() { std::thread::spawn(|| { let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink()); eprintln!("stopped: pu is gone"); std::process::exit(130) }); }
    let a: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = go(&a) { eprintln!("{e}"); std::process::exit(2) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn verdicts() {
        let r = |d, ci| Row { key: "x", a: 100.0, b: 100.0 + d, d, ci };
        for (d, ci, dir, want) in [(20.0, 5.0, "up", "right"), (20.0, 5.0, "down", "wrong"), (2.0, 1.0, "up", "too small to matter"), (2.0, 9.0, "up", "unclear"),
            (-20.0, 5.0, "down", "right"), (0.5, 1.0, "same", "right"), (20.0, 5.0, "same", "wrong"), (1.0, 9.0, "same", "unclear"), (0.0, 1.0, "up", "wrong")] {
            assert_eq!(verdict(&r(d, ci), dir), want, "{d} {ci} {dir}");
        }
    }
    #[test] fn first_seed_moves_the_histories_and_nothing_else() {
        let s = Spec::parse("years = 60").unwrap();
        let v = |first, runs| many(&s, first, runs, 2).iter().map(|s| s.v).collect::<Vec<_>>();
        assert_eq!(v(1, 6)[3..], v(4, 3)[..]);
        assert_ne!(v(1, 3), v(4, 3));
        let t = Spec::parse("first_seed = 10001").unwrap();
        assert_eq!((t.first_seed, t.settings()), (10001, Spec::default().settings()));
        assert!(Spec::parse("first_seed = 0").is_err());
    }
    #[test] fn names_cannot_leave_the_folder() { assert!(file("/u", "../etc").is_err() && file("/u", "order-world").is_ok()); }
}
