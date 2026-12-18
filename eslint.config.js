import js from "@eslint/js";
import tseslint from "typescript-eslint";

export default tseslint.config(
  {
    ignores: ["dist/", "target/", "src-tauri/", "node_modules/", "examples/"],
  },
  js.configs.recommended,
  ...tseslint.configs.strict,
  {
    files: ["scripts/**/*.mjs"],
    languageOptions: {
      globals: { console: "readonly", process: "readonly", URL: "readonly" },
    },
  },
  {
    files: ["src/**/*.ts"],
    rules: {
      // Document values are untrusted: the UI builds DOM nodes and sets textContent only.
      "no-restricted-properties": [
        "error",
        { property: "innerHTML", message: "Use textContent and DOM nodes." },
        { property: "outerHTML", message: "Use textContent and DOM nodes." },
        { property: "insertAdjacentHTML", message: "Use DOM nodes." },
      ],
      "no-restricted-globals": [
        "error",
        { name: "fetch", message: "The app makes no network requests." },
        { name: "XMLHttpRequest", message: "The app makes no network requests." },
        { name: "WebSocket", message: "The app makes no network requests." },
      ],
      "no-eval": "error",
      "no-implied-eval": "error",
      "no-new-func": "error",
    },
  },
);
