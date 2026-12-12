import { Container, Skeleton, Stack } from "@mantine/core";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";

export default function PostLoading() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <Container size="lg" py={48} style={{ flex: 1 }}>
        <Stack gap="md" maw={760}>
          <Skeleton height={18} width={120} radius="sm" />
          <Skeleton height={48} width="90%" radius="md" />
          <Skeleton height={24} width="60%" radius="sm" />
          <Skeleton height={320} mt="lg" radius="md" />
          <Skeleton height={18} width="100%" radius="sm" />
          <Skeleton height={18} width="95%" radius="sm" />
          <Skeleton height={18} width="88%" radius="sm" />
        </Stack>
      </Container>
      <SiteFooter />
    </div>
  );
}
