# Contributing migration records

Submit a pull request or use the migration/correction issue templates. Include a
primary source and explain exactly what it supports. Research leads belong in
`data/candidates`, not the published directory. No scraping or model output alone
is sufficient evidence of a migration.

1. Look for an existing project/migration; one organization can have many records.
2. Read `docs/schema.md` and the public methodology in `templates/methodology.html`.
3. Copy `docs/migration-example.toml` and replace every synthetic field. Keep dates
   unknown unless substantiated. Use the exact vocabularies. Source each outcome
   and every non-Unknown AI classification. Distinguish a project's source language
   from the language it parses, compiles or serves.
4. Include concise original summaries, not copied articles. State measurement
   context. Do not infer “traditional” from a date or “agent-assisted” from a
   company name. Preserve unfavorable results and incomplete verification.
5. Run `make check`. Inspect profiles and exports. A reviewer checks source content,
   classifications, duplicate identity, timeline and metric context before merging.

For corrections, include record ID, disputed text, proposed replacement and evidence.
Do not rename permanent IDs/slugs to edit titles. A factual correction belongs in
Git history with a new verification date after review, not a silent automated edit.
If two records describe different attempts in one project, make the relationship
clear in their narratives. Withdraw unsubstantiated records rather than retain an
unsupported claim to meet a coverage target.

No contributor credentials, personal data or paid API access are needed. Never
commit secrets. Automated discovery and future model providers must use the same
review queue; they do not get a publication bypass.
