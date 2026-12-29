import { t } from "nsh/i18n";
import {
	dayLabel,
	durationLabel,
	knownValues,
	meanOf,
	missing,
	mondayOf,
	monthLabel,
	monthsSince,
	percentChange,
	recentDays,
	shortDate,
	stepsLabel,
} from "../shared/format";
import type {
	FigureRow,
	HealthHistory,
	HealthKind,
	HealthPoint,
	HealthRange,
	HealthReading,
	HealthSeries,
	HealthTrend,
} from "../types";

const kinds: HealthKind[] = [
	{
		metric: "asleepMinutes",
		average: "averageAsleepMinutes",
		tone: "plum",
		goal: 420,
		valueLabel: durationLabel,
	},
	{
		metric: "stepCount",
		average: "averageStepCount",
		tone: "clay",
		goal: 5000,
		valueLabel: stepsLabel,
	},
	{
		metric: "appleExerciseMinutes",
		average: "averageAppleExerciseMinutes",
		tone: "sage",
		goal: 30,
		valueLabel: durationLabel,
	},
];

export const healthRanges: HealthRange[] = [
	{ name: "month", days: 30, ticks: [4, 14, 24] },
	{ name: "quarter", days: 90, ticks: [14, 44, 74] },
	{ name: "all" },
];

const YEAR = 365;

// Fewer weeks would make the squares of the calendar huge.
const CALENDAR_DAYS = 26 * 7;

const TABLE_MONTHS = 5;

export function healthSeries(history: HealthHistory): HealthSeries[] {
	const days = new Map(history.days.map((day) => [day.date, day]));
	const dates = recentDays(YEAR);
	const first = dates.findIndex((date) => days.has(date));
	const known = first < 0 ? YEAR - CALENDAR_DAYS : Math.min(first, YEAR - CALENDAR_DAYS);
	const months = new Map(history.months.map((month) => [month.start, month]));
	return kinds
		.map((kind) => ({
			kind,
			known,
			days: dates.map((date) => {
				const day = days.get(date);
				return { date, value: day === undefined ? null : day[kind.metric] };
			}),
			months: monthsSince(history.months[0].start).map((date) => {
				const month = months.get(date);
				return { date, value: month === undefined ? null : month[kind.average] };
			}),
		}))
		.filter((series) => knownValues(series.months).length > 0);
}

export function healthValue(kind: HealthKind, value: number | null): string {
	if (value === null) return missing;
	return kind.valueLabel(Math.round(value));
}

const mean = (readings: HealthReading[]) => meanOf(knownValues(readings));

function changeLabel(value: number | null, before: number | null): string {
	return value === null || before === null || before === 0 ? missing : percentChange(value, before);
}

const WEEKLY_MONTHS = 12;

function wholeTrend({ days, months }: HealthSeries): Pick<HealthTrend, "step" | "points"> {
	if (months.length > WEEKLY_MONTHS)
		return { step: "month", points: months.map((month) => ({ ...month, average: null })) };
	const weeks = new Map<string, HealthReading[]>();
	for (const day of days.filter(({ date }) => date >= months[0].date)) {
		const monday = mondayOf(day.date);
		const week = weeks.get(monday);
		if (week === undefined) weeks.set(monday, [day]);
		else week.push(day);
	}
	const known = [...weeks].map(([date, week]) => ({ date, value: mean(week), average: null }));
	return { step: "week", points: known.slice(known.findIndex(({ value }) => value !== null)) };
}

export function healthTrend(series: HealthSeries, range: HealthRange): HealthTrend {
	if (range.name === "all") return { series, range, ...wholeTrend(series) };
	const { days } = series;
	const points = days.slice(-range.days).map((day, index): HealthPoint => {
		const end = days.length - range.days + index + 1;
		return { ...day, average: mean(days.slice(end - 7, end)) };
	});
	return { series, range, step: "day", points };
}

const stepLabels: Record<HealthTrend["step"], (date: string) => string> = {
	day: dayLabel,
	week: (date) => t("status.day.from", { date: shortDate(date) }),
	month: monthLabel,
};

export function latestReading(kind: HealthKind, days: HealthReading[]) {
	const latest = days.findLast(({ value }) => value !== null);
	return latest === undefined
		? { value: healthValue(kind, null), date: "" }
		: { value: healthValue(kind, latest.value), date: dayLabel(latest.date) };
}

export function healthReading({ series, step, points }: HealthTrend, hovered: number | null) {
	const { kind, days } = series;
	if (hovered === null) return latestReading(kind, days);
	const shown = points[hovered];
	return {
		value: healthValue(kind, shown.value),
		date: stepLabels[step](shown.date),
	};
}

export const averageLabel = ({ series, points }: HealthTrend) =>
	t("status.health.average", { value: healthValue(series.kind, mean(points)) });

export function healthTable(measured: HealthSeries[]): { columns: string[]; rows: FigureRow[] } {
	const months = measured.length === 0 ? [] : measured[0].months.slice(-TABLE_MONTHS);
	return {
		columns: [
			t("status.health.latest"),
			t("status.health.week"),
			t("status.health.range.month"),
			t("status.health.change"),
			...months.map(({ date }) => monthLabel(date)),
		],
		rows: measured.map(({ kind, days, months }) => {
			const [week, month] = [mean(days.slice(-7)), mean(days.slice(-30))];
			return {
				name: t(`status.health.${kind.metric}`),
				tone: kind.tone,
				values: [
					latestReading(kind, days).value,
					healthValue(kind, week),
					healthValue(kind, month),
					changeLabel(week, month),
					...months.slice(-TABLE_MONTHS).map(({ value }) => healthValue(kind, value)),
				],
			};
		}),
	};
}

export const healthDay = ({ kind }: HealthSeries, { date, value }: HealthReading) => ({
	value: healthValue(kind, value),
	date: dayLabel(date),
});
