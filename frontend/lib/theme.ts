"use client";

import { createTheme, type MantineColorsTuple } from "@mantine/core";

const teal: MantineColorsTuple = [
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
  primaryColor: "teal",
  primaryShade: { light: 7, dark: 4 },
  fontFamily: 'var(--font-sans), "Segoe UI", sans-serif',
  headings: {
    fontFamily: 'var(--font-serif), Georgia, serif',
    fontWeight: "560",
  },
  defaultRadius: "md",
  white: "#f7f4ef",
  black: "#1c1915",
  colors: { teal },
  cursorType: "pointer",
});
