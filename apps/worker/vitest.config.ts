import { defineConfig } from "vite-plus";

export default defineConfig({
	test: { include: ["tests/*.test.ts"], testTimeout: 20_000, fileParallelism: false },
});
