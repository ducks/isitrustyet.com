use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use isitrustyet::{
    catalog::Catalog,
    config::Config,
    web::{App, router},
};
use tower::ServiceExt;
fn app() -> axum::Router {
    router(App {
        catalog: std::sync::Arc::new(
            Catalog::load(std::path::Path::new("data/migrations")).unwrap(),
        ),
        config: Config::load().unwrap(),
    })
}
async fn request(path: &str, hx: bool) -> (StatusCode, axum::http::HeaderMap, String) {
    let mut r = Request::builder().uri(path);
    if hx {
        r = r.header("HX-Request", "true");
    }
    let res = app().oneshot(r.body(Body::empty()).unwrap()).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let text =
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    (status, headers, text)
}
#[tokio::test]
async fn all_routes_and_seo() {
    for p in [
        "/",
        "/migrations",
        "/community",
        "/timeline",
        "/analytics",
        "/methodology",
        "/data",
        "/migrations/discord-read-states",
        "/organizations/shopify",
        "/languages/go",
    ] {
        let (s, h, b) = request(p, false).await;
        assert_eq!(s, StatusCode::OK, "{p}");
        assert!(b.contains("rel=\"canonical\""));
        assert!(b.contains("<h1"));
        assert!(h.contains_key("content-security-policy"));
    }
}
#[tokio::test]
async fn no_empty_seo_pages() {
    for p in [
        "/organizations/no-such-org",
        "/languages/unknown",
        "/migrations/no-such-record",
        "/not-here",
    ] {
        assert_eq!(request(p, false).await.0, StatusCode::NOT_FOUND);
    }
}
#[tokio::test]
async fn htmx_returns_only_results() {
    let (s, h, b) = request("/migrations?organization=discord", true).await;
    assert_eq!(s, StatusCode::OK);
    assert!(b.contains("Read States"));
    assert!(!b.contains("<!doctype"));
    assert!(h["vary"].to_str().unwrap().contains("HX-Request"));
}
#[tokio::test]
async fn normal_get_preserves_filters() {
    let (_, _, b) = request("/migrations?organization=discord&q=read", false).await;
    assert!(b.contains("value=\"read\""));
    assert!(b.contains("value=\"discord\" selected"));
}
#[tokio::test]
async fn untrusted_query_escaped() {
    let (_, _, b) = request("/migrations?q=%3Cscript%3Ealert(1)%3C%2Fscript%3E", false).await;
    assert!(!b.contains("<script>alert(1)</script>"));
    assert!(b.contains("&#60;script&#62;") || b.contains("&lt;script&gt;"));
}
#[tokio::test]
async fn exports_and_filters() {
    let (s, h, b) = request("/api/v1/migrations?organization=discord", false).await;
    assert_eq!(s, StatusCode::OK);
    assert!(
        h["content-type"]
            .to_str()
            .unwrap()
            .contains("application/json")
    );
    let v: serde_json::Value = serde_json::from_str(&b).unwrap();
    assert_eq!(v["migrations"].as_array().unwrap().len(), 1);
    for p in [
        "/api/v1/migrations.json",
        "/data/migrations.json",
        "/data/migrations.csv",
        "/feed.xml",
        "/sitemap.xml",
        "/robots.txt",
        "/healthz",
        "/static/vendor/htmx.min.js",
    ] {
        assert_eq!(request(p, false).await.0, StatusCode::OK, "{p}");
    }
}
#[tokio::test]
async fn filtered_empty_state() {
    let (_, _, b) = request("/migrations?q=does-not-exist-9876", false).await;
    assert!(b.contains("No matching records"));
    assert!(b.contains("0 matching migrations"));
}

#[tokio::test]
async fn community_selects_independent_reimplementations() {
    let mut records = Catalog::load(std::path::Path::new("data/migrations"))
        .unwrap()
        .records;
    records.truncate(2);
    records[0].scope = serde_json::from_str("\"Independent reimplementation\"").unwrap();
    records[1].scope = serde_json::from_str("\"Component replacement\"").unwrap();
    let included = records[0].slug.clone();
    let excluded = records[1].slug.clone();
    let router = router(App {
        catalog: std::sync::Arc::new(Catalog::new(records).unwrap()),
        config: Config::load().unwrap(),
    });
    let response = router
        .oneshot(
            Request::builder()
                .uri("/community")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = String::from_utf8(
        response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(body.contains(&format!("data-slug=\"{included}\"")));
    assert!(!body.contains(&format!("data-slug=\"{excluded}\"")));
    assert!(body.contains("does not imply upstream endorsement or production readiness"));
}
