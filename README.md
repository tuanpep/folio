# Folio

A writing desk for a developer who publishes essays and wants a polished, image-backed post on a Facebook Page without pasting the essay into the composer.

The public site is a Next.js blog. The API is Rust (Axum, Tokio, SQLite). Covers, social copy, and Page delivery all run on the API, including a dry-run mode that needs no Facebook credentials.

## Layout

```
frontend/   Next.js App Router, TypeScript, Tailwind CSS
backend/    Axum, Tokio, SQLite via sqlx (migrations run on startup)
```

SQLite and uploaded images live under `backend/data/`. Nothing else has to be installed.

## Run it locally

Requirements: Node.js 22+, Rust (stable, 1.85 or newer; the backend pins a toolchain in `backend/rust-toolchain.toml`).

```bash
cp backend/.env.example backend/.env
cp frontend/.env.example frontend/.env.local

# terminal 1
cd backend && cargo run

# terminal 2
cd frontend && npm install && npm run dev
```

- Site: http://localhost:3000
- Desk: http://localhost:3000/admin
- API: http://127.0.0.1:8080/api/health

An empty database is seeded with two sample essays. Set `SEED_DEMO=false` to start blank.

The Next server proxies `/api` and `/media` to the Rust process, so the browser stays on one origin. Open Graph images use the same paths.

## Facebook Page

Leave the credentials empty to rehearse the whole workflow. Publish still validates the post, stores the Graph API request, and marks the delivery `dry_run`. The desk shows the payload and a retry button.

To post for real, create a Page access token with `pages_manage_posts`, `pages_read_engagement`, and `pages_show_list`, then set:

```bash
FACEBOOK_PAGE_ID=your-page-id
FACEBOOK_PAGE_ACCESS_TOKEN=your-page-token
```

Restart the API after changing either value. Image posts go to:

`POST https://graph.facebook.com/v21.0/{page_id}/photos`

Text or link posts go to:

`POST https://graph.facebook.com/v21.0/{page_id}/feed`

The stored payload redacts `access_token`. A background worker publishes scheduled notes and retries transient Graph errors with exponential backoff. Attempts, external ids, and errors are kept in SQLite.

Optional `ADMIN_TOKEN` (and the matching `NEXT_PUBLIC_ADMIN_TOKEN`) requires `Authorization: Bearer …` on `/api/admin`. Leave both unset for local use.

## AI, and the fallback when it is off

`OPENAI_API_KEY` turns on two hooks. Both keep working with the key unset.

- **Make the output better for post** calls a chat-completions compatible API (`OPENAI_BASE_URL`, `OPENAI_MODEL`) and asks for a hook, short paragraphs, bullets, a takeaway, and hashtags. The canonical essay URL is appended. If the key is missing or the reply is unusable, a deterministic formatter builds the same shape from the title, subtitle, lists, and headings.
- **Try AI image** calls an images API (`OPENAI_IMAGE_MODEL`). The result is cropped to 1200×630 and the title is drawn on top. If the key is missing or the provider errors, the built-in cover generator draws the card instead.

Every new note gets a 1200×630 cover even when you never upload a file. Themes: `ink`, `ocean`, `ember`, `forest`, `dusk`.

## Adding another network

`SocialPublisher` in `backend/src/publisher` is the extension point for X, LinkedIn, or Threads. Implement the trait, register the publisher in `PublisherSet::from_config`, and the existing queue, retries, and delivery log pick it up. The admin API already stores a `platform` on each delivery.

## CI/CD

- **CI** (`.github/workflows/ci.yml`) runs on every pull request and push to `main`: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, then `npm ci`, `typecheck`, `lint`, `build`. The aggregate **CI OK** job is the required status check on `main`.
- **Deploy** (`.github/workflows/deploy.yml`) runs after CI passes on `main` (or manually from the Actions tab). GitHub Actions builds the backend and frontend images and pushes them to GHCR (`ghcr.io/tuanpep/folio-backend`, `ghcr.io/tuanpep/folio-frontend`, tagged `latest` and the commit SHA). The VPS only receives `docker-compose.yml` and the `Caddyfile`, pulls the images, and restarts with `docker compose up -d --wait`; the job then health-checks `/api/health` and `/`. Nothing compiles on the VPS. Runs are serialized in the `production-vps` concurrency group and never cancelled.
- **Dependabot** opens weekly updates for cargo, npm, GitHub Actions and Docker.
- `deploy/` holds the production Compose file, Caddyfile and Dockerfiles. Secrets (`.env`, the Caddy basic-auth file) live only on the server.

Setup details: [docs/CICD.md](docs/CICD.md).

## Checks

```bash
cd backend && cargo test && cargo build
cd frontend && npm run typecheck && npm run lint && npm run build
# with the API already running, and no Facebook credentials set:
./scripts/smoke.sh
```

Cover cards use the DejaVu fonts under the Bitstream Vera license. See `backend/assets/fonts/LICENSE-DejaVu.txt`.
