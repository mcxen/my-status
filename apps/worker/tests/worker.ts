import { spawn } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { vi } from "vite-plus/test";
import type { Headers, Json, Worker } from "./types";

export const ORIGIN = "http://127.0.0.1:8798";

const DATABASES = `${ORIGIN}/cdn-cgi/local/explorer/api/d1/database`;

export async function startWorker(): Promise<Worker> {
	const state = await mkdtemp(join(tmpdir(), "my-status-"));
	const child = spawn(
		"pnpm",
		["exec", "cf", "dev", "--mode", "test", "--port", "8798", "--host", "127.0.0.1"],
		{
			env: {
				...process.env,
				PERSIST_TO: state,
				CF_AIG_TOKEN: "gateway-token",
				MONZO_CLIENT_ID: "client",
				MONZO_CLIENT_SECRET: "secret",
			},
			detached: true,
		},
	);
	const output: string[] = [];
	child.stdout.on("data", (chunk) => output.push(String(chunk)));
	child.stderr.on("data", (chunk) => output.push(String(chunk)));
	await vi.waitFor(
		async () => {
			if (child.exitCode !== null) throw new Error(output.join(""));
			await fetch(`${ORIGIN}/api/nothing`);
		},
		{ timeout: 30_000, interval: 200 },
	);
	const databases: { result: { uuid: string }[] } = await (await fetch(DATABASES)).json();
	const sql = async (statements: string) => {
		const rows: Json[][] = [];
		for (const { uuid } of databases.result) {
			const answer = await fetch(`${DATABASES}/${uuid}/raw`, {
				method: "POST",
				headers: { "content-type": "application/json" },
				body: JSON.stringify({ sql: statements }),
			});
			if (!answer.ok) throw new Error(await answer.text());
			const { result }: { result: { results: { rows: Json[][] } }[] } = await answer.json();
			rows.push(...result.flatMap(({ results }) => results.rows));
		}
		return rows;
	};
	await sql(await readFile(new URL("../schema.sql", import.meta.url), "utf8"));
	return {
		output,
		sql,
		async stop() {
			process.kill(-Number(child.pid));
			await rm(state, { recursive: true });
		},
	};
}

export const NOBODY: Headers = {};
export const bearer = (session: string): Headers => ({ authorization: `Bearer ${session}` });

export const send = (method: string, path: string, headers: Headers, body: Json) =>
	fetch(ORIGIN + path, {
		method,
		headers,
		body: method === "GET" || method === "DELETE" ? null : JSON.stringify(body),
		redirect: "manual",
	});

export const get = (path: string, headers: Headers) => send("GET", path, headers, null);

export const importTransactions = () => fetch(`${ORIGIN}/cdn-cgi/local/scheduled`);
