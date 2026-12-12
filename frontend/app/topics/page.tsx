import { Text } from "@mantine/core";
import type { Metadata } from "next";
import { connection } from "next/server";
import { NextLink } from "@/components/NextLink";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";
import { ApiError, getPublishedPosts, getTags } from "@/lib/api";
import type { Post, TagCount } from "@/lib/types";

export const metadata: Metadata = {
  title: "Topics",
  description: "Browse Folio stories by topic.",
};

export default async function TopicsPage() {
  await connection();

  let tags: TagCount[] = [];
  let posts: Post[] = [];
  let offline = false;

  try {
    const [tagResult, postResult] = await Promise.all([getTags(), getPublishedPosts()]);
    tags = [...tagResult.tags].sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
    posts = postResult.posts;
  } catch (error) {
    offline = !(error instanceof ApiError && error.status === 404);
  }

  return (
    <div className="folio-shell">
      <SiteHeader />
      <main style={{ flex: 1, width: "min(100%, 728px)", margin: "0 auto", padding: "48px 24px 80px" }}>
        <Text size="sm" c="dimmed" mb={8}>
          Explore topics
        </Text>
        <h1 className="folio-article__title" style={{ fontSize: "2.4rem" }}>
          Topics
        </h1>
        <Text mt="md" c="dimmed" maw={520}>
          Follow a subject to reshape the home feed. Counts reflect published stories only.
        </Text>

        {offline ? (
          <Text mt="xl" c="dimmed">
            Could not reach the writing API.
          </Text>
        ) : tags.length === 0 ? (
          <Text mt="xl" c="dimmed">
            No topics yet.
          </Text>
        ) : (
          <div style={{ marginTop: 36, display: "flex", flexDirection: "column" }}>
            {tags.map((tag) => {
              const sample = posts.find((post) =>
                post.tags.some((name) => name.toLowerCase() === tag.name.toLowerCase()),
              );
              return (
                <NextLink
                  key={tag.name}
                  href={`/?tag=${encodeURIComponent(tag.name)}`}
                  underline="never"
                  c="inherit"
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    gap: 24,
                    padding: "22px 0",
                    borderBottom: "1px solid var(--folio-border)",
                  }}
                >
                  <div>
                    <Text fw={700} style={{ fontFamily: "var(--folio-read)", fontSize: "1.25rem" }}>
                      {tag.name}
                    </Text>
                    {sample ? (
                      <Text size="sm" c="dimmed" mt={4} lineClamp={1}>
                        {sample.title}
                      </Text>
                    ) : null}
                  </div>
                  <Text size="sm" c="dimmed" style={{ whiteSpace: "nowrap" }}>
                    {tag.count} {tag.count === 1 ? "story" : "stories"}
                  </Text>
                </NextLink>
              );
            })}
          </div>
        )}
      </main>
      <SiteFooter />
    </div>
  );
}
