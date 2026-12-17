//! Minimal JSON parser/serializer (stdlib only).
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(BTreeMap<String, Value>) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> { if let Value::Obj(m) = self { m.get(k) } else { None } }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_num(&self) -> Option<f64> { if let Value::Num(n) = self { Some(*n) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(v) = self { Some(v) } else { None } }
    pub fn dump(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", *n as i64) } else { format!("{:.2}", n) },
            Value::Str(s) => format!("\"{}\"", escape(s)),
            Value::Arr(v) => format!("[{}]", v.iter().map(|x| x.dump()).collect::<Vec<_>>().join(",")),
            Value::Obj(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("\"{}\":{}", escape(k), v.dump())).collect::<Vec<_>>().join(",")),
        }
    }
}
pub fn escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) }
    }
    o
}
pub fn parse(input: &str) -> Result<Value, String> {
    let b: Vec<char> = input.chars().collect();
    let mut i = 0usize;
    let v = value(&b, &mut i)?;
    ws(&b, &mut i);
    if i != b.len() { return Err("trailing data".into()); }
    Ok(v)
}
fn ws(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn value(b: &[char], i: &mut usize) -> Result<Value, String> {
    ws(b, i);
    match b.get(*i) {
        Some('{') => { *i += 1; let mut m = BTreeMap::new(); ws(b, i);
            if b.get(*i) == Some(&'}') { *i += 1; return Ok(Value::Obj(m)); }
            loop { ws(b, i); let k = match value(b, i)? { Value::Str(s) => s, _ => return Err("key".into()) };
                ws(b, i); if b.get(*i) != Some(&':') { return Err("colon".into()); } *i += 1;
                let v = value(b, i)?; m.insert(k, v); ws(b, i);
                match b.get(*i) { Some(',') => { *i += 1; } Some('}') => { *i += 1; break; } _ => return Err("obj".into()) } }
            Ok(Value::Obj(m)) }
        Some('[') => { *i += 1; let mut v = Vec::new(); ws(b, i);
            if b.get(*i) == Some(&']') { *i += 1; return Ok(Value::Arr(v)); }
            loop { v.push(value(b, i)?); ws(b, i);
                match b.get(*i) { Some(',') => { *i += 1; } Some(']') => { *i += 1; break; } _ => return Err("arr".into()) } }
            Ok(Value::Arr(v)) }
        Some('"') => { *i += 1; let mut s = String::new();
            loop { match b.get(*i) { None => return Err("unterminated".into()),
                Some('"') => { *i += 1; break; }
                Some('\\') => { *i += 1; match b.get(*i) {
                    Some('n') => s.push('\n'), Some('t') => s.push('\t'), Some('r') => s.push('\r'),
                    Some('u') => { let hex: String = b.iter().skip(*i + 1).take(4).collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "unicode")?;
                        s.push(char::from_u32(code).ok_or("unicode")?); *i += 4; }
                    Some(c) => s.push(*c), None => return Err("escape".into()) } *i += 1; }
                Some(c) => { s.push(*c); *i += 1; } } }
            Ok(Value::Str(s)) }
        Some(c) if c.is_ascii_digit() || *c == '-' => {
            let start = *i;
            while *i < b.len() && (b[*i].is_ascii_digit() || ".-+eE".contains(b[*i])) { *i += 1; }
            let s: String = b[start..*i].iter().collect();
            s.parse::<f64>().map(Value::Num).map_err(|_| "number".to_string()) }
        Some(_) => {
            for (lit, v) in [("true", Value::Bool(true)), ("false", Value::Bool(false)), ("null", Value::Null)] {
                if b.iter().skip(*i).take(lit.len()).collect::<String>() == lit { *i += lit.len(); return Ok(v); }
            }
            Err("literal".into()) }
        None => Err("eof".into()),
    }
}
