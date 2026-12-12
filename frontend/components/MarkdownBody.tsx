"use client";

import { ActionIcon, Code, CopyButton, Group, Text, Tooltip } from "@mantine/core";
import { IconCheck, IconCopy, IconLink } from "@tabler/icons-react";
import type { Components } from "react-markdown";
import ReactMarkdown from "react-markdown";
import rehypeHighlight from "rehype-highlight";
import remarkGfm from "remark-gfm";
import { slugifyHeading } from "@/lib/markdown";
import "highlight.js/styles/github-dark.css";

function textFromNode(node: React.ReactNode): string {
  if (node == null || typeof node === "boolean") return "";
  if (typeof node === "string" || typeof node === "number") return String(node);
  if (Array.isArray(node)) return node.map(textFromNode).join("");
  if (typeof node === "object" && "props" in node) {
    const props = (node as { props?: { children?: React.ReactNode } }).props;
    return textFromNode(props?.children);
  }
  return "";
}

function CodeBlock({ className, children }: { className?: string; children: React.ReactNode }) {
  const language = /language-([\w-]+)/.exec(className ?? "")?.[1] ?? "text";
  const code = textFromNode(children).replace(/\n$/, "");

  return (
    <div className="folio-code-block">
      <div className="folio-code-block__bar">
        <Text size="xs" tt="uppercase" style={{ letterSpacing: "0.08em", opacity: 0.7 }}>
          {language}
        </Text>
        <CopyButton value={code} timeout={1500}>
          {({ copied, copy }) => (
            <Tooltip label={copied ? "Copied" : "Copy"} withArrow>
              <ActionIcon
                size="sm"
                variant="light"
                color={copied ? "teal" : "gray"}
                onClick={copy}
                aria-label="Copy code"
              >
                {copied ? <IconCheck size={14} /> : <IconCopy size={14} />}
              </ActionIcon>
            </Tooltip>
          )}
        </CopyButton>
      </div>
      <pre>
        <code className={className}>{children}</code>
      </pre>
    </div>
  );
}

function Heading({
  level,
  children,
}: {
  level: 2 | 3;
  children: React.ReactNode;
}) {
  const text = textFromNode(children);
  const id = slugifyHeading(text) || "section";
  const Tag = level === 2 ? "h2" : "h3";

  return (
    <Tag id={id}>
      <Group gap={8} wrap="nowrap" justify="flex-start">
        <span>{children}</span>
        <a href={`#${id}`} aria-label={`Link to ${text}`} style={{ opacity: 0.45, lineHeight: 0 }}>
          <IconLink size={16} />
        </a>
      </Group>
    </Tag>
  );
}

const components: Components = {
  h2: ({ children }) => <Heading level={2}>{children}</Heading>,
  h3: ({ children }) => <Heading level={3}>{children}</Heading>,
  code: ({ className, children, ...props }) => {
    const isBlock = Boolean(className) || String(children).includes("\n");
    if (isBlock) {
      return <CodeBlock className={className}>{children}</CodeBlock>;
    }
    return (
      <Code {...props} className={className}>
        {children}
      </Code>
    );
  },
  pre: ({ children }) => <>{children}</>,
  a: ({ href, children }) => (
    <a href={href} target={href?.startsWith("http") ? "_blank" : undefined} rel="noreferrer">
      {children}
    </a>
  ),
  img: ({ src, alt }) => (
    // eslint-disable-next-line @next/next/no-img-element
    <img src={src ?? ""} alt={alt ?? ""} loading="lazy" />
  ),
};

export function MarkdownBody({ markdown }: { markdown: string }) {
  return (
    <div className="folio-md">
      <ReactMarkdown remarkPlugins={[remarkGfm]} rehypePlugins={[rehypeHighlight]} components={components}>
        {markdown}
      </ReactMarkdown>
    </div>
  );
}
