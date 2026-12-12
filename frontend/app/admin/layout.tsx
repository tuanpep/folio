import { Container, Stack, Text, Title } from "@mantine/core";
import type { Metadata } from "next";
import { Suspense } from "react";
import { AdminNav } from "@/components/AdminNav";
import { SiteHeader } from "@/components/SiteHeader";

export const metadata: Metadata = {
  title: "Desk",
  robots: { index: false, follow: false },
};

export default function AdminLayout({ children }: { children: React.ReactNode }) {
  return (
    <div className="folio-shell">
      <SiteHeader desk />
      <Container size="lg" py="xl" style={{ flex: 1, width: "100%", maxWidth: "100%", overflowX: "clip" }}>
        <Stack gap="lg">
          <div
            style={{
              display: "flex",
              flexWrap: "wrap",
              justifyContent: "space-between",
              gap: 16,
              alignItems: "flex-end",
            }}
          >
            <div>
              <Text size="xs" tt="uppercase" c="folio" fw={700} style={{ letterSpacing: "0.16em" }}>
                Desk
              </Text>
              <Title order={1} mt={4} fz={34} style={{ letterSpacing: "-0.03em" }}>
                Write the note.
              </Title>
            </div>
            <Suspense>
              <AdminNav />
            </Suspense>
          </div>
          {children}
        </Stack>
      </Container>
    </div>
  );
}
