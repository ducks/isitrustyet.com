use isitrustyet::{catalog::Catalog, config::Config, static_site};
#[tokio::test]
async fn builds_only_verified_records_and_supports_project_paths() {
    let c = Catalog::load(std::path::Path::new("data/migrations")).unwrap();
    let mut cfg = Config::load().unwrap();
    cfg.base_url = "https://example.org/observatory".into();
    let temp = tempfile::tempdir().unwrap();
    let out = temp.path().join("site");
    static_site::build(c.clone(), cfg.clone(), &out)
        .await
        .unwrap();
    let home = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(home.contains("href=\"/observatory/static/site.css\""));
    assert!(home.contains("static-filter.js"));
    assert!(!home.contains("src=\"/static/"));
    assert!(out.join("404.html").is_file());
    assert!(out.join("community/index.html").is_file());
    assert!(out.join("api/v1/migrations.json").is_file());
    assert!(!out.join("data/candidates").exists());
    for r in &c.records {
        assert!(
            out.join(format!("migrations/{}/index.html", r.slug))
                .is_file()
        );
    }
    assert!(static_site::build(c, cfg, &out).await.is_err());
}
