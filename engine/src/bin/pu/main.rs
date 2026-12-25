//! The workflow: pu help. Runs on the host and starts the engine in rootless Podman.
#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../../json.rs"]
mod json;
mod lead;
mod paper;
mod site;
mod value;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const HELP: &str = "pu new NAME                  start a universe file (then edit it, or ask Claude to)
pu check NAME                is it valid, does it have a guess?
pu run NAME [PAIRS]          compare it with its control, judge the guess, update the dashboard
pu all [PAIRS]               the same for every universe
pu sweep NAME                does the result survive other values of the numbers we chose? (universes/NAME.sweep)
pu world NAME [key=value]    one big world. PU_GB=12 memory cap
                             every run: PU_CPUS=4, pauses at PU_PAUSE_C=82 until 5 C cooler
pu ask NAME SEED             what the six leaders see now
pu answer NAME SEED LINE     their decisions: year TAB Aru=teach: reason TAB Benn=...
pu lead NAME SEED [--model haiku] [--max-calls 100]   Claude plays the leaders (needs `claude auth login`)
pu site                      rebuild the dashboard data
pu paper                     every number, table and figure of the paper, from results/
pu service install|remove    the dashboard's web server, as your own user service
pu build                     tests, then the Podman image and this command";

const NEW: &str = "# One change only. Write guess and predict BEFORE running. Settings: docs/WRITER.md
name = \nchange = \nguess = \npredict = craft down\ncontrol = control\n";

type Res<T> = Result<T, String>;
pub struct Pu { pub root: PathBuf }

fn env<T: std::str::FromStr>(k: &str, or: T) -> Res<T> { std::env::var(k).map_or(Ok(or), |v| v.parse().map_err(|_| format!("{k}={v}: not a valid value"))) }
fn named(s: &str) -> Res<&str> {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') { Ok(s) } else { Err("name: use a-z, 0-9 and -".into()) }
}
fn number(s: &str) -> Res<&str> { s.parse::<u64>().ok().filter(|n| *n > 0).map(|_| s).ok_or(format!("'{s}': expected a number above 0")) }
fn ok(c: &mut Command) -> Res<()> {
    let s = c.status().map_err(|e| format!("{:?}: {e}", c.get_program()))?;
    if s.success() { Ok(()) } else { Err(format!("{:?}: {s}", c.get_program())) }
}
fn quiet(args: &[&str]) -> bool { Command::new("podman").args(args).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success()) }

/// CPU temperature in C, 0 when there is no sensor.
fn temp(sensors: &Path) -> u32 {
    fs::read_dir(sensors).into_iter().flatten().flatten().map(|h| h.path())
        .find(|h| fs::read_to_string(h.join("name")).is_ok_and(|n| n.trim() == "k10temp"))
        .and_then(|h| fs::read_to_string(h.join("temp1_input")).ok()?.trim().parse::<u32>().ok()).unwrap_or(0) / 1000
}
/// Removes runs left paused by a command that was killed: ours are named pu-PID, and that process is gone.
fn orphans() {
    let out = Command::new("podman").args(["ps", "-a", "--format", "{{.Names}}"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    for n in out.lines().filter(|n| orphan(n, |pid| Path::new("/proc").join(pid).exists())) { quiet(&["rm", "-f", n]); }
}
fn orphan(name: &str, alive: impl Fn(&str) -> bool) -> bool {
    name.strip_prefix("pu-").is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && !alive(p))
}
#[derive(Debug, PartialEq)]
enum Heat { Fine, Pause, Resume }
/// Heat is the real limit of a small machine: pause, go on 5 degrees lower, or after 15 s below the limit
/// when other work keeps the machine warm. A paused run makes no heat, so it is never killed. `paused`: for how many seconds.
fn heat(c: u32, paused: Option<u64>, pause: u32) -> Heat {
    match paused {
        None if c >= pause => Heat::Pause,
        Some(s) if c + 5 <= pause || (s >= 15 && c < pause) => Heat::Resume,
        _ => Heat::Fine,
    }
}

impl Pu {
    /// The engine, locked down: no network, read-only, no capabilities. It ends when this command does.
    fn engine(&self, name: &str, cpus: usize, mem: &str, args: &[&str]) -> Res<String> {
        let mount = |d: &str| format!("{}:/{d}:ro", self.root.join(d).display());
        let mut c = Command::new("nice");
        c.args(["-n", "19", "podman", "run", "--rm", "--network", "none", "--read-only", "--cap-drop", "ALL", "--security-opt", "no-new-privileges", "--pids-limit", "64"])
            .args(["--name", name, "--cpus", &cpus.to_string(), "--memory", mem, "--memory-swap", mem, "-v", &mount("universes"), "-v", &mount("minds")]);
        c.args(["-i", "-e", "PU_TIED=1"]);
        c.arg(env("PU_IMAGE", "pu-engine:dev".to_string())?).args(args)
            .stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = c.spawn().map_err(|e| format!("podman: {e}"))?;
        let held = child.stdin.take();
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        drop(held);
        if !out.status.success() { return Err(format!("the engine stopped: {}", out.status)) }
        String::from_utf8(out.stdout).map_err(|e| e.to_string())
    }
    fn small(&self, args: &[&str]) -> Res<String> {
        let name = format!("pu-{}", std::process::id());
        let (cpus, mem) = (env("PU_CPUS", 4)?, env("PU_MEM", "2g".to_string())?);
        self.cooled(&name, || self.engine(&name, cpus, &mem, args))
    }
    /// Runs the engine and watches the CPU meanwhile: pauses that container, goes on, or stops it.
    fn cooled(&self, name: &str, work: impl FnOnce() -> Res<String>) -> Res<String> {
        let (pause, max) = (env("PU_PAUSE_C", 82)?, env("PU_MAX_C", 90)?);
        let sensors = PathBuf::from(env("PU_SENSORS", "/sys/class/hwmon".to_string())?);
        if temp(&sensors) == 0 { eprintln!("warning: no CPU temperature sensor found, heat is not watched") }
        orphans();
        let done = AtomicBool::new(false);
        std::thread::scope(|s| {
            s.spawn(|| {
                let mut paused: Option<Instant> = None;
                while !done.load(Ordering::Relaxed) {
                    let c = temp(&sensors);
                    match heat(c, paused.map(|t| t.elapsed().as_secs()), pause) {
                        Heat::Pause => if quiet(&["pause", name]) { paused = Some(Instant::now()); eprintln!("cooling at {c} C") }
                            // Pausing failed: the run is not up yet, just ended, or cannot be controlled. Too hot, so end it.
                            else if c >= max && quiet(&["kill", name]) { eprintln!("stopped: CPU at {c} C and pausing failed") },
                        Heat::Resume => if quiet(&["unpause", name]) { paused = None },
                        Heat::Fine => {}
                    }
                    for _ in 0..10 { if !done.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_millis(100)) } }
                }
            });
            let out = work();
            done.store(true, Ordering::Relaxed);
            out
        })
    }
    /// When the guess was saved in git: "commit time", or None when the universe or its control was changed since.
    fn guess_saved(&self, name: &str) -> Option<(String, String)> { self.saved(name, false) }
    fn saved(&self, name: &str, sweep: bool) -> Option<(String, String)> {
        let text = fs::read_to_string(self.root.join(format!("universes/{name}.txt"))).ok()?;
        let control = text.lines().filter_map(|l| l.split('#').next()?.split_once('=')).filter(|p| p.0.trim() == "control").last().map_or("control", |p| p.1.trim());
        let mut files = vec![format!("universes/{name}.txt"), format!("universes/{control}.txt")];
        if sweep { files.push(format!("universes/{name}.sweep")); }
        let git = |a: &[&str], f: &[String]| Command::new("git").arg("-C").arg(&self.root).args(a).arg("--").args(f).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
        if !git(&["status", "--porcelain", "--ignored"], &files)?.is_empty() { return None }
        let (c, t) = git(&["log", "-1", "--format=%h %ct"], &files)?.split_once(' ').map(|p| (p.0.to_string(), p.1.to_string()))?;
        Some((c, t))
    }
    fn save(&self, json: &str, name: &str) -> Res<()> {
        value::Value::read(json.trim())?;
        site::write(&self.root.join(format!("results/{name}.json")), json)?;
        println!("saved results/{name}.json");
        self.site()
    }
    fn site(&self) -> Res<()> { println!("{}", site::build(&self.root)?); Ok(()) }
    fn check(&self, name: &str) -> Res<()> { print!("{}", self.small(&["check", "/universes", named(name)?])?); Ok(()) }
    fn run(&self, name: &str, pairs: &str) -> Res<()> {
        number(pairs)?;
        self.check(name)?;
        let saved = self.guess_saved(name);
        if saved.is_none() { eprintln!("note: this universe is not committed as it is now, so nothing proves when the guess was written") }
        let mut d = value::Value::read(self.small(&["report", "/universes", name, pairs, &env("PU_CPUS", 4usize)?.to_string()])?.trim())?;
        if let Some((commit, time)) = saved { d.put("guess_commit", value::Value::Str(commit)); d.put("guess_time", value::Value::Raw(time)); }
        self.save(&d.write(), name)
    }
    fn sweep(&self, name: &str) -> Res<()> {
        let saved = self.saved(named(name)?, true);
        if saved.is_none() { eprintln!("note: the plan is not committed as it is now, so nothing proves it was written before the run") }
        let mut d = value::Value::read(self.small(&["sweep", "/universes", name, &env("PU_CPUS", 4usize)?.to_string()])?.trim())?;
        if let Some((commit, time)) = saved { d.put("guess_commit", value::Value::Str(commit)); d.put("guess_time", value::Value::Raw(time)); }
        // Its own folder: the dashboard shows comparisons, not sweeps.
        fs::create_dir_all(self.root.join("results/sweeps")).map_err(|e| e.to_string())?;
        site::write(&self.root.join(format!("results/sweeps/{name}.json")), &d.write())?;
        println!("saved results/sweeps/{name}.json");
        Ok(())
    }
    fn all(&self, pairs: &str) -> Res<()> {
        let mut u: Vec<String> = fs::read_dir(self.root.join("universes")).map_err(|e| e.to_string())?.flatten()
            .filter_map(|f| f.file_name().to_str()?.strip_suffix(".txt").map(String::from))
            .filter(|n| !["control", "planet", "ai-"].iter().any(|p| n.starts_with(p))).collect();
        u.sort();
        u.iter().try_for_each(|n| self.run(n, pairs))
    }
    fn world(&self, name: &str, over: &[&str]) -> Res<()> {
        named(name)?;
        let lock = File::create(self.root.join("results/.world.lock")).map_err(|e| e.to_string())?;
        if lock.try_lock().is_err() { return Err("a world is already running".into()) }
        // We hold the lock, so a container with this name was left by a command that died.
        quiet(&["rm", "-f", "-i", "pu-world"]);
        let (gb, cpus) = (env("PU_GB", 12u64)?, env("PU_CPUS", 4usize)?);
        let free = fs::read_to_string("/proc/meminfo").ok()
            .and_then(|m| m.lines().find(|l| l.starts_with("MemAvailable"))?.split_whitespace().nth(1)?.parse::<u64>().ok()).unwrap_or(0) / 1048576;
        if gb + 4 > free { return Err(format!("asked for {gb} GB, {free} GB available, 4 GB must stay free for the server")) }
        let threads = cpus.to_string();
        let mut args = vec!["world", "/universes", name, &threads];
        args.extend(over);
        self.save(&self.cooled("pu-world", || self.engine("pu-world", cpus, &format!("{gb}g"), &args))?, name)
    }
    fn mind(&self, name: &str, seed: &str) -> Res<String> { Ok(format!("minds/{}.{}.tsv", named(name)?, number(seed)?)) }
    pub fn ask(&self, name: &str, seed: &str) -> Res<String> {
        let f = self.mind(name, seed)?;
        OpenOptions::new().create(true).append(true).open(self.root.join(&f)).map_err(|e| format!("{f}: {e}"))?;
        self.small(&["play", "/universes", name, seed, &format!("/{f}")])
    }
    /// Adds one line of decisions. The next question, or None when the history is finished and saved.
    pub fn answer(&self, name: &str, seed: &str, line: &str) -> Res<Option<String>> {
        let f = self.mind(name, seed)?;
        if line.trim().is_empty() || line.contains('\n') { return Err("an answer is one line".into()) }
        let mut file = OpenOptions::new().create(true).append(true).open(self.root.join(&f)).map_err(|e| format!("{f}: {e}"))?;
        writeln!(file, "{line}").map_err(|e| e.to_string())?;
        let out = self.ask(name, seed)?;
        if out.starts_with("{\"ask\"") { return Ok(Some(out)) }
        self.save(&out, &format!("{name}.led"))?;
        println!("FINISHED");
        Ok(None)
    }
    fn service(&self, install: bool) -> Res<()> {
        let home = PathBuf::from(std::env::var("HOME").map_err(|_| "no HOME")?);
        let units = home.join(".config/systemd/user");
        let ctl = |a: &[&str]| ok(Command::new("systemctl").arg("--user").args(a));
        let files = ["pu-web.socket", "pu-web.service"];
        if !install {
            let _ = ctl(&["disable", "--now", files[0], files[1]]);
            for f in files { let _ = fs::remove_file(units.join(f)); }
            return ctl(&["daemon-reload"]);
        }
        if !quiet(&["image", "exists", "finrs-finance-rs:dev"]) {
            ok(Command::new("podman").args(["load", "-q", "-i"]).arg(home.join("Documents/Research/minibox/finance-rs/dist/finance-rs-image.tar")))?;
        }
        fs::create_dir_all(&units).map_err(|e| e.to_string())?;
        for f in files { fs::copy(self.root.join("service").join(f), units.join(f)).map_err(|e| format!("{f}: {e}"))?; }
        ctl(&["daemon-reload"])?;
        ctl(&["enable", "--now", files[0]])
    }
    fn go(&self, a: &[&str]) -> Res<()> {
        for d in ["results", "minds", "site/data"] { fs::create_dir_all(self.root.join(d)).map_err(|e| format!("{d}: {e}"))?; }
        match a {
            ["build"] => ok(&mut Command::new(self.root.join("engine/build.sh"))),
            ["new", name] => {
                let f = format!("universes/{}.txt", named(name)?);
                let mut file = OpenOptions::new().write(true).create_new(true).open(self.root.join(&f)).map_err(|e| format!("{f}: {e}"))?;
                file.write_all(NEW.as_bytes()).map_err(|e| e.to_string())?;
                println!("{f}");
                Ok(())
            }
            ["check", name] => self.check(name),
            ["run", name] => self.run(name, "5000"),
            ["run", name, pairs] => self.run(name, pairs),
            ["sweep", name] => self.sweep(name),
            ["all"] => self.all("5000"),
            ["all", pairs] => self.all(pairs),
            ["world", name, over @ ..] => self.world(name, over),
            ["ask", name] => { print!("{}", self.ask(name, "1")?); Ok(()) }
            ["ask", name, seed] => { print!("{}", self.ask(name, seed)?); Ok(()) }
            ["answer", name, seed, line] => { if let Some(q) = self.answer(name, seed, line)? { print!("{q}") } Ok(()) }
            ["lead", name, seed, rest @ ..] => {
                let (mut model, mut max) = ("haiku", "100");
                for p in rest.chunks(2) { match p { ["--model", m] => model = m, ["--max-calls", n] => max = number(n)?, _ => return Err(HELP.into()) } }
                lead::play(self, name, seed, model, max.parse().map_err(|_| HELP)?)
            }
            ["site"] => self.site(),
            ["paper"] => { println!("{}", paper::build(&self.root)?); Ok(()) }
            ["service", "install"] => self.service(true),
            ["service", "remove"] => self.service(false),
            [] | ["help"] => { println!("{HELP}"); Ok(()) }
            _ => Err(HELP.into()),
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let root = std::env::var_os("PU_ROOT").map(PathBuf::from).or_else(|| Some(std::env::current_exe().ok()?.canonicalize().ok()?.parent()?.into()));
    let r = root.ok_or("cannot find the project folder".to_string()).and_then(|root| Pu { root }.go(&a.iter().map(|s| s.as_str()).collect::<Vec<_>>()));
    if let Err(e) = r { eprintln!("{e}"); std::process::exit(1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn heat_pauses_and_resumes() {
        for (c, paused, want) in [(81, None, Heat::Fine), (82, None, Heat::Pause), (95, None, Heat::Pause), (95, Some(99), Heat::Fine), (82, Some(99), Heat::Fine),
            (81, Some(14), Heat::Fine), (81, Some(15), Heat::Resume), (77, Some(0), Heat::Resume), (0, None, Heat::Fine)] {
            assert_eq!(heat(c, paused, 82), want, "{c} {paused:?}");
        }
    }
    #[test] fn only_our_own_dead_runs_are_removed() {
        let alive = |p: &str| p == "7";
        assert!(orphan("pu-12", alive));
        for n in ["pu-7", "pu-web", "pu-world", "pu-", "core-caddy", "xpu-12"] { assert!(!orphan(n, alive), "{n}"); }
    }
    #[test] fn sensor_is_found_by_name() {
        let d = std::env::temp_dir().join(format!("pu-temp-{}", std::process::id()));
        for (h, n, t) in [("hwmon0", "nvme", "30000"), ("hwmon3", "k10temp", "84250")] { fs::create_dir_all(d.join(h)).unwrap(); fs::write(d.join(h).join("name"), format!("{n}\n")).unwrap(); fs::write(d.join(h).join("temp1_input"), format!("{t}\n")).unwrap(); }
        assert_eq!((temp(&d), temp(&d.join("none"))), (84, 0));
        fs::remove_dir_all(d).unwrap();
    }
    #[test] fn unsafe_names_and_seeds_are_refused() {
        let p = Pu { root: "/nowhere".into() };
        assert!(p.mind("../x", "1").is_err() && p.mind("x", "../1").is_err() && p.mind("x", "0").is_err() && p.mind("order-world", "1").is_ok());
    }
    #[test] fn a_guess_counts_as_saved_only_when_committed_and_unchanged() {
        let d = std::env::temp_dir().join(format!("pu-git-{}", std::process::id()));
        fs::create_dir_all(d.join("universes")).unwrap();
        let git = |a: &[&str]| assert!(Command::new("git").arg("-C").arg(&d).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(a).stdout(Stdio::null()).status().unwrap().success());
        let put = |f: &str, t: &str| fs::write(d.join("universes").join(f), t).unwrap();
        git(&["init", "-q"]);
        let p = Pu { root: d.clone() };
        put("a.txt", "control = c # x\n"); put("c.txt", "name = C\n");
        assert_eq!(p.guess_saved("a"), None);
        git(&["add", "."]); git(&["commit", "-qm", "x"]);
        assert!(p.guess_saved("a").is_some());
        put("c.txt", "war = off\n");
        assert_eq!(p.guess_saved("a"), None);
        git(&["commit", "-qam", "y"]);
        put("a.sweep", "predict = pop up\n");
        assert!(p.guess_saved("a").is_some() && p.saved("a", true).is_none());
        git(&["add", "."]); git(&["commit", "-qm", "z"]);
        assert!(p.saved("a", true).is_some());
        fs::remove_dir_all(d).unwrap();
    }
    #[test] fn new_never_overwrites() {
        let d = std::env::temp_dir().join(format!("pu-new-{}", std::process::id()));
        fs::create_dir_all(d.join("universes")).unwrap();
        let p = Pu { root: d.clone() };
        assert!(p.go(&["new", "a"]).is_ok() && p.go(&["new", "a"]).is_err() && p.go(&["new", "A/b"]).is_err() && p.go(&["what"]).is_err());
        fs::remove_dir_all(d).unwrap();
    }
}
