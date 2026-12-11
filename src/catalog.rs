use crate::model::{Ai, Migration, Status};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Clone, Debug)]
pub struct Catalog {
    pub records: Vec<Migration>,
}
#[derive(Default, Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct Filters {
    pub q: String,
    pub organization: String,
    pub language: String,
    pub year: String,
    pub status: String,
    pub scope: String,
    pub ai: String,
    pub industry: String,
    pub verification: String,
}
#[derive(Debug, Serialize)]
pub struct Stats {
    pub total: usize,
    pub agent_assisted: usize,
    pub production: usize,
    pub organizations: usize,
    pub languages: usize,
    pub announcements: BTreeMap<String, usize>,
    pub completions: BTreeMap<String, usize>,
    pub language_distribution: BTreeMap<String, usize>,
    pub scopes: BTreeMap<String, usize>,
    pub statuses: BTreeMap<String, usize>,
    pub ai: BTreeMap<String, usize>,
    pub verification: BTreeMap<String, usize>,
    pub ai_by_year: BTreeMap<String, BTreeMap<String, usize>>,
}
fn counts(values: impl Iterator<Item = String>) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for v in values {
        *out.entry(v).or_default() += 1;
    }
    out
}
impl Catalog {
    pub fn load(dir: &Path) -> Result<Self> {
        let mut files = std::fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
        files.sort_by_key(|f| f.path());
        let mut records = Vec::new();
        for f in files {
            if f.path().extension().is_some_and(|e| e == "toml") {
                ensure!(f.file_type()?.is_file(), "record must be regular file");
                let r: Migration = toml::from_str(&std::fs::read_to_string(f.path())?)
                    .with_context(|| format!("parsing {}", f.path().display()))?;
                r.validate()
                    .with_context(|| format!("validating {}", f.path().display()))?;
                records.push(r);
            }
        }
        Self::new(records)
    }
    pub fn new(mut records: Vec<Migration>) -> Result<Self> {
        let (mut ids, mut slugs, mut identities) =
            (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let mut orgs = BTreeMap::new();
        for r in &records {
            r.validate()?;
            ensure!(
                ids.insert(&r.id) && slugs.insert(&r.slug),
                "duplicate migration id or slug"
            );
            ensure!(
                identities.insert((
                    r.organization_slug.clone(),
                    r.project.to_lowercase(),
                    r.scope.to_string(),
                    r.announced.clone()
                )),
                "possible duplicate migration; review project/scope/date"
            );
            if let Some(name) = orgs.insert(&r.organization_slug, &r.organization) {
                ensure!(name == &r.organization, "inconsistent organization label");
            }
        }
        records.sort_by(|a, b| {
            b.announced
                .replace("unknown", "0000")
                .cmp(&a.announced.replace("unknown", "0000"))
                .then(a.slug.cmp(&b.slug))
        });
        Ok(Self { records })
    }
    pub fn filter(&self, f: &Filters) -> Vec<Migration> {
        fn matches(filter: &str, value: &str) -> bool {
            filter.is_empty() || filter.eq_ignore_ascii_case(value)
        }
        self.records
            .iter()
            .filter(|r| {
                (f.q.is_empty()
                    || format!(
                        "{} {} {} {}",
                        r.project, r.organization, r.description, r.rationale
                    )
                    .to_lowercase()
                    .contains(&f.q.to_lowercase()))
                    && matches(&f.organization, &r.organization_slug)
                    && (f.language.is_empty()
                        || r.original_languages
                            .iter()
                            .any(|l| l.eq_ignore_ascii_case(&f.language)))
                    && matches(&f.year, &r.year())
                    && matches(&f.status, &r.status.to_string())
                    && matches(&f.scope, &r.scope.to_string())
                    && matches(&f.ai, &r.ai.to_string())
                    && matches(&f.industry, &r.industry)
                    && (f.verification.is_empty()
                        || r.verification
                            .iter()
                            .any(|v| v.eq_ignore_ascii_case(&f.verification)))
            })
            .cloned()
            .collect()
    }
    pub fn stats(&self) -> Stats {
        let rs = &self.records;
        let mut ai_by_year: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        for r in rs {
            *ai_by_year
                .entry(r.year())
                .or_default()
                .entry(r.ai.to_string())
                .or_default() += 1;
        }
        Stats {
            total: rs.len(),
            agent_assisted: rs.iter().filter(|r| r.ai == Ai::Agent).count(),
            production: rs.iter().filter(|r| r.status == Status::Production).count(),
            organizations: rs
                .iter()
                .map(|r| &r.organization_slug)
                .collect::<BTreeSet<_>>()
                .len(),
            languages: rs
                .iter()
                .flat_map(|r| r.original_languages.iter())
                .filter(|s| s.as_str() != "Unknown")
                .collect::<BTreeSet<_>>()
                .len(),
            announcements: counts(rs.iter().map(|r| r.year())),
            completions: counts(rs.iter().map(|r| {
                if r.completed == "unknown" {
                    "Unknown".into()
                } else {
                    r.completed[..4].into()
                }
            })),
            language_distribution: counts(rs.iter().flat_map(|r| r.original_languages.clone())),
            scopes: counts(rs.iter().map(|r| r.scope.to_string())),
            statuses: counts(rs.iter().map(|r| r.status.to_string())),
            ai: counts(rs.iter().map(|r| r.ai.to_string())),
            verification: counts(rs.iter().flat_map(|r| r.verification.clone())),
            ai_by_year,
        }
    }
}
