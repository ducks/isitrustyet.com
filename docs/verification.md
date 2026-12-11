# Initial verification — December 11, 2026

## Passed locally

- `make check`: rustfmt, Clippy with warnings denied, 25 Rust tests, 2 Python release
  safeguard tests, and validation of all 20 published TOML records.
- The same deterministic gate inside the locked Nix shell (Rust 1.99.1); the host
  Rust 1.94.1 gate also passed.
- `make browser`: all 20 profile pages, HTTP routes, HTMX same-document filtering,
  bookmarked filters, history, dark/light persistence, desktop/mobile overflow,
  query escaping, and no-JavaScript GET form behavior.
- `make static-browser`: project-path export and asset/navigation links, static
  filters, history, agent-only timeline, JSON downloads, mobile and no-JS reading.
- Desktop dark and mobile screenshots inspected. Light and profile captures are
  available under artifacts/screenshots; not a pixel-diff test suite.
- `maintain links`: 28 distinct source/repository URLs returned successful responses.
  This does not independently reproduce or prove the sources' claims.
- Live configured-feed discovery produced one unpublished lead in an isolated
  `/tmp` directory. No verified records were changed.
- `make release`: full gate, optimized builds, both browser suites, metadata checks,
  local archive, SHA-256 checksum and archive-content check.
- Docker build completed; hardened read-only runtime health/data smoke test passed.

## Limits

- No independent reproduction of migration benchmarks. AI classifications and
  measurements remain explicitly sourced publisher reports.
- Five research leads are withheld pending deeper source review; see research.md.
- No tests on aarch64 or non-Linux hosts yet.
- No comprehensive assistive-technology audit; semantic landmarks, labels,
  keyboard focus, contrast palette, no-JS behavior and responsive layouts were
  reviewed. No claim of WCAG certification.
- Container base image tags are versioned but not digest-pinned.
- Release archive was prepared before the initial Git commit and is marked dirty /
  uncommitted in its metadata. It is a local test artifact, not a published release.
- GitHub controls static-host security headers. Axum applies CSP, nosniff and
  referrer policy; Pages cannot reproduce these response headers through source files.

CI repeats the relevant checks before Pages publication. Live deployment evidence
belongs in deployment.md once the workflow and custom-domain HTTPS checks complete.

## Dataset expansion — December 11, 2026

- `make check`: 25 Rust tests, two release guard tests, strict validation of 28 records.
- `make browser`: all 28 profiles, HTMX/history, no-JS forms, themes and mobile checks passed.
- `make static-browser`: Pages export, filters, history, internal links and downloads passed.
- `maintain links`: all 39 distinct source URLs returned success. This verifies reachability, not claims.
- Primary-source review details and exclusions are recorded in `docs/research.md`.
