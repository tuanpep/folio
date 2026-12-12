"use client";

import { useWindowEvent, useWindowScroll } from "@mantine/hooks";
import { useCallback, useState } from "react";

export function ReadingProgress() {
  const [scroll] = useWindowScroll();
  const [viewportH, setViewportH] = useState(0);

  const onResize = useCallback(() => {
    setViewportH(window.innerHeight);
  }, []);

  useWindowEvent("resize", onResize);

  let progress = 0;
  if (typeof document !== "undefined") {
    const article = document.querySelector("[data-folio-article]");
    if (!article) {
      const max = document.documentElement.scrollHeight - (viewportH || window.innerHeight);
      progress = max > 0 ? Math.min(1, scroll.y / max) : 0;
    } else {
      const rect = article.getBoundingClientRect();
      const total = rect.height - (viewportH || window.innerHeight);
      const consumed = Math.min(Math.max(-rect.top, 0), Math.max(total, 1));
      progress = total > 0 ? consumed / total : 0;
    }
  }

  return <div className="folio-progress" style={{ width: `${progress * 100}%` }} aria-hidden />;
}
