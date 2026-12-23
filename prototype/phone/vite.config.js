import { defineConfig } from "vite";

export default defineConfig({
  base: "/skbooks/",
  // scanner.ts is imported from ../app, whose node_modules may not be installed
  resolve: { dedupe: ["zxing-wasm"] },
});
