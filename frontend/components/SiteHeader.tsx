import Link from "next/link";
import { siteName } from "@/lib/format";

export function SiteHeader({ desk = false }: { desk?: boolean }) {
  return (
    <header className="border-b border-line bg-paper/90 backdrop-blur">
      <div className="mx-auto flex max-w-6xl items-center justify-between gap-6 px-5 py-4">
        <Link href="/" className="group flex items-baseline gap-3">
          <span className="font-serif text-2xl tracking-tight text-ink">{siteName()}</span>
          <span className="hidden text-xs uppercase tracking-[0.22em] text-muted sm:inline">
            {desk ? "Desk" : "Field notes"}
          </span>
        </Link>
        <nav className="flex items-center gap-5 text-sm">
          <Link href="/" className="text-ink hover:text-pine">
            Writing
          </Link>
          <Link
            href="/admin"
            className="rounded-full bg-ink px-3.5 py-1.5 text-paper hover:bg-pine-deep"
          >
            Desk
          </Link>
        </nav>
      </div>
    </header>
  );
}

export function SiteFooter() {
  return (
    <footer className="mt-auto border-t border-line">
      <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-5 py-6 text-sm text-muted">
        <p>Essays stay on the site. The Page post is the invitation.</p>
        <Link href="/admin" className="text-pine-deep hover:underline">
          Open the desk
        </Link>
      </div>
    </footer>
  );
}
