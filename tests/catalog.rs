use isitrustyet::{
    catalog::{Catalog, Filters},
    config::Config,
    exports,
    model::{Ai, Migration, date, public_url},
};
fn catalog() -> Catalog {
    Catalog::load(std::path::Path::new("data/migrations")).unwrap()
}
#[test]
fn published_records_validate() {
    let c = catalog();
    assert!(!c.records.is_empty());
    for r in c.records {
        r.validate().unwrap();
    }
}
#[test]
fn unknowns_are_not_zero() {
    let r = catalog().records.remove(0);
    let mut r = r;
    r.team_size = None;
    r.lines_of_code = None;
    let v = serde_json::to_value(&r).unwrap();
    assert!(v["team_size"].is_null());
    assert!(v["lines_of_code"].is_null());
}
#[test]
fn rejects_duplicate_ids_and_slugs() {
    let r = catalog().records.remove(0);
    assert!(Catalog::new(vec![r.clone(), r]).is_err());
}
#[test]
fn rejects_unsupported_schema_and_unknown_fields() {
    let mut r = catalog().records.remove(0);
    r.schema_version = 8;
    assert!(r.validate().is_err());
    let mut v = serde_json::to_value(&r).unwrap();
    v["invented"] = true.into();
    assert!(serde_json::from_value::<Migration>(v).is_err());
}
#[test]
fn ai_confirmation_needs_source() {
    let mut r = catalog().records.remove(0);
    r.ai = Ai::Agent;
    r.ai_sources.clear();
    assert!(r.validate().is_err());
    r.ai_sources = vec!["missing".into()];
    assert!(r.validate().is_err());
}
#[test]
fn historical_records_do_not_infer_ai() {
    let c = catalog();
    assert_eq!(
        c.records
            .iter()
            .find(|r| r.id == "discord-read-states")
            .unwrap()
            .ai,
        Ai::Unknown
    );
}
#[test]
fn date_validation() {
    assert!(date("unknown").unwrap().is_none());
    for v in ["2026-02-30", "2026-2-1", "2026", ""] {
        assert!(date(v).is_err());
    }
}
#[test]
fn dates_cannot_contradict() {
    let mut r = catalog().records.remove(0);
    r.started = "2026-12-09".into();
    r.completed = "2025-01-01".into();
    assert!(r.validate().is_err());
}
#[test]
fn safe_urls() {
    for s in [
        "javascript:alert(1)",
        "http://example.org",
        "https://localhost/a",
        "https://127.0.0.1/",
        "https://user:pass@example.org",
    ] {
        assert!(public_url(s).is_err());
    }
    assert!(public_url("https://example.org/a").is_ok());
}
#[test]
fn combined_filters() {
    let c = catalog();
    let f = Filters {
        language: "go".into(),
        organization: "discord".into(),
        status: "Production".into(),
        verification: "Load testing".into(),
        q: "read".into(),
        ..Default::default()
    };
    let r = c.filter(&f);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].id, "discord-read-states");
    let f = Filters {
        year: "1900".into(),
        ..f
    };
    assert!(c.filter(&f).is_empty());
}
#[test]
fn aggregates_match_records() {
    let c = catalog();
    let s = c.stats();
    assert_eq!(s.total, c.records.len());
    assert_eq!(s.announcements.values().sum::<usize>(), s.total);
    assert_eq!(s.statuses.values().sum::<usize>(), s.total);
    assert_eq!(s.completions.values().sum::<usize>(), s.total);
    assert_eq!(s.ai.values().sum::<usize>(), s.total);
}
#[test]
fn candidates_are_not_published() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("candidates")).unwrap();
    std::fs::write(d.path().join("candidates/unverified.toml"), "not valid").unwrap();
    assert!(Catalog::load(d.path()).unwrap().records.is_empty());
}
#[test]
fn csv_full_record_roundtrips_and_blocks_formulas() {
    let mut c = catalog();
    c.records[0].project = "=SUM(1,2)".into();
    let s = exports::csv(&c).unwrap();
    let mut reader = csv::Reader::from_reader(s.as_bytes());
    let row = reader.records().next().unwrap().unwrap();
    assert_eq!(&row[2], "'=SUM(1,2)");
    let r: Migration = serde_json::from_str(&row[13]).unwrap();
    assert_eq!(r.id, c.records[0].id);
}
#[test]
fn xml_escapes_data() {
    assert_eq!(exports::escape("<&\"'>"), "&lt;&amp;&quot;&apos;&gt;");
    let c = catalog();
    let config = Config::load().unwrap();
    let feed = exports::feed(&c, &config);
    assert!(feed.contains("xmlns=\"http://www.w3.org/2005/Atom\""));
    assert!(feed.contains("<entry>"));
}
