import { Container, Text, Title } from "@mantine/core";
import { NextLink } from "@/components/NextLink";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";

export default function NotFound() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <Container size="sm" py={96} style={{ flex: 1 }}>
        <Text size="xs" tt="uppercase" c="folio" fw={700} style={{ letterSpacing: "0.16em" }}>
          404
        </Text>
        <Title order={1} mt="sm" fz={48} style={{ letterSpacing: "-0.03em" }}>
          That note is not on the desk.
        </Title>
        <Text mt="md" c="dimmed" maw={420}>
          The article may have been unpublished, renamed, or never existed.
        </Text>
        <NextLink href="/" mt="xl" display="inline-block" fw={600}>
          Back to articles
        </NextLink>
      </Container>
      <SiteFooter />
    </div>
  );
}
