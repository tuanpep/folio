# Folio frontend

Next.js App Router site for the public blog and the writing desk. The UI is Mantine (`@mantine/core`, `@mantine/hooks`, `@mantine/notifications`). Setup and the bot API are documented in the repository [README](../README.md).

```bash
npm install
npm run dev
```

The dev server proxies `/api` and `/media` to the Rust API at `BACKEND_URL` (default `http://127.0.0.1:8080`).
