const labels: Record<string, string> = {
  draft: "Draft",
  scheduled: "Scheduled",
  published: "Published",
  queued: "Queued",
  processing: "Publishing",
  dry_run: "Dry run",
  failed: "Failed",
};

const tones: Record<string, string> = {
  draft: "bg-[#efe6d8] text-[#5c5348]",
  scheduled: "bg-[#f8e7c8] text-[#8a4b12]",
  published: "bg-foam text-pine-deep",
  queued: "bg-[#e4eef8] text-[#1d4e89]",
  processing: "bg-[#f8e7c8] text-[#8a4b12]",
  dry_run: "bg-[#ece7f6] text-[#4c3d78]",
  failed: "bg-[#fde4dc] text-[#9f2d16]",
};

export function StatusPill({ status }: { status: string }) {
  return (
    <span
      className={`inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium ${tones[status] ?? tones.draft}`}
    >
      {labels[status] ?? status}
    </span>
  );
}
