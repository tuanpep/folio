"use client";

import { ActionIcon, Anchor, Button, Group, Text, UnstyledButton } from "@mantine/core";
import { spotlight } from "@mantine/spotlight";
import { IconSearch } from "@tabler/icons-react";
import Link from "next/link";
import { ColorSchemeToggle } from "@/components/ColorSchemeToggle";
import { SearchSpotlight } from "@/components/SearchSpotlight";
import { siteName } from "@/lib/format";

export function SiteHeader({ desk = false }: { desk?: boolean }) {
  return (
    <>
      <header className="folio-header">
        <div
          style={{
            width: "min(100%, 1192px)",
            margin: "0 auto",
            height: 57,
            padding: "0 24px",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 16,
          }}
        >
          <Group gap="lg" wrap="nowrap">
            <Anchor component={Link} href="/" underline="never" c="inherit">
              <Text className="folio-brand" fz={28}>
                {siteName()}
              </Text>
            </Anchor>
            {!desk ? (
              <Group gap="md" visibleFrom="sm">
                <Anchor component={Link} href="/" size="sm" c="dimmed" underline="never">
                  Home
                </Anchor>
                <Anchor component={Link} href="/topics" size="sm" c="dimmed" underline="never">
                  Topics
                </Anchor>
              </Group>
            ) : (
              <Text size="sm" c="dimmed">
                Desk
              </Text>
            )}
          </Group>

          <Group gap={8} wrap="nowrap">
            <UnstyledButton
              onClick={() => spotlight.open()}
              aria-label="Search"
              style={{
                display: "inline-flex",
                alignItems: "center",
                gap: 8,
                color: "var(--folio-muted)",
                padding: "6px 8px",
              }}
            >
              <IconSearch size={18} stroke={1.5} />
              <Text size="sm" visibleFrom="md" c="dimmed">
                Search
              </Text>
            </UnstyledButton>
            <ColorSchemeToggle />
            {desk ? (
              <Button component={Link} href="/" variant="default" radius="xl" size="compact-md">
                View site
              </Button>
            ) : (
              <Button component={Link} href="/admin" radius="xl" size="compact-md" color="folio">
                Write
              </Button>
            )}
          </Group>
        </div>
      </header>
      <SearchSpotlight />
    </>
  );
}

export function SiteFooter() {
  return (
    <footer className="folio-footer">
      <div
        style={{
          width: "min(100%, 1192px)",
          margin: "0 auto",
          padding: "28px 24px",
          display: "flex",
          flexWrap: "wrap",
          gap: 16,
          justifyContent: "space-between",
          alignItems: "center",
        }}
      >
        <Text size="sm" c="dimmed">
          {siteName()} — human stories & ideas from the desk.
        </Text>
        <Group gap="md">
          <Anchor component={Link} href="/" size="sm" c="dimmed" underline="never">
            Home
          </Anchor>
          <Anchor component={Link} href="/topics" size="sm" c="dimmed" underline="never">
            Topics
          </Anchor>
          <Anchor component={Link} href="/rss.xml" size="sm" c="dimmed" underline="never">
            RSS
          </Anchor>
          <Anchor component={Link} href="/admin" size="sm" c="dimmed" underline="never">
            Write
          </Anchor>
        </Group>
      </div>
    </footer>
  );
}

/** Compact icon-only search used in dense toolbars. */
export function SearchIconButton() {
  return (
    <ActionIcon variant="subtle" radius="xl" aria-label="Search" onClick={() => spotlight.open()}>
      <IconSearch size={18} />
    </ActionIcon>
  );
}
