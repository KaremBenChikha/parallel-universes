//! A sweep file asks: does this result survive when the numbers we chose are different?
//! One line per row, `key = value, key = value`: both worlds get them. `world key = value` changes only the size of the
//! universe's own change. Rows are written out in full, so the file is the complete plan and can be saved before the run.
use crate::spec::{order_pairs, Spec};

pub struct Row { pub label: String, pub control: Spec, pub world: Spec }
pub struct Plan { pub metric: String, pub dir: String, pub first_seed: u64, pub pairs: usize, pub rows: Vec<Row> }

impl Plan {
    pub fn parse(text: &str, control: &Spec, world: &Spec) -> Result<Plan, String> {
        let mut head = Spec::default();
        let mut pairs = 1000;
        // The first row changes nothing: the same result again, on the sweep's own seeds.
        let mut rows = vec![Row { label: "nothing".into(), control: control.clone(), world: world.clone() }];
        let changed: Vec<&str> = control.settings().iter().zip(world.settings()).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0).collect();
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() { continue }
            let mut row = || -> Result<(), String> {
                let (k, v) = line.split_once('=').ok_or("expected key = value")?;
                match k.trim() {
                    "predict" | "first_seed" => return head.set(k.trim(), v.trim()),
                    "pairs" => { pairs = v.trim().parse().ok().filter(|p| (2..=100_000).contains(p)).ok_or("pairs: 2 to 100000")?; return Ok(()) }
                    _ => {}
                }
                let mut r = Row { label: line.into(), control: control.clone(), world: world.clone() };
                for part in line.split(',') {
                    let (k, v) = part.split_once('=').ok_or("expected key = value")?;
                    let (k, v) = (k.trim(), v.trim());
                    let (only, k) = k.strip_prefix("world ").map_or((false, k), |k| (true, k.trim()));
                    if !control.settings().iter().any(|s| s.0 == k) { return Err(format!("'{k}' is not a setting of the world")) }
                    if only != changed.contains(&k) { return Err(format!("{k}: write 'world {k}' for what the universe itself changes, and only for that")) }
                    if !only { r.control.set(k, v)?; }
                    r.world.set(k, v)?;
                }
                if r.world.law != world.law { r.label += &format!(" ({} of 36 pairs depend on order)", order_pairs(&r.world.law)); }
                rows.push(r);
                Ok(())
            };
            row().map_err(|e| format!("line {}: {e}", i + 1))?;
        }
        let [(metric, dir)] = &head.predict[..] else { return Err("write one prediction, for example: predict = pop up".into()) };
        Ok(Plan { metric: metric.clone(), dir: dir.clone(), first_seed: head.first_seed, pairs, rows })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan(t: &str) -> Result<Plan, String> { Plan::parse(t, &Spec::default(), &Spec::parse("drought = 0.1").unwrap()) }
    #[test] fn rows_change_both_worlds_and_keep_the_one_difference() {
        let p = plan("predict = pop up # x\npairs = 50\nfirst_seed = 7\nland = 20\nland = 80, swap = 0.01\nworld drought = 0.2\n").unwrap();
        assert_eq!((p.metric.as_str(), p.dir.as_str(), p.pairs, p.first_seed, p.rows.len()), ("pop", "up", 50, 7, 4));
        assert!(p.rows.iter().all(|r| r.control.drought == 0.025));
        assert_eq!(p.rows.iter().map(|r| (r.control.land, r.world.land, r.world.swap, r.world.drought)).collect::<Vec<_>>(),
            [(40.0, 40.0, 0.03, 0.1), (20.0, 20.0, 0.03, 0.1), (80.0, 80.0, 0.01, 0.1), (40.0, 40.0, 0.03, 0.2)]);
    }
    #[test] fn a_row_with_another_law_says_how_much_order_matters() {
        let x = Spec::parse("law = ordered").unwrap();
        let p = Plan::parse("predict = wars up\nworld law = 012345 123450 234501 345012 450123 501234\nswap = 0, world law = 103245 251304 430521 542130 314052 025413\nswap = 0", &Spec::default(), &x).unwrap();
        assert_eq!([0, 18], [order_pairs(&Spec::default().law), order_pairs(&x.law)]);
        assert!(p.rows[1].label.ends_with("(0 of 36 pairs depend on order)") && p.rows[2].label.ends_with("(30 of 36 pairs depend on order)") && p.rows[3].label == "swap = 0");
        assert!(p.rows[1..3].iter().all(|r| r.control.law == Spec::default().law));
    }
    #[test] fn plans_that_would_mislead_are_refused() {
        for bad in ["land = 20", "predict = pop up, craft up", "predict = pop up\ndrought = 0.05", "predict = pop up\nworld land = 20", "predict = pop up\nname = x",
                    "predict = pop up\nland = -1", "predict = pop up\npairs = 1", "predict = pop up\nland"] { assert!(plan(bad).is_err(), "{bad}"); }
    }
}
