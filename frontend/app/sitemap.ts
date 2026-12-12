import type { MetadataRoute } from "next";
import { getPublishedPosts } from "@/lib/api";
import { siteUrl } from "@/lib/format";

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const site = siteUrl();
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
