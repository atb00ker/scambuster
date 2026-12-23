import path from "node:path";
import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";

export default defineConfig({
  plugins: [pluginReact()],
  html: {
    title: "Scambuster",
    meta: {
      "color-scheme": "light dark",
      description:
        "Report a fake bank link in India without opening it, and find out who else to tell.",
      // Reports are private, so no other website learns that the person came from here.
      referrer: "no-referrer",
    },
    tags: [
      { tag: "html", attrs: { lang: "en" } },
      { tag: "link", attrs: { rel: "icon", href: "/icon.svg", type: "image/svg+xml" } },
    ],
  },
  server: {
    port: 4000,
  },
  resolve: {
    alias: {
      "@web": path.join(import.meta.dirname, "src"),
      "@contracts": path.join(import.meta.dirname, "../../packages/contracts/ts"),
    },
  },
});
