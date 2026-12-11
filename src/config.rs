use anyhow::{Result, ensure};
use serde::Deserialize;
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub static_mode: bool,
    pub bind: String,
    pub base_url: String,
    pub data_dir: String,
    pub static_dir: String,
    pub site_name: String,
    pub tagline: String,
    pub repository_url: String,
    pub companion_url: String,
    pub attribution_url: String,
    pub stale_days: i64,
}
impl Config {
    pub fn path_prefix(&self) -> String {
        url::Url::parse(&self.base_url)
            .expect("validated URL")
            .path()
            .trim_end_matches('/')
            .into()
    }
    pub fn load() -> Result<Self> {
        let path = std::env::var("OBSERVATORY_CONFIG").unwrap_or_else(|_| "config.toml".into());
        let mut c: Self = toml::from_str(&std::fs::read_to_string(path)?)?;
        for (key, field) in [
            ("BIND", &mut c.bind),
            ("BASE_URL", &mut c.base_url),
            ("DATA_DIR", &mut c.data_dir),
            ("STATIC_DIR", &mut c.static_dir),
            ("REPOSITORY_URL", &mut c.repository_url),
        ] {
            if let Ok(v) = std::env::var(format!("OBSERVATORY_{key}")) {
                *field = v;
            }
        }
        c.base_url = c.base_url.trim_end_matches('/').into();
        let u = url::Url::parse(&c.base_url)?;
        ensure!(
            ["http", "https"].contains(&u.scheme())
                && u.host_str().is_some()
                && u.query().is_none()
                && u.fragment().is_none()
                && u.username().is_empty()
                && u.password().is_none(),
            "base_url must be an HTTP(S) URL without credentials, query or fragment"
        );
        c.bind.parse::<std::net::SocketAddr>()?;
        for u in [&c.companion_url, &c.attribution_url, &c.repository_url] {
            if !u.is_empty() {
                crate::model::public_url(u)?;
            }
        }
        ensure!(c.stale_days > 0, "stale_days must be positive");
        Ok(c)
    }
}
