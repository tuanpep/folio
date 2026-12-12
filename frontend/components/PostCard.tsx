import Link from "next/link";
import { formatDate, readingLabel } from "@/lib/format";
import type { Post } from "@/lib/types";

export function PostCard({ post, featured = false }: { post: Post; featured?: boolean }) {
  return (
    <article
      className={`group overflow-hidden rounded-3xl border border-line bg-card ${
        featured ? "md:grid md:grid-cols-[1.3fr_1fr]" : ""
      }`}
    >
      <Link href={`/posts/${post.slug}`} className="block bg-[#ebe4d8]">
        {post.cover_image_url ? (
          // Cover files are generated or uploaded through the Rust media route.
          // eslint-disable-next-line @next/next/no-img-element
          <img
            src={post.cover_image_url}
            alt=""
            className={`w-full object-cover ${featured ? "aspect-[1200/630] md:h-full" : "aspect-[1200/630]"}`}
          />
        ) : (
          <div className="aspect-[1200/630] bg-[#1c1915]" />
        )}
      </Link>
      <div className="flex flex-col gap-4 p-6 md:p-8">
        <div className="flex flex-wrap gap-2 text-xs uppercase tracking-[0.16em] text-pine">
          {post.tags.length === 0 ? <span>Notes</span> : post.tags.map((tag) => <span key={tag}>{tag}</span>)}
        </div>
        <h2 className={`font-serif leading-tight tracking-tight text-ink ${featured ? "text-4xl" : "text-2xl"}`}>
          <Link href={`/posts/${post.slug}`} className="hover:text-pine-deep">
            {post.title}
          </Link>
        </h2>
        {post.subtitle ? <p className="text-lg text-[#3f3a33]">{post.subtitle}</p> : null}
        <p className="text-[#4e4840]">{post.excerpt}</p>
        <p className="mt-auto text-sm text-muted">
          {formatDate(post.published_at ?? post.created_at)} · {readingLabel(post.reading_time_minutes)}
        </p>
      </div>
    </article>
  );
}
