import { type HealthHistory, localDate } from "my-status-ui";
import { expect, test } from "nsh/test";
import { healthRanges, healthReading, healthSeries, healthTrend } from "../src/health/series";

const all = healthRanges[2];

const dates = Array.from({ length: 200 }, (_, index) => localDate(Date.now() - (199 - index) * 86_400_000));

const historyOf = (months: string[]): HealthHistory => ({
	nights: [],
	heartRate: [],
	days: dates.map((date) => ({
		date,
		stepCount: 2182,
		asleepMinutes: 421,
		appleExerciseMinutes: null,
	})),
	months: months.map((start) => ({
		start,
		averageStepCount: 2182,
		averageAsleepMinutes: 421,
		averageAppleExerciseMinutes: null,
	})),
});

const recentMonths = [...new Set(dates.map((date) => `${date.slice(0, 7)}-01`))];

test("exact numbers", () => {
	const [sleep, steps] = healthSeries(historyOf(recentMonths));
	const valueOf = (series: typeof sleep) => healthReading(healthTrend(series, all), null).value;
	expect([valueOf(sleep), valueOf(steps)]).toEqual(["7 h 1 min", "2,182"]);
});

test("whole history by week", () => {
	const [sleep] = healthSeries(historyOf(recentMonths));
	const { step, points } = healthTrend(sleep, all);
	expect(step).toBe("week");
	expect([29, 30]).toContain(points.length);
	expect(points.every(({ value }) => value === 421)).toBe(true);
});

test("a history of years by month", () => {
	const years = [2025, 2026].flatMap((year) =>
		Array.from({ length: 12 }, (_, month) => `${year}-${String(month + 1).padStart(2, "0")}-01`),
	);
	const [sleep] = healthSeries(historyOf(years));
	expect(healthTrend(sleep, all).step).toBe("month");
});
