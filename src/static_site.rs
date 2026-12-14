//! GitHub Pages export reuses the actual Axum/Askama rendering path.
use crate::{
    catalog::Catalog,
    config::Config,
    exports,
    model::language_slug,
    web::{App, router},
};
use anyhow::{Result, ensure};
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use std::{collections::BTreeSet, path::Path, sync::Arc};
use tower::ServiceExt;
fn copy_assets(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let e = entry?;
        ensure!(
            !e.file_type()?.is_symlink(),
            "symlinks are not permitted in static assets"
        );
        if e.file_type()?.is_dir() {
            copy_assets(&e.path(), &to.join(e.file_name()))?;
        } else {
            std::fs::copy(e.path(), to.join(e.file_name()))?;
        }
    }
    Ok(())
}
pub async fn build(c: Catalog, mut config: Config, out: &Path) -> Result<()> {
    ensure!(
        !out.exists(),
        "static destination already exists; use a fresh output directory"
    );
    ensure!(
        !c.records.is_empty(),
        "refusing to publish an empty catalog"
    );
    config.static_mode = true;
    let prefix = config.path_prefix();
    let mut paths: BTreeSet<String> = [
        "/",
        "/migrations",
        "/community",
        "/timeline",
        "/analytics",
        "/methodology",
        "/data",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for r in &c.records {
        paths.insert(format!("/migrations/{}", r.slug));
        paths.insert(format!("/organizations/{}", r.organization_slug));
        for l in &r.original_languages {
            if l != "Unknown" {
                paths.insert(format!("/languages/{}", language_slug(l)));
            }
        }
    }
    let app = router(App {
        catalog: Arc::new(c.clone()),
        config: config.clone(),
    });
    std::fs::create_dir_all(out)?;
    for path in paths.into_iter().chain(std::iter::once("/404".into())) {
        let response = app
            .clone()
            .oneshot(Request::builder().uri(&path).body(Body::empty())?)
            .await?;
        ensure!(
            response.status().is_success() || path == "/404",
            "export failed: {path}"
        );
        let mut body =
            String::from_utf8(to_bytes(response.into_body(), 10_000_000).await?.to_vec())?;
        for attr in ["href", "src", "action", "hx-get"] {
            body = body.replace(&format!("{attr}=\"/"), &format!("{attr}=\"{prefix}/"));
        }
        let dest = if path == "/404" {
            out.join("404.html")
        } else {
            out.join(path.trim_start_matches('/')).join("index.html")
        };
        std::fs::create_dir_all(dest.parent().expect("parent"))?;
        std::fs::write(dest, body)?;
    }
    std::fs::create_dir_all(out.join("api/v1"))?;
    let json = serde_json::to_string_pretty(&exports::json(&c))?;
    std::fs::write(out.join("data/migrations.json"), &json)?;
    std::fs::write(out.join("api/v1/migrations.json"), json)?;
    std::fs::write(out.join("data/migrations.csv"), exports::csv(&c)?)?;
    std::fs::write(out.join("feed.xml"), exports::feed(&c, &config))?;
    std::fs::write(out.join("sitemap.xml"), exports::sitemap(&c, &config))?;
    std::fs::write(
        out.join("robots.txt"),
        format!(
            "User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n",
            config.base_url
        ),
    )?;
    std::fs::write(out.join(".nojekyll"), "")?;
    copy_assets(Path::new(&config.static_dir), &out.join("static"))?;
    Ok(())
}
