import { Badge, Container, Group, Image, Skeleton, Stack, Text, Title } from "@mantine/core";
import { IconClock } from "@tabler/icons-react";
import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { connection } from "next/server";
import { Suspense } from "react";
import { MarkdownBody } from "@/components/MarkdownBody";
import { NextLink } from "@/components/NextLink";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";
import { ApiError, getPublishedPost } from "@/lib/api";
import { formatDate, readingLabel, siteName } from "@/lib/format";
import type { Post } from "@/lib/types";

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> {
  const { slug } = await params;
  try {
    const post = await getPublishedPost(slug);
    const description = post.excerpt || post.subtitle || post.title;
    const images = post.cover_image_url
      ? [{ url: post.cover_image_url, width: 1200, height: 630, alt: post.title }]
      : [];
    return {
      title: post.title,
      description,
      alternates: { canonical: `/posts/${post.slug}` },
      openGraph: {
        type: "article",
        title: post.title,
        description,
        url: `/posts/${post.slug}`,
        siteName: siteName(),
        publishedTime: post.published_at ?? undefined,
        tags: post.tags,
        images,
      },
      twitter: {
        card: "summary_large_image",
        title: post.title,
        description,
        images: post.cover_image_url ? [post.cover_image_url] : [],
      },
    };
  } catch {
    return { title: "Post" };
  }
}

export default function PostPage({ params }: { params: Promise<{ slug: string }> }) {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <Suspense fallback={<Skeleton height={420} mx="auto" mt="xl" maw={760} radius="lg" />}>
        <Article params={params} />
      </Suspense>
      <SiteFooter />
    </div>
  );
}

async function Article({ params }: { params: Promise<{ slug: string }> }) {
  await connection();
  const { slug } = await params;
  let post: Post;
  try {
    post = await getPublishedPost(slug);
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) notFound();
    throw error;
  }

  const jsonLd = {
    "@context": "https://schema.org",
    "@type": "BlogPosting",
    headline: post.title,
    description: post.excerpt,
    datePublished: post.published_at,
    keywords: post.tags.join(", "),
    image: post.cover_image_url ?? undefined,
  };

  return (
    <Container component="article" size="sm" py={48} style={{ flex: 1 }}>
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }} />
      <NextLink href="/" size="sm">
        All notes
      </NextLink>
      <Group gap={6} mt="lg">
        {post.tags.map((tag) => (
          <Badge key={tag} variant="light" color="teal">
            {tag}
          </Badge>
        ))}
      </Group>
      <Title order={1} mt="sm" fz={{ base: 36, sm: 48 }} lh={1.1}>
        {post.title}
      </Title>
      {post.subtitle ? (
        <Text mt="md" size="xl" c="dimmed">
          {post.subtitle}
        </Text>
      ) : null}
      <Group gap="xs" mt="md" c="dimmed">
        <IconClock size={16} />
        <Text size="sm">
          {formatDate(post.published_at)} · {readingLabel(post.reading_time_minutes)}
        </Text>
      </Group>
      {post.cover_image_url ? (
        <Image src={post.cover_image_url} alt="" mt="xl" radius="lg" mah={420} fit="cover" />
      ) : null}
      <Stack mt="xl">
        <MarkdownBody markdown={post.body_markdown} />
      </Stack>
    </Container>
  );
}
