"use client";

import { Text } from "@mantine/core";
import { StoryRow } from "@/components/PostCard";
import type { Post } from "@/lib/types";

export function RelatedPosts({ posts }: { posts: Post[] }) {
  if (posts.length === 0) return null;

  return (
    <section className="folio-related">
      <Text
        size="xs"
        tt="uppercase"
        fw={700}
        c="dimmed"
        mb="md"
        style={{ letterSpacing: "0.06em" }}
      >
        More from Folio
      </Text>
      <div>
        {posts.map((post) => (
          <StoryRow key={post.id} post={post} />
        ))}
      </div>
    </section>
  );
}
