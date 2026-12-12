import { Text } from "@mantine/core";
import { NextLink } from "@/components/NextLink";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";

export default function NotFound() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <main style={{ flex: 1, width: "min(100%, 680px)", margin: "0 auto", padding: "80px 24px" }}>
        <Text size="sm" c="dimmed" mb={8}>
          404
        </Text>
        <h1 className="folio-article__title">Page not found</h1>
        <Text mt="md" c="dimmed" maw={420}>
          The story may have been unpublished, renamed, or never existed.
        </Text>
        <NextLink href="/" mt="xl" display="inline-block" c="folio" underline="never" fw={600}>
          Back to home
        </NextLink>
      </main>
      <SiteFooter />
    </div>
  );
}
