import { Container, Skeleton, Stack, Text, Title } from "@mantine/core";
import { connection } from "next/server";
import { Suspense } from "react";
import { PostBrowser } from "@/components/PostBrowser";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";
import { ApiError, getPublishedPosts } from "@/lib/api";
import type { Post } from "@/lib/types";

export default function HomePage() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <Container component="main" size="lg" py={56} style={{ flex: 1 }}>
        <Text size="xs" tt="uppercase" c="teal" fw={700} style={{ letterSpacing: "0.18em" }}>
          Writing
        </Text>
        <Title order={1} mt="sm" maw={760} fz={{ base: 44, sm: 60 }} lh={1.05}>
          Notes from the build.
        </Title>
        <Text mt="md" maw={640} size="lg" c="dimmed">
          Essays with a cover, a reading time, and a page that is ready when the note is.
        </Text>
        <Suspense fallback={<Skeleton height={280} mt="xl" radius="lg" />}>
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
  let offline = false;
  try {
    posts = (await getPublishedPosts()).posts;
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      posts = [];
    } else {
      offline = true;
    }
  }

  if (offline) {
    return (
      <Text mt="xl" p="md" style={{ border: "1px solid var(--mantine-color-default-border)", borderRadius: 16 }}>
        The writing API is not running. Start it with <code>cargo run</code> in <code>backend/</code>.
      </Text>
    );
  }

  if (posts.length === 0) {
    return (
      <Stack
        mt="xl"
        p="xl"
        style={{ border: "1px dashed var(--mantine-color-default-border)", borderRadius: 16 }}
      >
        <Text c="dimmed">Nothing published yet. Open the desk and ship the first note.</Text>
      </Stack>
    );
  }

  return <PostBrowser posts={posts} />;
}
