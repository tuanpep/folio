"use client";

import { SimpleGrid, Stack, Text, Title } from "@mantine/core";
import { PostCard } from "@/components/PostCard";
import type { Post } from "@/lib/types";

export function RelatedPosts({ posts }: { posts: Post[] }) {
  if (posts.length === 0) return null;

  return (
    <Stack gap="lg" mt={56}>
      <div>
        <Text size="xs" tt="uppercase" fw={700} c="dimmed" style={{ letterSpacing: "0.14em" }}>
          Keep reading
        </Text>
        <Title order={2} mt={6} fz={28} style={{ letterSpacing: "-0.02em" }}>
          More articles
        </Title>
      </div>
      <SimpleGrid cols={{ base: 1, sm: 2, lg: 3 }} spacing="lg">
        {posts.map((post) => (
          <PostCard key={post.id} post={post} />
        ))}
      </SimpleGrid>
    </Stack>
  );
}
