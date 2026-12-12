"use client";

import { Button, Group, SimpleGrid, Stack, Text } from "@mantine/core";
import { useMemo, useState } from "react";
import { FeaturedPost, PostCard } from "@/components/PostCard";
import type { Post } from "@/lib/types";

export function PostBrowser({ posts }: { posts: Post[] }) {
  const [tag, setTag] = useState<string | null>(null);
  const tags = useMemo(() => {
    const names = new Set<string>();
    for (const post of posts) {
      for (const name of post.tags) names.add(name);
    }
    return Array.from(names).sort((a, b) => a.localeCompare(b));
  }, [posts]);

  const visible = tag
    ? posts.filter((post) => post.tags.some((name) => name.toLowerCase() === tag.toLowerCase()))
    : posts;
  const [featured, ...rest] = visible;

  return (
    <Stack gap="xl" mt="xl">
      <Group gap="xs">
        <Button
          size="compact-md"
          radius="xl"
          variant={tag === null ? "filled" : "default"}
          onClick={() => setTag(null)}
        >
          All
        </Button>
        {tags.map((name) => (
          <Button
            key={name}
            size="compact-md"
            radius="xl"
            variant={tag === name ? "filled" : "default"}
            onClick={() => setTag((current) => (current === name ? null : name))}
          >
            {name}
          </Button>
        ))}
      </Group>
      {featured ? <FeaturedPost post={featured} /> : null}
      {rest.length > 0 ? (
        <SimpleGrid cols={{ base: 1, sm: 2 }} spacing="lg">
          {rest.map((post) => (
            <PostCard key={post.id} post={post} />
          ))}
        </SimpleGrid>
      ) : visible.length === 0 ? (
        <Text c="dimmed">No notes with that tag.</Text>
      ) : null}
    </Stack>
  );
}
