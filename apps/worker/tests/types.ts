export type Worker = {
	output: string[];
	sql: (statements: string) => Promise<Json[][]>;
	stop: () => Promise<void>;
};

export type Json = string | number | boolean | null | Json[] | { [key: string]: Json };

export type Headers = Record<string, string>;

export type BankTransaction = {
	id: string;
	created: string;
	settled: string;
	amount: number;
	currency: string;
	description: string;
	merchant: { name: string } | null;
	category: string;
	decline_reason: string | null;
};

export type BankAnswer = { code: number; body: object };

export type Claims = { iss: string; aud: string; sub: string; exp: number };

export type Document = {
	paths: Record<string, Record<string, { security: Record<string, string[]>[] }>>;
};

export type Decision = {
	input: { state: Record<string, { merchant: string }>; questions: Record<string, object> };
	options: { gateway: { id: string; collectLog: boolean } };
};
