use crate::{
    catalog::Catalog,
    model::{Migration, public_url},
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    net::IpAddr,
    path::{Path, PathBuf},
    time::Duration,
};
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub schema_version: u32,
    pub title: String,
    pub url: String,
    pub note: String,
    pub state: String,
}
impl Candidate {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.schema_version == 1 && self.state == "Needs review",
            "candidate must remain unverified"
        );
        ensure!(
            !self.title.trim().is_empty() && !self.note.trim().is_empty(),
            "title/note required"
        );
        public_url(&self.url)?;
        Ok(())
    }
}
pub fn save_candidate(c: &Candidate, dir: &Path) -> Result<PathBuf> {
    c.validate()?;
    std::fs::create_dir_all(dir)?;
    let mut url = public_url(&c.url)?;
    url.set_fragment(None);
    let hash = format!("{:x}", Sha256::digest(url.as_str().as_bytes()));
    let path = dir.join(format!("{}.toml", &hash[..20]));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(toml::to_string_pretty(c)?.as_bytes())?;
    Ok(path)
}
fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            !(v.is_private()
                || v.is_loopback()
                || v.is_link_local()
                || v.is_broadcast()
                || v.is_documentation()
                || v.is_unspecified()
                || v.is_multicast()
                || v.octets()[0] == 0
                || v.octets()[0] >= 240
                || (v.octets()[0] == 100 && (64..=127).contains(&v.octets()[1])))
        }
        IpAddr::V6(v) => v
            .to_ipv4_mapped()
            .map(|v| public_ip(IpAddr::V4(v)))
            .unwrap_or_else(|| {
                !(v.is_loopback()
                    || v.is_unspecified()
                    || v.is_multicast()
                    || (v.segments()[0] & 0xfe00) == 0xfc00
                    || (v.segments()[0] & 0xffc0) == 0xfe80
                    || (v.segments()[0] == 0x2001 && v.segments()[1] == 0xdb8))
            }),
    }
}
/// Resolve and pin public addresses per hop, including redirects.
pub async fn fetch(url: &str) -> Result<Vec<u8>> {
    let mut current = public_url(url)?;
    for _ in 0..6 {
        let host = current
            .host_str()
            .ok_or_else(|| anyhow::anyhow!("host required"))?;
        let addresses: Vec<_> = tokio::time::timeout(
            Duration::from_secs(10),
            tokio::net::lookup_host((host, current.port_or_known_default().unwrap_or(443))),
        )
        .await??
        .collect();
        ensure!(
            !addresses.is_empty() && addresses.iter().all(|a| public_ip(a.ip())),
            "source resolves to a nonpublic address"
        );
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(host, &addresses)
            .no_proxy()
            .user_agent("IsItRustYet/1.0 (+https://isitrustyet.com/methodology)")
            .build()?;
        let mut response = client.get(current.clone()).send().await?;
        if response.status().is_redirection() {
            let location = response
                .headers()
                .get("location")
                .ok_or_else(|| anyhow::anyhow!("redirect without location"))?
                .to_str()?;
            current = public_url(current.join(location)?.as_str())?;
            continue;
        }
        response.error_for_status_ref()?;
        ensure!(
            response.content_length().unwrap_or(0) <= 5_000_000,
            "source too large"
        );
        let mut data = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            ensure!(data.len() + chunk.len() <= 5_000_000, "source too large");
            data.extend_from_slice(&chunk);
        }
        return Ok(data);
    }
    anyhow::bail!("too many redirects")
}
pub fn propose(path: &Path, c: &Catalog, out: &Path) -> Result<PathBuf> {
    let r: Migration = toml::from_str(&std::fs::read_to_string(path)?)?;
    r.validate()?;
    let old = c
        .records
        .iter()
        .find(|v| v.id == r.id)
        .ok_or_else(|| anyhow::anyhow!("proposals require an existing id"))?;
    ensure!(old.slug == r.slug, "permanent slug cannot change");
    std::fs::create_dir_all(out)?;
    let dest = out.join(format!("{}-proposal.json", r.id));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&dest)?;
    file.write_all(
        serde_json::to_string_pretty(
            &serde_json::json!({"state":"Needs review","before":old,"proposed":r}),
        )?
        .as_bytes(),
    )?;
    Ok(dest)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocked_addresses() {
        for s in [
            "127.0.0.1",
            "10.1.2.3",
            "169.254.169.254",
            "100.64.0.1",
            "::1",
            "::ffff:127.0.0.1",
            "fc00::1",
        ] {
            assert!(!public_ip(s.parse().unwrap()));
        }
        assert!(public_ip("1.1.1.1".parse().unwrap()));
    }
    #[test]
    fn duplicate_candidates_do_not_overwrite() {
        let d = tempfile::tempdir().unwrap();
        let c = Candidate {
            schema_version: 1,
            title: "Synthetic lead".into(),
            url: "https://example.org/migration".into(),
            note: "Not verified".into(),
            state: "Needs review".into(),
        };
        assert!(save_candidate(&c, d.path()).is_ok());
        assert!(save_candidate(&c, d.path()).is_err());
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryConfig {
    pub keywords: Vec<String>,
    pub feeds: Vec<String>,
}
/// Feed parsing is independent of fetching, so future providers can share intake.
pub fn feed_candidates(bytes: &[u8], keywords: &[String]) -> Result<Vec<Candidate>> {
    let feed = feed_rs::parser::parse(bytes)?;
    let mut result = Vec::new();
    for entry in feed.entries {
        let title = entry.title.map(|v| v.content).unwrap_or_default();
        let text = format!(
            "{} {}",
            title,
            entry.summary.map(|v| v.content).unwrap_or_default()
        )
        .to_lowercase();
        if !keywords.iter().any(|k| text.contains(&k.to_lowercase())) {
            continue;
        }
        if let Some(link) = entry.links.iter().find(|l| public_url(&l.href).is_ok()) {
            result.push(Candidate {schema_version:1,title,url:link.href.clone(),note:"Keyword match from a configured feed. Not verified; inspect the primary source before proposing a migration.".into(),state:"Needs review".into()});
        }
    }
    Ok(result)
}
pub async fn discover_feeds(config: &Path, out: &Path) -> Result<usize> {
    let cfg: DiscoveryConfig = toml::from_str(&std::fs::read_to_string(config)?)?;
    ensure!(
        !cfg.keywords.is_empty() && cfg.keywords.iter().all(|k| !k.trim().is_empty()),
        "discovery keywords required"
    );
    let mut count = 0;
    for url in cfg.feeds {
        for lead in feed_candidates(&fetch(&url).await?, &cfg.keywords)? {
            match save_candidate(&lead, out) {
                Ok(_) => count += 1,
                Err(e)
                    if e.downcast_ref::<std::io::Error>()
                        .is_some_and(|e| e.kind() == std::io::ErrorKind::AlreadyExists) => {}
                Err(e) => return Err(e),
            }
        }
    }
    Ok(count)
}
#[cfg(test)]
mod feed_tests {
    use super::*;
    #[test]
    fn selects_candidates_without_publishing() {
        let input=br#"<?xml version="1.0"?><rss version="2.0"><channel><title>Fixture</title><link>https://example.org</link><description>Synthetic</description><item><title>Moving a service to Rust</title><link>https://example.org/port</link></item><item><title>Company picnic</title><link>https://example.org/picnic</link></item></channel></rss>"#;
        let leads = feed_candidates(input, &["Rust".into()]).unwrap();
        assert_eq!(leads.len(), 1);
        assert_eq!(leads[0].state, "Needs review");
        assert!(feed_candidates(b"not XML", &["Rust".into()]).is_err());
    }
}
