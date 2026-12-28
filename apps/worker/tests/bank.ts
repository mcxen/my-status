import { createServer } from "node:http";
import { text } from "node:stream/consumers";
import type { BankAnswer, BankTransaction } from "./types";

export const BANK_PORT = 8799;

export class Bank {
	approved = false;
	tokenValid = true;
	revoked = false;
	pages = 0;
	grants: string[] = [];
	webhooks: string[] = [];
	loggedOut = false;
	transactions: BankTransaction[] = [];

	#server = createServer(async (req, res) => {
		const form = new URLSearchParams(await text(req));
		const { code, body } = this.#answer(new URL(String(req.url), "http://bank"), form);
		res.writeHead(code, { "content-type": "application/json" });
		res.end(JSON.stringify(body));
	}).listen(BANK_PORT);

	#answer(url: URL, form: URLSearchParams): BankAnswer {
		if (url.pathname === "/oauth2/token") {
			this.grants.push(String(form.get("grant_type")));
			if (this.revoked) return { code: 400, body: { error: "invalid_grant" } };
			const turn = this.grants.length;
			return {
				code: 200,
				body: {
					access_token: `access_${turn}`,
					client_id: "client",
					expires_in: 21600,
					refresh_token: `refresh_${turn}`,
					token_type: "Bearer",
					user_id: "user",
				},
			};
		}
		if (!this.tokenValid) return { code: 401, body: { error: "invalid_token" } };
		if (!this.approved) return { code: 403, body: { code: "forbidden.insufficient_permissions" } };
		if (url.pathname === "/oauth2/logout") {
			this.loggedOut = true;
			return { code: 200, body: {} };
		}
		if (url.pathname === "/webhooks") {
			this.webhooks.push(String(form.get("url")));
			return { code: 200, body: { webhook: { id: "webhook", account_id: "acc_1" } } };
		}
		if (url.pathname === "/webhooks/webhook") {
			this.webhooks.pop();
			return { code: 200, body: {} };
		}
		if (url.pathname === "/accounts") {
			return { code: 200, body: { accounts: [{ id: "acc_1", description: "", created: "" }] } };
		}
		this.pages += 1;
		const start = this.transactions.findIndex(({ id }) => id === url.searchParams.get("since")) + 1;
		return { code: 200, body: { transactions: this.transactions.slice(start, start + 100) } };
	}

	close() {
		this.#server.close();
	}
}
