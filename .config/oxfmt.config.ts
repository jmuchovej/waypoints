import { defineConfig } from "oxfmt";

export default defineConfig({
  printWidth: 80,
  trailingComma: "all",
  sortPackageJson: true,
  sortImports: true,
  sortTailwindcss: true,
  bracketSameLine: true,
  singleQuote: false,
  vueIndentScriptAndStyle: true,
  tabWidth: 2,
  proseWrap: "always",
  bracketSpacing: true,
  embeddedLanguageFormatting: "auto",
  arrowParens: "always",
  endOfLine: "lf",
  experimentalOperatorPosition: "start",
  htmlWhitespaceSensitivity: "strict",
  insertFinalNewline: true,
  jsdoc: true,
  jsxSingleQuote: false,
  objectWrap: "preserve",
  quoteProps: "as-needed",
  semi: true,
  useTabs: false,
  singleAttributePerLine: false,
  svelte: false,
  astro: false,
  overrides: [
    { files: ["*.md"], options: { printWidth: 72 } },
    {
      files: ["*.test.ts", "*.spec.ts"],
      options: {
        printWidth: 120,
      },
    },
  ],
});
