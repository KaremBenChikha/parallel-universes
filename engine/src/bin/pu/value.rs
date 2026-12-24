//! Reads the engine's and Claude's JSON. Order and the text of numbers are kept, so writing it back changes nothing.
use crate::json::{arr, q};

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Raw(String), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
use Value::*;

struct Reader<'a> { b: &'a [u8], i: usize, depth: usize }

impl Reader<'_> {
    fn err<T>(&self, what: &str) -> Result<T, String> { Err(format!("JSON: {what} at byte {}", self.i)) }
    fn peek(&mut self) -> u8 {
        while self.b.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) { self.i += 1 }
        self.b.get(self.i).copied().unwrap_or(0)
    }
    fn eat(&mut self, c: u8) -> bool { let hit = self.peek() == c && self.i < self.b.len(); if hit { self.i += 1 } hit }
    fn hex(&mut self) -> Result<u32, String> {
        let h = self.b.get(self.i..self.i + 4).filter(|h| h.iter().all(u8::is_ascii_hexdigit)).and_then(|h| std::str::from_utf8(h).ok());
        let Some(h) = h else { return self.err("bad \\u") };
        self.i += 4;
        Ok(u32::from_str_radix(h, 16).unwrap())
    }
    fn string(&mut self) -> Result<String, String> {
        if !self.eat(b'"') { return self.err("expected a string") }
        let mut o = Vec::new();
        loop {
            let Some(&c) = self.b.get(self.i) else { return self.err("unfinished string") };
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(o).map_err(|e| e.to_string()),
                b'\\' => {
                    let e = self.b.get(self.i).copied().unwrap_or(0);
                    self.i += 1;
                    let ch = match e {
                        b'n' => '\n', b't' => '\t', b'r' => '\r', b'b' => '\u{8}', b'f' => '\u{c}', b'"' | b'\\' | b'/' => e as char,
                        b'u' => {
                            let mut u = self.hex()?;
                            if (0xD800..0xDC00).contains(&u) && self.b[self.i..].starts_with(b"\\u") {
                                self.i += 2;
                                let lo = self.hex()?;
                                u = if (0xDC00..0xE000).contains(&lo) { 0x10000 + ((u - 0xD800) << 10) + (lo - 0xDC00) } else { 0xFFFD };
                            }
                            char::from_u32(u).unwrap_or('\u{FFFD}')
                        }
                        _ => return self.err("bad escape"),
                    };
                    o.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                }
                c => o.push(c),
            }
        }
    }
    fn value(&mut self) -> Result<Value, String> {
        self.depth += 1;
        if self.depth > 64 { return self.err("too deep") }
        let v = match self.peek() {
            b'"' => Str(self.string()?),
            b'[' => {
                self.i += 1;
                let mut a = vec![];
                if !self.eat(b']') { loop { a.push(self.value()?); if self.eat(b']') { break } if !self.eat(b',') { return self.err("expected , or ]") } } }
                Arr(a)
            }
            b'{' => {
                self.i += 1;
                let mut o = vec![];
                if !self.eat(b'}') { loop {
                    self.peek();
                    let k = self.string()?;
                    if !self.eat(b':') { return self.err("expected :") }
                    o.push((k, self.value()?));
                    if self.eat(b'}') { break }
                    if !self.eat(b',') { return self.err("expected , or }") }
                } }
                Obj(o)
            }
            _ => {
                let from = self.i;
                while self.b.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c)) { self.i += 1 }
                let t = std::str::from_utf8(&self.b[from..self.i]).unwrap();
                if !matches!(t, "true" | "false" | "null") && t.parse::<f64>().is_err() { return self.err("expected a value") }
                Raw(t.into())
            }
        };
        self.depth -= 1;
        Ok(v)
    }
}

impl Value {
    pub fn read(s: &str) -> Result<Value, String> {
        let mut r = Reader { b: s.as_bytes(), i: 0, depth: 0 };
        let v = r.value()?;
        r.peek();
        if r.i < s.len() { return r.err("text after the end") }
        Ok(v)
    }
    pub fn write(&self) -> String {
        match self {
            Raw(t) => t.clone(),
            Str(s) => q(s),
            Arr(a) => arr(a.iter().map(Value::write)),
            Obj(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}:{}", q(k), v.write())).collect::<Vec<_>>().join(",")),
        }
    }
    pub fn get(&self, k: &str) -> Option<&Value> { if let Obj(o) = self { o.iter().find(|x| x.0 == k).map(|x| &x.1) } else { None } }
    pub fn get_mut(&mut self, k: &str) -> Option<&mut Value> { if let Obj(o) = self { o.iter_mut().find(|x| x.0 == k).map(|x| &mut x.1) } else { None } }
    pub fn put(&mut self, k: &str, v: Value) { if let Obj(o) = self { o.retain(|x| x.0 != k); o.push((k.into(), v)) } }
    pub fn items(&self) -> &[Value] { if let Arr(a) = self { a } else { &[] } }
    pub fn str(&self) -> &str { if let Str(s) = self { s } else { "" } }
    pub fn num(&self) -> f64 { if let Raw(t) = self { t.parse().unwrap_or(0.0) } else { 0.0 } }
}

#[test] fn reading_and_writing_changes_nothing() {
    let s = r#"{"a":[1,-2.50,1e3,null,true],"b":{"c":"x \"y\" \\ é"},"d":[],"e":{}}"#;
    assert_eq!(Value::read(s).unwrap().write(), s);
    assert_eq!(Value::read(" { \"a\" : [ 1 , 2 ] } ").unwrap().write(), "{\"a\":[1,2]}");
    assert_eq!(Value::read(r#""\u00e9\ud83d\ude00\n""#).unwrap().str(), "é😀\n");
}
#[test] fn broken_json_is_an_error() {
    for s in ["", "{", "[1", "[1 2]", "{\"a\"}", "\"x", "\"\\u12", "\"\\ud800\\u", "tru", "1 2", "{1:2}", &"[".repeat(5000)] { assert!(Value::read(s).is_err(), "{s:.20}"); }
}
