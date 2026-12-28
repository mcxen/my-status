import Worker, { Live } from "../build/index.js";

const FEEDS = "http://127.0.0.1:8796";

// Workers AI has no local simulator.
const AI = {
	run: async (model, input, options) => {
		const response = await fetch(`${FEEDS}/ai/${model}`, {
			method: "POST",
			body: JSON.stringify({ input, options }),
		});
		if (!response.ok) throw new Error(`HTTP ${response.status}`);
		return response.json();
	},
	gateway: (id) => ({ getUrl: async (provider) => `${FEEDS}/gateway/${id}/${provider}` }),
};

export { Live };

export default class extends Worker {
	constructor(ctx, env) {
		super(ctx, { ...env, AI });
	}
}
