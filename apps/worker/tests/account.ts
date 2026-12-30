import { createHash, generateKeyPairSync, type KeyObject, sign } from "node:crypto";
import { createServer } from "node:http";
import { text } from "node:stream/consumers";
import type { Claims } from "./types";

export const ACCOUNT_PORT = 8797;
export const OWNER = "H28WOLHjZncQc43RDsdqapZN1CuP5war";

const ISSUER = `http://127.0.0.1:${ACCOUNT_PORT}`;
const KEY_ID = "key";

const { privateKey, publicKey } = generateKeyPairSync("ed25519");
const encoded = (part: object) => Buffer.from(JSON.stringify(part)).toString("base64url");

export const claims = (): Claims => ({
	iss: ISSUER,
	aud: "https://my-status.imsalt.workers.dev",
	sub: OWNER,
	exp: Math.floor(Date.now() / 1000) + 600,
});

export function signed(body: Claims, key: KeyObject): string {
	const content = `${encoded({ alg: "EdDSA", kid: KEY_ID })}.${encoded(body)}`;
	return `${content}.${sign(null, Buffer.from(content), key).toString("base64url")}`;
}

export const accessToken = (body: Claims) => signed(body, privateKey);

export class Account {
	user = OWNER;
	challenge = "";

	#server = createServer(async (req, res) => {
		const form = new URLSearchParams(await text(req));
		const answer = (code: number, body: object) => {
			res.writeHead(code, { "content-type": "application/json" });
			res.end(JSON.stringify(body));
		};
		if (req.url === "/jwks") {
			return answer(200, { keys: [{ ...publicKey.export({ format: "jwk" }), kid: KEY_ID, alg: "EdDSA" }] });
		}
		if (req.url === "/oauth2/userinfo") {
			const known = req.headers.authorization === "Bearer account_token";
			return known ? answer(200, { sub: this.user }) : answer(401, { error: "invalid_token" });
		}
		const verifier = String(form.get("code_verifier"));
		const proved = createHash("sha256").update(verifier).digest("base64url") === this.challenge;
		return proved && form.get("code") === "code"
			? answer(200, { access_token: "account_token", token_type: "Bearer" })
			: answer(400, { error: "invalid_grant" });
	}).listen(ACCOUNT_PORT);

	close() {
		this.#server.close();
	}
}
