"use client";

import { createTheme, type MantineColorsTuple } from "@mantine/core";

const folio: MantineColorsTuple = [
  "#f0fdfa",
  "#ccfbf1",
  "#99f6e4",
  "#5eead4",
  "#2dd4bf",
  "#14b8a6",
  "#0d9488",
  "#0f766e",
  "#115e59",
  "#134e4a",
];

export const theme = createTheme({
  primaryColor: "folio",
  primaryShade: { light: 7, dark: 4 },
  fontFamily: 'var(--font-sans), "Segoe UI", sans-serif',
  fontFamilyMonospace: 'var(--font-mono), ui-monospace, monospace',
  headings: {
    fontFamily: 'var(--font-sans), "Segoe UI", sans-serif',
    fontWeight: "650",
    sizes: {
      h1: { fontSize: "2.75rem", lineHeight: "1.1" },
      h2: { fontSize: "1.85rem", lineHeight: "1.2" },
      h3: { fontSize: "1.35rem", lineHeight: "1.3" },
    },
  },
  defaultRadius: "md",
  white: "#fafafa",
  black: "#0a0a0a",
  colors: { folio },
  cursorType: "pointer",
  autoContrast: true,
  luminanceThreshold: 0.35,
  other: {
    readingFont: 'var(--font-reading), Georgia, serif',
    maxReadWidth: "70ch",
  },
  components: {
    Title: {
      defaultProps: {
        c: "var(--mantine-color-text)",
      },
    },
  },
});
