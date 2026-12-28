import type { BarPart, Category, CategoryCount, Spending, SpendingGroup, Tone } from "../types";

export const spendingGroups: SpendingGroup[] = [
	{ name: "food", tone: "clay", categories: ["groceries", "eating_out", "meal_deal", "coffee"] },
	{ name: "trips", tone: "sage", categories: ["transport", "travel"] },
	{ name: "subscriptions", tone: "plum", categories: ["subscriptions"] },
	{ name: "rest", tone: "ash", categories: ["shopping", "other"] },
];

export const spendingCategories: { category: Category; tone: Tone }[] = spendingGroups.flatMap(
	({ tone, categories }) => categories.map((category) => ({ category, tone })),
);

export function toneOf(category: Category): Tone {
	const [group] = spendingGroups.filter(({ categories }) => categories.includes(category));
	return group.tone;
}

export function groupParts(valueOf: (category: Category) => number): BarPart[] {
	return spendingGroups.map(({ tone, categories }) => ({
		tone,
		value: categories.reduce((sum, category) => sum + valueOf(category), 0),
	}));
}

export function categoriesOf(spending: Spending | null, date: string): CategoryCount[] {
	const day = spending === null ? undefined : spending.days.find((known) => known.date === date);
	return day === undefined ? [] : day.categories;
}
