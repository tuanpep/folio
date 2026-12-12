# Folio

A writing desk and a public blog. The site is a Next.js app styled with Mantine. The API is Rust (Axum, Tokio, SQLite). Grok Bot publishes through a bearer-token REST API at `/api/bot/*`.

## Layout

```
frontend/   Next.js App Router, TypeScript, Mantine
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

Optional `ADMIN_TOKEN` (and the matching `NEXT_PUBLIC_ADMIN_TOKEN`) requires `Authorization: Bearer …` on `/api/admin`. Leave both unset for local use. In production, Caddy also puts `/admin` and `/api/admin` behind HTTP basic auth. `/api/bot/*` is not behind that basic auth; it checks `BOT_API_TOKEN` itself.

## Bot API

Set `BOT_API_TOKEN` in `backend/.env` (the deploy Compose file loads it from `env_file: .env`). Every `/api/bot/*` route requires:

```
Authorization: Bearer <BOT_API_TOKEN>
```

The token is compared in constant time. A missing or wrong token is `401`. If `BOT_API_TOKEN` is unset or empty, the routes return `503`.

| Method | Path | Purpose |
| --- | --- | --- |
| `GET` | `/api/bot/posts` | List posts. Optional `status` (`draft`, `published`, `scheduled`), `tag`, `limit` (1–100, default 50), `offset`. |
| `GET` | `/api/bot/posts/:id` | One post, by id or slug. |
| `POST` | `/api/bot/posts` | Create a post. |
| `PATCH` | `/api/bot/posts/:id` | Update fields, publish, unpublish, or regenerate the cover. |
| `DELETE` | `/api/bot/posts/:id` | Delete a post. |
| `POST` | `/api/bot/media` | Multipart image upload (`file`). Returns the public path and metadata. |
| `POST` | `/api/bot/covers` | Draw a 1200×630 PNG from a title and return its URL. |

Create body:

```json
{
  "title": "Shipping a Rust API",
  "slug": "shipping-a-rust-api",
  "subtitle": "Optional",
  "excerpt": "Optional",
  "body_markdown": "Optional markdown",
  "tags": ["Rust"],
  "status": "draft",
  "cover_image_url": "/media/existing.png",
  "auto_cover": true,
  "theme": "ink"
}
```

`title` is required. `status` is `"draft"` (default) or `"published"`. `auto_cover: true` draws a 1200×630 PNG and stores it on the post. `theme` is `ink`, `ocean`, `ember`, `forest`, or `dusk`. On `PATCH`, `status` publishes or unpublishes, and `auto_cover: true` draws a new cover from the current title, subtitle, and tags.

```bash
export BOT_API_TOKEN=replace-me
export API=http://127.0.0.1:8080

curl -sS -H "Authorization: Bearer $BOT_API_TOKEN" "$API/api/bot/posts?status=draft&limit=20"

curl -sS -X POST "$API/api/bot/posts" \
  -H "Authorization: Bearer $BOT_API_TOKEN" \
  -H 'content-type: application/json' \
  -d '{"title":"Hello from the bot","body_markdown":"A short note.","tags":["Notes"],"status":"published","auto_cover":true}'

curl -sS -X POST "$API/api/bot/covers" \
  -H "Authorization: Bearer $BOT_API_TOKEN" \
  -H 'content-type: application/json' \
  -d '{"title":"Hello from the bot","subtitle":"A card","tags":["Notes"],"theme":"ocean"}'

curl -sS -X POST "$API/api/bot/media" \
  -H "Authorization: Bearer $BOT_API_TOKEN" \
  -F 'file=@cover.png;type=image/png'
```

`url` is the site path (`/media/….png`). `public_url` prefixes `PUBLIC_BASE_URL`. Store `url` in `cover_image_url` so the blog can render it.

Public routes stay open: `GET /api/health`, `GET /health`, `GET /api/posts`, `GET /api/posts/:slug`, `GET /api/tags`, `GET /media/*`.

## Covers

Every new note from the desk gets a 1200×630 cover even when you never upload a file. Themes: `ink`, `ocean`, `ember`, `forest`, `dusk`. The bot only draws one when `auto_cover` is true, or when you call `POST /api/bot/covers`.

## CI/CD

- **CI** (`.github/workflows/ci.yml`) runs on every pull request and push to `main`: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, then `npm ci`, `typecheck`, `lint`, `build`. The aggregate **CI OK** job is the required status check on `main`.
- **Deploy** (`.github/workflows/deploy.yml`) runs after CI passes on `main` (or manually from the Actions tab). GitHub Actions builds the backend and frontend images and pushes them to GHCR (`ghcr.io/tuanpep/folio-backend`, `ghcr.io/tuanpep/folio-frontend`, tagged `latest` and the commit SHA). The VPS only receives `docker-compose.yml` and the `Caddyfile`, pulls the images, and restarts with `docker compose up -d --wait`; the job then health-checks `/api/health` and `/`. Nothing compiles on the VPS. Runs are serialized in the `production-vps` concurrency group and never cancelled.
- **Dependabot** opens weekly updates for cargo, npm, GitHub Actions and Docker.
- `deploy/` holds the production Compose file, Caddyfile and Dockerfiles. Secrets (`.env`, including `BOT_API_TOKEN`, and the Caddy basic-auth file) live only on the server.

Setup details: [docs/CICD.md](docs/CICD.md).

## Checks

```bash
cd backend && cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked
cd frontend && npm ci && npm run typecheck && npm run lint && npm run build
# with the API already running:
./scripts/smoke.sh
```

Cover cards use the DejaVu fonts under the Bitstream Vera license. See `backend/assets/fonts/LICENSE-DejaVu.txt`.
