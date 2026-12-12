"use client";

import { Button, Group, SimpleGrid, Stack, Text, TextInput } from "@mantine/core";
import { IconSearch } from "@tabler/icons-react";
import { usePathname, useRouter, useSearchParams } from "next/navigation";
import { useMemo, useState } from "react";
import { FeaturedPost, PostCard } from "@/components/PostCard";
import type { Post, TagCount } from "@/lib/types";

const PAGE_SIZE = 9;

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
      for (const name of post.tags) {
        counts.set(name, (counts.get(name) ?? 0) + 1);
      }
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
      const haystack = [post.title, post.subtitle ?? "", post.excerpt, post.tags.join(" ")]
        .join(" ")
        .toLowerCase();
      return haystack.includes(needle);
    });
  }, [posts, activeTag, query]);

  const featured = filtered[0] ?? null;
  const rest = filtered.slice(1);
  const page = rest.slice(0, visibleCount);
  const canLoadMore = rest.length > visibleCount;

  return (
    <Stack gap="xl" mt="xl">
      <Group justify="space-between" align="flex-end" gap="md" wrap="wrap">
        <Group gap="xs">
          <Button
            size="compact-md"
            radius="md"
            variant={activeTag === null ? "filled" : "default"}
            onClick={() => selectTag(null)}
          >
            All
            <Text span ml={6} size="xs" opacity={0.75}>
              {posts.length}
            </Text>
          </Button>
          {tagOptions.slice(0, 10).map((tag) => (
            <Button
              key={tag.name}
              size="compact-md"
              radius="md"
              variant={activeTag === tag.name ? "filled" : "default"}
              onClick={() => selectTag(activeTag === tag.name ? null : tag.name)}
            >
              {tag.name}
              <Text span ml={6} size="xs" opacity={0.75}>
                {tag.count}
              </Text>
            </Button>
          ))}
        </Group>
        <TextInput
          placeholder="Filter on this page"
          leftSection={<IconSearch size={16} />}
          value={query}
          onChange={(event) => {
            setQuery(event.currentTarget.value);
            setVisibleByKey((current) => ({ ...current, [pageKey]: PAGE_SIZE }));
          }}
          w={{ base: "100%", sm: 260 }}
          radius="md"
        />
      </Group>

      {featured ? <FeaturedPost post={featured} /> : null}

      {page.length > 0 ? (
        <SimpleGrid cols={{ base: 1, sm: 2, lg: 3 }} spacing="lg">
          {page.map((post) => (
            <PostCard key={post.id} post={post} />
          ))}
        </SimpleGrid>
      ) : (
        <Text c="dimmed">No articles match that filter.</Text>
      )}

      {canLoadMore ? (
        <Group justify="center">
          <Button
            variant="default"
            radius="md"
            onClick={() =>
              setVisibleByKey((current) => ({
                ...current,
                [pageKey]: (current[pageKey] ?? PAGE_SIZE) + PAGE_SIZE,
              }))
            }
          >
            Load more
          </Button>
        </Group>
      ) : null}
    </Stack>
  );
}
