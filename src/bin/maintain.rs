use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use isitrustyet::{
    catalog::Catalog,
    config::Config,
    exports,
    maintenance::{self, Candidate},
    model::date,
};
use std::path::PathBuf;
#[derive(Parser)]
#[command(
    version,
    about = "Validate data and propose research candidates; never auto-publish"
)]
struct Cli {
    #[arg(long)]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}
#[derive(Clone, ValueEnum)]
enum Format {
    Json,
    Csv,
}
#[derive(Subcommand)]
enum Command {
    BuildSite {
        #[arg(long, default_value = "artifacts/site")]
        out: PathBuf,
    },
    DiscoverFeeds {
        #[arg(long, default_value = "discovery.toml")]
        config: PathBuf,
        #[arg(long, default_value = "data/candidates")]
        out: PathBuf,
    },
    Validate,
    Stats,
    Export {
        #[arg(value_enum)]
        format: Format,
    },
    Stale {
        #[arg(long)]
        as_of: Option<String>,
        #[arg(long)]
        days: Option<i64>,
    },
    Links,
    /// Fetch a public source and preserve an unverified lead.
    Discover {
        url: String,
        #[arg(long)]
        title: String,
        #[arg(long, default_value = "data/candidates")]
        out: PathBuf,
    },
    /// Import a TOML candidate, not a verified migration.
    Import {
        file: PathBuf,
        #[arg(long, default_value = "data/candidates")]
        out: PathBuf,
    },
    Propose {
        file: PathBuf,
        #[arg(long, default_value = "data/candidates")]
        out: PathBuf,
    },
}
#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::load()?;
    let c = Catalog::load(
        &cli.data_dir
            .unwrap_or_else(|| PathBuf::from(&config.data_dir)),
    )?;
    match cli.command {
        Command::BuildSite { out } => {
            isitrustyet::static_site::build(c, config, &out).await?;
            println!("{}", out.display());
        }
        Command::DiscoverFeeds { config, out } => println!(
            "{} new review candidates",
            maintenance::discover_feeds(&config, &out).await?
        ),
        Command::Validate => println!("Validated {} published migrations", c.records.len()),
        Command::Stats => println!("{}", serde_json::to_string_pretty(&c.stats())?),
        Command::Export { format } => match format {
            Format::Json => println!("{}", serde_json::to_string_pretty(&exports::json(&c))?),
            Format::Csv => print!("{}", exports::csv(&c)?),
        },
        Command::Stale { as_of, days } => {
            let today = as_of
                .map(|s| date(&s))
                .transpose()?
                .flatten()
                .unwrap_or_else(|| chrono::Utc::now().date_naive());
            let days = days.unwrap_or(config.stale_days);
            anyhow::ensure!(days > 0, "days must be positive");
            for r in &c.records {
                if (today - date(&r.last_verified)?.expect("date")).num_days() >= days {
                    println!("{}\t{}", r.id, r.last_verified);
                }
            }
        }
        Command::Links => {
            let urls = c
                .records
                .iter()
                .flat_map(|r| {
                    r.sources
                        .iter()
                        .map(|s| s.url.clone())
                        .chain(r.repositories.clone())
                })
                .collect::<std::collections::BTreeSet<_>>();
            let mut failures = 0;
            for url in urls {
                match maintenance::fetch(&url).await {
                    Ok(_) => println!("OK\t{url}"),
                    Err(e) => {
                        failures += 1;
                        println!("REVIEW\t{url}\t{e}");
                    }
                }
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            }
            anyhow::ensure!(
                failures == 0,
                "{failures} URLs require review; no records modified"
            );
        }
        Command::Discover { url, title, out } => {
            let data = maintenance::fetch(&url).await?;
            let c = Candidate {
                schema_version: 1,
                title,
                url,
                note: format!(
                    "Source fetched ({} bytes). Claims, dates, scope and AI involvement require human review.",
                    data.len()
                ),
                state: "Needs review".into(),
            };
            println!("{}", maintenance::save_candidate(&c, &out)?.display());
        }
        Command::Import { file, out } => {
            let lead: Candidate = toml::from_str(&std::fs::read_to_string(file)?)?;
            println!("{}", maintenance::save_candidate(&lead, &out)?.display());
        }
        Command::Propose { file, out } => {
            println!("{}", maintenance::propose(&file, &c, &out)?.display())
        }
    }
    Ok(())
}
