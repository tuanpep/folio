import { Container, Text, Title } from "@mantine/core";
import { NextLink } from "@/components/NextLink";
import { SiteHeader } from "@/components/SiteHeader";

export default function NotFound() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <Container size="sm" py={96} style={{ flex: 1 }}>
        <Text size="xs" tt="uppercase" c="teal" fw={700} style={{ letterSpacing: "0.18em" }}>
          404
        </Text>
        <Title order={1} mt="sm" fz={48}>
          That note is not on the desk.
        </Title>
        <NextLink href="/" mt="lg" display="inline-block">
          Back to the writing
        </NextLink>
      </Container>
    </div>
  );
}
