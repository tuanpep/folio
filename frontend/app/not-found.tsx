import Link from "next/link";
import { SiteHeader } from "@/components/SiteHeader";

export default function NotFound() {
  return (
    <div className="flex min-h-full flex-col">
      <SiteHeader />
      <main className="mx-auto flex w-full max-w-3xl flex-1 flex-col justify-center px-5 py-20">
        <p className="text-xs uppercase tracking-[0.22em] text-clay">404</p>
        <h1 className="mt-3 font-serif text-5xl text-ink">That note is not on the desk.</h1>
        <Link href="/" className="mt-6 text-pine-deep hover:underline">
          Back to the writing
        </Link>
      </main>
    </div>
  );
}
