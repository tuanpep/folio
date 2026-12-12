import type { MetadataRoute } from "next";
import { getPublishedPosts } from "@/lib/api";

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const site = (process.env.NEXT_PUBLIC_SITE_URL ?? "http://localhost:3000").replace(/\/$/, "");
  const entries: MetadataRoute.Sitemap = [
    { url: site, changeFrequency: "daily", priority: 1 },
  ];
  try {
    const { posts } = await getPublishedPosts();
    for (const post of posts) {
      entries.push({
        url: `${site}/posts/${post.slug}`,
        lastModified: post.updated_at,
        changeFrequency: "weekly",
        priority: 0.8,
      });
    }
  } catch {
    return entries;
  }
  return entries;
}
