import { Suspense } from "react";
import { EditPostScreen } from "@/components/Editor";

export default function EditPostPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<div className="h-80 animate-pulse rounded-3xl bg-[#ebe4d8]" />}>
      <EditPostScreen params={params} />
    </Suspense>
  );
}
