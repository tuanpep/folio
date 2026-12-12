import { Group, Skeleton, Text } from "@mantine/core";
import { IconClock } from "@tabler/icons-react";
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
import { ApiError, getPublishedPost, getPublishedPosts } from "@/lib/api";
import { absoluteUrl, formatDate, readingLabel, siteName } from "@/lib/format";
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
      <Suspense
        fallback={
          <div className="folio-article">
            <Skeleton height={40} width="80%" mb="md" />
            <Skeleton height={24} width="60%" mb="xl" />
            <Skeleton height={320} radius={0} />
          </div>
        }
      >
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
      .slice(0, 4);
  } catch {
    related = [];
  }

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
    <>
      <article className="folio-article" data-folio-article>
        <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }} />

        <Group justify="space-between" mb="lg">
          <NextLink href="/" size="sm" c="dimmed" underline="never">
            ← Home
          </NextLink>
          <ShareButton url={shareUrl} />
        </Group>

        <div style={{ display: "flex", flexWrap: "wrap", gap: 8, marginBottom: 18 }}>
          {post.tags.map((tag) => (
            <NextLink
              key={tag}
              href={`/?tag=${encodeURIComponent(tag)}`}
              className="folio-topic-chip"
              underline="never"
              c="inherit"
            >
              {tag}
            </NextLink>
          ))}
        </div>

        <h1 className="folio-article__title">{post.title}</h1>
        {post.subtitle ? <p className="folio-article__subtitle">{post.subtitle}</p> : null}

        <Group gap="xs" mt="lg" c="dimmed">
          <IconClock size={15} stroke={1.5} />
          <Text size="sm">
            {formatDate(post.published_at)} · {readingLabel(post.reading_time_minutes)}
          </Text>
        </Group>

        {post.cover_image_url ? (
          <div className="folio-article__cover">
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img src={post.cover_image_url} alt="" />
          </div>
        ) : null}

        <MarkdownBody markdown={post.body_markdown} />
      </article>

      <RelatedPosts posts={related} />
    </>
  );
}
