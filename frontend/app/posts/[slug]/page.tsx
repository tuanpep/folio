import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";
import { connection } from "next/server";
import { MarkdownBody } from "@/components/MarkdownBody";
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
    <div className="flex min-h-full flex-col">
      <SiteHeader />
      <Suspense fallback={<div className="mx-auto mt-16 h-96 w-full max-w-3xl animate-pulse rounded-3xl bg-[#ebe4d8]" />}>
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
    <article className="mx-auto w-full max-w-3xl flex-1 px-5 py-12">
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }} />
      <Link href="/" className="text-sm text-pine-deep hover:underline">
        All notes
      </Link>
      <div className="mt-6 flex flex-wrap gap-2 text-xs uppercase tracking-[0.16em] text-pine">
        {post.tags.map((tag) => (
          <span key={tag}>{tag}</span>
        ))}
      </div>
      <h1 className="mt-3 font-serif text-4xl leading-tight tracking-tight text-ink sm:text-5xl">
        {post.title}
      </h1>
      {post.subtitle ? <p className="mt-4 text-xl text-[#3f3a33]">{post.subtitle}</p> : null}
      <p className="mt-4 text-sm text-muted">
        {formatDate(post.published_at)} · {readingLabel(post.reading_time_minutes)}
      </p>
      {post.cover_image_url ? (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          src={post.cover_image_url}
          alt=""
          className="mt-8 aspect-[1200/630] w-full rounded-3xl object-cover"
        />
      ) : null}
      <div className="mt-10">
        <MarkdownBody markdown={post.body_markdown} />
      </div>
    </article>
  );
}
