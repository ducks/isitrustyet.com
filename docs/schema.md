# Migration schema v1

`src/model.rs` is the strict serde schema. Unknown fields are errors. Every record
is one TOML file; nested arrays use `[[sources]]` and `[[outcomes]]`. See the
synthetic example next to this document. Published data is loaded from only the
configured directory's regular `.toml` files, not subdirectories.

| Field | Meaning and representation |
|---|---|
| schema_version | Integer 1 |
| id, slug | Stable lowercase ASCII kebab identifiers; globally unique |
| project | Named project or migration attempt, not just the company |
| organization, organization_slug | Display name and stable aggregation key |
| industry | Curated industry label |
| description | Short original summary |
| original_languages | Nonempty language list; `["Unknown"]` permitted |
| original_stack | Actual replaced implementation/technology context |
| target_language | Must be Rust |
| scope | Complete rewrite, Component replacement, Incremental migration, Successor implementation, Independent reimplementation, Research experiment |
| status | Announced, In progress, Experimental, Merged, Production, Completed, Abandoned, Reverted, Unknown |
| status_as_of | Required date of supporting status evidence |
| announced, started, completed | ISO date or literal `unknown`; announcement can be retrospective disclosure |
| rationale, methodology | Why and how; `Unknown.` if unsupported |
| ai | Confirmed agent-assisted, Confirmed AI-assisted, Confirmed traditional engineering, Reported but unverified, Unknown |
| ai_notes, ai_sources | Qualification and local source IDs; non-Unknown requires references |
| ai_models, ai_tools | Explicitly documented identities; empty means not documented |
| team_size | Optional positive human count, absent when unknown; never agent count |
| duration | Optional source-described duration; not inferred from announcement dates |
| lines_of_code | Optional count; context must explain what was counted; not lines changed |
| compatibility | Requirements, or explicit unknown |
| verification | Curated method list; `["Unknown"]` if unavailable |
| verification_notes | Actual methods and their limits; planned proof is not finished proof |
| challenges, lessons, remaining | Engineering case-study narrative; explicit unknown allowed |
| repositories | Public HTTPS URLs; empty if not documented |
| sources | At least one Primary source; id/title/url/kind/note |
| outcomes | category/description/evidence/context/sources; empty means unrecorded |
| last_verified | Required date a human/assisted review inspected the evidence |
| featured | Editorial boolean, never used to influence computed statistics |

Outcome categories are Performance, Memory, Infrastructure cost, Other. Evidence
values: Reported measurement, Reported claim, Independently reproduced. Every
outcome references existing sources and explains context. Publication review is
required even when validation passes. Validation cannot establish truth.

JSON serializes omitted optional numeric fields and duration as null. TOML has no
null; omit those optional keys. Empty lists mean not recorded, not proven absent.
Unknown dates are separate statistical buckets. No exact date is extrapolated from
“two weeks” or “by release X.” Completion date is unknown unless its exact milestone
is evidenced; Completed status does not imply an exact day is known.

Organization-slug/name mappings must be consistent. Duplicate IDs/slugs and the
same normalized organization/project/scope/announcement tuple fail validation.
Semantically similar records still require human duplicate review. Ordering is
announcement descending, unknown last, slug as tie-breaker.

The API envelope is `{schema_version, coverage, migrations}`. CSV has common fields
and full `record_json` to preserve nested information. Atom uses permanent URLs as
IDs and last_verified as the update timestamp. `/sitemap.xml` contains populated
profiles only. Runtime configuration and research candidates have separate schemas.
