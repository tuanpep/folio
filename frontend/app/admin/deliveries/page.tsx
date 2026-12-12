"use client";

import Link from "next/link";
import { useEffect, useState } from "react";
import { StatusPill } from "@/components/StatusPill";
import { listDeliveries, retryDelivery } from "@/lib/api";
import { formatDate } from "@/lib/format";
import type { SocialDelivery } from "@/lib/types";

export default function DeliveriesPage() {
  const [rows, setRows] = useState<SocialDelivery[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  useEffect(() => {
    listDeliveries()
      .then((result) => setRows(result.deliveries))
      .catch((err: unknown) => setError(err instanceof Error ? err.message : "Could not load deliveries"));
  }, []);

  async function retry(id: string) {
    setBusy(id);
    setError(null);
    try {
      const updated = await retryDelivery(id);
      setRows((current) => current?.map((row) => (row.id === id ? updated : row)) ?? [updated]);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Retry failed");
    } finally {
      setBusy(null);
    }
  }

  if (error && !rows) {
    return <p className="rounded-2xl bg-[#fde4dc] px-4 py-3 text-sm text-[#9f2d16]">{error}</p>;
  }
  if (!rows) return <div className="h-64 animate-pulse rounded-3xl bg-[#ebe4d8]" />;

  return (
    <div className="space-y-4">
      {error ? <p className="rounded-2xl bg-[#fde4dc] px-4 py-3 text-sm text-[#9f2d16]">{error}</p> : null}
      {rows.length === 0 ? (
        <p className="rounded-3xl border border-dashed border-line bg-card px-5 py-10">
          No Page deliveries yet. Publish a note and one will show up here.
        </p>
      ) : (
        <ul className="space-y-4">
          {rows.map((row) => (
            <li key={row.id} className="rounded-3xl border border-line bg-card p-5">
              <div className="flex flex-wrap items-center gap-3">
                <Link href={`/admin/posts/${row.post_id}`} className="font-serif text-2xl hover:text-pine-deep">
                  {row.post_title}
                </Link>
                <StatusPill status={row.status} />
                <span className="text-sm text-muted">{formatDate(row.updated_at)}</span>
              </div>
              <p className="mt-3 line-clamp-3 whitespace-pre-wrap text-sm text-[#3f3a33]">{row.copy}</p>
              {row.last_error ? <p className="mt-2 text-sm text-[#9f2d16]">{row.last_error}</p> : null}
              {row.external_post_id ? (
                <p className="mt-2 text-sm text-muted">External id {row.external_post_id}</p>
              ) : null}
              <p className="mt-2 text-xs text-muted">{row.attempts.length} recorded attempts</p>
              {row.status === "failed" || row.status === "dry_run" ? (
                <button
                  type="button"
                  className="mt-3 rounded-full bg-ink px-4 py-2 text-sm text-paper disabled:opacity-60"
                  disabled={busy === row.id}
                  onClick={() => retry(row.id)}
                >
                  {busy === row.id ? "Retrying…" : "Retry"}
                </button>
              ) : null}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
