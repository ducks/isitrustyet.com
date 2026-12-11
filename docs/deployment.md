# Deployment

## GitHub Pages (primary site)

The `pages.yml` workflow validates data and code, runs browser checks, builds static
HTML from the same Axum/Askama routes and uploads the output with GitHub's Pages
actions. Deployments run after successful builds on main. There is no server or
runtime API key on Pages. Main updates regenerate the full consistent snapshot.

Pages settings must use **GitHub Actions** as the build source. The action supplies
`OBSERVATORY_BASE_URL`; this supports both a custom domain and a project URL such
as `https://ducks.github.io/isitrustyet.com`. Do not hardcode root-domain asset paths
into a static export. `static-browser` tests a project path specifically.

Set the custom domain in the repository's Pages settings before pointing DNS to
GitHub. Follow GitHub's current documented apex A/AAAA and www CNAME records;
verify DNS and enable Enforce HTTPS once certificate issuance completes. Never
replace unrelated mail/TXT records. The domain is administered separately from Git.
No domain credentials or registrar purchase records belong in this repository.

Static directory filtering needs JavaScript; otherwise all records remain visible.
The JSON endpoint `/api/v1/migrations.json` returns the whole snapshot on Pages,
and URL queries do not change it. Atom, sitemap, robots, JSON and CSV are generated
files. GitHub controls response headers; the Axum CSP is not configurable via a
Pages `_headers` file. There is no secret-dependent frontend behavior.

Local static build (destination must not exist):

```sh
OBSERVATORY_BASE_URL=https://isitrustyet.com make site
python3 -m http.server 8080 --directory artifacts/site
```

Use a temporary base URL if testing canonical URLs locally. `make static-browser`
creates and cleans its own isolated export. `make clean` removes only target and
artifacts and refuses symlink roots.

## Self-hosted Axum

```sh
make build
OBSERVATORY_BIND=127.0.0.1:3080 ./target/release/observatory
```

Run from a directory containing config/data/static, or set their paths explicitly.
Put a TLS reverse proxy in front; set BASE_URL to the public HTTPS origin. Run as
an unprivileged user with read-only access to the snapshot. GET `/healthz` is ready
only after schema validation and catalog loading succeed. SIGINT/SIGTERM shut down
gracefully. Logs are structured JSON on stdout and contain no authentication data.
Do not expose arbitrary file directories or the research CLI as web endpoints.

## Docker

```sh
docker build -t isitrustyet:local .
docker run --rm --read-only --cap-drop ALL --security-opt no-new-privileges \
  -p 127.0.0.1:3080:3080 \
  -e OBSERVATORY_BASE_URL=https://isitrustyet.com isitrustyet:local
```

No persistent volumes are required. To update data without rebuilding, mount a
reviewed `data/migrations` directory read-only and restart. Rebuilding gives a
single versioned application/data artifact. Images use versioned Debian/Rust tags;
these tags are not digest-pinned. Cargo and Nix inputs are locked. Container
publication happens only on authorized release tags, not ordinary PRs.

## Rollback and operations

For Pages, rerun a known-good deployment or revert the bad commit and let CI rebuild.
For self-hosting, restore the previous immutable image or binary/data snapshot.
There are no database migrations. Validate restored data before restart. Run the
scheduled link/staleness report weekly. Treat network failures as review signals.
The scheduled workflow does not edit records or open unsolicited issues.

`make release` archives binaries, config, verified data, assets and docs with a
SHA-256 checksum and revision/dirty metadata. It never changes remote state. Do not
reuse a published tag; inspect partial release failures before retrying publication.

## Deployment configuration for this instance

Repository: https://github.com/ducks/isitrustyet.com

Pages uses GitHub Actions and custom domain `isitrustyet.com`. Repository variable
`SITE_BASE_URL=https://isitrustyet.com` fixes canonical URLs to HTTPS while DNS and
certificate provisioning settle. Removing that variable uses configure-pages'
automatically discovered base URL. The DNS zone contains GitHub's four apex A and
four apex AAAA records, plus `www CNAME ducks.github.io`. No mail records were changed.
