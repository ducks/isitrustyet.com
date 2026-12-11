# Project workflow

Read README.md, docs/architecture.md and docs/schema.md. Keep model/catalog,
rendering, exports and research intake separate. Published data must have primary
evidence; candidates never enter the public loader. Do not infer AI involvement.
Use `make check`, `make browser` and `make static-browser` for relevant changes.
Run tests with synthetic fixtures; never contact sources during deterministic tests.
Configuration belongs in TOML/environment, not deployment-specific code.
Do not edit vendored libraries or generated artifacts by hand. Keep stable slugs.
Work on feature branches. Publication requires user authorization; `make release`
only prepares local files. No credentials belong in this repository.
