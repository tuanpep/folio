import { Container, Skeleton, Stack, Text, Title } from "@mantine/core";
import { connection } from "next/server";
import { Suspense } from "react";
import { PostBrowser } from "@/components/PostBrowser";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";
import { ApiError, getPublishedPosts, getTags } from "@/lib/api";
import { siteDescription, siteName } from "@/lib/format";
import type { Post, TagCount } from "@/lib/types";

export default function HomePage() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <Container component="main" size="lg" py={{ base: 40, sm: 56 }} style={{ flex: 1 }}>
        <Text size="xs" tt="uppercase" c="folio" fw={700} style={{ letterSpacing: "0.16em" }}>
          {siteName()}
        </Text>
        <Title order={1} mt="sm" maw={760} fz={{ base: 40, sm: 56 }} lh={1.05} style={{ letterSpacing: "-0.04em" }}>
          Notes from the build.
        </Title>
        <Text mt="md" maw={620} size="lg" c="dimmed">
          {siteDescription()}
        </Text>
        <Suspense fallback={<HomeFallback />}>
          <PostIndex />
        </Suspense>
      </Container>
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
      <Text
        mt="xl"
        p="md"
        style={{ border: "1px solid var(--folio-hairline)", borderRadius: 12 }}
      >
        The writing API is not running. Start it with <code>cargo run</code> in <code>backend/</code>.
      </Text>
    );
  }

  if (posts.length === 0) {
    return (
      <Stack mt="xl" p="xl" style={{ border: "1px dashed var(--folio-hairline)", borderRadius: 12 }}>
        <Text c="dimmed">Nothing published yet. Open the desk and ship the first note.</Text>
      </Stack>
    );
  }

  return <PostBrowser posts={posts} tags={tags} />;
}

function HomeFallback() {
  return (
    <Stack gap="lg" mt="xl">
      <Skeleton height={36} width="70%" radius="md" />
      <Skeleton height={320} radius="md" />
      <Skeleton height={220} radius="md" />
    </Stack>
  );
}
