import type { Tone } from "./figure";
import type { CalendarDate, SleepStage } from "./protocol";

export type HealthMetric = "asleepMinutes" | "stepCount" | "appleExerciseMinutes";

export type HealthAverage = "averageAsleepMinutes" | "averageStepCount" | "averageAppleExerciseMinutes";

export type HealthReading = { date: CalendarDate; value: number | null };

export type HealthPoint = HealthReading & { average: number | null };

export type HealthKind = {
	metric: HealthMetric;
	average: HealthAverage;
	tone: Tone;
	goal: number;
	valueLabel: (value: number) => string;
};

export type HealthSeries = {
	kind: HealthKind;
	days: HealthReading[];
	/** The index of the first day the calendar shows. */
	known: number;
	months: HealthReading[];
};

export type HealthRange = { name: "month" | "quarter"; days: number; ticks: number[] } | { name: "all" };

export type HealthRangeName = HealthRange["name"];

export type HealthTrend = {
	series: HealthSeries;
	range: HealthRange;
	/** What one point stands for. A week or a month is an average. */
	step: "day" | "week" | "month";
	points: HealthPoint[];
};

export type HealthPlotProps = { label: string; onHover: (index: number | null) => void };

export type StageShare = { stage: SleepStage; minutes: number };
