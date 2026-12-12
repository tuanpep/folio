import { Suspense } from "react";
import { connection } from "next/server";
import { PostCard } from "@/components/PostCard";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";
import { ApiError, getPublishedPosts } from "@/lib/api";
import type { Post } from "@/lib/types";

export default function HomePage() {
  return (
    <div className="flex min-h-full flex-col">
      <SiteHeader />
      <main className="mx-auto w-full max-w-6xl flex-1 px-5 py-12">
        <p className="text-xs uppercase tracking-[0.22em] text-clay">Writing</p>
        <h1 className="mt-3 max-w-3xl font-serif text-5xl leading-[1.05] tracking-tight text-ink sm:text-6xl">
          Notes from the build.
        </h1>
        <p className="mt-5 max-w-2xl text-lg text-[#4e4840]">
          Essays with a cover, a reading time, and a Facebook post that is ready when the essay is.
        </p>
        <Suspense fallback={<PostListFallback />}>
          <PostIndex />
        </Suspense>
      </main>
      <SiteFooter />
    </div>
  );
}

async function PostIndex() {
  await connection();
  let posts: Post[] = [];
  let offline = false;
  try {
    posts = (await getPublishedPosts()).posts;
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      posts = [];
    } else {
      offline = true;
    }
  }

  if (offline) {
    return (
      <p className="mt-12 rounded-2xl border border-line bg-card px-5 py-4 text-[#4e4840]">
        The writing API is not running. Start it with <code className="font-mono">cargo run</code> in{" "}
        <code className="font-mono">backend/</code>.
      </p>
    );
  }

  if (posts.length === 0) {
    return (
      <p className="mt-12 rounded-2xl border border-dashed border-line bg-card px-5 py-8 text-[#4e4840]">
        Nothing published yet. Open the desk and ship the first note.
      </p>
    );
  }

  const [featured, ...rest] = posts;
  return (
    <div className="mt-12 space-y-8">
      {featured ? <PostCard post={featured} featured /> : null}
      {rest.length > 0 ? (
        <div className="grid gap-8 md:grid-cols-2">
          {rest.map((post) => (
            <PostCard key={post.id} post={post} />
          ))}
        </div>
      ) : null}
    </div>
  );
}

function PostListFallback() {
  return <div className="mt-12 h-72 animate-pulse rounded-3xl bg-[#ebe4d8]" />;
}
