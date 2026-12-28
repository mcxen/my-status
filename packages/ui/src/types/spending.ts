import type { Tone } from "./figure";
import type { Category } from "./protocol";

export type SpendingGroupName = "food" | "trips" | "subscriptions" | "rest";

export type SpendingGroup = { name: SpendingGroupName; tone: Tone; categories: Category[] };

export type SpendingNode = { name: string; tone: Tone | null };

export type SpendingFlows = {
	nodes: SpendingNode[];
	links: { source: number; target: number; value: number }[];
};
