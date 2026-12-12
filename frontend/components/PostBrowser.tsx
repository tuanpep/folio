"use client";

import { Button, Stack, Text, TextInput } from "@mantine/core";
import { IconSearch } from "@tabler/icons-react";
import { usePathname, useRouter, useSearchParams } from "next/navigation";
import { useMemo, useState } from "react";
import { SidebarStory, StoryRow } from "@/components/PostCard";
import type { Post, TagCount } from "@/lib/types";

const PAGE_SIZE = 10;

export function PostBrowser({
  posts,
  tags = [],
}: {
  posts: Post[];
  tags?: TagCount[];
}) {
  const router = useRouter();
  const pathname = usePathname();
  const searchParams = useSearchParams();
  const activeTag = searchParams.get("tag");
  const pageKey = activeTag ?? "all";

  const [query, setQuery] = useState("");
  const [visibleByKey, setVisibleByKey] = useState<Record<string, number>>({});
  const visibleCount = visibleByKey[pageKey] ?? PAGE_SIZE;

  function selectTag(next: string | null) {
    const params = new URLSearchParams(searchParams.toString());
    if (next) params.set("tag", next);
    else params.delete("tag");
    const qs = params.toString();
    router.replace(qs ? `${pathname}?${qs}` : pathname, { scroll: false });
  }

  const tagOptions = useMemo(() => {
    if (tags.length > 0) {
      return [...tags].sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
    }
    const counts = new Map<string, number>();
    for (const post of posts) {
      for (const name of post.tags) counts.set(name, (counts.get(name) ?? 0) + 1);
    }
    return Array.from(counts.entries())
      .map(([name, count]) => ({ name, count }))
      .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
  }, [posts, tags]);

  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return posts.filter((post) => {
      if (activeTag && !post.tags.some((tag) => tag.toLowerCase() === activeTag.toLowerCase())) {
        return false;
      }
      if (!needle) return true;
      return [post.title, post.subtitle ?? "", post.excerpt, post.tags.join(" ")]
        .join(" ")
        .toLowerCase()
        .includes(needle);
    });
  }, [posts, activeTag, query]);

  const page = filtered.slice(0, visibleCount);
  const canLoadMore = filtered.length > visibleCount;
  const picks = posts.slice(0, 4);

  return (
    <div className="folio-feed-layout">
      <div>
        <div style={{ display: "flex", flexWrap: "wrap", gap: 8, marginBottom: 12 }}>
          <button type="button" className="folio-topic-chip" data-active={activeTag === null} onClick={() => selectTag(null)}>
            For you
          </button>
          {tagOptions.slice(0, 12).map((tag) => (
            <button
              key={tag.name}
              type="button"
              className="folio-topic-chip"
              data-active={activeTag === tag.name}
              onClick={() => selectTag(activeTag === tag.name ? null : tag.name)}
            >
              {tag.name}
            </button>
          ))}
        </div>

        <TextInput
          placeholder="Filter this feed"
          leftSection={<IconSearch size={16} />}
          value={query}
          onChange={(event) => {
            setQuery(event.currentTarget.value);
            setVisibleByKey((current) => ({ ...current, [pageKey]: PAGE_SIZE }));
          }}
          mb="md"
          radius="xl"
          variant="filled"
        />

        {page.length > 0 ? (
          <div>
            {page.map((post) => (
              <StoryRow key={post.id} post={post} />
            ))}
          </div>
        ) : (
          <Text c="dimmed" py="xl">
            No stories match that filter.
          </Text>
        )}

        {canLoadMore ? (
          <Button
            mt="lg"
            variant="default"
            radius="xl"
            onClick={() =>
              setVisibleByKey((current) => ({
                ...current,
                [pageKey]: (current[pageKey] ?? PAGE_SIZE) + PAGE_SIZE,
              }))
            }
          >
            Show more
          </Button>
        ) : null}
      </div>

      <aside className="folio-sidebar">
        <Stack gap={36} style={{ position: "sticky", top: 80 }}>
          <div>
            <h2>Staff Picks</h2>
            <div className="folio-sidebar-list">
              {picks.map((post) => (
                <SidebarStory key={post.id} post={post} />
              ))}
            </div>
          </div>
          <div>
            <h2>Recommended topics</h2>
            <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
              {tagOptions.slice(0, 8).map((tag) => (
                <button
                  key={tag.name}
                  type="button"
                  className="folio-topic-chip"
                  onClick={() => selectTag(tag.name)}
                >
                  {tag.name}
                </button>
              ))}
            </div>
          </div>
        </Stack>
      </aside>
    </div>
  );
}
