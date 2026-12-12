"use client";

import { Button } from "@mantine/core";
import { notifications } from "@mantine/notifications";
import { IconLink } from "@tabler/icons-react";

export function ShareButton({ url }: { url: string }) {
  async function copy() {
    try {
      await navigator.clipboard.writeText(url);
      notifications.show({
        title: "Link copied",
        message: "Story URL is on your clipboard.",
        color: "folio",
      });
    } catch {
      notifications.show({
        title: "Could not copy",
        message: "Copy the URL from the address bar instead.",
        color: "red",
      });
    }
  }

  return (
    <Button
      variant="subtle"
      color="gray"
      radius="xl"
      size="compact-md"
      leftSection={<IconLink size={15} />}
      onClick={() => void copy()}
    >
      Copy link
    </Button>
  );
}
