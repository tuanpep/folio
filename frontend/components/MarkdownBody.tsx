"use client";

import { Typography } from "@mantine/core";
import ReactMarkdown from "react-markdown";
import rehypeHighlight from "rehype-highlight";
import remarkGfm from "remark-gfm";
import "highlight.js/styles/github-dark.css";

export function MarkdownBody({ markdown }: { markdown: string }) {
  return (
    <Typography className="folio-md">
      <ReactMarkdown remarkPlugins={[remarkGfm]} rehypePlugins={[rehypeHighlight]}>
        {markdown}
      </ReactMarkdown>
    </Typography>
  );
}
