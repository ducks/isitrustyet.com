# Architecture and implementation plan

## Boundaries

One Rust package exposes a shared library and two binaries: `observatory` serves
Axum routes and Askama templates; `maintain` handles research and validation. No
database, account system, runtime AI dependency, or background publishing worker.

`model` defines strict, versioned records and evidence; `catalog` loads and validates
TOML into an immutable snapshot, filters it and calculates aggregates; `exports`
produces interoperable formats; `web` owns HTTP and view models; `maintenance`
handles explicit network checks and candidate proposals. Templates escape all
record content. The site never fetches arbitrary source URLs on visitors' behalf.

Published records live in `data/migrations`. Candidate leads and proposed updates
live in `data/candidates`, excluded by the loader. Human review and a Git change
are required to publish. Startup fails closed on invalid or duplicate records.
Restart the service after updating the dataset; a request sees one consistent
snapshot. Configuration is loaded at runtime from TOML and environment overrides.

## Schema

A migration has stable `id` and permanent `slug`, project and organization labels
with canonical organization slugs, original languages, target, industry, scope,
status and AI classification. Dates use ISO calendar dates or the literal
`unknown`; missing numerical metadata uses optional fields, exported as JSON null.
Sources have stable local IDs, primary/secondary type, URL, title and an evidence
note. Outcomes carry an evidence type, context and source references. No aggregate
speedup: unlike workloads cannot be meaningfully averaged. Unknown is not zero.

All descriptive case-study sections and source references are required. Dates of
announcement and completion remain separate. Historical production evidence is
reported as of the source, not a claim of continuous operation today. Verification
date means the source was reviewed, not that its benchmarks were reproduced.

## Phases

1. Foundation, configuration, schema validation and tests.
2. Primary-source research; publish substantiated records only, retain a lead log.
3. Directory, case studies, organization/language profiles, timeline and homepage.
4. Aggregates, public JSON/CSV/feed, metadata and discoverability.
5. Candidate CLI, link/staleness checks and deterministic CI.
6. Browser inspection, operational checks and deployment/contribution docs.

## Decisions and limits

Use an in-memory scan while the curated dataset is small; no search service.
HTMX progressively enhances GET forms; ordinary HTML works without JavaScript.
SSR bar charts include exact counts and text labels. Dark is the initial theme.
HTTP link success is never treated as verification of factual claims. Automated
discovery consumes configured public feeds or supplied candidate files; it cannot
prove migration claims. No LLM integration until its research value is established.
GitHub publication and production deployment are separate, authorized operations.

## GitHub Pages delivery (requested during implementation)

Added a static build boundary that invokes the same router/templates in-process.
It exports verified profiles, data and feed files, rewrites local asset/navigation
paths for project hosting, and refuses to overwrite an existing output directory.
Axum remains a self-hostable runtime. Pages uses a small progressive filter script
on already-rendered records; no frontend framework or server is required. API
filtering is a capability of the Axum mode; Pages exposes the whole JSON snapshot.
The review/publication boundary and aggregate calculations are identical in both.
