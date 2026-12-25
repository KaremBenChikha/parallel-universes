//! A universe file: `key = value` lines, `#` comments. Unknown keys and out-of-range values are errors,
//! so a universe writer (person or AI) can only change what the engine really simulates.

pub type Table = [[u8; 6]; 6];

#[derive(Clone, Debug)]
pub struct Spec {
    pub name: String,
    pub change: String,
    pub guess: String,
    pub control: String,
    /// Checkable form of the guess: (metric, "up" | "down" | "same").
    pub predict: Vec<(String, String)>,
    /// History i of a comparison uses seed first_seed + i - 1, in the control too. Not a law of the world.
    pub first_seed: u64,
    pub neighbours: usize,
    pub law: Table,
    pub years: u32,
    pub valleys: usize,
    pub founders: usize,
    pub land: f64,
    pub council: u32,
    pub swap: f64,
    pub substitute: f64,
    pub script_factor: f64,
    pub script_cost: f64,
    pub experiment: f64,
    pub lifespan: f64,
    pub drought: f64,
    /// None: soil wears out and recovers. Some(x): it stays at x whatever happens.
    pub soil: Option<f64>,
    /// Numbers we chose. They are settings so that `pu sweep` can test how much the results depend on them.
    pub accident_chance: f64,
    pub accident_size: f64,
    pub soil_gain: f64,
    pub soil_loss: f64,
    pub soil_plenty: f64,
    pub drought_harvest: f64,
    pub hunger_death: f64,
    pub births: f64,
    pub repair: f64,
    pub writing: bool,
    /// A valley that writes keeps a book per craft, and children can learn from it. Off: writing only makes copies more exact.
    pub books: bool,
    /// Children copy each craft from the best adult they meet. Off: from one adult drawn evenly, whatever that adult knows.
    pub best: bool,
    pub war: bool,
}

pub fn abelian() -> Table {
    let mut t = [[0; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            t[a][b] = ((a + b) % 6) as u8;
        }
    }
    t
}

pub fn ordered() -> Table {
    const P: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let mut t = [[0; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            let c = [P[a][P[b][0]], P[a][P[b][1]], P[a][P[b][2]]];
            t[a][b] = P.iter().position(|p| *p == c).unwrap() as u8;
        }
    }
    t
}

/// How many of the 36 pairs give something else when their order is flipped: 0 = order never matters, 30 = the most possible.
pub fn order_pairs(t: &Table) -> usize { (0..36).filter(|i| t[i / 6][i % 6] != t[i % 6][i / 6]).count() }

pub fn is_group(t: &Table) -> bool {
    let m = |a: usize, b: usize| t[a][b] as usize;
    let Some(e) = (0..6).find(|&e| (0..6).all(|x| m(e, x) == x && m(x, e) == x)) else { return false };
    (0..6).all(|a| (0..6).any(|b| m(a, b) == e))
        && (0..216).all(|i| {
            let (a, b, c) = (i / 36, i / 6 % 6, i % 6);
            m(m(a, b), c) == m(a, m(b, c))
        })
}

impl Default for Spec {
    fn default() -> Self {
        Spec {
            name: "unnamed".into(), change: String::new(), guess: String::new(), control: "control".into(), predict: vec![], first_seed: 1,
            neighbours: 5, law: abelian(), years: 1000,
            valleys: 6, founders: 20, land: 40.0, council: 10, swap: 0.03, substitute: 0.004, script_factor: 0.25,
            script_cost: 0.08, experiment: 0.01, lifespan: 1.0, drought: 0.025, soil: None,
            accident_chance: 1.0, accident_size: 3.0, soil_gain: 0.01, soil_loss: 0.004, soil_plenty: 1.1, drought_harvest: 0.6, hunger_death: 0.22, births: 0.15, repair: 0.15,
            writing: true, books: true, best: true, war: true,
        }
    }
}

fn num(k: &str, v: &str, lo: f64, hi: f64) -> Result<f64, String> {
    let x: f64 = v.parse().map_err(|_| format!("{k}: '{v}' is not a number"))?;
    if x >= lo && x <= hi { Ok(x) } else { Err(format!("{k}: {v} is outside {lo} to {hi}")) }
}

fn flag(k: &str, v: &str) -> Result<bool, String> {
    match v { "on" => Ok(true), "off" => Ok(false), _ => Err(format!("{k}: use on or off")) }
}

impl Spec {
    pub fn set(&mut self, k: &str, v: &str) -> Result<(), String> {
        match k {
            "name" => self.name = v.into(),
            "change" => self.change = v.into(),
            "guess" => self.guess = v.into(),
            "control" => self.control = v.into(),
            "predict" => {
                self.predict = vec![];
                for p in v.split(',') {
                    let (m, d) = p.trim().split_once(' ').ok_or("predict: write 'metric up', 'metric down' or 'metric same'")?;
                    if !crate::sim::KEYS.contains(&m) || !["up", "down", "same"].contains(&d.trim()) {
                        return Err(format!("predict: '{}' is not a known metric with up, down or same", p.trim()));
                    }
                    self.predict.push((m.into(), d.trim().into()));
                }
            }
            "first_seed" => self.first_seed = num(k, v, 1.0, 1e12)? as u64,
            "neighbours" => self.neighbours = num(k, v, 1.0, 50.0)? as usize,
            "law" => {
                self.law = match v {
                    "abelian" => abelian(),
                    "ordered" => ordered(),
                    _ => {
                        let d: Vec<u8> = v.bytes().filter(|b| !b.is_ascii_whitespace()).map(|b| b.wrapping_sub(b'0')).collect();
                        if d.len() != 36 || d.iter().any(|x| *x > 5) {
                            return Err("law: abelian, ordered, or 36 digits from 0 to 5".into());
                        }
                        let mut t = [[0; 6]; 6];
                        for (i, x) in d.iter().enumerate() { t[i / 6][i % 6] = *x; }
                        for x in 0..6 {
                            if d.iter().filter(|y| **y == x).count() != 6 {
                                return Err("law: each material must come from exactly 6 pairs, or blind luck is not equal".into());
                            }
                        }
                        t
                    }
                }
            }
            "years" => self.years = num(k, v, 1.0, 100_000.0)? as u32,
            "valleys" => self.valleys = num(k, v, 1.0, 5_000_000.0)? as usize,
            "founders" => self.founders = num(k, v, 2.0, 1_000_000.0)? as usize,
            "land" => self.land = num(k, v, 1.0, 2_000_000.0)?,
            "council" => self.council = num(k, v, 1.0, 1000.0)? as u32,
            "swap" => self.swap = num(k, v, 0.0, 1.0)?,
            "substitute" => self.substitute = num(k, v, 0.0, 1.0)?,
            "script_factor" => self.script_factor = num(k, v, 0.0, 1.0)?,
            "script_cost" => self.script_cost = num(k, v, 0.0, 0.9)?,
            "experiment" => self.experiment = num(k, v, 0.0, 0.15)?,
            "lifespan" => self.lifespan = num(k, v, 0.5, 20.0)?,
            "drought" => self.drought = num(k, v, 0.0, 1.0)?,
            "soil" => self.soil = if v == "live" { None } else { Some(num(k, v, 0.2, 1.0)?) },
            "accident_chance" => self.accident_chance = num(k, v, 0.0, 10.0)?,
            "accident_size" => self.accident_size = num(k, v, 1.0, 20.0)?,
            "soil_gain" => self.soil_gain = num(k, v, 0.0, 1.0)?,
            "soil_loss" => self.soil_loss = num(k, v, 0.0, 1.0)?,
            "soil_plenty" => self.soil_plenty = num(k, v, 0.5, 3.0)?,
            "drought_harvest" => self.drought_harvest = num(k, v, 0.0, 1.0)?,
            "hunger_death" => self.hunger_death = num(k, v, 0.0, 1.0)?,
            "births" => self.births = num(k, v, 0.01, 1.0)?,
            "repair" => self.repair = num(k, v, 0.0, 1.0)?,
            "writing" => self.writing = flag(k, v)?,
            "books" => self.books = flag(k, v)?,
            "best" => self.best = flag(k, v)?,
            "war" => self.war = flag(k, v)?,
            _ => return Err(format!("unknown key '{k}': the engine does not simulate that")),
        }
        Ok(())
    }

    pub fn parse(text: &str) -> Result<Spec, String> {
        let mut s = Spec::default();
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() { continue }
            let (k, v) = line.split_once('=').ok_or(format!("line {}: expected key = value", i + 1))?;
            s.set(k.trim(), v.trim()).map_err(|e| format!("line {}: {e}", i + 1))?;
        }
        Ok(s)
    }

    pub fn settings(&self) -> Vec<(&'static str, String)> {
        let on = |b| if b { "on".to_string() } else { "off".to_string() };
        let law = if self.law == abelian() { "abelian".into() } else if self.law == ordered() { "ordered".into() } else { "custom".to_string() };
        vec![("law", law), ("years", self.years.to_string()), ("valleys", self.valleys.to_string()), ("founders", self.founders.to_string()),
             ("land", self.land.to_string()), ("neighbours", self.neighbours.to_string()), ("council", self.council.to_string()),
             ("swap", self.swap.to_string()), ("substitute", self.substitute.to_string()), ("writing", on(self.writing)), ("books", on(self.books)), ("best", on(self.best)),
             ("script_factor", self.script_factor.to_string()), ("script_cost", self.script_cost.to_string()),
             ("experiment", self.experiment.to_string()), ("lifespan", self.lifespan.to_string()), ("drought", self.drought.to_string()),
             ("soil", self.soil.map_or("live".into(), |x| x.to_string())),
             ("accident_chance", self.accident_chance.to_string()), ("accident_size", self.accident_size.to_string()), ("soil_gain", self.soil_gain.to_string()), ("soil_loss", self.soil_loss.to_string()), ("soil_plenty", self.soil_plenty.to_string()), ("drought_harvest", self.drought_harvest.to_string()), ("hunger_death", self.hunger_death.to_string()), ("births", self.births.to_string()), ("repair", self.repair.to_string()),
             ("war", on(self.war))]
    }
}
