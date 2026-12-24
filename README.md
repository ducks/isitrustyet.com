# Is It Rust Yet?

**Resistance is futile. Migration is incremental.**

An open-source observatory of significant Rust migrations and reimplementations.
Engineering outcomes, primary sources, and explicit unknowns — including abandoned
attempts and independent experiments. The curated dataset contains 32
records; it is not a census and does not establish causal effects of AI tooling.

## Run locally

Rust 1.94+ and a C linker are required. The locked Nix environment is preferred:

```sh
nix --extra-experimental-features 'nix-command flakes' develop
make setup
make check
make dev
```

Open http://127.0.0.1:3080. No credentials, database or external runtime services.
The initial dataset is real, sourced data. Tests use synthetic mutations and feed
fixtures; nothing is sent to AI services. Run `make help` for all targets.

## Two deployment modes

- **Axum**: server-rendered Askama pages, URL-based filtering enhanced with locally
  served HTMX; JSON API supports the same filters. `make build` or Docker.
- **GitHub Pages**: `make site` renders the same routes to `artifacts/site`.
  Tiny vanilla JavaScript filters already-rendered records using the exported
  dataset. Without JS, every record and profile remains readable. JSON is a static
  snapshot; server-side API query filtering is unavailable on Pages.

Every page works without a client framework. The site defaults to dark mode and
remembers theme preference locally. No analytics, tracking, external fonts or
runtime CDN requests are included.

## Development and verification

```sh
make format
make check
make build
npm ci --ignore-scripts
npx playwright install chromium
make browser
make site                          # refuses an existing output directory
make static-browser                # isolated export + static-host browser checks
```

`BROWSER_EXECUTABLE=/usr/bin/chromium make browser` uses an installed Chromium.
Browser checks own their test server and stop it afterward. Screenshots are in
`artifacts/screenshots`; this is capture plus behavioral testing, not pixel-diff
regression testing. Review desktop, mobile, dark and light images when changing UI.
Linux x86_64 is the tested baseline; aarch64 Linux is exposed in the flake but is
not claimed as tested. Nix pins Rust 1.99.1; Rust 1.94.1 is also tested locally.

## Configuration

Runtime configuration is `config.toml`, or a file selected by `OBSERVATORY_CONFIG`.
Overrides: `OBSERVATORY_BIND`, `OBSERVATORY_BASE_URL`, `OBSERVATORY_DATA_DIR`,
`OBSERVATORY_STATIC_DIR`, `OBSERVATORY_REPOSITORY_URL`. The canonical base URL may
include a project path for static hosting; the Axum listener routes remain at `/`.
Site name, tagline, attribution and companion URLs are configuration, not code.
Change the data/configuration and restart to load a new immutable catalog snapshot.
Invalid data prevents startup. `RUST_LOG` controls structured JSON logs.

## Research and maintenance

```sh
cargo run --bin maintain -- validate
cargo run --bin maintain -- stats
cargo run --bin maintain -- stale --as-of 2027-06-10 --days 180
cargo run --bin maintain -- links
cargo run --bin maintain -- discover-feeds --config discovery.toml --out artifacts/feed-review
cargo run --bin maintain -- discover https://example.org/source --title 'Research lead'
cargo run --bin maintain -- import docs/candidate-example.toml
cargo run --bin maintain -- propose edited-existing-record.toml
make export
```

Network commands are explicit. Feed discovery checks the Hacker News front page,
Lobsters Rust tag and engineering blogs listed in discovery.toml. It searches
current feed titles and summaries for any configured keyword. Older submissions
may have dropped out of the feeds. The command above stages **unpublished** leads
in artifacts/feed-review for comparison against existing sources and candidates.
Use the import command with a selected file to retain it in data/candidates. Import accepts candidate TOML, never auto-publishes.
`propose` emits before/proposed JSON for an existing stable ID. Neither command
updates `data/migrations`. Link checks use bounded responses/timeouts, validate
public addresses and redirects, and never refresh verification dates. A 403 or
rate limit needs manual review, not automatic record deletion.

See `docs/architecture.md`, `docs/schema.md`, `docs/research.md`,
`docs/deployment.md`, `docs/verification.md`, and `CONTRIBUTING.md`.
The public methodology is also available at `/methodology`.

## Release

`make release` runs the checks, builds and prepares a local archive and checksum.
It does not commit, tag, push or deploy. Cargo.toml owns the CalVer version;
Cargo.lock and CHANGELOG.md must agree. Release metadata records revision and dirty
state. Artifacts refuse overwrites. Authorized `vVERSION` tag pushes run the release
workflow and publish binaries/container; main pushes run the Pages workflow.
Publication failures should be inspected before retrying an already-created release.

## License and ecosystem

MIT for code and original dataset summaries. Linked source material retains its
original rights. HTMX is vendored with its license in `static/vendor/`.

Is It Rust Yet? documents migrations. The companion toolkit
https://github.com/ducks/rewrite-in-rust helps engineers carry them out.

A Moist project: https://getmoist.dev

Community rewrites are collected at `/community` using the existing Independent
reimplementation scope, and remain searchable in the complete directory.
