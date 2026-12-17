//! Core: preservation risk for historic-city records.
use crate::json::Value;
use std::collections::BTreeMap;
pub const REFERENCE_YEAR: i64 = 2026;
#[derive(Debug, Clone)]
pub struct Record { pub name: String, pub city: String, pub kind: String, pub year: i64,
    pub condition: f64, pub copies: i64, pub metadata: f64 }
#[derive(Debug, Clone)]
pub struct Assessed { pub record: Record, pub risk: f64, pub level: &'static str, pub actions: Vec<&'static str> }
pub fn round2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
pub fn risk(r: &Record) -> f64 {
    let age = ((REFERENCE_YEAR - r.year).max(0) as f64).min(400.0) / 4.0;
    let copies_f = match r.copies { 0 => 100.0, 1 => 70.0, 2 => 40.0, _ => 15.0 };
    round2(0.45 * (100.0 - r.condition) + 0.20 * age + 0.20 * copies_f + 0.15 * (100.0 - r.metadata))
}
pub fn level(risk: f64) -> &'static str { if risk >= 60.0 { "urgent" } else if risk >= 35.0 { "watch" } else { "stable" } }
pub fn assess(records: &[Record]) -> Result<Vec<Assessed>, String> {
    if records.is_empty() { return Err("no records".into()); }
    let mut out = Vec::new();
    for r in records {
        if r.name.trim().is_empty() { return Err("record without name".into()); }
        if !(0.0..=100.0).contains(&r.condition) || !(0.0..=100.0).contains(&r.metadata) {
            return Err(format!("condition/metadata out of 0-100: {}", r.name));
        }
        if r.copies < 0 || r.year < 1000 || r.year > REFERENCE_YEAR {
            return Err(format!("invalid copies/year: {}", r.name));
        }
        let rk = risk(r);
        let mut actions: Vec<&'static str> = Vec::new();
        if r.condition < 50.0 { actions.push("digitize"); actions.push("restore"); }
        if r.copies < 2 { actions.push("make_copies"); }
        if r.metadata < 70.0 { actions.push("complete_metadata"); }
        if REFERENCE_YEAR - r.year > 200 { actions.push("climate_storage"); }
        if actions.is_empty() { actions.push("catalog_review"); }
        actions.truncate(3);
        out.push(Assessed { record: r.clone(), risk: rk, level: level(rk), actions });
    }
    out.sort_by(|x, y| y.risk.partial_cmp(&x.risk).unwrap().then(x.record.name.cmp(&y.record.name)));
    Ok(out)
}
pub fn from_json(v: &Value) -> Result<Vec<Record>, String> {
    let arr = v.get("records").and_then(|x| x.as_arr()).ok_or("expected {\"records\":[...]}")?;
    let mut out = Vec::new();
    for it in arr {
        let s = |k: &str| it.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let n = |k: &str| it.get(k).and_then(|x| x.as_num()).ok_or_else(|| format!("missing {}", k));
        out.push(Record { name: s("name"), city: s("city"), kind: s("type"),
            year: n("year")? as i64, condition: n("condition")?, copies: n("copies")? as i64, metadata: n("metadata")? });
    }
    Ok(out)
}
pub fn demo_records() -> Vec<Record> {
    let mk = |name: &str, city: &str, kind: &str, year: i64, condition: f64, copies: i64, metadata: f64| Record {
        name: name.into(), city: city.into(), kind: kind.into(), year, condition, copies, metadata };
    vec![
        mk("Council minutes 1742", "Ouro Preto", "minutes", 1742, 38.0, 1, 55.0),
        mk("Harbor customs ledger", "Paraty", "ledger", 1820, 64.0, 2, 80.0),
        mk("Cathedral baptism book", "Olinda", "register", 1690, 25.0, 0, 40.0),
        mk("Tram line photographs", "Santos", "photos", 1912, 82.0, 4, 92.0),
        mk("Market hall blueprints", "Belém", "blueprints", 1901, 57.0, 1, 68.0),
    ]
}
pub fn to_json(items: &[Assessed]) -> Value {
    let arr: Vec<Value> = items.iter().map(|a| {
        let mut m = BTreeMap::new();
        m.insert("name".into(), Value::Str(a.record.name.clone()));
        m.insert("score".into(), Value::Num(a.risk));
        m.insert("level".into(), Value::Str(a.level.into()));
        m.insert("detail".into(), Value::Str(format!("{} · {} · {} · x{}", a.record.city, a.record.year, a.record.kind, a.record.copies)));
        m.insert("actions".into(), Value::Arr(a.actions.iter().map(|x| Value::Str(x.to_string())).collect()));
        Value::Obj(m)
    }).collect();
    let urgent = items.iter().filter(|a| a.level == "urgent").count();
    let mean = round2(items.iter().map(|a| a.risk).sum::<f64>() / items.len() as f64);
    let oldest = items.iter().map(|a| a.record.year).min().unwrap_or(0);
    let mut summary = BTreeMap::new();
    summary.insert("records".into(), Value::Num(items.len() as f64));
    summary.insert("urgent".into(), Value::Num(urgent as f64));
    summary.insert("meanRisk".into(), Value::Num(mean));
    summary.insert("oldestYear".into(), Value::Num(oldest as f64));
    let mut root = BTreeMap::new();
    root.insert("items".into(), Value::Arr(arr));
    root.insert("summary".into(), Value::Obj(summary));
    Value::Obj(root)
}
pub fn demo_json() -> Value { to_json(&assess(&demo_records()).unwrap()) }
