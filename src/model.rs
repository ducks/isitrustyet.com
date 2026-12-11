use anyhow::{Result, ensure};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fmt};

macro_rules! vocabulary {
    ($name:ident { $($variant:ident => $label:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $(#[serde(rename = $label)] $variant),+ }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(match self { $(Self::$variant => $label),+ })
            }
        }
    }
}
vocabulary!(Scope { Rewrite => "Complete rewrite", Component => "Component replacement", Incremental => "Incremental migration", Successor => "Successor implementation", Independent => "Independent reimplementation", Research => "Research experiment" });
vocabulary!(Status { Announced => "Announced", Progress => "In progress", Experimental => "Experimental", Merged => "Merged", Production => "Production", Completed => "Completed", Abandoned => "Abandoned", Reverted => "Reverted", Unknown => "Unknown" });
vocabulary!(Ai { Agent => "Confirmed agent-assisted", Assisted => "Confirmed AI-assisted", Traditional => "Confirmed traditional engineering", Unverified => "Reported but unverified", Unknown => "Unknown" });
vocabulary!(Evidence { ReportedMeasurement => "Reported measurement", Claim => "Reported claim", Reproduced => "Independently reproduced" });
vocabulary!(SourceKind { Primary => "Primary", Secondary => "Secondary" });

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub url: String,
    pub kind: SourceKind,
    pub note: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    pub category: String,
    pub description: String,
    pub evidence: Evidence,
    pub context: String,
    pub sources: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Migration {
    pub schema_version: u32,
    pub id: String,
    pub slug: String,
    pub project: String,
    pub organization: String,
    pub organization_slug: String,
    pub industry: String,
    pub description: String,
    pub original_languages: Vec<String>,
    pub original_stack: String,
    pub target_language: String,
    pub scope: Scope,
    pub status: Status,
    pub status_as_of: String,
    pub rationale: String,
    pub announced: String,
    pub started: String,
    pub completed: String,
    pub methodology: String,
    pub ai: Ai,
    pub ai_notes: String,
    pub ai_sources: Vec<String>,
    pub ai_models: Vec<String>,
    pub ai_tools: Vec<String>,
    pub team_size: Option<u32>,
    pub duration: Option<String>,
    pub lines_of_code: Option<u64>,
    pub compatibility: String,
    pub verification: Vec<String>,
    pub verification_notes: String,
    pub challenges: String,
    pub lessons: String,
    pub remaining: String,
    pub repositories: Vec<String>,
    pub sources: Vec<Source>,
    pub outcomes: Vec<Outcome>,
    pub last_verified: String,
    pub featured: bool,
}
pub fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
pub fn date(s: &str) -> Result<Option<NaiveDate>> {
    if s == "unknown" {
        return Ok(None);
    }
    let d = NaiveDate::parse_from_str(s, "%Y-%m-%d")?;
    ensure!(d.to_string() == s, "dates must be YYYY-MM-DD or unknown");
    Ok(Some(d))
}
pub fn public_url(s: &str) -> Result<url::Url> {
    let u = url::Url::parse(s)?;
    ensure!(
        u.scheme() == "https"
            && u.host_str().is_some()
            && u.username().is_empty()
            && u.password().is_none(),
        "expected public HTTPS URL"
    );
    let h = u.host_str().unwrap_or_default();
    ensure!(
        h.contains('.') && h != "localhost" && !h.ends_with(".localhost") && !h.ends_with(".local"),
        "local URLs are forbidden"
    );
    ensure!(
        h.parse::<std::net::IpAddr>().is_err() && !h.starts_with('['),
        "literal IP URLs are forbidden"
    );
    Ok(u)
}
impl Migration {
    pub fn validate(&self) -> Result<()> {
        ensure!(self.schema_version == 1, "unsupported schema_version");
        for s in [&self.id, &self.slug, &self.organization_slug] {
            ensure!(valid_slug(s), "invalid identifier: {s}");
        }
        ensure!(self.target_language == "Rust", "target must be Rust");
        for s in [
            &self.project,
            &self.organization,
            &self.industry,
            &self.description,
            &self.original_stack,
            &self.rationale,
            &self.methodology,
            &self.ai_notes,
            &self.compatibility,
            &self.verification_notes,
            &self.challenges,
            &self.lessons,
            &self.remaining,
        ] {
            ensure!(
                !s.trim().is_empty(),
                "empty required text; use Unknown explicitly"
            );
        }
        ensure!(
            !self.original_languages.is_empty(),
            "original languages required (Unknown permitted)"
        );
        let mut langs = HashSet::new();
        for l in &self.original_languages {
            ensure!(
                !l.trim().is_empty() && langs.insert(l),
                "empty/duplicate original language"
            );
        }
        for d in [
            &self.announced,
            &self.started,
            &self.completed,
            &self.status_as_of,
            &self.last_verified,
        ] {
            date(d)?;
        }
        let verified = date(&self.last_verified)?
            .ok_or_else(|| anyhow::anyhow!("verification date required"))?;
        ensure!(
            date(&self.status_as_of)?.is_some(),
            "status evidence date required"
        );
        for d in [
            &self.announced,
            &self.started,
            &self.completed,
            &self.status_as_of,
        ] {
            if let Some(d) = date(d)? {
                ensure!(d <= verified, "event later than last verification");
            }
        }
        if let (Some(a), Some(b)) = (date(&self.started)?, date(&self.completed)?) {
            ensure!(a <= b, "completion precedes start");
        }
        ensure!(
            self.team_size != Some(0),
            "unknown team size must be absent"
        );
        let mut ids = HashSet::new();
        ensure!(
            self.sources.iter().any(|s| s.kind == SourceKind::Primary),
            "primary evidence required"
        );
        for s in &self.sources {
            ensure!(
                valid_slug(&s.id) && ids.insert(s.id.clone()),
                "invalid/duplicate source id"
            );
            ensure!(
                !s.title.trim().is_empty() && !s.note.trim().is_empty(),
                "source title and evidence note required"
            );
            public_url(&s.url)?;
        }
        for u in &self.repositories {
            public_url(u)?;
        }
        if self.ai != Ai::Unknown {
            ensure!(
                !self.ai_sources.is_empty(),
                "AI classification requires explicit evidence"
            );
        }
        for r in &self.ai_sources {
            ensure!(ids.contains(r), "AI source missing: {r}");
        }
        for o in &self.outcomes {
            ensure!(
                ["Performance", "Memory", "Infrastructure cost", "Other"]
                    .contains(&o.category.as_str()),
                "invalid outcome category"
            );
            ensure!(
                !o.sources.is_empty()
                    && !o.context.trim().is_empty()
                    && !o.description.trim().is_empty(),
                "outcome evidence/context required"
            );
            for r in &o.sources {
                ensure!(ids.contains(r), "outcome source missing: {r}");
            }
        }
        ensure!(
            !self.verification.is_empty(),
            "verification required; Unknown permitted"
        );
        Ok(())
    }
    pub fn year(&self) -> String {
        date(&self.announced)
            .ok()
            .flatten()
            .map(|d| d.format("%Y").to_string())
            .unwrap_or_else(|| "Unknown".into())
    }
    pub fn languages(&self) -> String {
        self.original_languages.join(", ")
    }
}
pub fn language_slug(s: &str) -> String {
    match s {
        "C++" => "cpp".into(),
        "C#" => "csharp".into(),
        _ => s.to_lowercase().replace(' ', "-"),
    }
}
