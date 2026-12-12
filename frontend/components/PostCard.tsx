"use client";

import { Badge, Card, Group, Image, Stack, Text, Title } from "@mantine/core";
import { IconClock } from "@tabler/icons-react";
import Link from "next/link";
import { formatDate, readingLabel } from "@/lib/format";
import type { Post } from "@/lib/types";

export function PostCard({ post }: { post: Post }) {
  return (
    <Card component={Link} href={`/posts/${post.slug}`} withBorder padding="lg" radius="lg" h="100%">
      {post.cover_image_url ? (
        <Card.Section>
          <Image src={post.cover_image_url} alt="" h={180} fit="cover" />
        </Card.Section>
      ) : null}
      <Stack gap="sm" mt={post.cover_image_url ? "md" : 0} style={{ flex: 1 }}>
        <Group gap={6}>
          {post.tags.slice(0, 3).map((tag) => (
            <Badge key={tag} variant="light" color="teal" size="sm">
              {tag}
            </Badge>
          ))}
        </Group>
        <Title order={3} fz="h3">
          {post.title}
        </Title>
        {post.excerpt ? (
          <Text c="dimmed" size="sm" lineClamp={3}>
            {post.excerpt}
          </Text>
        ) : null}
        <Group gap="xs" mt="auto" c="dimmed">
          <IconClock size={14} />
          <Text size="xs">
            {formatDate(post.published_at)} · {readingLabel(post.reading_time_minutes)}
          </Text>
        </Group>
      </Stack>
    </Card>
  );
}

export function FeaturedPost({ post }: { post: Post }) {
  return (
    <Card component={Link} href={`/posts/${post.slug}`} withBorder padding={0} radius="lg">
      <Group align="stretch" gap={0} wrap="nowrap" visibleFrom="sm">
        {post.cover_image_url ? (
          <Image src={post.cover_image_url} alt="" w="58%" h={360} fit="cover" />
        ) : null}
        <FeaturedCopy post={post} />
      </Group>
      <Stack hiddenFrom="sm" gap={0}>
        {post.cover_image_url ? <Image src={post.cover_image_url} alt="" h={200} fit="cover" /> : null}
        <FeaturedCopy post={post} />
      </Stack>
    </Card>
  );
}

function FeaturedCopy({ post }: { post: Post }) {
  return (
    <Stack gap="sm" p="xl" justify="center" style={{ flex: 1 }}>
      <Text size="xs" tt="uppercase" c="teal" fw={700} style={{ letterSpacing: "0.16em" }}>
        Featured
      </Text>
      <Group gap={6}>
        {post.tags.map((tag) => (
          <Badge key={tag} variant="dot" color="teal">
            {tag}
          </Badge>
        ))}
      </Group>
      <Title order={2} fz={{ base: 32, sm: 40 }} lh={1.1}>
        {post.title}
      </Title>
      {post.subtitle ? (
        <Text size="lg" c="dimmed">
          {post.subtitle}
        </Text>
      ) : null}
      {post.excerpt ? (
        <Text lineClamp={3} c="dimmed">
          {post.excerpt}
        </Text>
      ) : null}
      <Group gap="xs" c="dimmed">
        <IconClock size={16} />
        <Text size="sm">
          {formatDate(post.published_at)} · {readingLabel(post.reading_time_minutes)}
        </Text>
      </Group>
    </Stack>
  );
}
