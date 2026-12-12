"use client";

import { Anchor, Stack, Text } from "@mantine/core";
import { useEffect, useState } from "react";
import type { TocItem } from "@/lib/markdown";

export function TableOfContents({ items }: { items: TocItem[] }) {
  const [activeId, setActiveId] = useState<string | null>(items[0]?.id ?? null);

  useEffect(() => {
    if (items.length === 0) return;

    const headings = items
      .map((item) => document.getElementById(item.id))
      .filter((node): node is HTMLElement => Boolean(node));

    if (headings.length === 0) return;

    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((entry) => entry.isIntersecting)
          .sort((a, b) => b.intersectionRatio - a.intersectionRatio);
        if (visible[0]?.target.id) setActiveId(visible[0].target.id);
      },
      { rootMargin: "-20% 0px -65% 0px", threshold: [0, 0.25, 0.5, 1] },
    );

    for (const heading of headings) observer.observe(heading);
    return () => observer.disconnect();
  }, [items]);

  if (items.length === 0) return null;

  return (
    <Stack gap="xs" visibleFrom="lg" style={{ position: "sticky", top: 96 }}>
      <Text size="xs" tt="uppercase" fw={700} c="dimmed" style={{ letterSpacing: "0.14em" }}>
        On this page
      </Text>
      <Stack gap={6}>
        {items.map((item) => {
          const active = item.id === activeId;
          return (
            <Anchor
              key={item.id}
              href={`#${item.id}`}
              size="sm"
              underline="never"
              c={active ? "folio" : "dimmed"}
              fw={active ? 650 : 400}
              style={{
                paddingLeft: item.level === 3 ? 12 : 0,
                borderLeft: active ? "2px solid var(--mantine-color-folio-filled)" : "2px solid transparent",
                paddingInlineStart: item.level === 3 ? 14 : 10,
              }}
            >
              {item.text}
            </Anchor>
          );
        })}
      </Stack>
    </Stack>
  );
}
