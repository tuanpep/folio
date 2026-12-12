"use client";

import { Badge } from "@mantine/core";

export function StatusBadge({ status }: { status: string }) {
  const color = status === "published" ? "teal" : status === "scheduled" ? "yellow" : "gray";
  return (
    <Badge variant="light" color={color} tt="capitalize">
      {status}
    </Badge>
  );
}
