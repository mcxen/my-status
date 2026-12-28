import { cloudflare } from "@cloudflare/vite-plugin";
import { defineConfig, type Plugin } from "vite-plus";

/**
 * worker-build writes `import source`, which Vite turns into a fetch and a compile at runtime.
 * Workers forbid that: the module has to reach the Cloudflare plugin as a plain import.
 */
const compiledWasm: Plugin = {
	name: "compiled-wasm",
	enforce: "pre",
	transform: {
		filter: { id: /build\/index_bg\.js$/ },
		handler: (code) => code.replace("import source wasmModule from", "import wasmModule from"),
	},
};

export default defineConfig({
	publicDir: "../web/dist/Pleasure1234",
	plugins: [
		compiledWasm,
		cloudflare({ persistState: process.env.PERSIST_TO ? { path: process.env.PERSIST_TO } : true }),
	],
});
