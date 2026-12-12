import { Badge, Card, Container, Group, SimpleGrid, Stack, Text, Title } from "@mantine/core";
import { connection } from "next/server";
import type { Metadata } from "next";
import { NextLink } from "@/components/NextLink";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";
import { ApiError, getPublishedPosts, getTags } from "@/lib/api";
import type { Post, TagCount } from "@/lib/types";

export const metadata: Metadata = {
  title: "Topics",
  description: "Browse Folio essays by topic.",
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
      <Container component="main" size="lg" py={{ base: 40, sm: 56 }} style={{ flex: 1 }}>
        <Text size="xs" tt="uppercase" c="folio" fw={700} style={{ letterSpacing: "0.16em" }}>
          Topics
        </Text>
        <Title order={1} mt="sm" fz={{ base: 36, sm: 48 }} style={{ letterSpacing: "-0.03em" }}>
          Browse by subject.
        </Title>
        <Text mt="md" c="dimmed" maw={560}>
          Tags are collected from published essays. Open a topic to jump into matching articles.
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
          <SimpleGrid cols={{ base: 1, sm: 2, lg: 3 }} spacing="lg" mt="xl">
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
                  style={{ display: "block" }}
                >
                  <Card withBorder padding="lg" radius="md" className="folio-card" h="100%">
                    <Stack gap="sm">
                      <Group justify="space-between">
                        <Title order={3} fz="1.2rem">
                          {tag.name}
                        </Title>
                        <Badge variant="light" color="folio" radius="sm">
                          {tag.count}
                        </Badge>
                      </Group>
                      {sample ? (
                        <Text size="sm" c="dimmed" lineClamp={2}>
                          Latest: {sample.title}
                        </Text>
                      ) : null}
                    </Stack>
                  </Card>
                </NextLink>
              );
            })}
          </SimpleGrid>
        )}
      </Container>
      <SiteFooter />
    </div>
  );
}
