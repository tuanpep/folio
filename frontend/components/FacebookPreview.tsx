import { siteName } from "@/lib/format";

export function FacebookPreview({
  copy,
  imageUrl,
}: {
  copy: string;
  imageUrl: string | null;
}) {
  return (
    <article className="overflow-hidden rounded-2xl border border-[#d9dde3] bg-white text-[#1c1e21] shadow-[0_8px_30px_rgba(28,25,21,0.06)]">
      <div className="flex items-center gap-3 px-4 pt-4">
        <div className="flex h-10 w-10 items-center justify-center rounded-full bg-[#1877f2] text-sm font-semibold text-white">
          {siteName().slice(0, 1).toUpperCase()}
        </div>
        <div>
          <p className="text-sm font-semibold leading-tight">{siteName()}</p>
          <p className="text-xs text-[#65676b]">Just now · Facebook Page</p>
        </div>
      </div>
      <p className="whitespace-pre-wrap px-4 py-3 text-[15px] leading-snug">
        {copy.trim() || "The enhanced caption will land here. Edit it before you publish."}
      </p>
      {imageUrl ? (
        // User media is served by the API and is not a static import.
        // eslint-disable-next-line @next/next/no-img-element
        <img src={imageUrl} alt="" className="aspect-[1200/630] w-full object-cover" />
      ) : (
        <div className="flex aspect-[1200/630] items-center justify-center bg-[#f0f2f5] px-6 text-center text-sm text-[#65676b]">
          Generate or upload a cover and it will sit under the caption.
        </div>
      )}
      <div className="flex justify-between border-t border-[#e4e6eb] px-4 py-2 text-xs font-medium text-[#65676b]">
        <span>Like</span>
        <span>Comment</span>
        <span>Share</span>
      </div>
    </article>
  );
}
