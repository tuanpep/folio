import { Skeleton, Stack } from "@mantine/core";
import { SiteFooter, SiteHeader } from "@/components/SiteHeader";

export default function PostLoading() {
  return (
    <div className="folio-shell">
      <SiteHeader />
      <div className="folio-article" style={{ flex: 1 }}>
        <Stack gap="md">
          <Skeleton height={18} width={100} />
          <Skeleton height={52} width="90%" />
          <Skeleton height={28} width="65%" />
          <Skeleton height={280} mt="lg" radius={0} />
          <Skeleton height={18} width="100%" />
          <Skeleton height={18} width="95%" />
          <Skeleton height={18} width="88%" />
        </Stack>
      </div>
      <SiteFooter />
    </div>
  );
}
