//! pu paper: every number, table and figure of the paper, written from results/ into paper/auto/. Nothing in the paper is typed by hand.
use crate::value::Value;
use std::fmt::Write;
use std::path::Path;

/// One comparison: control, universe, difference, half of the 95% interval, and the verdict the engine gave.
#[derive(Clone, Debug)]
struct Cmp { label: String, a: f64, b: f64, d: f64, ci: f64, dir: String, said: String }

const Z95: f64 = 1.96;

/// The engine's rule, with any floor and any strictness. `z` = 1.96 and `floor` = 0.05 must give the engine's own verdicts.
fn verdict(c: &Cmp, floor: f64, z: f64) -> &'static str {
    let (f, ci) = (floor * c.a.abs().max(1e-9), c.ci * z / Z95);
    let (lo, hi) = (c.d - ci, c.d + ci);
    if c.dir == "same" { return if lo > -f && hi < f { "right" } else if lo > 0.0 || hi < 0.0 { "wrong" } else { "unclear" } }
    let (lo, hi, d) = if c.dir == "up" { (lo, hi, c.d) } else { (-hi, -lo, -c.d) };
    if lo > 0.0 { if d >= f { "right" } else { "too small to matter" } } else if hi < f { "wrong" } else { "unclear" }
}
/// Chance that a normal number is above z (Simpson's rule, far more exact than needed).
fn tail(z: f64) -> f64 {
    let (n, h) = (2000, (12.0 - z) / 2000.0);
    let f = |x: f64| (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
    (0..=n).map(|i| f(z + i as f64 * h) * if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }).sum::<f64>() * h / 3.0
}
/// Bonferroni: the z that keeps the chance of even one false "clear" among m two-sided tests below 5%.
fn strict_z(m: usize) -> f64 {
    let (mut lo, mut hi) = (0.0, 10.0);
    for _ in 0..60 { let z = (lo + hi) / 2.0; if tail(z) > 0.025 / m as f64 { lo = z } else { hi = z } }
    hi
}
fn sweep(v: &Value) -> Vec<Cmp> {
    let dir = v.get("direction").map_or("", |d| d.str());
    v.get("rows").map_or(&[][..], |r| r.items()).iter().map(|r| { let r = r.items(); let n = |i: usize| r[i].num();
        Cmp { label: r[0].str().into(), a: n(1), b: n(2), d: n(3), ci: n(4), dir: dir.into(), said: r[5].str().into() } }).collect()
}
fn guesses(v: &Value) -> Vec<Cmp> {
    let ms = v.get("metrics").map_or(&[][..], |m| m.items());
    v.get("predict").map_or(&[][..], |p| p.items()).iter().filter_map(|p| {
        let p = p.items();
        let m = ms.iter().find(|m| m.items()[0].str() == p[0].str())?.items();
        Some(Cmp { label: p[0].str().into(), a: m[1].num(), b: m[2].num(), d: m[3].num(), ci: m[4].num(), dir: p[1].str().into(), said: p[2].str().into() })
    }).collect()
}
fn pairs_of(label: &str) -> Option<usize> { label.split_once('(')?.1.split_once(" of 36")?.0.parse().ok() }
fn pct(c: &Cmp) -> f64 { 100.0 * c.d / c.a }
fn mean(x: &[f64]) -> f64 { x.iter().sum::<f64>() / x.len() as f64 }
fn span(x: &[f64]) -> (f64, f64) { x.iter().fold((f64::MAX, f64::MIN), |m, v| (m.0.min(*v), m.1.max(*v))) }
fn sign(x: f64) -> String { let r = x.round(); if r == 0.0 { "0".into() } else { format!("${r:+.0}$") } }

pub fn build(root: &Path) -> Result<String, String> {
    let read = |f: String| -> Result<Value, String> { Value::read(std::fs::read_to_string(root.join(&f)).map_err(|e| format!("{f}: {e}"))?.trim()).map_err(|e| format!("{f}: {e}")) };
    let names = |d: &str| -> Result<Vec<String>, String> {
        let mut n: Vec<String> = std::fs::read_dir(root.join(d)).map_err(|e| format!("{d}: {e}"))?.flatten().filter_map(|f| f.file_name().to_str()?.strip_suffix(".json").map(|n| format!("{d}/{n}.json"))).collect();
        n.sort();
        Ok(n)
    };
    // Every guess that was judged in the second round counts for the strict limit, also those of universes that are not in the paper.
    let mut all = vec![];
    for f in names("results")?.into_iter().chain(names("results/sweeps")?) {
        let v = read(f)?;
        if v.get("first_seed").map_or(0.0, |s| s.num()) >= 50001.0 { all.extend(guesses(&v)); all.extend(sweep(&v)); }
    }
    for c in &all { if verdict(c, 0.05, Z95) != c.said && (c.d.abs() - 0.05 * c.a.abs()).abs() > 0.02 { return Err(format!("{}: the engine said {}, here {}", c.label, c.said, verdict(c, 0.05, Z95))) } }
    let z = strict_z(all.len());
    let ow = read("results/order-world.json".into())?;
    let ns = read("results/order-world-no-swap.json".into())?;
    let (ow_g, ns_g) = (guesses(&ow), guesses(&ns));
    let (deaths, losses, noflip) = (&ow_g[0], &ow_g[1], &ns_g[0]);
    let (sw, st, any) = (sweep(&read("results/sweeps/order-world.json".into())?), sweep(&read("results/sweeps/order-steps.json".into())?), sweep(&read("results/sweeps/copy-anybody.json".into())?));
    let step = |k: usize, flips: bool| -> Vec<Cmp> { st[1..].iter().filter(|c| pairs_of(&c.label) == Some(k) && c.label.starts_with("swap = 0") != flips).cloned().collect() };
    let steps = [0, 6, 12, 18, 24, 30];
    if steps.iter().any(|k| step(*k, true).len() != 4) || step(30, false).len() != 4 || sw.len() != 77 || any.len() != 4 { return Err("the sweeps are not the ones the paper describes".into()) }
    let col = |x: &[Cmp]| x.iter().map(|c| c.b).collect::<Vec<_>>();

    // Numbers used in the text.
    let mut o = String::from("% Written by `pu paper`. Do not edit.\n");
    let mut put = |k: &str, v: String| { let _ = writeln!(o, "\\newcommand{{\\{k}}}{{{v}}}"); };
    put("DeathsControl", format!("{:.1}", deaths.a)); put("DeathsOrder", format!("{:.1}", deaths.b)); put("DeathsPct", format!("{:.0}", pct(deaths)));
    put("LossesPct", format!("{:.1}", pct(losses))); put("NoFlipDiff", format!("${:.1} \\pm {:.1}$", noflip.d, noflip.ci));
    put("StepsControl", format!("{:.1}", st[1].a));
    for (k, w) in steps.iter().zip(["Zero", "Six", "Twelve", "Eighteen", "TwentyFour", "Thirty"]) { put(&format!("Step{w}"), format!("{:.1}", mean(&col(&step(*k, true))))); }
    let m = steps.map(|k| mean(&col(&step(k, true))));
    put("FirstStep", format!("{:.0}", m[1] - m[0])); put("LastStep", format!("{:.0}", m[5] - m[4]));
    put("StepNoFlip", format!("{:.1}", mean(&col(&step(30, false))))); put("OwnLaw", format!("{:.1}", st[0].b));
    let (one, rnd) = (&sw[..37], &sw[37..]);
    for (k, g) in [("One", one), ("Rnd", rnd)] { let (lo, hi) = span(&g.iter().map(pct).collect::<Vec<_>>()); put(&format!("Sweep{k}Lo"), format!("{lo:.0}")); put(&format!("Sweep{k}Hi"), format!("{hi:.0}")); }
    for (k, l) in [("HalfFlip", "swap = 0.015"), ("DoubleFlip", "swap = 0.06")] { put(k, format!("{:.0}", pct(sw.iter().find(|c| c.label == l).ok_or(l)?))); }
    put("Guesses", all.len().to_string()); put("StrictZ", format!("{z:.2}"));
    put("AnyControl", format!("{:.1}", any[1].a)); put("AnyOrder", format!("{:.1}", any[1].b)); put("AnyPct", format!("{:.0}", pct(&any[1])));

    // Table: all measures.
    let mut t = String::new();
    let words = [("accident_deaths", "Accident deaths"), ("accidents", "Accidents"), ("repairs", "Repairs"), ("losses", "Losses (a craft level of a valley falls)"), ("craft", "Craft level at the end"), ("discoveries", "Discoveries"),
        ("pop", "People at the end"), ("peak", "Peak population"), ("wars", "Raids"), ("war_deaths", "Raid deaths")];
    let row = |v: &Value, k: &str| v.get("metrics").and_then(|m| m.items().iter().find(|m| m.items()[0].str() == k).cloned()).map(|m| m.items().iter().map(|x| x.num()).collect::<Vec<_>>()).ok_or(format!("no {k}"));
    for (k, w) in words { let (a, b) = (row(&ow, k)?, row(&ns, k)?);
        let _ = writeln!(t, "{w} & {:.1} & {:.1} & ${:+.1} \\pm {:.1}$ & ${:+.1} \\pm {:.1}$ \\\\", a[1], a[2], a[3], a[4], b[3], b[4]); }

    // Table: steps.
    let mut s = String::new();
    for (k, flips) in steps.iter().map(|k| (*k, true)).chain([(30, false)]) {
        let c = step(k, flips); let (lo, hi) = span(&col(&c));
        let _ = writeln!(s, "{k}{} & {:.1} & {:.1} & {lo:.1} to {hi:.1} & {} & {} of 4 \\\\", if flips { "" } else { ", no swaps" }, c[0].a, mean(&col(&c)), sign(100.0 * (mean(&col(&c)) - c[0].a) / c[0].a), c.iter().filter(|c| c.said == "right").count());
    }
    // Table: how many verdicts "right" survive other limits.
    let ordered: Vec<Cmp> = steps[1..].iter().flat_map(|k| step(*k, true)).collect();
    let free: Vec<Cmp> = step(0, true).into_iter().chain(step(30, false)).collect();
    let mut f = String::new();
    let one_word = |c: &Cmp, fl: f64, z: f64| verdict(c, fl, z).to_string();
    let count = |g: &[Cmp], fl: f64, z: f64| format!("{} of {}", g.iter().filter(|c| verdict(c, fl, z) == "right").count(), g.len());
    for (z, zs) in [(Z95, "95\\%"), (z, "strict")] { for fl in [0.02, 0.05, 0.10] {
        let _ = writeln!(f, "{zs} & {:.0}\\% & {} & {} & {} & {} & {} & {} \\\\", fl * 100.0, one_word(deaths, fl, z), one_word(noflip, fl, z), one_word(losses, fl, z), count(&sw, fl, z), count(&ordered, fl, z), count(&free, fl, z));
    } }
    // Table: who is copied.
    let mut w = String::new();
    for (c, l) in any.iter().zip(["best of the adults met", "one random adult", "one random adult, no books", "one random adult, no writing"]) {
        let _ = writeln!(w, "{l} & {:.2} & {:.2} & ${:+.2} \\pm {:.2}$ & {} & {} \\\\", c.a, c.b, c.d, c.ci, sign(pct(c)), c.said);
    }
    // Figures: coordinates for pgfplots.
    let xy = |c: &[(f64, f64)]| c.iter().map(|p| format!("({:.2},{:.2})", p.0, p.1)).collect::<String>();
    let mut g = String::from("% Written by `pu paper`. Do not edit.\n");
    let dots = |flips: bool, ks: &[usize]| ks.iter().flat_map(|k| step(*k, flips).iter().enumerate().map(|(i, c)| (*k as f64 + (i as f64 - 1.5) * 0.45, c.b)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let _ = writeln!(g, "\\newcommand{{\\StepDots}}{{{}}}", xy(&dots(true, &steps)));
    let _ = writeln!(g, "\\newcommand{{\\StepNoFlipDots}}{{{}}}", xy(&dots(false, &[30])));
    let _ = writeln!(g, "\\newcommand{{\\StepMeans}}{{{}}}", xy(&steps.iter().zip(m).map(|(k, m)| (*k as f64, m)).collect::<Vec<_>>()));
    for (k, r) in [("SweepOne", one), ("SweepRnd", rnd)] {
        let mut r: Vec<_> = r.iter().map(|c| (pct(c), 100.0 * c.ci / c.a)).collect();
        r.sort_by(|a, b| a.0.total_cmp(&b.0));
        let _ = writeln!(g, "\\newcommand{{\\{k}}}{{{}}}", r.iter().enumerate().map(|(i, p)| format!("({},{:.1}) +- (0,{:.1})", i + 1, p.0, p.1)).collect::<String>());
    }
    let dir = root.join("paper/auto");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (n, x) in [("numbers", o), ("measures", t), ("steps", s), ("floors", f), ("copying", w), ("figures", g)] { std::fs::write(dir.join(format!("{n}.tex")), x).map_err(|e| format!("{n}: {e}"))?; }
    Ok(format!("paper/auto: 6 files from {} judged guesses, strict limit z = {z:.2}", all.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c(d: f64, ci: f64, dir: &str) -> Cmp { Cmp { label: "x".into(), a: 100.0, b: 100.0 + d, d, ci, dir: dir.into(), said: String::new() } }
    #[test] fn same_rule_as_the_engine() {
        for (d, ci, dir, want) in [(20.0, 5.0, "up", "right"), (20.0, 5.0, "down", "wrong"), (2.0, 1.0, "up", "too small to matter"), (2.0, 9.0, "up", "unclear"),
            (-20.0, 5.0, "down", "right"), (0.5, 1.0, "same", "right"), (20.0, 5.0, "same", "wrong"), (1.0, 9.0, "same", "unclear"), (0.0, 1.0, "up", "wrong")] {
            assert_eq!(verdict(&c(d, ci, dir), 0.05, Z95), want, "{d} {ci} {dir}");
        }
    }
    #[test] fn stricter_limits_remove_verdicts() {
        let x = c(8.0, 6.0, "up");
        assert_eq!([verdict(&x, 0.05, Z95), verdict(&x, 0.10, Z95), verdict(&x, 0.05, 3.7)], ["right", "too small to matter", "unclear"]);
    }
    #[test] fn bonferroni_limits_are_the_known_ones() {
        // From normal tables: 0.05 two-sided is 1.95996, 0.05/10 is 2.80703, 0.05/100 is 3.48076.
        for (m, z) in [(1, 1.95996), (10, 2.80703), (100, 3.48076)] { assert!((strict_z(m) - z).abs() < 1e-4, "{m} {}", strict_z(m)); }
    }
    #[test] fn no_minus_zero() { assert_eq!([sign(-0.4), sign(-2.4), sign(45.2)], ["0", "$-2$", "$+45$"]); }
    #[test] fn labels_say_how_many_pairs_depend_on_order() {
        assert_eq!([pairs_of("swap = 0, world law = 1 (30 of 36 pairs depend on order)"), pairs_of("nothing")], [Some(30), None]);
    }
}
