# Research ledger

Reviewed December 10–11, 2026. Published entries are concise original summaries
of primary sources, not benchmark reproductions. `last_verified` records the
initial source inspection; a historical `status_as_of` is deliberately visible.
Do not read this starting sample as a current inventory of every company's stack.
No record was added to satisfy a numerical target.

## Published leads

| Lead | Record(s) | Important qualification |
|---|---|---|
| Shopify | YJIT; Storefront Renderer | Distinct projects. YJIT source is a 2022 porting account; storefront source explicitly describes agents. |
| GitHub | Blackbird | Successor architecture, not a line translation. Source is a 2023 beta snapshot. Original languages left unknown. |
| Microsoft | SymCrypt | Ongoing rewrite with formal verification; do not equate this with rewriting all Windows or with the FFI wrapper crate. |
| Meta / WhatsApp | wamedia | One organization record, one bounded media-library replacement, not two company-wide migrations. |
| Anthropic | C compiler experiment | Independent clean-room experiment, not adoption by GCC. C is input language; original implementation language is unknown. |
| Bun | Rust port | July 2026 merged-port snapshot; JavaScriptCore is outside the stated rewrite scope. |
| OpenAI | Codex native CLI | May 2025 announcement snapshot; coding-agent software is not automatically agent-built. |
| Cloudflare | Pingora | NGINX successor for a particular service; architecture contributed to reported savings. |
| Discord | Read States | Entire named service, not the Discord application. No AI inference from age. |
| Vercel | Turborepo | Incremental port; announcement and completion retrospective are different dates. Exact completion day unknown. |
| Confluent | First attempt; revised client | The first translation was discarded after a few weeks, not after the entire three-month feasibility study. Later Rust client reached GA. |
| Ladybird | LibJS pipeline | Explicit human-directed agents; no claim that the full browser is Rust. |
| pnpm | pnpm 12 | Stable release; distinguish default npm tag and compatibility exceptions. |
| GitButler | Grit | Independent implementation. Body reports 99.3% tests, despite a broader headline. No legal conclusion about license compatibility. |
| Vite | Rolldown integration | Component replacement, not a full Rust rewrite of Vite. |
| Grab | Counter Service | Reported infrastructure cost reduction, not a universal Rust performance ratio. |
| mold | Rust rewrite | Maintainer discussion establishes rationale and platform regressions. AI attribution remains unknown here. |
| Statsig | Server Core | Shared multi-language SDK core; headline speedup remains a claim with limited benchmark context. |

Each published TOML contains its primary URLs and evidence notes. Source availability
was separately checked with `maintain links`; successful HTTP responses do not
increase evidence confidence or reset verification dates.

## Investigated but not yet published

These are follow-up leads, not negative findings. They remain outside public counts.

| Lead | Primary / discovery pointer | What still needs review |
|---|---|---|
| Google (further projects) | https://bughunters.google.com/blog/scaling-memory-safety | libgav1 is now included. giflib primary article could not be read; Zircon remains a follow-up requiring a separate scope/status review. General adoption statistics are insufficient. |
| AWS | https://aws.amazon.com/blogs/aws/twenty-years-of-amazon-s3-and-building-whats-next/ | S3 retrospective located; map specific replacements, original stack and verification to first-class records. |
| Yarn | https://v6.yarnpkg.com/blog/2026-01-28-yarn-6-preview.html | Preview lead located, but primary page could not be retrieved by research browser. Do not publish a mirror as primary evidence. |
| Agoda | https://medium.com/agoda-engineering/why-we-bet-on-rust-to-supercharge-feature-store-at-agoda-ed4a70d2efb7 | Official engineering publication located; full source/measurement review still needed. |

## Follow-up priorities

- Refresh older snapshot statuses using explicit later releases or maintainer reports.
- Add further failed/reverted projects; the initial sample remains strongly biased
  toward publicly reported successes. Do not manufacture failures to balance it.
- Gather controlled, reproducible economic comparisons. Current counts and
  publisher claims cannot establish that agents caused lower migration cost.
- Record dated completion milestones only where source evidence supports exact days.
- Review source updates without overwriting permanent record identity.

An index used for discovery was https://halyph.github.io/blog/2026/2026-11-28-big-rust-rewrites/ .
It is not a substitute for the primary evidence in the published files.

## Expansion review — December 11, 2026

Added eight records. The catalog now contains 28 migrations: 13 confirmed
agent-assisted, one confirmed AI-assisted, and 14 with unknown AI involvement.
Nine have production evidence as of their individual source dates. These are
coverage counts, not estimates of worldwide adoption or present deployment share.

| Record | Review decision |
|---|---|
| `anthropic-messages-api` | Production request path, not model inference; metrics remain publisher reports. |
| `github-copilot-runtime` | Incremental runtime port; exact completion milestone supported, UI excluded. |
| `openai-habitat` | Production but partial traffic cutover; correctness methodology undisclosed. |
| `arxiv-latexml` | Ongoing port with a substantial handwritten foundation; Perl still recommended at source date. |
| `tsz-typescript` | Independent experiment; AI assistance confirmed, stronger agent attribution withheld. |
| `proton-mail-mobile-core` | Shared business logic, native UI retained; old implementation languages left unknown. |
| `kov-curl` | Independent experiment; compatibility exceptions and upstream maintenance concerns retained. |
| `google-libgav1` | Experimental classification because the source does not establish a production rollout. |

Every new record cites inspected primary evidence. Mutable README sources for
tsz and kov/curl are pinned to exact Git revisions and were read through GitHub's
contents API. No third-party project code was run, and benchmark/test claims were
not reproduced. Unknown announcement dates were not replaced with repository
creation dates; retrospective publication dates do not claim first disclosure.

Additional discovery index: https://github.com/kevincouton/awesome-rust-migrations .
Its summaries were treated only as leads and not copied into records. Further
leads include pgrust, independent formatter ports, and additional Google work;
these remain outside the counts pending primary-source review. Existing AWS,
Yarn and Agoda leads remain unresolved. This pass expands coverage rather than
refreshing the status of every historical record.

## Community rewrites — December 14, 2026

Added RSCode and discourse-rs after reviewing their public READMEs and the
Discourse port's roadmap. Both are independent reimplementations, attributed to
their own maintainers. RSCode explicitly documents agent development; discourse-rs
remains AI Unknown. Both use In progress to preserve documented remaining work.
Source links track main; exact announcement/completion dates remain unknown.
No benchmarks were reproduced or adopted. The Community rewrites section includes
all records with Independent reimplementation scope; it is not an endorsement.

## Popular rewrite discovery — December 14, 2026

A targeted web scan checked eight public GitHub repositories against the local
catalog; none was already listed. Rounded stars below are a discovery snapshot,
not quality scores or a comprehensive ranking. Leads are saved in data/candidates
and excluded from the public loader pending full source review.

| Project | Approx. stars | Proposed scope | Primary source |
|---|---:|---|---|
| uutils/coreutils | 24.5k | Independent reimplementation | https://github.com/uutils/coreutils |
| sudo-rs | 4.5k | Independent reimplementation | https://github.com/trifectatechfoundation/sudo-rs |
| RustPython | 22.5k | Independent reimplementation | https://github.com/RustPython/RustPython |
| gitoxide | 12.2k | Independent reimplementation | https://github.com/GitoxideLabs/gitoxide |
| uv | 93.3k | Successor implementation | https://github.com/astral-sh/uv |
| Ruff | 52.0k | Successor implementation | https://github.com/astral-sh/ruff |
| fish shell | 34.7k | Incremental migration | https://github.com/fish-shell/fish-shell |
| SWC | 34.2k | Needs scope review | https://github.com/swc-project/swc |

Prioritize coreutils, sudo-rs, RustPython and gitoxide for Community rewrites.
Fish belongs in the upstream migration catalog (https://fishshell.com/blog/rustport/).
uv and Ruff need successor-implementation treatment; SWC needs a more specific
replacement case. Leave AI involvement unknown until explicitly documented.

## Source check — December 20, 2026

The configured GitButler feed matched only the existing Grit source. A separate
search yielded five unpublished candidates in data/candidates/scan-2026-12-20-*.toml.
Wasmer and Jason McAffee describe backend rewrites. The GPS ingestion team kept
Node.js after testing Rust. Yarn's January preview article was accessible this
time, and https://yarnpkg.com/concepts/yarn-6 describes release candidate status.

### Freefall and related desktop agents

https://github.com/FelixJiashengFu/freefall-windows explicitly credits the macOS
agent at https://github.com/walidboulanouar/freefall. The candidate covers the
native Rust Windows client. Python components remain. Check shared history with
https://github.com/BenjaminHornung/freefall-windows before counting another port.

These Rust projects describe themselves as Skydive alternatives. Keep them as
discovery pointers pending evidence of a specific reimplementation.

- DeskDive for Linux, Windows and macOS — https://github.com/lymvista/DeskDive
- OpenDive for Windows and macOS — https://github.com/sourabhsinha396/opendive
- open-skydive for macOS with experimental Linux support — https://github.com/Rikinshah787/open-skydive

The similarly named https://github.com/colonelpanic8/freefall describes an
unofficial Skydive client using Rust and Kotlin. Confirm lineage separately.
Platform coverage comes from project documentation. No apps were run.
