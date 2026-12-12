"use client";

import { createTheme, type MantineColorsTuple } from "@mantine/core";

/** Medium-inspired green accent */
const folio: MantineColorsTuple = [
  "#eef8ee",
  "#d7efd7",
  "#b3e0b3",
  "#86cc86",
  "#57b357",
  "#3a9c3a",
  "#1a8917",
  "#177a14",
  "#146812",
  "#0f4f0e",
];

export const theme = createTheme({
  primaryColor: "folio",
  primaryShade: { light: 6, dark: 4 },
  fontFamily: 'var(--font-sans), "Helvetica Neue", Helvetica, Arial, sans-serif',
  fontFamilyMonospace: 'var(--font-mono), ui-monospace, monospace',
  headings: {
    fontFamily: 'var(--font-serif), Georgia, "Times New Roman", serif',
    fontWeight: "400",
    sizes: {
      h1: { fontSize: "2.625rem", lineHeight: "1.15", fontWeight: "400" },
      h2: { fontSize: "1.75rem", lineHeight: "1.25", fontWeight: "400" },
      h3: { fontSize: "1.35rem", lineHeight: "1.3", fontWeight: "400" },
    },
  },
  defaultRadius: "xl",
  white: "#ffffff",
  black: "#242424",
  colors: { folio },
  cursorType: "pointer",
  other: {
    readingWidth: "680px",
  },
});
