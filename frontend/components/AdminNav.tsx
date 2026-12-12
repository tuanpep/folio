"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

const links = [
  { href: "/admin", label: "Posts" },
  { href: "/admin/posts/new", label: "New note" },
  { href: "/admin/deliveries", label: "Deliveries" },
];

export function AdminNav() {
  const pathname = usePathname();
  return (
    <nav className="flex flex-wrap gap-2">
      {links.map((link) => {
        const active = pathname === link.href;
        return (
          <Link
            key={link.href}
            href={link.href}
            className={`rounded-full px-3.5 py-1.5 text-sm ${
              active ? "bg-ink text-paper" : "bg-card text-ink ring-1 ring-line hover:bg-foam"
            }`}
          >
            {link.label}
          </Link>
        );
      })}
    </nav>
  );
}
