import { locale } from "nsh";

export const monthName = (month: number) =>
	new Date(2026, month - 1, 1).toLocaleDateString(locale(), { month: "short" });

// The first of February 2026 is a Sunday.
export const weekdayName = (weekday: number) =>
	new Date(2026, 1, 1 + weekday).toLocaleDateString(locale(), { weekday: "narrow" });
