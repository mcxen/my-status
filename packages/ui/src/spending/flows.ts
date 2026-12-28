import { t } from "nsh/i18n";
import type { BarPart, Category, SpendingFlows, Tone } from "../types";
import { spendingGroups } from "./groups";

type Week = { name: string; parts: BarPart[] };

export function spendingFlows(weeks: Week[], countOf: (category: Category) => number): SpendingFlows {
	const groups = spendingGroups
		.map(({ tone, categories }) => ({
			tone,
			categories: categories
				.map((category) => ({ category, count: countOf(category) }))
				.filter(({ count }) => count > 0),
		}))
		.filter(({ categories }) => categories.length > 0);
	const groupAt = (tone: Tone) => weeks.length + groups.findIndex((group) => group.tone === tone);
	const leaves = groups.flatMap(({ tone, categories }) =>
		categories.map(({ category, count }) => ({ tone, category, count })),
	);
	return {
		nodes: [
			...weeks.map(({ name, parts }) => ({
				name: `${name}  ${parts.reduce((sum, { value }) => sum + value, 0)}`,
				tone: null,
			})),
			...groups.map(({ tone }) => ({ name: "", tone })),
			...leaves.map(({ tone, category, count }) => ({
				name: `${t(`status.spending.category.${category}`)}  ${count}`,
				tone,
			})),
		],
		links: [
			...weeks.flatMap(({ parts }, source) =>
				parts
					.filter(({ value }) => value > 0)
					.map(({ tone, value }) => ({ source, target: groupAt(tone), value })),
			),
			...leaves.map(({ tone, count }, index) => ({
				source: groupAt(tone),
				target: weeks.length + groups.length + index,
				value: count,
			})),
		],
	};
}
