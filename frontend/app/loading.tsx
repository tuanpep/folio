import { Container, Skeleton, Stack } from "@mantine/core";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";

export default function Loading() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <Container size="lg" py={56} style={{ flex: 1 }}>
        <Stack gap="md">
          <Skeleton height={18} width={120} radius="sm" />
          <Skeleton height={56} width="70%" radius="md" />
          <Skeleton height={24} width="50%" radius="sm" />
          <Skeleton height={320} mt="xl" radius="md" />
        </Stack>
      </Container>
      <SiteFooter />
    </div>
  );
}
