"use client";

import { Anchor, Button, Container, Group, Kbd, Text, UnstyledButton } from "@mantine/core";
import { spotlight } from "@mantine/spotlight";
import { IconRss, IconSearch } from "@tabler/icons-react";
import Link from "next/link";
import { ColorSchemeToggle } from "@/components/ColorSchemeToggle";
import { SearchSpotlight } from "@/components/SearchSpotlight";
import { siteDescription, siteName } from "@/lib/format";

export function SiteHeader({ desk = false }: { desk?: boolean }) {
  return (
    <>
      <header className="folio-header">
        <Container size="lg" h={64}>
          <Group h="100%" justify="space-between" wrap="nowrap" gap="md">
            <Anchor component={Link} href="/" underline="never" c="inherit">
              <Group gap={10} wrap="nowrap">
                <Text fw={750} fz={22} lh={1} style={{ letterSpacing: "-0.03em" }}>
                  {siteName()}
                </Text>
                <Text visibleFrom="sm" size="xs" c="dimmed" tt="uppercase" style={{ letterSpacing: "0.16em" }}>
                  {desk ? "Desk" : "Journal"}
                </Text>
              </Group>
            </Anchor>

            <Group gap="xs" wrap="nowrap">
              {!desk ? (
                <>
                  <Anchor component={Link} href="/" size="sm" c="inherit" underline="hover" visibleFrom="xs">
                    Articles
                  </Anchor>
                  <Anchor component={Link} href="/topics" size="sm" c="inherit" underline="hover" visibleFrom="sm">
                    Topics
                  </Anchor>
                  <Anchor
                    component={Link}
                    href="/rss.xml"
                    size="sm"
                    c="inherit"
                    underline="hover"
                    visibleFrom="md"
                    style={{ display: "inline-flex", alignItems: "center", gap: 6 }}
                  >
                    <IconRss size={14} />
                    RSS
                  </Anchor>
                </>
              ) : (
                <Anchor component={Link} href="/" size="sm" c="inherit" underline="hover">
                  View site
                </Anchor>
              )}

              <UnstyledButton
                onClick={() => spotlight.open()}
                aria-label="Search articles"
                style={{
                  display: "inline-flex",
                  alignItems: "center",
                  gap: 8,
                  border: "1px solid var(--folio-hairline)",
                  borderRadius: 10,
                  padding: "6px 10px",
                  background: "color-mix(in srgb, var(--mantine-color-body) 70%, transparent)",
                }}
              >
                <IconSearch size={15} stroke={1.5} />
                <Text size="sm" c="dimmed" visibleFrom="sm">
                  Search
                </Text>
                <Group gap={4} visibleFrom="md">
                  <Kbd size="xs">⌘</Kbd>
                  <Kbd size="xs">K</Kbd>
                </Group>
              </UnstyledButton>

              <ColorSchemeToggle />

              <Button component={Link} href="/admin" radius="md" size="compact-md" variant={desk ? "light" : "filled"}>
                Desk
              </Button>
            </Group>
          </Group>
        </Container>
      </header>
      <SearchSpotlight />
    </>
  );
}

export function SiteFooter() {
  const name = siteName();
  return (
    <footer style={{ marginTop: "auto", borderTop: "1px solid var(--folio-hairline)" }}>
      <Container size="lg" py={40}>
        <Group justify="space-between" align="flex-start" gap="xl" wrap="wrap">
          <div style={{ maxWidth: 420 }}>
            <Text fw={700} fz={18} style={{ letterSpacing: "-0.02em" }}>
              {name}
            </Text>
            <Text mt={8} size="sm" c="dimmed">
              {siteDescription()} Built for long-form notes that stay on your site.
            </Text>
          </div>
          <Group gap="lg">
            <Anchor component={Link} href="/" size="sm" c="dimmed">
              Articles
            </Anchor>
            <Anchor component={Link} href="/topics" size="sm" c="dimmed">
              Topics
            </Anchor>
            <Anchor component={Link} href="/rss.xml" size="sm" c="dimmed">
              RSS feed
            </Anchor>
            <Anchor component={Link} href="/admin" size="sm" c="dimmed">
              Desk
            </Anchor>
          </Group>
        </Group>
      </Container>
    </footer>
  );
}
