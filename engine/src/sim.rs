//! The world. Same rules as universe/sim.py. A person is exactly 64 bytes, and every valley has its own random
//! stream, so a history is the same whatever the number of threads.
use crate::spec::{Spec, Table};

pub const MAX: usize = 10;
const POWER: usize = 3;
const DEAD: u16 = 0x8000;
const LEADER: u16 = 0x4000;
const AGE: u16 = 0x3fff;
const LOG_MAX_VALLEYS: usize = 50;
pub const CRAFTS: [&str; 4] = ["food", "healing", "shelter", "power"];
pub const MATERIALS: [&str; 6] = ["salt", "iron", "ash", "clay", "amber", "glass"];
const SYL: [&str; 16] = ["ka", "lo", "mi", "ren", "tas", "vi", "oru", "sel", "dan", "ne", "ya", "kor", "him", "ul", "be", "sha"];

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64, stream: u64) -> Self {
        let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03);
        let a = r.next();
        Rng(a ^ Rng(stream.wrapping_mul(0xA0761D6478BD642F)).next())
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn below(&mut self, n: usize) -> usize { ((self.next() as u128 * n as u128) >> 64) as usize }
    pub fn gauss(&mut self, m: f64, s: f64) -> f64 {
        m + s * (-2.0 * (1.0 - self.f()).ln()).sqrt() * (std::f64::consts::TAU * self.f()).cos()
    }
    fn mat(&mut self) -> u8 { self.below(6) as u8 }
}
fn name(r: &mut Rng) -> String {
    let (a, b) = (SYL[r.below(16)], SYL[r.below(16)]);
    a[..1].to_uppercase() + &a[1..] + b
}

type Stage = [u8; 4];

/// 10 stages of 11 bits per craft (56 bytes), length and working level per craft, age and flags, four 4-bit traits.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Person { know: [[u8; 14]; 4], lv: [u8; 4], age: u16, tr: u16 }
const _: () = assert!(std::mem::size_of::<Person>() == 64);

impl Person {
    fn new(r: &mut Rng, age: u16) -> Self { Person { know: [[0; 14]; 4], lv: [0; 4], age, tr: r.next() as u16 } }
    #[inline] fn years(&self) -> u16 { self.age & AGE }
    #[inline] fn adult(&self) -> bool { self.age & DEAD == 0 && self.years() >= 16 }
    #[inline] fn lvl(&self, d: usize) -> usize { (self.lv[d] & 15) as usize }
    #[inline] fn len(&self, d: usize) -> usize { (self.lv[d] >> 4) as usize }
    fn set(&mut self, d: usize, len: usize, lvl: usize) { self.lv[d] = (len << 4 | lvl) as u8 }
    fn word(&self, d: usize) -> u128 { let mut b = [0; 16]; b[..14].copy_from_slice(&self.know[d]); u128::from_le_bytes(b) }
    fn stage(&self, d: usize, i: usize) -> Stage {
        let x = (self.word(d) >> (11 * i)) as u32 & 0x7ff;
        [(x / 216) as u8, (x / 36 % 6) as u8, (x / 6 % 6) as u8, (x % 6) as u8]
    }
    fn put(&mut self, d: usize, i: usize, s: Stage) {
        let x = s.iter().fold(0u128, |a, m| a * 6 + *m as u128);
        let w = self.word(d) & !(0x7ff << (11 * i)) | x << (11 * i);
        self.know[d].copy_from_slice(&w.to_le_bytes()[..14]);
    }
}
fn trait_of(tr: u16, i: usize) -> f64 { ((tr >> (4 * i) & 15) as f64 + 0.5) / 16.0 }
const CURIOUS: usize = 0; const CAREFUL: usize = 1; const KIND: usize = 2; const BOLD: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Explore, Teach, Trade, Raid, Script, Settle }
pub const ACTS: [(&str, Act); 6] = [("explore", Act::Explore), ("teach", Act::Teach), ("trade", Act::Trade), ("raid", Act::Raid), ("write", Act::Script), ("settle", Act::Settle)];
impl Act { pub fn word(self) -> &'static str { ACTS.iter().find(|a| a.1 == self).unwrap().0 } }

#[derive(Clone, Debug)]
pub struct Event { pub y: u32, pub k: &'static str, pub v: u32, pub t: String, pub w: u8 }

pub struct Village {
    pub people: Vec<Person>, r: Rng, pub soil: f64, pub script: bool, pub policy: Act, leader: Option<(String, u16)>, pub levels: [u8; 4],
    losses: f64, hunger: f64, bonus: f64, adults: u32, count: [u64; 6], news: Vec<Event>, found: [(u8, u8); 4], past: Vec<String>,
    /// The written recipes: what they hold and how far they work. Empty when the valley does not write.
    book: Person,
}
const NO_BOOK: Person = Person { know: [[0; 14]; 4], lv: [0; 4], age: 0, tr: 0 };
const DISC: usize = 0; const LOSS: usize = 1; const REP: usize = 2; const ACC: usize = 3; const ACCD: usize = 4;

pub const KEYS: [&str; 12] = ["pop", "peak", "valleys", "craft", "discoveries", "losses", "repairs", "accidents", "accident_deaths", "wars", "war_deaths", "scripts"];
/// year, people, craft level, soil, share of valleys that write, accident deaths so far, war deaths so far
pub type Point = [f64; 7];
#[derive(Default, Clone, Debug)]
pub struct Stats { pub v: [f64; 12], pub extinct: Option<u32>, pub person_years: u64, pub series: Vec<Point> }

struct Ctx { s: Spec, t: Table, targets: [[[u8; 2]; MAX]; 4], hazard: Vec<f64>, top: u16, log: bool }

impl Ctx {
    fn works(&self, d: usize, i: usize, s: &Stage) -> bool {
        self.t[s[0] as usize][s[1] as usize] == self.targets[d][i][0] && self.t[s[2] as usize][s[3] as usize] == self.targets[d][i][1]
    }
    fn measure(&self, q: &mut Person, d: usize) {
        let n = q.len(d);
        let l = (0..n).take_while(|&i| self.works(d, i, &q.stage(d, i))).count();
        q.set(d, n, l);
    }
    fn copy(&self, r: &mut Rng, src: &Person, dst: &mut Person, d: usize, script: bool) {
        let k = if script { self.s.script_factor } else { 1.0 };
        for i in 0..src.len(d) {
            let mut s = src.stage(d, i);
            for j in [0, 2] {
                if r.f() < self.s.swap * k { s.swap(j, j + 1); }
                if r.f() < self.s.substitute * k { s[j] = r.mat(); }
            }
            dst.put(d, i, s);
        }
        dst.set(d, src.len(d), 0);
        self.measure(dst, d);
    }
    fn news(&self, v: &mut Village, y: u32, k: &'static str, w: u8, t: impl FnOnce(&mut Rng) -> String) {
        // Names come from a throwaway stream, so logging never changes history.
        if self.log { let mut r = Rng::new(v.news.len() as u64 + 1, (y as u64) << 20 | v.people.len() as u64); v.news.push(Event { y, k, v: 0, t: t(&mut r), w }); }
    }

    fn accident(&self, v: &mut Village, y: u32, level: usize) {
        let alive = v.people.iter().filter(|p| p.age & DEAD == 0).count();
        let n = (alive / 2).min(1 + v.r.below((self.s.accident_size * level as f64) as usize));
        let mut k = 0;
        while k < n {
            let i = v.r.below(v.people.len());
            if v.people[i].age & DEAD == 0 { v.people[i].age |= DEAD; k += 1; }
        }
        if self.s.soil.is_none() { v.soil *= 0.85; }
        v.count[ACC] += 1;
        v.count[ACCD] += n as u64;
        self.news(v, y, "accident", 2, |r| format!("{} joined power stones in the wrong order or kind. {n} died.", name(r)));
    }

    fn live(&self, v: &mut Village, y: u32, world: f64) {
        let l = v.levels.map(|x| x as f64);
        let climate = world * v.r.gauss(1.0, 0.1);
        let cost = if v.script { self.s.script_cost } else { 0.0 };
        let cap = self.s.land * v.soil * climate * (1.0 + 0.25 * l[0]) * (1.0 - cost);
        let ratio = cap * (1.0 + v.bonus) / v.people.len() as f64;
        v.bonus = 0.0;
        v.hunger = (1.0 - ratio).max(0.0);
        if self.s.soil.is_none() { v.soil = (v.soil + if ratio > self.s.soil_plenty { self.s.soil_gain } else { -self.s.soil_loss }).clamp(0.2, 1.0); }
        let (heal, hunger, last) = (1.0 - 0.07 * l[1], v.hunger * self.s.hunger_death, self.hazard.len() - 1);
        // A longer life spreads the same number of children over more years.
        let rate = self.s.births / self.s.lifespan * ratio.clamp(0.0, 1.15) * (1.0 + 0.04 * l[2]);
        let (r, top) = (&mut v.r, self.top);
        let (mut kept, mut kids, mut adults, mut teens) = (0u32, 0, 0u32, vec![]);
        v.people.retain_mut(|q| {
            q.age += 1;
            let a = q.years();
            if r.f() < self.hazard[(a as usize).min(last)] * heal + hunger { return false }
            if a >= 16 {
                adults += 1;
                if a >= 18 && a <= top && r.f() < rate { kids += 1; }
            } else if a == 12 { teens.push(kept) }
            kept += 1;
            true
        });
        if adults > 0 {
            let want = if v.policy == Act::Teach { 10 } else { 4 };
            let few: Vec<u32> = if adults as usize <= want { (0..kept).filter(|&i| v.people[i as usize].adult()).collect() } else { vec![] };
            for i in teens {
                let mut pool = [0u32; 10];
                let n = want.min(adults as usize);
                if !few.is_empty() { pool[..n].copy_from_slice(&few) } else {
                    let mut k = 0;
                    while k < n {
                        let c = v.r.below(kept as usize) as u32;
                        if v.people[c as usize].adult() && !pool[..k].contains(&c) { pool[k] = c; k += 1; }
                    }
                }
                let mut q = v.people[i as usize];
                // One adult for all four crafts, drawn only when the switch is off, so the usual histories do not change.
                let any = if self.s.best { None } else { Some(loop { let c = v.r.below(kept as usize); if v.people[c].adult() { break c } }) };
                for d in 0..4 {
                    let mut best = pool[0] as usize;
                    for &c in &pool[1..n] { if v.people[c as usize].lvl(d) > v.people[best].lvl(d) { best = c as usize; } }
                    if let Some(c) = any { best = c; }
                    let src = if v.book.lvl(d) > v.people[best].lvl(d) { v.book } else { v.people[best] };
                    self.copy(&mut v.r, &src, &mut q, d, v.script);
                }
                v.people[i as usize] = q;
            }
        }
        let tries = self.s.experiment * 2.0 * if v.policy == Act::Explore { 3.0 } else { 1.0 };
        let before = v.count[ACC];
        for i in 0..v.people.len() {
            let q = v.people[i];
            if q.years() < 16 { continue }
            for d in 0..4 { if q.lvl(d) < q.len(d) { self.mend(v, y, i, d); } }
            if v.r.f() < tries * trait_of(q.tr, CURIOUS) { self.experiment(v, y, i); }
        }
        if v.count[ACC] > before { v.people.retain(|q| q.age & DEAD == 0); }
        let n = v.people.len() + kids;
        if n > v.people.capacity() { v.people.reserve_exact(kids + n / 32); }
        for _ in 0..kids { let p = Person::new(&mut v.r, 0); v.people.push(p); }
        if v.people.capacity() > 2 * n + 64 { v.people.shrink_to(n + n / 16); }
        self.take_stock(v, y);
        self.write_down(v);
    }

    /// Once a year, for each craft where somebody knows more than the book: copy the best adult, with the usual errors of a valley that writes.
    /// The new text replaces the old one only if it is better.
    fn write_down(&self, v: &mut Village) {
        if !(self.s.books && v.script) { return }
        for d in 0..4 {
            if v.levels[d] as usize <= v.book.lvl(d) { continue }
            let Some(best) = v.people.iter().copied().find(|q| q.adult() && q.lvl(d) == v.levels[d] as usize) else { continue };
            let mut new = v.book;
            self.copy(&mut v.r, &best, &mut new, d, true);
            if new.lvl(d) > v.book.lvl(d) { v.book = new; }
        }
    }

    fn mend(&self, v: &mut Village, y: u32, i: usize, d: usize) {
        let q = v.people[i];
        let (at, len, careful) = (q.lvl(d), q.len(d), trait_of(q.tr, CAREFUL));
        if d == POWER && len >= 3 && v.r.f() < 0.02 * (1.5 - careful) * self.s.accident_chance {
            self.accident(v, y, len);
            v.people[i].set(d, at, at);
        } else if v.r.f() < self.s.repair * careful {
            let mut s = q.stage(d, at);
            let j = v.r.below(2) * 2;
            s.swap(j, j + 1);
            if self.works(d, at, &s) {
                v.people[i].put(d, at, s);
                self.measure(&mut v.people[i], d);
                v.count[REP] += 1;
                self.news(v, y, "repair", 0, |r| format!("{} fixed a failing {} recipe by putting {} before {}.", name(r), CRAFTS[d], MATERIALS[s[j] as usize], MATERIALS[s[j + 1] as usize]));
            }
        } else if v.r.f() < 0.1 { v.people[i].set(d, at, at); }
    }

    fn experiment(&self, v: &mut Village, y: u32, i: usize) {
        let q = v.people[i];
        let mut open = [0; 4];
        let mut n = 0;
        for d in 0..4 { if q.lvl(d) == q.len(d) && q.len(d) < MAX { open[n] = d; n += 1; } }
        if n == 0 { return }
        let d = open[v.r.below(n)];
        let at = q.lvl(d);
        let s = [v.r.mat(), v.r.mat(), v.r.mat(), v.r.mat()];
        if self.works(d, at, &s) {
            v.people[i].put(d, at, s);
            v.people[i].set(d, at + 1, at + 1);
            v.found[d] = (s[0], s[1]);
            v.count[DISC] += 1;
        } else if d == POWER && at >= 3 && v.r.f() < 0.04 * self.s.accident_chance { self.accident(v, y, at); }
    }

    fn take_stock(&self, v: &mut Village, y: u32) {
        let (mut now, mut adults, mut led) = ([0u8; 4], 0, false);
        for q in &v.people {
            if q.years() < 16 { continue }
            adults += 1;
            led |= q.age & LEADER != 0;
            for d in 0..4 { now[d] = now[d].max(q.lv[d] & 15); }
        }
        for d in 0..4 {
            if now[d] < v.levels[d] {
                v.count[LOSS] += 1;
                v.losses += 1.0;
                let was = v.levels[d];
                self.news(v, y, "loss", 1, |_| format!("{} knowledge fell from level {was} to {}: the last person who could do it is gone.", CRAFTS[d], now[d]));
            }
        }
        v.levels = now;
        v.adults = adults;
        v.losses *= 0.985;
        if !led { v.leader = None }
        if v.people.is_empty() {
            v.script = false;
            v.book = NO_BOOK;
            v.losses = 0.0;
            self.news(v, y, "collapse", 3, |_| "The valley is empty.".into());
        }
    }
}

/// Decisions given from outside (an AI, a person): one line per council, `year TAB Valley=act: reason TAB ...`.
pub type Answers = Vec<Vec<(String, String, String)>>;
pub fn parse_answers(text: &str) -> Answers {
    text.lines().filter(|l| !l.trim().is_empty()).map(|l| l.split('\t').skip(1).filter_map(|p| {
        let (v, rest) = p.split_once('=')?;
        let (a, why) = rest.split_once(':').unwrap_or((rest, ""));
        Some((v.trim().into(), a.trim().to_lowercase(), why.trim().trim_end_matches('.').chars().take(200).collect()))
    }).collect()).collect()
}

pub struct Universe { c: Ctx, r: Rng, pub v: Vec<Village>, pub year: u32, best: [u8; 4], pub st: Stats, war: [u64; 2], pub events: Vec<Event>,
                      pub frames: Vec<(u32, Vec<[f64; 8]>)>, answers: Option<Answers>, councils: usize, threads: usize, every: u32 }

pub fn valley_name(i: usize) -> String {
    ["Aru", "Benn", "Cald", "Dovi", "Esk", "Fenn"].get(i).map(|s| s.to_string()).unwrap_or(format!("Valley {}", i + 1))
}

impl Universe {
    pub fn new(s: &Spec, seed: u64, threads: usize, record: bool) -> Self {
        let mut r = Rng::new(seed, 0);
        let mut targets = [[[0; 2]; MAX]; 4];
        for d in targets.iter_mut() { for t in d.iter_mut() { *t = [r.mat(), r.mat()]; } }
        let span = s.lifespan;
        let hazard = (0..=(200.0 * span) as usize).map(|a| { let a = a as f64;
            if a < 5.0 { 0.06 } else if a < 45.0 * span { 0.007 / span } else { 0.007 / span * 1.095f64.powf((a - 45.0 * span) / span) } }).collect();
        let c = Ctx { s: s.clone(), t: s.law, targets, hazard, top: (40.0 * span) as u16, log: record && s.valleys <= LOG_MAX_VALLEYS };
        let v = (0..s.valleys).map(|i| {
            let mut r = Rng::new(seed, i as u64 + 1);
            let mut people = Vec::with_capacity(s.founders);
            for _ in 0..s.founders { let a = 5 + r.below(35) as u16; people.push(Person::new(&mut r, a)); }
            Village { people, r, soil: s.soil.unwrap_or(1.0), script: false, policy: Act::Explore, leader: None, levels: [0; 4], losses: 0.0, hunger: 0.0, bonus: 0.0,
                      adults: 0, count: [0; 6], news: vec![], found: [(0, 0); 4], past: vec![], book: NO_BOOK }
        }).collect();
        let every = (s.years / 200).max(1).max(if s.years >= 200 { 5 } else { 1 });
        let mut u = Universe { c, r, v, year: 0, best: [0; 4], st: Stats::default(), war: [0; 2], events: vec![], frames: vec![], answers: None, councils: 0, threads, every };
        u.point();
        u
    }
    pub fn led_by(mut self, a: Answers) -> Self { self.answers = Some(a); self }
    pub fn pop(&self) -> usize { self.v.iter().map(|v| v.people.len()).sum() }

    /// One year. False when a decision from outside is needed and missing.
    pub fn step(&mut self) -> bool {
        self.year += 1;
        let y = self.year;
        let mut world = self.r.gauss(1.0, 0.08);
        if self.r.f() < self.c.s.drought {
            world *= self.c.s.drought_harvest;
            self.events.push(Event { y, k: "drought", v: u32::MAX, t: "A dry year in every valley.".into(), w: 1 });
        }
        let c = &self.c;
        let work = |vs: &mut [Village]| for v in vs { if !v.people.is_empty() { c.live(v, y, world); } };
        if self.threads > 1 && self.v.len() >= self.threads {
            let n = self.v.len().div_ceil(self.threads);
            std::thread::scope(|s| for part in self.v.chunks_mut(n) { s.spawn(move || work(part)); });
        } else { work(&mut self.v) }
        self.gather();
        if y % self.c.s.council == 0 {
            if self.answers.is_some() {
                for i in 0..self.v.len() { self.elect(i); }
                let Some(a) = self.answers.as_ref().and_then(|a| a.get(self.councils)).cloned() else { return false };
                for i in 0..self.v.len() {
                    if self.v[i].adults == 0 { continue }
                    let n = valley_name(i);
                    let (word, why) = a.iter().find(|x| x.0 == n).map(|x| (x.1.clone(), x.2.clone())).unwrap_or(("teach".into(), "gave no answer".into()));
                    let act = ACTS.iter().find(|x| x.0 == word).map(|x| x.1);
                    let ok = act.filter(|a| self.options(i).iter().any(|o| o.0 == *a));
                    self.act(i, ok.unwrap_or(Act::Teach), if ok.is_some() { why } else { format!("'{word}' was not possible, so they taught") });
                }
            } else {
                for i in 0..self.v.len() {
                    if !self.elect(i) { continue }
                    let mut pick = (f64::MIN, Act::Teach);
                    for (a, s) in self.options(i) { let s = s + self.r.gauss(0.0, 0.15); if s > pick.0 { pick = (s, a); } }
                    let v = &self.v[i];
                    let why = if !self.c.log { String::new() } else { match pick.1 {
                        Act::Explore => "curiosity won".into(), Act::Teach => "the young must know more".into(), Act::Trade => "the neighbours know things we do not".into(),
                        Act::Settle => "an empty valley is waiting".into(), Act::Script => format!("{} crafts were forgotten in recent memory", v.losses.round()),
                        Act::Raid => (if v.hunger > 0.1 { "the stores are empty" } else { "they looked weak" }).into() } };
                    self.act(i, pick.1, why);
                }
            }
            self.councils += 1;
            self.gather();
        }
        let pop = self.pop();
        self.st.v[1] = self.st.v[1].max(pop as f64);
        self.st.person_years += pop as u64;
        if y % self.every == 0 || pop == 0 { self.point(); }
        true
    }

    fn gather(&mut self) {
        for i in 0..self.v.len() {
            let v = &mut self.v[i];
            for mut e in v.news.drain(..) { e.v = i as u32; self.events.push(e); }
            for d in 0..4 {
                if v.levels[d] > self.best[d] {
                    self.best[d] = v.levels[d];
                    let (a, b) = v.found[d];
                    self.events.push(Event { y: self.year, k: "discovery", v: i as u32, w: 2,
                        t: format!("First in the world to reach {} level {}: {} then {}.", CRAFTS[d], v.levels[d], MATERIALS[a as usize], MATERIALS[b as usize]) });
                }
            }
        }
    }

    fn total(&self, k: usize) -> f64 { self.v.iter().map(|v| v.count[k]).sum::<u64>() as f64 }
    fn point(&mut self) {
        let n = self.v.len() as f64;
        let live = self.v.iter().filter(|v| !v.people.is_empty());
        let (mut craft, mut soil, mut script) = (0.0, 0.0, 0.0);
        for v in live { craft += v.levels.iter().map(|x| *x as f64).sum::<f64>(); soil += v.soil; script += v.script as u8 as f64; }
        self.st.series.push([self.year as f64, self.pop() as f64, craft / n, soil / n, script / n, self.total(ACCD), self.war[1] as f64]);
        if self.c.log && (self.year % (self.c.s.years / 100).max(1).max(self.every) == 0) {
            self.frames.push((self.year, self.v.iter().map(|v| [v.people.len() as f64, v.levels[0] as f64, v.levels[1] as f64, v.levels[2] as f64, v.levels[3] as f64,
                (v.soil * 100.0).round() / 100.0, v.script as u8 as f64, v.policy as u8 as f64]).collect()));
        }
    }

    fn near(&self, me: usize) -> Vec<usize> {
        let (n, mut out) = (self.v.len(), vec![]);
        for k in 1..=n / 2 {
            for o in [(me + k) % n, (me + n - k) % n] { if out.len() < self.c.s.neighbours && o != me && !out.contains(&o) { out.push(o); } }
            if out.len() >= self.c.s.neighbours { break }
        }
        out.sort_unstable();
        out
    }

    fn adult(&mut self, i: usize) -> usize {
        loop { let k = self.r.below(self.v[i].people.len()); if self.v[i].people[k].adult() { return k } }
    }

    fn elect(&mut self, me: usize) -> bool {
        if self.v[me].adults == 0 { return false }
        if self.v[me].leader.is_none() {
            let (mut best, mut seen) = ((f64::MIN, 0), vec![]);
            while seen.len() < (self.v[me].adults as usize).min(5) {
                let c = self.adult(me);
                if seen.contains(&c) { continue }
                seen.push(c);
                let q = &self.v[me].people[c];
                let s = trait_of(q.tr, BOLD) + trait_of(q.tr, KIND) + q.years() as f64 / 60.0;
                if s > best.0 { best = (s, c); }
            }
            let n = name(&mut self.r);
            let q = &mut self.v[me].people[best.1];
            q.age |= LEADER;
            let tr = q.tr;
            self.v[me].leader = Some((n, tr));
        }
        true
    }

    fn options(&self, me: usize) -> Vec<(Act, f64)> {
        let v = &self.v[me];
        let Some((_, tr)) = &v.leader else { return vec![(Act::Teach, 0.0)] };
        let [cu, ca, ki, bo] = [CURIOUS, CAREFUL, KIND, BOLD].map(|t| trait_of(*tr, t));
        let sum = |v: &Village| v.levels.iter().map(|x| *x as u32).sum::<u32>();
        let near = self.near(me);
        let (others, empty): (Vec<usize>, Vec<usize>) = near.into_iter().partition(|&o| !self.v[o].people.is_empty());
        let losses = v.losses.round();
        let ahead = others.iter().any(|&o| sum(&self.v[o]) > sum(v)) as u8 as f64;
        let mut opt = vec![(Act::Explore, 0.35 + cu * 0.7), (Act::Teach, 0.3 + ki * 0.6 + 0.15 * losses)];
        if !others.is_empty() {
            opt.push((Act::Trade, 0.3 + ki * 0.3 + cu * 0.3 + 0.2 * ahead));
            if self.c.s.war { opt.push((Act::Raid, -0.4 + bo * 0.9 + 1.2 * v.hunger - ki * 0.4)); }
        }
        if self.c.s.writing && !v.script && sum(v) >= 3 { opt.push((Act::Script, -0.1 + ca * 0.6 + 0.22 * losses)); }
        if !empty.is_empty() && v.people.len() >= 30 { opt.push((Act::Settle, 0.2 + bo * 0.5 + 0.8 * (v.people.len() as f64 / 100.0).min(1.0))); }
        opt
    }

    fn say(&mut self, me: usize, k: &'static str, w: u8, t: impl FnOnce(&str) -> String) {
        if !self.c.log { return }
        let who = self.v[me].leader.as_ref().map(|l| l.0.clone()).unwrap_or("The elders".into());
        self.events.push(Event { y: self.year, k, v: me as u32, t: t(&who), w });
    }

    fn act(&mut self, me: usize, act: Act, why: String) {
        let changed = self.v[me].policy != act;
        self.v[me].policy = act;
        if self.answers.is_some() {
            let line = format!("year {}: {} ({why})", self.year, act.word());
            self.v[me].past.push(line);
        }
        let (others, empty): (Vec<usize>, Vec<usize>) = self.near(me).into_iter().partition(|&o| !self.v[o].people.is_empty());
        match act {
            Act::Script => { self.v[me].script = true; self.say(me, "script", 3, |n| format!("{n} orders that recipes be written down: {why}.")); }
            Act::Raid => {
                let o = *others.iter().min_by_key(|&&o| self.v[o].levels[POWER] as usize * 10 + self.v[o].people.len()).unwrap();
                self.raid(me, o, why);
            }
            Act::Settle => {
                let o = empty[self.r.below(empty.len())];
                let n = self.v[me].people.len() / 3;
                for _ in 0..n {
                    let i = self.r.below(self.v[me].people.len());
                    let mut q = self.v[me].people.swap_remove(i);
                    q.age &= !LEADER;
                    self.v[o].people.push(q);
                }
                self.v[o].script = self.v[me].script;
                self.v[o].levels = [0; 4];
                self.say(me, "settle", 2, |l| format!("{l} sends {n} people to {}: {why}.", valley_name(o)));
                for i in [me, o] { self.c.take_stock(&mut self.v[i], self.year); }
            }
            Act::Trade => {
                for d in 0..4 {
                    let mut o = others[0];
                    for &x in &others { if self.v[x].levels[d] > self.v[o].levels[d] { o = x; } }
                    if self.v[o].levels[d] > self.v[me].levels[d] {
                        // The recorded level can be stale: an earlier trade this year may have overwritten the only expert.
                        let mut src: Option<Person> = None;
                        for q in &self.v[o].people { if q.adult() && src.is_none_or(|s| q.lvl(d) > s.lvl(d)) { src = Some(*q); } }
                        let Some(src) = src else { continue };
                        let who = self.adult(me);
                        let script = self.v[me].script && self.v[o].script;
                        self.c.copy(&mut self.r, &src, &mut self.v[me].people[who], d, script);
                    }
                }
                if changed { self.say(me, "decision", 0, |n| format!("{n} chooses to trade: {why}.")); }
            }
            _ => if changed { self.say(me, "decision", 0, |n| format!("{n} chooses to {}: {why}.", act.word())); }
        }
    }

    fn raid(&mut self, a: usize, b: usize, why: String) {
        let mut force = |i: usize| self.v[i].people.len() as f64 * (1.0 + 0.3 * self.v[i].levels[POWER] as f64) * (0.7 + 0.6 * self.r.f());
        let (fa, fb) = (force(a), force(b));
        let (win, lose) = if fa > fb { (a, b) } else { (b, a) };
        let p = self.v[win].levels[POWER];
        let mut dead = 0;
        for (x, f) in [(win, 0.06), (lose, 0.2)] {
            let f = f * (1.0 + 0.1 * p as f64);
            let before = self.v[x].people.len();
            let r = &mut self.r;
            self.v[x].people.retain(|_| r.f() > f);
            dead += before - self.v[x].people.len();
        }
        if p >= 7 && self.c.s.soil.is_none() { self.v[lose].soil *= 0.4; }
        if win == a { self.v[a].bonus = 0.3; }
        self.war[0] += 1;
        self.war[1] += dead as u64;
        self.say(a, "war", 2, |l| format!("{l} raids {}: {why}. {} wins, {dead} die.", valley_name(b), valley_name(win)));
        for i in [a, b] { self.c.take_stock(&mut self.v[i], self.year); }
    }

    /// What the leaders are told. They are never told the law of matter.
    pub fn ask(&self) -> String {
        use crate::json::{arr, q};
        let vs = (0..self.v.len()).filter_map(|i| {
            let v = &self.v[i];
            let (n, tr) = v.leader.as_ref()?;
            let t = [CURIOUS, CAREFUL, KIND, BOLD].map(|x| (trait_of(*tr, x) * 10.0).round() as u32);
            let since = self.events.iter().filter(|e| (e.v == i as u32 || e.v == u32::MAX) && e.k != "decision" && e.y + self.c.s.council > self.year).map(|e| q(&e.t)).collect::<Vec<_>>();
            Some(format!("{{\"valley\":{},\"leader\":{},\"traits_out_of_10\":{{\"curious\":{},\"careful\":{},\"kind\":{},\"bold\":{}}},\"people\":{},\"levels\":{{\"food\":{},\"healing\":{},\"shelter\":{},\"power\":{}}},\"soil\":{:.2},\"hunger\":{:.2},\"recipes_written\":{},\"options\":{},\"last_10_years\":{},\"past_decisions\":{}}}",
                q(&valley_name(i)), q(n), t[0], t[1], t[2], t[3], v.people.len(), v.levels[0], v.levels[1], v.levels[2], v.levels[3], v.soil, v.hunger, v.script,
                arr(self.options(i).iter().map(|o| q(o.0.word()))), arr(since.iter().rev().take(8).rev().cloned()), arr(v.past.iter().rev().take(3).rev().map(|s| q(s)))))
        });
        format!("{{\"year\":{},\"until\":{},\"valleys\":{}}}", self.year, self.c.s.years, arr(vs))
    }

    pub fn finish(&mut self) {
        let live: Vec<&Village> = self.v.iter().filter(|v| !v.people.is_empty()).collect();
        let k = [live.iter().map(|v| v.people.len()).sum::<usize>() as f64, self.st.v[1], live.len() as f64,
            live.iter().map(|v| v.levels.iter().map(|x| *x as f64).sum::<f64>()).sum::<f64>() / self.v.len() as f64,
            self.total(DISC), self.total(LOSS), self.total(REP), self.total(ACC), self.total(ACCD), self.war[0] as f64, self.war[1] as f64,
            live.iter().filter(|v| v.script).count() as f64];
        self.st.v = k;
    }
    /// True when the history reached its end (or its extinction), false when waiting for the leaders.
    pub fn play(&mut self) -> bool {
        while self.year < self.c.s.years {
            if !self.step() { return false }
            if self.pop() == 0 { self.st.extinct = Some(self.year); break }
        }
        self.finish();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::*;

    fn run(s: &Spec, seed: u64, th: usize, rec: bool) -> Universe { let mut u = Universe::new(s, seed, th, rec); u.play(); u }

    #[test] fn both_laws_are_groups_and_one_is_abelian() {
        let c = |t: Table| (0..36).filter(|i| t[i / 6][i % 6] == t[i % 6][i / 6]).count();
        assert!(is_group(&abelian()) && is_group(&ordered()));
        assert_eq!((c(abelian()), c(ordered())), (36, 18));
    }
    #[test] fn blind_luck_is_equal() {
        for t in [abelian(), ordered()] { for g in 0..6 { assert_eq!(t.iter().flatten().filter(|x| **x == g).count(), 6); } }
    }
    #[test] fn packing_keeps_every_recipe() {
        let mut r = Rng::new(1, 1);
        for _ in 0..200 {
            let mut p = Person::new(&mut r, 30);
            let s: Vec<Stage> = (0..40).map(|_| [r.mat(), r.mat(), r.mat(), r.mat()]).collect();
            for i in 0..40 { p.put(i / 10, i % 10, s[i]); }
            for i in 0..40 { assert_eq!(p.stage(i / 10, i % 10), s[i]); }
            p.set(2, 10, 7);
            assert_eq!((p.len(2), p.lvl(2), p.years()), (10, 7, 30));
        }
    }
    #[test] fn history_does_not_depend_on_threads_or_logging() {
        let s = Spec { law: ordered(), years: 200, valleys: 24, ..Spec::default() };
        let a = format!("{:?}", run(&s, 3, 1, false).st);
        assert_eq!(a, format!("{:?}", run(&s, 3, 5, false).st));
        assert_eq!(a, format!("{:?}", run(&s, 3, 1, true).st));
    }
    fn broken_by_swaps(law: Table) -> f64 {
        let mut u = Universe::new(&Spec { law, swap: 1.0, substitute: 0.0, ..Spec::default() }, 5, 1, false);
        let (mut r, mut bad) = (Rng::new(9, 9), 0);
        for _ in 0..4000 {
            let s = [r.mat(), r.mat(), r.mat(), r.mat()];
            u.c.targets[0][0] = [law[s[0] as usize][s[1] as usize], law[s[2] as usize][s[3] as usize]];
            let (mut a, mut b) = (Person::new(&mut r, 40), Person::new(&mut r, 12));
            a.put(0, 0, s);
            a.set(0, 1, 1);
            u.c.copy(&mut r, &a, &mut b, 0, false);
            bad += (b.lvl(0) == 0) as u32;
        }
        bad as f64 / 4000.0
    }
    #[test] fn swaps_harm_only_the_ordered_universe() {
        assert_eq!(broken_by_swaps(abelian()), 0.0);
        assert!((broken_by_swaps(ordered()) - 0.75).abs() < 0.03);
    }
    #[test] fn switches_work_and_levels_stay_bounded() {
        let u = run(&Spec { war: false, writing: false, experiment: 0.15, years: 300, ..Spec::default() }, 4, 1, false);
        assert!(u.v.iter().all(|v| !v.script && v.levels.iter().all(|x| *x as usize <= MAX)));
        assert_eq!(u.st.v[9], 0.0);
    }
    #[test] fn constant_soil_never_moves_and_live_soil_does() {
        // The histories must hold accidents, and raids by a valley strong enough (power 7) to burn soil: both change it too.
        let soils = |soil| {
            let (mut out, mut accidents, mut wars, mut power) = (vec![], 0.0, 0.0, 0);
            for seed in 1..=12 {
                let u = run(&Spec { soil, experiment: 0.15, years: 500, ..Spec::default() }, seed, 1, false);
                accidents += u.st.v[7];
                wars += u.st.v[9];
                power = u.v.iter().map(|v| v.levels[POWER]).fold(power, u8::max);
                out.extend(u.v.iter().map(|v| v.soil));
            }
            assert!(accidents > 0.0 && wars > 0.0 && power >= 7);
            out
        };
        assert!(soils(Some(0.5)).iter().all(|x| *x == 0.5));
        assert!(soils(None).iter().any(|x| *x != 1.0));
        assert_eq!((Spec::parse("soil = live").unwrap().soil, Spec::parse("soil = 0.35").unwrap().soil), (None, Some(0.35)));
    }
    #[test] fn every_chosen_number_changes_history() {
        let end = |line: &str| (1..=4).map(|seed| run(&Spec::parse(&format!("years = 600\nexperiment = 0.1\nlaw = ordered\ndrought = 0.1\n{line}")).unwrap(), seed, 1, false).st.v).collect::<Vec<_>>();
        let normal = end("");
        for k in ["accident_chance = 2", "accident_size = 6", "soil_gain = 0.02", "soil_loss = 0.008", "soil_plenty = 1.2", "drought_harvest = 0.3", "hunger_death = 0.44", "births = 0.2", "repair = 0.3"] {
            assert_ne!(end(k), normal, "{k}");
        }
        assert_eq!(end("accident_chance = 0").iter().map(|v| v[8]).sum::<f64>(), 0.0);
    }
    #[test] fn longer_lifespan_means_older_people() {
        let old = |l| run(&Spec { lifespan: l, years: 400, ..Spec::default() }, 2, 1, false).v.iter().flat_map(|v| &v.people).map(|p| p.years()).max().unwrap();
        assert!(old(4.0) > 120 && old(1.0) < 120);
    }
    #[test] fn six_valleys_are_all_neighbours_and_a_big_world_is_a_ring() {
        let u = Universe::new(&Spec::default(), 1, 1, false);
        assert_eq!(u.near(2), vec![0, 1, 3, 4, 5]);
        let u = Universe::new(&Spec { valleys: 100, founders: 2, ..Spec::default() }, 1, 1, false);
        assert_eq!(u.near(0), vec![1, 2, 3, 98, 99]);
    }
    #[test] fn outside_leaders_are_asked_obeyed_and_bad_answers_survive() {
        let s = Spec { years: 30, ..Spec::default() };
        let go = |t: &str| { let mut u = Universe::new(&s, 1, 1, true).led_by(parse_answers(t)); let done = u.play(); (done, u) };
        let (done, u) = go("");
        assert!(!done && u.year == 10 && u.ask().contains("\"valley\":\"Aru\"") && !u.ask().contains("abelian"));
        let (done, u) = go("10\tAru=raid: we are strong.\tBenn=fly: why not\n");
        assert!(!done && u.year == 20);
        assert!(u.events.iter().any(|e| e.k == "war" && e.v == 0 && e.t.contains("we are strong. ")));
        assert!(u.ask().contains("was not possible"));
        assert!(go("10\tx\n20\tx\n30\tx\n").0);
    }
    #[test] fn trading_with_a_valley_whose_expert_is_gone_is_safe() {
        let mut u = Universe::new(&Spec::default(), 1, 1, false);
        u.v[3].levels[0] = 5; // recorded, but nobody knows it any more
        u.act(0, Act::Trade, String::new());
        assert!(u.v[0].people.iter().all(|q| q.lvl(0) == 0));
    }
    #[test] fn a_craft_comes_back_from_the_book() {
        // Exact copies. The only expert writes a book and dies; then a child turns 12 among adults who know nothing.
        let level = |books, script| {
            let mut u = Universe::new(&Spec { books, swap: 0.0, substitute: 0.0, experiment: 0.0, ..Spec::default() }, 5, 1, false);
            let (c, v) = (&u.c, &mut u.v[0]);
            let mut r = Rng::new(1, 1);
            v.people = (0..20).map(|_| Person::new(&mut r, 20)).collect();
            for i in 0..3 {
                let g = c.targets[0][i];
                let half = |g: u8| (0..36u8).map(|x| (x / 6, x % 6)).find(|x| c.t[x.0 as usize][x.1 as usize] == g).unwrap();
                let (a, b) = (half(g[0]), half(g[1]));
                v.people[0].put(0, i, [a.0, a.1, b.0, b.1]);
            }
            v.people[0].set(0, 3, 3);
            v.script = script;
            c.take_stock(v, 1);
            c.write_down(v);
            assert_eq!(v.book.lvl(0), if books && script { 3 } else { 0 });
            v.people.remove(0);
            for _ in 0..60 { v.people.push(Person::new(&mut r, 11)); }
            c.take_stock(v, 2);
            assert_eq!(v.levels[0], 0);
            c.live(v, 3, 1.0);
            let child = v.people.iter().filter(|q| q.years() == 12).map(|q| q.lvl(0)).max().unwrap();
            v.people.clear();
            c.take_stock(v, 4);
            assert_eq!(v.book.lvl(0), 0, "an empty valley keeps no book");
            child
        };
        assert_eq!((level(true, true), level(true, false), level(false, true)), (3, 0, 0));
    }
    #[test] fn children_copy_the_best_or_anybody() {
        // One expert among 40 adults, exact copies, everybody is met: with `best` every child of 12 is an expert, without it few are.
        let experts = |best| {
            let u = Universe::new(&Spec { best, swap: 0.0, substitute: 0.0, experiment: 0.0, ..Spec::default() }, 5, 1, false);
            let (c, mut u2) = (&u.c, Universe::new(&u.c.s, 5, 1, false));
            let v = &mut u2.v[0];
            let mut r = Rng::new(1, 1);
            v.policy = Act::Teach;
            v.people = (0..10).map(|_| Person::new(&mut r, 20)).collect();
            v.people[0].set(0, 1, 1);
            let g = c.targets[0][0];
            let half = |g: u8| (0..36u8).map(|x| (x / 6, x % 6)).find(|x| c.t[x.0 as usize][x.1 as usize] == g).unwrap();
            let (a, b) = (half(g[0]), half(g[1]));
            v.people[0].put(0, 0, [a.0, a.1, b.0, b.1]);
            for _ in 0..200 { v.people.push(Person::new(&mut r, 11)); }
            c.live(v, 1, 40.0);
            let t: Vec<_> = v.people.iter().filter(|q| q.years() == 12).collect();
            (t.iter().filter(|q| q.lvl(0) == 1).count() as f64 / t.len() as f64, v.people.iter().any(|q| q.years() == 21 && q.lvl(0) == 1))
        };
        let (all, few) = (experts(true), experts(false));
        assert!(all.1 && all.0 == 1.0, "{all:?}");
        assert!(few.0 < 0.3, "{few:?}");
    }
    #[test] fn bad_files_are_refused() {
        for bad in ["religion = off", "swap = 7", "law = 123", "war = maybe", "soil = 0", "soil = rich", "years", "founders = NaN", "predict = joy up", "predict = craft sideways"] { assert!(Spec::parse(bad).is_err(), "{bad}"); }
        assert!(Spec::parse("law = 000000111111222222333333444444555555 # odd but fair").is_ok());
        assert_eq!(Spec::parse("predict = craft down, wars same").unwrap().predict.len(), 2);
    }
}
