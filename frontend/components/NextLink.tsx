"use client";

import { Anchor, type AnchorProps } from "@mantine/core";
import Link from "next/link";
import type { ReactNode } from "react";

type NextLinkProps = AnchorProps & { href: string; children?: ReactNode };

export function NextLink({ href, children, ...props }: NextLinkProps) {
  return (
    <Anchor component={Link} href={href} {...props}>
      {children}
    </Anchor>
  );
}
