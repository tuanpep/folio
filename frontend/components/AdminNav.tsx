"use client";

import { Button, Group } from "@mantine/core";
import Link from "next/link";
import { usePathname } from "next/navigation";

const links = [
  { href: "/admin", label: "Posts" },
  { href: "/admin/posts/new", label: "New note" },
];

export function AdminNav() {
  const pathname = usePathname();
  return (
    <Group gap="xs">
      {links.map((link) => {
        const active = pathname === link.href;
        return (
          <Button
            key={link.href}
            component={Link}
            href={link.href}
            radius="md"
            size="compact-md"
            variant={active ? "filled" : "default"}
          >
            {link.label}
          </Button>
        );
      })}
    </Group>
  );
}
