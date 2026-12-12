export function formatDate(iso: string | null | undefined): string {
  if (!iso) return "Unscheduled";
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return new Intl.DateTimeFormat("en-US", {
    month: "short",
    day: "numeric",
    year: "numeric",
    timeZone: "UTC",
  }).format(date);
}

export function readingLabel(minutes: number): string {
  return `${Math.max(1, minutes)} min read`;
}

function envOr(value: string | undefined, fallback: string): string {
  const trimmed = value?.trim();
  return trimmed ? trimmed : fallback;
}

export function siteUrl(): string {
  return envOr(process.env.NEXT_PUBLIC_SITE_URL, "http://localhost:3000").replace(/\/$/, "");
}

export function siteName(): string {
  return envOr(process.env.NEXT_PUBLIC_SITE_NAME, "Folio");
}

export function siteDescription(): string {
  return "Essays and digests from a developer writing desk.";
}

export function absoluteUrl(path: string): string {
  const base = siteUrl();
  if (!path) return base;
  if (path.startsWith("http://") || path.startsWith("https://")) return path;
  return `${base}${path.startsWith("/") ? path : `/${path}`}`;
}
