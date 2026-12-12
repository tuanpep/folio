"use client";

import Link from "next/link";
import { useEffect, useState } from "react";
import { StatusPill } from "@/components/StatusPill";
import { getHealth, listAdminPosts } from "@/lib/api";
import { formatDate } from "@/lib/format";
import type { Health, Post } from "@/lib/types";

export default function AdminHomePage() {
  const [posts, setPosts] = useState<Post[] | null>(null);
  const [health, setHealth] = useState<Health | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    Promise.all([listAdminPosts(), getHealth()])
      .then(([list, status]) => {
        setPosts(list.posts);
        setHealth(status);
      })
      .catch((err: unknown) => setError(err instanceof Error ? err.message : "Could not load the desk"));
  }, []);

  if (error) {
    return <p className="rounded-2xl bg-[#fde4dc] px-4 py-3 text-sm text-[#9f2d16]">{error}</p>;
  }
  if (!posts || !health) {
    return <div className="h-64 animate-pulse rounded-3xl bg-[#ebe4d8]" />;
  }

  return (
    <div className="space-y-6">
      {health.facebook_mode === "dry_run" ? (
        <p className="rounded-2xl bg-foam px-4 py-3 text-sm text-pine-deep">
          Facebook is in dry-run mode. Set FACEBOOK_PAGE_ID and FACEBOOK_PAGE_ACCESS_TOKEN, restart the API, and the same button will post to the Page.
          {health.ai_configured ? " AI enhancement is on." : " AI keys are unset, so covers and captions use the built-in tools."}
        </p>
      ) : (
        <p className="rounded-2xl bg-foam px-4 py-3 text-sm text-pine-deep">
          Facebook Page publishing is live.
          {health.ai_configured ? " AI enhancement is on." : " AI keys are unset."}
        </p>
      )}
      {posts.length === 0 ? (
        <p className="rounded-3xl border border-dashed border-line bg-card px-5 py-10">
          No notes yet.{" "}
          <Link href="/admin/posts/new" className="text-pine-deep hover:underline">
            Start one
          </Link>
          .
        </p>
      ) : (
        <ul className="divide-y divide-line overflow-hidden rounded-3xl border border-line bg-card">
          {posts.map((post) => (
            <li key={post.id} className="flex flex-wrap items-center gap-4 px-5 py-4">
              {post.cover_image_url ? (
                // eslint-disable-next-line @next/next/no-img-element
                <img src={post.cover_image_url} alt="" className="h-16 w-28 rounded-xl object-cover" />
              ) : (
                <div className="h-16 w-28 rounded-xl bg-[#ebe4d8]" />
              )}
              <div className="min-w-0 flex-1">
                <Link href={`/admin/posts/${post.id}`} className="font-serif text-xl hover:text-pine-deep">
                  {post.title}
                </Link>
                <p className="text-sm text-muted">{formatDate(post.updated_at)}</p>
              </div>
              <StatusPill status={post.status} />
              {post.social ? <StatusPill status={post.social.status} /> : null}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
