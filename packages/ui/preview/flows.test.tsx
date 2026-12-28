import { type Category, groupParts } from "my-status-ui";
import { expect, test } from "nsh/test";
import { spendingFlows } from "../src/spending/flows";

test("purchases from weeks to categories", () => {
	const counts = new Map<Category, number>([
		["coffee", 2],
		["travel", 1],
	]);
	const countOf = (category: Category) => Number(counts.has(category) ? counts.get(category) : 0);
	const { nodes, links } = spendingFlows([{ name: "Dec 1", parts: groupParts(countOf) }], countOf);
	expect(nodes.map(({ name }) => name)).toEqual(["Dec 1  3", "", "", "Coffee  2", "Travel  1"]);
	expect(links).toEqual([
		{ source: 0, target: 1, value: 2 },
		{ source: 0, target: 2, value: 1 },
		{ source: 1, target: 3, value: 2 },
		{ source: 2, target: 4, value: 1 },
	]);
});
