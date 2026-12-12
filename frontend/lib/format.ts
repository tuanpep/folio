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

export function siteUrl(): string {
  return process.env.NEXT_PUBLIC_SITE_URL ?? "http://localhost:3000";
}

export function siteName(): string {
  return process.env.NEXT_PUBLIC_SITE_NAME ?? "Folio";
}

export function slugify(value: string): string {
  const slug = value
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return slug || "post";
}

export function canonicalUrl(slug: string): string {
  return `${siteUrl().replace(/\/$/, "")}/posts/${slug}`;
}
