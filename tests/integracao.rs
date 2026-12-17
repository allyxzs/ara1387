use ara1387::json::parse;
use ara1387::nucleo::{assess, demo_json, demo_records, from_json, level, risk, Record};
fn rec(condition: f64, copies: i64, metadata: f64, year: i64) -> Record {
    Record { name: "X".into(), city: "Y".into(), kind: "ledger".into(), year, condition, copies, metadata }
}
#[test] fn risk_high_for_fragile_unique_old() { assert!(risk(&rec(20.0, 0, 30.0, 1700)) >= 60.0); }
#[test] fn risk_low_for_safe_copied() { assert!(risk(&rec(95.0, 5, 98.0, 2000)) < 35.0); }
#[test] fn levels_thresholds() { assert_eq!(level(60.0), "urgent"); assert_eq!(level(35.0), "watch"); assert_eq!(level(34.9), "stable"); }
#[test] fn demo_sorted_desc_and_summary() {
    let items = assess(&demo_records()).unwrap();
    assert_eq!(items.len(), 5);
    assert!(items.windows(2).all(|w| w[0].risk >= w[1].risk));
    let j = demo_json().dump();
    assert!(j.contains("\"records\":5") && j.contains("\"urgent\":"));
}
#[test] fn validation_rejects_bad_condition() { assert!(assess(&[rec(101.0, 1, 50.0, 1900)]).is_err()); }
#[test] fn validation_rejects_empty() { assert!(assess(&[]).is_err()); }
#[test] fn json_roundtrip_input() {
    let v = parse(r#"{"records":[{"name":"A","city":"B","type":"map","year":1800,"condition":50,"copies":1,"metadata":60}]}"#).unwrap();
    let r = from_json(&v).unwrap();
    assert_eq!(r[0].name, "A");
    assert!(parse("{oops").is_err());
}
#[test] fn actions_for_fragile() {
    let items = assess(&[rec(30.0, 0, 40.0, 1750)]).unwrap();
    assert!(items[0].actions.contains(&"digitize"));
}
#[test] fn page_trilingual() {
    let p = ara1387::web::PAGE;
    for k in ["title", "subtitle", "hero", "ranking", "try", "tryhint", "run", "score", "ok", "err", "urgent", "watch", "stable", "digitize", "make_copies", "complete_metadata", "climate_storage", "catalog_review", "restore", "limits"] {
        assert!(p.matches(&format!("\"{k}\":")).count() >= 3, "key {k} in 3 languages");
    }
    assert!(p.contains("data-lang=\"en\"") && p.contains("data-lang=\"pt\"") && p.contains("data-lang=\"es\""));
    assert!(p.contains("localStorage") && p.contains("ara1387-lang"));
    assert!(p.contains("document.documentElement.lang"));
}
#[test] fn readmes_link_each_other() {
    let base = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{base}/README.md")).unwrap();
    let pt = std::fs::read_to_string(format!("{base}/README.pt-BR.md")).unwrap();
    let es = std::fs::read_to_string(format!("{base}/README.es.md")).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(pt.contains("README.md") && es.contains("README.md"));
    assert!(en.contains("assets/demo.gif") && pt.contains("assets/demo.gif") && es.contains("assets/demo.gif"));
}
#[test] fn grafico_deterministic() {
    assert_eq!(ara1387::grafico::svg(), ara1387::grafico::svg());
    assert!(ara1387::grafico::svg().contains("<svg"));
}
