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
      {links.map((link) => (
        <Button
          key={link.href}
          component={Link}
          href={link.href}
          radius="xl"
          size="compact-md"
          variant={pathname === link.href ? "filled" : "default"}
        >
          {link.label}
        </Button>
      ))}
    </Group>
  );
}
