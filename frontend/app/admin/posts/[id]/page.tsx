import { Skeleton } from "@mantine/core";
import { Suspense } from "react";
import { EditPostScreen } from "@/components/Editor";

export default function EditPostPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<Skeleton height={480} radius="lg" />}>
      <EditPostScreen params={params} />
    </Suspense>
  );
}
