# Folio frontend

Next.js App Router site for the public blog and the publishing desk, styled with Mantine. Setup and API details live in the repository [README](../README.md).

```bash
npm ci
npm run dev
```

The dev server proxies `/api` and `/media` to the Rust API at `BACKEND_URL` (default `http://127.0.0.1:8080`).

Public routes include `/`, `/posts/[slug]`, `/topics`, `/rss.xml`, `sitemap.xml`, and `robots.txt`. The desk lives at `/admin`.
