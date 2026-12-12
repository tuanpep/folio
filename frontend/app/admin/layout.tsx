import { Text } from "@mantine/core";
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
      <main
        style={{
          flex: 1,
          width: "min(100%, 1080px)",
          margin: "0 auto",
          padding: "32px 24px 64px",
          overflowX: "clip",
        }}
      >
        <div
          style={{
            display: "flex",
            flexWrap: "wrap",
            justifyContent: "space-between",
            gap: 16,
            alignItems: "flex-end",
            marginBottom: 28,
            paddingBottom: 20,
            borderBottom: "1px solid var(--folio-border)",
          }}
        >
          <div>
            <Text size="sm" c="dimmed">
              Writing desk
            </Text>
            <h1
              style={{
                margin: "4px 0 0",
                fontFamily: "var(--folio-read)",
                fontWeight: 400,
                fontSize: "2rem",
                letterSpacing: "-0.02em",
              }}
            >
              Your stories
            </h1>
          </div>
          <Suspense>
            <AdminNav />
          </Suspense>
        </div>
        {children}
      </main>
    </div>
  );
}
