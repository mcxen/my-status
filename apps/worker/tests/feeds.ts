import { createServer } from "node:http";
import { json } from "node:stream/consumers";
import type { Decision } from "./types";

export const FEEDS_PORT = 8796;

const COLUMNS = "KEY,FREQ,CURRENCY,CURRENCY_DENOM,EXR_TYPE,EXR_SUFFIX,TIME_PERIOD,OBS_VALUE";

const rate = (currency: string, value: number) =>
	`EXR.D.${currency}.EUR.SP00.A,D,${currency},EUR,SP00,A,2026-12-28,${value}`;

export class Feeds {
	working = true;
	decisions: Decision[] = [];

	#server = createServer(async (req, res) => {
		if (!this.working) return res.writeHead(500).end();
		if (String(req.url).startsWith("/rates"))
			return res.end([COLUMNS, rate("CNY", 7.1355), rate("GBP", 0.83538), rate("USD", 1.0677)].join("\n"));
		if (req.url === "/ai/typesafe/jev") {
			const decision: Decision = Object(await json(req));
			this.decisions.push(decision);
			const answers = Object.entries(decision.input.state).map(([key, { merchant }]) => [
				key,
				{ type: "choice", choice: merchant === "Secret Cafe" ? "coffee" : "shopping", confidence: 0.9 },
			]);
			return res.end(JSON.stringify({ result: { answers: Object.fromEntries(answers) } }));
		}
		if (req.headers["cf-aig-authorization"] !== "Bearer gateway-token") return res.writeHead(401).end();
		if (req.url === "/gateway/default/custom-opencode/usage") {
			const window = { status: "ok", percent: 12.5, resetsAt: "2026-12-29T00:00:00.000Z" };
			return res.end(JSON.stringify({ usage: { rolling: window, weekly: window, monthly: window } }));
		}
		if (req.url === "/gateway/default/deepseek/user/balance")
			return res.end(
				JSON.stringify({
					balance_infos: [{ currency: "CNY", total_balance: "42.50", granted_balance: "9" }],
				}),
			);
		return res.writeHead(500).end();
	}).listen(FEEDS_PORT);

	close() {
		this.#server.close();
	}
}
