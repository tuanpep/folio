# Folio CI/CD

- `.github/workflows/ci.yml` — PR + main: backend (fmt, clippy -D warnings, test) and frontend (npm ci, typecheck, lint, build); aggregate "CI OK" check.
- `.github/workflows/deploy.yml` — after CI passes on main (or manual): rsync to /opt/folio, docker compose up -d --build, prune, health check.
- `.github/dependabot.yml` — weekly cargo, npm, github-actions, docker.
- `deploy/` — Compose, Caddyfile, Dockerfiles. Compose build contexts expect `/opt/folio/source/{backend,frontend}`.

## GitHub setup

Environment `production` with secrets: `VPS_HOST`, `VPS_USER` (`deploy`), `VPS_SSH_KEY` (dedicated ed25519 deploy key), `VPS_SSH_KNOWN_HOSTS` (`ssh-keyscan -t ed25519 HOST`). Optional variable `PUBLIC_URL` (defaults to `http://VPS_HOST`).

## Server layout (/opt/folio, owned by the `deploy` user)

Never sent or deleted by the workflow: `.env`, `caddy/auth.caddy`, `data/`, `backups/`, `deploy.log`. Only `source/` is mirrored with `--delete`.
