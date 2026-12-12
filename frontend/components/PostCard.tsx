"use client";

import { Badge, Button, Card, Group, Image, Stack, Text, Title } from "@mantine/core";
import { IconArrowRight, IconClock } from "@tabler/icons-react";
import Link from "next/link";
import { formatDate, readingLabel } from "@/lib/format";
import type { Post } from "@/lib/types";

function Cover({ post }: { post: Post }) {
  if (post.cover_image_url) {
    return (
      <div style={{ aspectRatio: "16 / 9", overflow: "hidden", background: "#111" }}>
        <Image
          src={post.cover_image_url}
          alt=""
          w="100%"
          h="100%"
          fit="cover"
          style={{ objectPosition: "center" }}
        />
      </div>
    );
  }

  return (
    <div className="folio-cover-fallback">
      <div>
        <Text size="xs" tt="uppercase" style={{ letterSpacing: "0.14em", opacity: 0.8 }}>
          {post.tags[0] ?? "Essay"}
        </Text>
        <Text fw={650} mt={6} lineClamp={3}>
          {post.title}
        </Text>
      </div>
    </div>
  );
}

export function PostCard({ post }: { post: Post }) {
  return (
    <Card
      component={Link}
      href={`/posts/${post.slug}`}
      withBorder
      padding={0}
      radius="md"
      h="100%"
      className="folio-card"
      style={{ overflow: "hidden", textDecoration: "none", color: "inherit" }}
    >
      <Cover post={post} />
      <Stack gap="sm" p="lg" style={{ flex: 1 }}>
        <Group gap={6}>
          {(post.tags.length ? post.tags : ["Notes"]).slice(0, 3).map((tag) => (
            <Badge key={tag} variant="light" color="folio" size="sm" radius="sm">
              {tag}
            </Badge>
          ))}
        </Group>
        <Title order={3} fz="1.2rem" lh={1.25} lineClamp={2}>
          {post.title}
        </Title>
        {post.excerpt ? (
          <Text c="dimmed" size="sm" lineClamp={3}>
            {post.excerpt}
          </Text>
        ) : null}
        <Group gap="xs" mt="auto" c="dimmed">
          <IconClock size={14} stroke={1.5} />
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
    <Card withBorder padding={0} radius="md" className="folio-card" style={{ overflow: "hidden" }}>
      <Group align="stretch" gap={0} wrap="nowrap" visibleFrom="md">
        <div style={{ width: "56%", minWidth: 0 }}>
          <Cover post={post} />
        </div>
        <FeaturedCopy post={post} />
      </Group>
      <Stack hiddenFrom="md" gap={0}>
        <Cover post={post} />
        <FeaturedCopy post={post} />
      </Stack>
    </Card>
  );
}

function FeaturedCopy({ post }: { post: Post }) {
  return (
    <Stack gap="md" p={{ base: "lg", sm: "xl" }} justify="center" style={{ flex: 1, minWidth: 0 }}>
      <Group gap={8}>
        <Badge variant="filled" color="folio" radius="sm">
          Lead story
        </Badge>
        {(post.tags[0] ? [post.tags[0]] : []).map((tag) => (
          <Badge key={tag} variant="light" color="folio" radius="sm">
            {tag}
          </Badge>
        ))}
      </Group>
      <Title order={2} fz={{ base: 30, sm: 40 }} lh={1.08} style={{ letterSpacing: "-0.03em" }}>
        <Link href={`/posts/${post.slug}`} style={{ color: "inherit", textDecoration: "none" }}>
          {post.title}
        </Link>
      </Title>
      {(post.subtitle || post.excerpt) && (
        <Text size="lg" c="dimmed" maw={520} lineClamp={3}>
          {post.subtitle || post.excerpt}
        </Text>
      )}
      <Group gap="xs" c="dimmed">
        <IconClock size={16} stroke={1.5} />
        <Text size="sm">
          {formatDate(post.published_at)} · {readingLabel(post.reading_time_minutes)}
        </Text>
      </Group>
      <Button
        component={Link}
        href={`/posts/${post.slug}`}
        w="fit-content"
        radius="md"
        rightSection={<IconArrowRight size={16} />}
      >
        Read article
      </Button>
    </Stack>
  );
}
