"use client";

import { Anchor, Card, Group, Image, Skeleton, Stack, Text } from "@mantine/core";
import Link from "next/link";
import { useEffect, useState } from "react";
import { StatusBadge } from "@/components/StatusBadge";
import { listAdminPosts } from "@/lib/api";
import { formatDate } from "@/lib/format";
import type { Post } from "@/lib/types";

export default function AdminHomePage() {
  const [posts, setPosts] = useState<Post[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    listAdminPosts()
      .then((list) => setPosts(list.posts))
      .catch((err: unknown) => setError(err instanceof Error ? err.message : "Could not load the desk"));
  }, []);

  if (error) {
    return (
      <Text c="red" p="md" style={{ borderRadius: 12, background: "var(--mantine-color-red-light)" }}>
        {error}
      </Text>
    );
  }
  if (!posts) {
    return <Skeleton height={240} radius="lg" />;
  }
  if (posts.length === 0) {
    return (
      <Card withBorder padding="xl" radius="lg">
        <Text>
          No notes yet.{" "}
          <Anchor component={Link} href="/admin/posts/new">
            Start one
          </Anchor>
          .
        </Text>
      </Card>
    );
  }

  return (
    <Stack gap="sm">
      {posts.map((post) => (
        <Card key={post.id} withBorder padding="md" radius="lg">
          <Group wrap="nowrap" align="center">
            {post.cover_image_url ? (
              <Image src={post.cover_image_url} alt="" w={112} h={72} radius="md" fit="cover" />
            ) : (
              <div style={{ width: 112, height: 72, borderRadius: 8, background: "var(--mantine-color-default)" }} />
            )}
            <Stack gap={2} style={{ flex: 1, minWidth: 0 }}>
              <Anchor component={Link} href={`/admin/posts/${post.id}`} fw={600} underline="hover" c="inherit">
                {post.title}
              </Anchor>
              <Text size="sm" c="dimmed">
                {formatDate(post.updated_at)}
              </Text>
            </Stack>
            <StatusBadge status={post.status} />
          </Group>
        </Card>
      ))}
    </Stack>
  );
}
