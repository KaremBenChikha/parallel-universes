//! Just enough JSON writing for our own output.
pub fn q(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c { '"' => o += "\\\"", '\\' => o += "\\\\", c if (c as u32) < 32 => o += " ", c => o.push(c) }
    }
    o + "\""
}
pub fn arr(x: impl IntoIterator<Item = String>) -> String { format!("[{}]", x.into_iter().collect::<Vec<_>>().join(",")) }
pub fn n(x: f64) -> String { if !x.is_finite() { "null".into() } else { let y = (x * 100.0).round() / 100.0 + 0.0; format!("{y}") } }
#[test] fn no_minus_zero() { assert_eq!((n(-0.001), n(-1.5)), ("0".into(), "-1.5".into())); }
#[test] fn text_is_escaped() { assert_eq!(q("a\"b\\\n"), "\"a\\\"b\\\\ \""); }
