"use client";

import { Anchor, Button, Container, Group, Text } from "@mantine/core";
import Link from "next/link";
import { ColorSchemeToggle } from "@/components/ColorSchemeToggle";
import { siteName } from "@/lib/format";

export function SiteHeader({ desk = false }: { desk?: boolean }) {
  return (
    <header className="folio-header">
      <Container size="lg" h={68}>
        <Group h="100%" justify="space-between" wrap="nowrap">
          <Anchor component={Link} href="/" underline="never" c="inherit">
            <Group gap="sm" wrap="nowrap">
              <Text ff="var(--font-serif), Georgia, serif" fz={26} fw={560} lh={1}>
                {siteName()}
              </Text>
              <Text visibleFrom="sm" size="xs" tt="uppercase" c="dimmed" style={{ letterSpacing: "0.18em" }}>
                {desk ? "Desk" : "Field notes"}
              </Text>
            </Group>
          </Anchor>
          <Group gap="sm" wrap="nowrap">
            <Anchor component={Link} href="/" c="inherit" underline="hover" size="sm">
              Writing
            </Anchor>
            <Button component={Link} href="/admin" radius="xl" size="compact-md">
              Desk
            </Button>
            <ColorSchemeToggle />
          </Group>
        </Group>
      </Container>
    </header>
  );
}

export function SiteFooter() {
  return (
    <footer style={{ marginTop: "auto", borderTop: "1px solid var(--mantine-color-default-border)" }}>
      <Container size="lg" py="lg">
        <Group justify="space-between">
          <Text size="sm" c="dimmed">
            Essays stay on the site.
          </Text>
          <Anchor component={Link} href="/admin" size="sm">
            Open the desk
          </Anchor>
        </Group>
      </Container>
    </footer>
  );
}
