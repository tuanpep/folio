# Folio CI/CD

- `.github/workflows/ci.yml` — PR + main: backend (fmt, clippy -D warnings, test) and frontend (npm ci, typecheck, lint, build); aggregate "CI OK" check.
- `.github/workflows/deploy.yml`: after CI passes on main (or manual), build images on Actions and push to GHCR (`:latest` + `:<sha>`, gha layer cache), copy `docker-compose.yml` + `Caddyfile` to the VPS, `docker compose pull && up -d --wait`, `docker image prune -af`, health check. Rollback: run Deploy for an older commit, or on the VPS `FOLIO_TAG=<sha> docker compose up -d`.
- `.github/dependabot.yml` — weekly cargo, npm, github-actions, docker.
- `deploy/`: Compose (GHCR images, memory limits sized for a 2 vCPU / 3.8 GB VPS), Caddyfile, Dockerfiles (built only on GitHub Actions).

## GitHub setup

Environment `production` with secrets: `VPS_HOST`, `VPS_USER` (`deploy`), `VPS_SSH_KEY` (dedicated ed25519 deploy key), `VPS_SSH_KNOWN_HOSTS` (`ssh-keyscan -t ed25519 HOST`). Optional variable `PUBLIC_URL` (defaults to `http://VPS_HOST`).

## Server layout (/opt/folio, owned by the `deploy` user)

Never sent or deleted by the workflow: `.env` (including `BOT_API_TOKEN`), `caddy/auth.caddy`, `data/`, `backups/`, `deploy.log`. Only `docker-compose.yml` and `Caddyfile` are copied. `/api/bot/*` is proxied without Caddy basic auth; the API checks the bearer token. `/admin` and `/api/admin` stay behind basic auth.
