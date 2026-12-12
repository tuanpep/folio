import { Skeleton, Stack } from "@mantine/core";

export default function AdminLoading() {
  return (
    <Stack gap="md">
      <Skeleton height={88} radius="md" />
      <Skeleton height={48} radius="md" />
      <Skeleton height={280} radius="md" />
    </Stack>
  );
}
