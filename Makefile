.DEFAULT_GOAL := help
.PHONY: help setup format lint test check build dev validate links stale stats export clean release-check release browser screenshots
help:
	@printf '%s\n' 'setup          Check development tools' 'dev            Run at http://127.0.0.1:3080' 'format         Format Rust' 'lint           Formatting and Clippy checks' 'test           Offline deterministic tests' 'check          Lint, test and dataset validation' 'build          Build release binaries' 'validate       Validate published records and duplicates' 'links          Network source URL check (no data edits)' 'stale          List records due for review' 'stats          Dataset statistics' 'export         Write JSON/CSV to artifacts/' 'browser        Browser behavior checks and screenshots' 'screenshots    Alias for browser' 'clean          Remove owned build outputs' 'release-check  Full local release gate' 'release        Prepare local archive; no tag/push/deploy'
setup:
	@command -v cargo >/dev/null
	@command -v rustc >/dev/null
	@command -v python3 >/dev/null
	@cargo --version
format:
	cargo fmt --all
lint:
	cargo fmt --all --check
	cargo clippy --locked --all-targets -- -D warnings
test:
	cargo test --locked
	python3 -m unittest discover -s scripts -p 'test_*.py'
check: lint test validate
build:
	cargo build --locked --release
dev:
	cargo run --locked --bin observatory
validate:
	cargo run --locked --bin maintain -- validate
links:
	cargo run --locked --bin maintain -- links
stale:
	cargo run --locked --bin maintain -- stale
stats:
	cargo run --locked --bin maintain -- stats
export:
	mkdir -p artifacts
	cargo run --locked --bin maintain -- export json > artifacts/migrations.json
	cargo run --locked --bin maintain -- export csv > artifacts/migrations.csv
browser:
	cargo build --locked --bin observatory
	node scripts/browser.mjs
screenshots: browser
clean:
	python3 scripts/clean.py
release-check: check build
	$(MAKE) browser static-browser
	python3 scripts/release.py --check
release: release-check
	python3 scripts/release.py

.PHONY: site
site:
	cargo run --locked --bin maintain -- build-site
.PHONY: static-browser
static-browser:
	cargo build --locked --bin maintain
	node scripts/static-browser.mjs
