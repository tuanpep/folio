"use client";

import { Spotlight, type SpotlightActionData } from "@mantine/spotlight";
import { IconSearch } from "@tabler/icons-react";
import { useRouter } from "next/navigation";
import { useEffect, useMemo, useState } from "react";
import type { Post } from "@/lib/types";

export function SearchSpotlight() {
  const router = useRouter();
  const [posts, setPosts] = useState<Post[]>([]);

  useEffect(() => {
    let cancelled = false;
    fetch("/api/posts")
      .then(async (response) => {
        if (!response.ok) return { posts: [] as Post[] };
        return (await response.json()) as { posts: Post[] };
      })
      .then((data) => {
        if (!cancelled) setPosts(data.posts ?? []);
      })
      .catch(() => {
        if (!cancelled) setPosts([]);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const actions = useMemo<SpotlightActionData[]>(
    () =>
      posts.map((post) => ({
        id: post.id,
        label: post.title,
        description: post.excerpt || post.subtitle || undefined,
        keywords: post.tags.join(" "),
        onClick: () => router.push(`/posts/${post.slug}`),
      })),
    [posts, router],
  );

  return (
    <Spotlight
      actions={actions}
      shortcut={["mod + K", "/"]}
      nothingFound="No published articles match that search."
      highlightQuery
      limit={8}
      scrollable
      maxHeight={380}
      searchProps={{
        leftSection: <IconSearch size={18} stroke={1.5} />,
        placeholder: "Search articles, excerpts, tags…",
      }}
      classNames={{
        action: "folio-spotlight-action",
      }}
    />
  );
}
