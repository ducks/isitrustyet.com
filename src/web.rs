use crate::{
    catalog::{Catalog, Filters},
    config::Config,
    exports,
    model::{Migration, language_slug},
};
use askama::Template;
use axum::{
    Router,
    extract::{OriginalUri, Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer, trace::TraceLayer};
#[derive(Clone)]
pub struct App {
    pub catalog: Arc<Catalog>,
    pub config: Config,
}
#[derive(Template)]
#[template(path = "page.html")]
struct Page<'a> {
    config: &'a Config,
    title: String,
    description: String,
    canonical: String,
    content: String,
}
#[derive(Template)]
#[template(path = "cards.html")]
struct Cards<'a> {
    records: &'a [Migration],
}
#[derive(Template)]
#[template(path = "profile.html")]
struct Profile<'a> {
    record: &'a Migration,
    metadata: Vec<(String, String)>,
    languages: Vec<(String, String)>,
}
#[derive(Template)]
#[template(path = "directory.html")]
struct Directory<'a> {
    filters: &'a Filters,
    controls: Vec<Control>,
    results: String,
}
struct Control {
    name: String,
    label: String,
    value: String,
    options: Vec<(String, String)>,
}
fn html(s: &str) -> String {
    exports::escape(s)
}
fn render(app: &App, path: &str, title: &str, description: &str, content: String) -> Response {
    match (Page {
        config: &app.config,
        title: title.into(),
        description: description.into(),
        canonical: format!("{}{path}", app.config.base_url),
        content,
    })
    .render()
    {
        Ok(s) => Html(s).into_response(),
        Err(e) => {
            tracing::error!(%e, "template error");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
fn cards(rs: &[Migration]) -> String {
    Cards { records: rs }.render().expect("infallible template")
}
fn bars(title: &str, counts: &BTreeMap<String, usize>) -> String {
    let max = counts.values().max().copied().unwrap_or(1).max(1);
    let mut s = format!("<section class=\"chart\"><h2>{}</h2>", html(title));
    for (label, n) in counts {
        s.push_str(&format!("<div class=\"bar-row\"><span>{}</span><meter min=\"0\" max=\"{max}\" value=\"{n}\" aria-label=\"{}: {n}\">{n}</meter><b>{n}</b></div>",html(label),html(label)));
    }
    s.push_str("</section>");
    s
}
fn stats(c: &Catalog) -> String {
    let s = c.stats();
    let mut out = String::from("<div class=\"stats\">");
    for (label, n) in [
        ("Tracked migrations", s.total),
        ("Confirmed agent-assisted", s.agent_assisted),
        ("Production records", s.production),
        ("Organizations", s.organizations),
        ("Original languages", s.languages),
    ] {
        out.push_str(&format!(
            "<div><strong>{n:02}</strong><span>{label}</span></div>"
        ));
    }
    out.push_str("</div>");
    out
}
async fn home(State(a): State<App>) -> Response {
    let mut s = format!(
        "<section class=\"hero\"><p class=\"eyebrow\">THE RUST MIGRATION OBSERVATORY</p><h1>Rust migrations.<br><em>An engineering record.</em></h1><p class=\"lede\">An open record of what moves to Rust, how it gets there, and what happens next. From incremental ports to agent-assisted rewrites.</p><p class=\"tagline\">{}</p><a class=\"button\" href=\"/migrations\">Explore the directory <span aria-hidden=\"true\">↗</span></a> <a class=\"text-link\" href=\"/methodology\">How we track migrations</a></section>",
        html(&a.config.tagline)
    );
    s.push_str("<section><h2>Community rewrites</h2><p>Independent projects rebuilding familiar software in Rust, with compatibility goals and evidence of their progress.</p><a href=\"/community\">Explore community rewrites →</a></section>");
    s.push_str(&stats(&a.catalog));
    s.push_str("<p class=\"muted\">Observations from tracked records, not a census of Rust adoption. Production reflects the cited evidence date.</p><div class=\"section-heading\"><h2>Recent announcements</h2><a href=\"/timeline\">View timeline →</a></div>");
    s.push_str(&cards(
        &a.catalog
            .records
            .iter()
            .take(4)
            .cloned()
            .collect::<Vec<_>>(),
    ));
    s.push_str("<div class=\"split\">");
    s.push_str(&bars(
        "Announcements over time",
        &a.catalog.stats().announcements,
    ));
    s.push_str("<aside class=\"editorial\"><p class=\"eyebrow\">AN ENGINEERING RECORD</p><h2>The work behind<br>the rewrite.</h2><p>Successes, experiments, reversals and unfinished work belong in the same record. Unknowns stay unknown. Reported gains keep their context.</p><a href=\"/data\">Inspect the public dataset →</a></aside></div><h2>Featured engineering case studies</h2>");
    s.push_str(&cards(
        &a.catalog
            .records
            .iter()
            .filter(|r| r.featured)
            .take(3)
            .cloned()
            .collect::<Vec<_>>(),
    ));
    render(
        &a,
        "/",
        "Rust migrations, documented",
        "An evidence-led observatory of Rust migrations and agent-assisted software engineering.",
        s,
    )
}
fn controls(a: &App, f: &Filters) -> Vec<Control> {
    let rs = &a.catalog.records;
    let pairs = |vs: Vec<String>| {
        vs.into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|v| (v.clone(), v))
            .collect()
    };
    vec![
        Control {
            name: "organization".into(),
            label: "Organization".into(),
            value: f.organization.clone(),
            options: rs
                .iter()
                .map(|r| (r.organization_slug.clone(), r.organization.clone()))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
        },
        Control {
            name: "language".into(),
            label: "Original language".into(),
            value: f.language.clone(),
            options: pairs(
                rs.iter()
                    .flat_map(|r| r.original_languages.clone())
                    .collect(),
            ),
        },
        Control {
            name: "year".into(),
            label: "Announcement year".into(),
            value: f.year.clone(),
            options: pairs(rs.iter().map(|r| r.year()).collect()),
        },
        Control {
            name: "status".into(),
            label: "Status".into(),
            value: f.status.clone(),
            options: pairs(rs.iter().map(|r| r.status.to_string()).collect()),
        },
        Control {
            name: "scope".into(),
            label: "Migration scope".into(),
            value: f.scope.clone(),
            options: pairs(rs.iter().map(|r| r.scope.to_string()).collect()),
        },
        Control {
            name: "ai".into(),
            label: "AI involvement".into(),
            value: f.ai.clone(),
            options: pairs(rs.iter().map(|r| r.ai.to_string()).collect()),
        },
        Control {
            name: "industry".into(),
            label: "Industry".into(),
            value: f.industry.clone(),
            options: pairs(rs.iter().map(|r| r.industry.clone()).collect()),
        },
        Control {
            name: "verification".into(),
            label: "Verification".into(),
            value: f.verification.clone(),
            options: pairs(rs.iter().flat_map(|r| r.verification.clone()).collect()),
        },
    ]
}
async fn community(State(a): State<App>) -> Response {
    let records = a.catalog.filter(&Filters {
        scope: "Independent reimplementation".into(),
        ..Default::default()
    });
    let mut content = String::from(
        "<p class=\"eyebrow\">INDEPENDENT REIMPLEMENTATIONS</p><h1>Community rewrites</h1><p class=\"lede\">Community projects rebuilding existing software in Rust.</p><p>Explore their compatibility goals, current status, testing and reported outcomes. Inclusion does not imply upstream endorsement or production readiness.</p><p><a href=\"/migrations?scope=Independent%20reimplementation\">Search and filter community rewrites →</a></p>",
    );
    content.push_str(&cards(&records));
    render(
        &a,
        "/community",
        "Community rewrites",
        "Independent Rust reimplementations, their compatibility goals and evidence.",
        content,
    )
}

async fn directory(
    State(a): State<App>,
    Query(f): Query<Filters>,
    headers: HeaderMap,
    OriginalUri(uri): OriginalUri,
) -> Response {
    let rs = a.catalog.filter(&f);
    let results = format!(
        "<p class=\"result-count\">{} matching migrations</p>{}",
        rs.len(),
        cards(&rs)
    );
    let enhanced = headers.get("hx-request").is_some_and(|v| v == "true")
        && !headers.contains_key("hx-history-restore-request");
    let mut response = if enhanced {
        Html(format!(
            "<div id=\"results\" aria-live=\"polite\">{results}</div>"
        ))
        .into_response()
    } else {
        let content = Directory {
            filters: &f,
            controls: controls(&a, &f),
            results,
        }
        .render()
        .expect("template");
        render(
            &a,
            &uri.to_string(),
            "Migration directory",
            "Search sourced Rust migrations by language, organization, status and engineering methodology.",
            content,
        )
    };
    response.headers_mut().insert(
        "vary",
        HeaderValue::from_static("HX-Request, HX-History-Restore-Request"),
    );
    response
}
async fn profile(State(a): State<App>, Path(slug): Path<String>) -> Response {
    let Some(r) = a.catalog.records.iter().find(|r| r.slug == slug) else {
        return not_found(State(a)).await;
    };
    let metadata = vec![
        ("Scope", r.scope.to_string()),
        (
            "Status",
            format!("{} · evidence as of {}", r.status, r.status_as_of),
        ),
        ("AI involvement", r.ai.to_string()),
        ("Announced", r.announced.clone()),
        ("Started", r.started.clone()),
        ("Completed", r.completed.clone()),
        (
            "Team size",
            r.team_size
                .map(|v| v.to_string())
                .unwrap_or("Unknown".into()),
        ),
        ("Duration", r.duration.clone().unwrap_or("Unknown".into())),
        (
            "Lines of code",
            r.lines_of_code
                .map(|v| v.to_string())
                .unwrap_or("Unknown".into()),
        ),
        (
            "AI models",
            if r.ai_models.is_empty() {
                "Unknown".into()
            } else {
                r.ai_models.join(", ")
            },
        ),
        (
            "AI tools",
            if r.ai_tools.is_empty() {
                "Unknown".into()
            } else {
                r.ai_tools.join(", ")
            },
        ),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_owned(), b))
    .collect();
    let content = Profile {
        record: r,
        metadata,
        languages: r
            .original_languages
            .iter()
            .map(|l| (l.clone(), language_slug(l)))
            .collect(),
    }
    .render()
    .expect("template");
    render(
        &a,
        &format!("/migrations/{slug}"),
        &format!(
            "{}: {} — {} to Rust",
            r.organization,
            r.project,
            r.languages()
        ),
        &r.description,
        content,
    )
}
async fn organization(State(a): State<App>, Path(slug): Path<String>) -> Response {
    let rs: Vec<_> = a
        .catalog
        .records
        .iter()
        .filter(|r| r.organization_slug == slug)
        .cloned()
        .collect();
    if rs.is_empty() {
        return not_found(State(a)).await;
    }
    let title = format!("{} Rust migrations", rs[0].organization);
    let c = Catalog::new(rs).expect("validated subset");
    let mut s = format!(
        "<p class=\"eyebrow\">ORGANIZATION PROFILE</p><h1>{}</h1><p>Projects and outcomes in this dataset, ordered by announcement. Each record preserves its own scope and evidence date.</p>{}",
        html(&title),
        stats(&c)
    );
    s.push_str(&bars("Verification methodologies", &c.stats().verification));
    s.push_str(&cards(&c.records));
    render(
        &a,
        &format!("/organizations/{slug}"),
        &title,
        "Sourced migration timeline and engineering outcomes.",
        s,
    )
}
async fn language(State(a): State<App>, Path(slug): Path<String>) -> Response {
    let Some(name) = a
        .catalog
        .records
        .iter()
        .flat_map(|r| r.original_languages.iter())
        .find(|l| l.as_str() != "Unknown" && language_slug(l) == slug)
        .cloned()
    else {
        return not_found(State(a)).await;
    };
    let rs = a.catalog.filter(&Filters {
        language: name.clone(),
        ..Default::default()
    });
    let c = Catalog::new(rs).expect("validated subset");
    let title = format!("{name} to Rust migrations");
    let s = format!(
        "<p class=\"eyebrow\">ORIGINAL LANGUAGE</p><h1>{}</h1><p>Tracked migrations involving {}. Multi-language projects can appear on more than one language page.</p>{}{}{}",
        html(&title),
        html(&name),
        stats(&c),
        bars("Migration outcomes", &c.stats().statuses),
        cards(&c.records)
    );
    render(
        &a,
        &format!("/languages/{slug}"),
        &title,
        "Engineering case studies of software moving to Rust.",
        s,
    )
}
async fn timeline(State(a): State<App>, Query(f): Query<Filters>) -> Response {
    let rs = a.catalog.filter(&Filters {
        ai: f.ai.clone(),
        ..Default::default()
    });
    let mut s = String::from(
        "<p class=\"eyebrow\">A HISTORICAL BASELINE</p><h1>Migration timeline</h1><p>Announcement dates, not inferred start dates. Source reports may describe work completed earlier.</p><p><a class=\"button secondary\" href=\"/timeline\">All migrations</a> <a class=\"button secondary\" href=\"/timeline?ai=Confirmed%20agent-assisted\">Confirmed agent-assisted</a></p>",
    );
    s.push_str(&format!(
        "<p id=\"timeline-count\">{} records · {}</p>",
        rs.len(),
        if f.ai.is_empty() {
            "All AI classifications".to_owned()
        } else {
            html(&f.ai)
        }
    ));
    let mut year = String::new();
    for r in rs {
        if year != r.year() {
            year = r.year();
            s.push_str(&format!("<h2 class=\"year\">{year}</h2>"));
        }
        s.push_str(&cards(&[r]));
    }
    if a.catalog.records.is_empty() {
        s.push_str("<p>No records yet.</p>");
    }
    render(
        &a,
        "/timeline",
        "Timeline of Rust migrations",
        "Historical and agent-era Rust migrations by announcement date.",
        s,
    )
}
async fn analytics(State(a): State<App>) -> Response {
    let st = a.catalog.stats();
    let mut s = String::from(
        "<p class=\"eyebrow\">OBSERVED, NOT EXTRAPOLATED</p><h1>The tracked landscape</h1><p>Counts describe this curated dataset, not all migrations globally. Multi-language and multi-method records count once in each applicable bucket. Unknown dates remain visible. No causal claims about AI productivity are supported by these counts.</p>",
    );
    s.push_str(&stats(&a.catalog));
    s.push_str("<div class=\"chart-grid\">");
    for (t, c) in [
        ("Announced by year", &st.announcements),
        ("Completed by year", &st.completions),
        ("Original languages", &st.language_distribution),
        ("Migration scope", &st.scopes),
        ("Status at evidence date", &st.statuses),
        ("AI involvement", &st.ai),
        ("Verification methods", &st.verification),
    ] {
        s.push_str(&bars(t, c));
    }
    for (year, c) in &st.ai_by_year {
        s.push_str(&bars(&format!("AI involvement · {year}"), c));
    }
    s.push_str("</div><h2>Reported improvements</h2><p>No pooled speedup: workloads, baselines and measurement methods differ. These measurements have not been independently reproduced by this project.</p>");
    for r in &a.catalog.records {
        for o in &r.outcomes {
            s.push_str(&format!("<article class=\"outcome\"><h3><a href=\"/migrations/{}\">{} · {}</a></h3><p>{}</p><p class=\"muted\">{} · {}</p></article>",r.slug,html(&r.project),html(&o.category),html(&o.description),o.evidence,html(&o.context)));
        }
    }
    render(
        &a,
        "/analytics",
        "Rust migration analytics",
        "Transparent aggregate observations from sourced migration records.",
        s,
    )
}
async fn methodology(State(a): State<App>) -> Response {
    render(
        &a,
        "/methodology",
        "Methodology and limitations",
        "Inclusion, evidence, classification and correction rules.",
        include_str!("../templates/methodology.html").into(),
    )
}
async fn data(State(a): State<App>) -> Response {
    render(
        &a,
        "/data",
        "Public data and API",
        "Download the versioned Rust migration dataset as JSON or CSV.",
        include_str!("../templates/data.html").into(),
    )
}
async fn not_found(State(a): State<App>) -> Response {
    let mut r=render(&a,"/404","Page not found","No matching record.","<h1>Nothing tracked here.</h1><p>This page does not exist. <a href=\"/migrations\">Browse the directory</a>.</p>".into());
    *r.status_mut() = StatusCode::NOT_FOUND;
    r
}
async fn dataset(State(a): State<App>, Query(f): Query<Filters>) -> impl IntoResponse {
    axum::Json(exports::json(
        &Catalog::new(a.catalog.filter(&f)).expect("subset"),
    ))
}
async fn download(State(a): State<App>) -> impl IntoResponse {
    (
        [
            ("content-type", "application/json"),
            (
                "content-disposition",
                "attachment; filename=migrations.json",
            ),
        ],
        serde_json::to_string_pretty(&exports::json(&a.catalog)).expect("json"),
    )
}
async fn csv(State(a): State<App>) -> Response {
    match exports::csv(&a.catalog) {
        Ok(s) => (
            [
                ("content-type", "text/csv; charset=utf-8"),
                ("content-disposition", "attachment; filename=migrations.csv"),
            ],
            s,
        )
            .into_response(),
        Err(e) => {
            tracing::error!(%e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
async fn feed(State(a): State<App>) -> impl IntoResponse {
    (
        [("content-type", "application/atom+xml; charset=utf-8")],
        exports::feed(&a.catalog, &a.config),
    )
}
async fn sitemap(State(a): State<App>) -> impl IntoResponse {
    (
        [("content-type", "application/xml; charset=utf-8")],
        exports::sitemap(&a.catalog, &a.config),
    )
}
async fn robots(State(a): State<App>) -> String {
    format!(
        "User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n",
        a.config.base_url
    )
}
pub fn router(app: App) -> Router {
    Router::new().route("/",get(home)).route("/migrations",get(directory)).route("/community",get(community)).route("/migrations/{slug}",get(profile))
        .route("/organizations/{slug}",get(organization)).route("/languages/{slug}",get(language))
        .route("/timeline",get(timeline)).route("/analytics",get(analytics)).route("/methodology",get(methodology)).route("/data",get(data))
        .route("/api/v1/migrations",get(dataset)).route("/api/v1/migrations.json",get(dataset)).route("/data/migrations.json",get(download)).route("/data/migrations.csv",get(csv))
        .route("/feed.xml",get(feed)).route("/sitemap.xml",get(sitemap)).route("/robots.txt",get(robots)).route("/healthz",get(||async{"ok"}))
        .nest_service("/static",ServeDir::new(&app.config.static_dir)).fallback(not_found)
        .layer(SetResponseHeaderLayer::if_not_present(axum::http::header::CONTENT_SECURITY_POLICY,HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'")))
        .layer(SetResponseHeaderLayer::if_not_present(axum::http::header::X_CONTENT_TYPE_OPTIONS,HeaderValue::from_static("nosniff")))
        .layer(SetResponseHeaderLayer::if_not_present(axum::http::header::REFERRER_POLICY,HeaderValue::from_static("strict-origin-when-cross-origin")))
        .layer(TraceLayer::new_for_http()).with_state(app)
}
