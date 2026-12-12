import { Skeleton, Stack, Text } from "@mantine/core";
import { connection } from "next/server";
import { Suspense } from "react";
import { PostBrowser } from "@/components/PostBrowser";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";
import { ApiError, getPublishedPosts, getTags } from "@/lib/api";
import type { Post, TagCount } from "@/lib/types";

export default function HomePage() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <main style={{ flex: 1 }}>
        <Suspense fallback={<HomeFallback />}>
          <PostIndex />
        </Suspense>
      </main>
      <SiteFooter />
    </div>
  );
}

async function PostIndex() {
  await connection();
  let posts: Post[] = [];
  let tags: TagCount[] = [];
  let offline = false;

  try {
    const [postResult, tagResult] = await Promise.all([getPublishedPosts(), getTags()]);
    posts = postResult.posts;
    tags = tagResult.tags;
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      posts = [];
    } else {
      offline = true;
    }
  }

  if (offline) {
    return (
      <div style={{ width: "min(100%, 728px)", margin: "48px auto", padding: "0 24px" }}>
        <Text c="dimmed">
          The writing API is not running. Start it with <code>cargo run</code> in <code>backend/</code>.
        </Text>
      </div>
    );
  }

  if (posts.length === 0) {
    return (
      <div style={{ width: "min(100%, 728px)", margin: "48px auto", padding: "0 24px" }}>
        <Text c="dimmed">Nothing published yet. Open Write and ship the first story.</Text>
      </div>
    );
  }

  return <PostBrowser posts={posts} tags={tags} />;
}

function HomeFallback() {
  return (
    <div style={{ width: "min(100%, 728px)", margin: "40px auto", padding: "0 24px" }}>
      <Stack gap="lg">
        <Skeleton height={28} width="40%" radius="xl" />
        <Skeleton height={96} radius="sm" />
        <Skeleton height={96} radius="sm" />
        <Skeleton height={96} radius="sm" />
      </Stack>
    </div>
  );
}
