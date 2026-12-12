import { connection } from "next/server";
import { getPublishedPosts } from "@/lib/api";
import { absoluteUrl, siteDescription, siteName, siteUrl } from "@/lib/format";
import { escapeXml } from "@/lib/markdown";

export async function GET() {
  await connection();

  const name = siteName();
  const base = siteUrl();
  const description = siteDescription();

  let itemsXml = "";
  try {
    const { posts } = await getPublishedPosts();
    itemsXml = posts
      .map((post) => {
        const link = absoluteUrl(`/posts/${post.slug}`);
        const pubDate = post.published_at
          ? new Date(post.published_at).toUTCString()
          : new Date(post.created_at).toUTCString();
        const summary = escapeXml(post.excerpt || post.subtitle || post.title);
        return `
    <item>
      <title>${escapeXml(post.title)}</title>
      <link>${escapeXml(link)}</link>
      <guid isPermaLink="true">${escapeXml(link)}</guid>
      <pubDate>${pubDate}</pubDate>
      <description>${summary}</description>
      ${post.tags.map((tag) => `<category>${escapeXml(tag)}</category>`).join("\n      ")}
    </item>`;
      })
      .join("");
  } catch {
    itemsXml = "";
  }

  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>${escapeXml(name)}</title>
    <link>${escapeXml(base)}</link>
    <description>${escapeXml(description)}</description>
    <language>en-us</language>
    <lastBuildDate>${new Date().toUTCString()}</lastBuildDate>
    ${itemsXml}
  </channel>
</rss>`;

  return new Response(xml, {
    headers: {
      "Content-Type": "application/rss+xml; charset=utf-8",
      "Cache-Control": "public, s-maxage=300, stale-while-revalidate=600",
    },
  });
}
