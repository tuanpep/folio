import { Badge, Container, Group, Image, Skeleton, Text, Title } from "@mantine/core";
import { IconArrowLeft, IconClock } from "@tabler/icons-react";
import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { connection } from "next/server";
import { Suspense } from "react";
import { MarkdownBody } from "@/components/MarkdownBody";
import { NextLink } from "@/components/NextLink";
import { ReadingProgress } from "@/components/ReadingProgress";
import { RelatedPosts } from "@/components/RelatedPosts";
import { ShareButton } from "@/components/ShareButton";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";
import { TableOfContents } from "@/components/TableOfContents";
import { ApiError, getPublishedPost, getPublishedPosts } from "@/lib/api";
import { absoluteUrl, formatDate, readingLabel, siteName } from "@/lib/format";
import { extractToc } from "@/lib/markdown";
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
      <ReadingProgress />
      <SiteHeader />
      <Suspense fallback={<Skeleton height={420} mx="auto" mt="xl" maw={760} radius="md" />}>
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

  let related: Post[] = [];
  try {
    const { posts } = await getPublishedPosts();
    related = posts
      .filter((item) => item.id !== post.id)
      .sort((a, b) => {
        const aScore = a.tags.filter((tag) => post.tags.includes(tag)).length;
        const bScore = b.tags.filter((tag) => post.tags.includes(tag)).length;
        return bScore - aScore;
      })
      .slice(0, 3);
  } catch {
    related = [];
  }

  const toc = extractToc(post.body_markdown);
  const shareUrl = absoluteUrl(`/posts/${post.slug}`);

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
    <Container component="article" size="lg" py={48} style={{ flex: 1 }} data-folio-article>
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }} />

      <Group justify="space-between" align="center" mb="lg">
        <NextLink href="/" style={{ display: "inline-flex", alignItems: "center", gap: 8 }} c="inherit" underline="never">
          <IconArrowLeft size={16} />
          <Text size="sm" span>
            Articles
          </Text>
        </NextLink>
        <ShareButton url={shareUrl} />
      </Group>

      <Group gap={6} mb="md">
        {post.tags.map((tag) => (
          <Badge key={tag} variant="light" color="folio" radius="sm">
            {tag}
          </Badge>
        ))}
      </Group>

      <Title order={1} maw={860} fz={{ base: 36, sm: 52 }} lh={1.08} style={{ letterSpacing: "-0.035em" }}>
        {post.title}
      </Title>
      {post.subtitle ? (
        <Text mt="md" size="xl" c="dimmed" maw={720}>
          {post.subtitle}
        </Text>
      ) : null}

      <Group gap="xs" mt="md" c="dimmed">
        <IconClock size={16} stroke={1.5} />
        <Text size="sm">
          {formatDate(post.published_at)} · {readingLabel(post.reading_time_minutes)}
        </Text>
      </Group>

      {post.cover_image_url ? (
        <Image
          src={post.cover_image_url}
          alt=""
          mt="xl"
          radius="md"
          mah={460}
          fit="cover"
          style={{ border: "1px solid var(--folio-hairline)" }}
        />
      ) : (
        <div className="folio-cover-fallback" style={{ marginTop: 32, borderRadius: 12, minHeight: 240 }}>
          <Text fw={650} fz={28} maw={520}>
            {post.title}
          </Text>
        </div>
      )}

      <div
        className="folio-article-grid"
        style={toc.length === 0 ? { gridTemplateColumns: "minmax(0, 1fr)" } : undefined}
      >
        <div>
          <MarkdownBody markdown={post.body_markdown} />
        </div>
        {toc.length > 0 ? <TableOfContents items={toc} /> : null}
      </div>

      <RelatedPosts posts={related} />
    </Container>
  );
}
