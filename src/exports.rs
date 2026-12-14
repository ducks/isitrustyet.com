use crate::{catalog::Catalog, config::Config};
use anyhow::Result;
use serde_json::json;
pub fn json(c: &Catalog) -> serde_json::Value {
    json!({"schema_version":1,"coverage":"Observations from tracked records; not a global census", "migrations":c.records})
}
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn csv_safe(s: &str) -> String {
    if s.trim_start().starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{s}")
    } else {
        s.into()
    }
}
pub fn csv(c: &Catalog) -> Result<String> {
    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record([
        "id",
        "slug",
        "project",
        "organization",
        "original_languages",
        "scope",
        "status",
        "status_as_of",
        "ai",
        "announced",
        "completed",
        "last_verified",
        "sources",
        "record_json",
    ])?;
    for r in &c.records {
        let row = vec![
            r.id.clone(),
            r.slug.clone(),
            r.project.clone(),
            r.organization.clone(),
            r.languages(),
            r.scope.to_string(),
            r.status.to_string(),
            r.status_as_of.clone(),
            r.ai.to_string(),
            r.announced.clone(),
            r.completed.clone(),
            r.last_verified.clone(),
            r.sources
                .iter()
                .map(|s| s.url.clone())
                .collect::<Vec<_>>()
                .join(" | "),
            serde_json::to_string(r)?,
        ];
        w.write_record(row.iter().map(|s| csv_safe(s)))?;
    }
    Ok(String::from_utf8(w.into_inner()?)?)
}
pub fn feed(c: &Catalog, config: &Config) -> String {
    let base = escape(&config.base_url);
    let mut s = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><feed xmlns=\"http://www.w3.org/2005/Atom\"><id>{base}/feed.xml</id><title>{}</title><link href=\"{base}/feed.xml\" rel=\"self\"/><link href=\"{base}\"/><updated>{}T00:00:00Z</updated><author><name>{}</name></author>",
        escape(&config.site_name),
        c.records
            .iter()
            .map(|r| r.last_verified.as_str())
            .max()
            .unwrap_or("1970-01-01"),
        escape(&config.site_name)
    );
    let mut records = c.records.iter().collect::<Vec<_>>();
    records.sort_by_key(|r| std::cmp::Reverse(&r.last_verified));
    for r in records.into_iter().take(50) {
        s.push_str(&format!("<entry><id>{base}/migrations/{}</id><title>{}: {}</title><link href=\"{base}/migrations/{}\"/><updated>{}T00:00:00Z</updated><summary>{}</summary></entry>",r.slug,escape(&r.organization),escape(&r.project),r.slug,r.last_verified,escape(&r.description)));
    }
    s.push_str("</feed>");
    s
}
pub fn sitemap(c: &Catalog, config: &Config) -> String {
    let mut paths = vec![
        "/".to_owned(),
        "/migrations".into(),
        "/community".into(),
        "/timeline".into(),
        "/analytics".into(),
        "/methodology".into(),
        "/data".into(),
    ];
    for r in &c.records {
        paths.push(format!("/migrations/{}", r.slug));
        paths.push(format!("/organizations/{}", r.organization_slug));
        for l in &r.original_languages {
            if l != "Unknown" {
                paths.push(format!("/languages/{}", crate::model::language_slug(l)));
            }
        }
    }
    paths.sort();
    paths.dedup();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{}</urlset>",
        paths
            .iter()
            .map(|p| format!(
                "<url><loc>{}{}</loc></url>",
                escape(&config.base_url),
                escape(p)
            ))
            .collect::<String>()
    )
}
