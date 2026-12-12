"use client";

import Link from "next/link";
import { formatDate, readingLabel } from "@/lib/format";
import type { Post } from "@/lib/types";

export function StoryRow({ post }: { post: Post }) {
  const dek = post.subtitle || post.excerpt;
  return (
    <Link href={`/posts/${post.slug}`} className="folio-story-row">
      <div>
        {post.tags[0] ? (
          <div style={{ marginBottom: 8, color: "var(--folio-muted)", fontSize: 13 }}>
            {post.tags[0]}
          </div>
        ) : null}
        <h2 className="folio-story-row__title">{post.title}</h2>
        {dek ? <p className="folio-story-row__dek">{dek}</p> : null}
        <div className="folio-story-row__meta">
          <span>{formatDate(post.published_at)}</span>
          <span>·</span>
          <span>{readingLabel(post.reading_time_minutes)}</span>
          {post.tags.slice(0, 2).map((tag) => (
            <span key={tag} className="folio-topic-chip" style={{ pointerEvents: "none", padding: "2px 10px" }}>
              {tag}
            </span>
          ))}
        </div>
      </div>
      <div className="folio-story-row__thumb" aria-hidden>
        {post.cover_image_url ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img src={post.cover_image_url} alt="" />
        ) : (
          <div className="folio-thumb-fallback">{post.tags[0] ?? "Essay"}</div>
        )}
      </div>
    </Link>
  );
}

/** Compact sidebar recommendation, Medium “Staff Picks” style. */
export function SidebarStory({ post }: { post: Post }) {
  return (
    <Link href={`/posts/${post.slug}`} className="folio-sidebar-item">
      <strong>{post.title}</strong>
      <span>
        {formatDate(post.published_at)} · {readingLabel(post.reading_time_minutes)}
      </span>
    </Link>
  );
}

/** Kept for related sections that still want a denser list. */
export function PostCard({ post }: { post: Post }) {
  return <StoryRow post={post} />;
}

export function FeaturedPost({ post }: { post: Post }) {
  return <StoryRow post={post} />;
}
