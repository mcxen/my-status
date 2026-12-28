import { defineConfig } from "vite-plus";

const generated = [
	"**/.nsh/**",
	"**/.cloudflare/**",
	"**/build/**",
	"**/dist/**",
	"target/**",
	"packages/ui/src/types/protocol.ts",
	"apps/web/public/api/openapi.json",
];

export default defineConfig({
	lint: { ignorePatterns: generated, options: { typeAware: true, typeCheck: true } },
	fmt: { useTabs: true, printWidth: 110, ignorePatterns: generated },
});
