import { type HealthHistory, localDate } from "my-status-ui";
import { expect, test } from "nsh/test";
import { receiptOf } from "../src/receipt/contents";

const day = (ago: number) => localDate(Date.now() - ago * 86_400_000);

test("receipt without readings of the day", () => {
	const history: HealthHistory = {
		days: [{ date: day(1), stepCount: 2200, asleepMinutes: 420, appleExerciseMinutes: 0 }],
		nights: [
			{
				date: day(1),
				spans: [
					{ stage: "asleepCore", minutes: 300.4 },
					{ stage: "awake", minutes: 5 },
					{ stage: "asleepDeep", minutes: 120 },
				],
			},
		],
		heartRate: [
			{ start: Date.now() - 1_800_000, average: 61, minimum: 48.6, maximum: 80 },
			{ start: Date.now(), average: 72, minimum: 58, maximum: 104.2 },
		],
		months: [
			{
				start: `${day(1).slice(0, 7)}-01`,
				averageStepCount: 2200,
				averageAsleepMinutes: 420,
				averageAppleExerciseMinutes: 0,
			},
		],
	};
	const source = {
		presence: null,
		notice: "In the library",
		map: null,
		history,
		spending: null,
		quotas: null,
		rates: null,
	};
	const [now, health] = receiptOf("day", source).sections;
	expect(now.rows).toEqual([
		{ name: "Doing", value: "In the library" },
		{ name: "Mac mini M4", value: "Away from the computer" },
	]);
	expect(health.rows).toEqual([
		{ name: "Heart rate Today", value: "49–104" },
		{ name: "Sleep Yesterday", value: "7 h" },
		{ name: "Steps Yesterday", value: "2,200" },
		{ name: "Exercise Yesterday", value: "0 min" },
		{ name: "  Deep", value: "2 h" },
		{ name: "  Core", value: "5 h" },
		{ name: "  REM", value: "0 min" },
		{ name: "  Awake", value: "5 min" },
	]);
});
