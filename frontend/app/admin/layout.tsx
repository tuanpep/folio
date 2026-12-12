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
    <div className="flex min-h-full flex-col">
      <SiteHeader desk />
      <div className="mx-auto flex w-full max-w-6xl flex-1 flex-col px-5 py-8">
        <div className="mb-8 flex flex-wrap items-end justify-between gap-4">
          <div>
            <p className="text-xs uppercase tracking-[0.22em] text-clay">Desk</p>
            <h1 className="mt-1 font-serif text-4xl text-ink">Publish the note, then the post.</h1>
          </div>
          <Suspense fallback={<div className="h-9 w-48 rounded-full bg-[#ebe4d8]" />}>
            <AdminNav />
          </Suspense>
        </div>
        {children}
      </div>
    </div>
  );
}
