import { Skeleton, Stack } from "@mantine/core";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";

export default function Loading() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <div style={{ width: "min(100%, 728px)", margin: "40px auto", padding: "0 24px", flex: 1 }}>
        <Stack gap="lg">
          <Skeleton height={28} width="35%" radius="xl" />
          <Skeleton height={88} radius="sm" />
          <Skeleton height={88} radius="sm" />
          <Skeleton height={88} radius="sm" />
        </Stack>
      </div>
      <SiteFooter />
    </div>
  );
}
