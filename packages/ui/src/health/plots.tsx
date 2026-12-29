import { computed, type JSX, token } from "nsh";
import { Area, Bar, Cell, Dot, Grid, Plot, PlotAxis } from "nsh/base/plot";
import { knownValues, mondayOf, monthLabel, shortDate, weekdayIndex } from "../shared/format";
import { crossLineClass, motion } from "../shared/motion";
import type { HealthMetric, HealthPlotProps, HealthPoint, HealthReading, HealthTrend, Tone } from "../types";

const lowest = (readings: HealthReading[]) => Math.min(...knownValues(readings));

const highest = (readings: HealthReading[]) => Math.max(1, ...knownValues(readings));

const ridge = ({ value, average }: HealthPoint) => (average === null ? Number(value) : average);

export function TrendPlot(props: HealthPlotProps & { trend: HealthTrend }) {
	const Marks = marks[props.trend.series.kind.metric];
	const ticks = () => {
		const { points, range } = props.trend;
		if (range.name !== "all") return range.ticks;
		return [1, 3, 5, 7].map((eighth) => Math.floor((points.length * eighth) / 8));
	};
	// Written out here, since a plot calls its format untracked and would keep the old language.
	const tickLabel = () => {
		const { points, step } = props.trend;
		const written = points.map(({ date }) => (step === "month" ? monthLabel(date) : shortDate(date)));
		return (index: number) => written[index];
	};
	return (
		<Plot
			data={props.trend.points}
			xScale={{ type: "band", paddingInner: 0.3, paddingOuter: 0 }}
			yScale={{
				type: "linear",
				domain: [0, Math.max(props.trend.series.kind.goal, highest(props.trend.points)) * 1.1],
			}}
			accessibilityLabel={props.label}
			motion={motion}
			appearGeneration={1}
			crossLineClass={crossLineClass}
			onHoverChange={({ index }) => props.onHover(index)}
			class="mb-5 h-20"
		>
			<Marks />
			<Grid
				y={[props.trend.series.kind.goal]}
				class="stroke-foreground/45"
				style={{ strokeDasharray: "3 3" }}
			/>
			<PlotAxis
				tickValues={ticks()}
				format={tickLabel()}
				labelClass="pt-1.5 text-xs tabular-nums text-foreground/70"
			/>
		</Plot>
	);
}

const marks: Record<HealthMetric, () => JSX.Element> = {
	asleepMinutes: () => (
		<Bar value="value" stagger={0.6} cornerRadii={2} inactiveOpacity={0.45} class="fill-plum" />
	),
	stepCount: () => (
		<>
			<Area
				y1={ridge}
				curve="natural"
				backgroundClass="bg-clay/12"
				class="stroke-clay"
				style={{ strokeWidth: 2 }}
			/>
			<Dot value="value" stagger={0.6} r={1.5} inactiveOpacity={0.5} class="fill-clay" />
		</>
	),
	appleExerciseMinutes: () => (
		<Bar value="value" stagger={0.6} cornerRadii={2} inactiveOpacity={0.45} class="fill-sage" />
	),
};

export function YearPlot(props: HealthPlotProps & { tone: Tone; days: HealthReading[] }) {
	const cells = computed(() =>
		props.days.map(({ date, value }) => ({
			value,
			week: mondayOf(date),
			weekday: String(weekdayIndex(date)),
		})),
	);
	const weeks = computed(() => [...new Set(cells().map(({ week }) => week))]);
	return (
		<Plot
			data={cells()}
			xScale={{ type: "band", domain: weeks(), paddingInner: 0.18 }}
			yScale={{ type: "band", domain: ["0", "1", "2", "3", "4", "5", "6"], paddingInner: 0.18 }}
			colorScale={{
				type: "sequential",
				domain: [lowest(props.days), highest(props.days)],
				range: [`color-mix(in srgb, ${token(props.tone)} 18%, ${token("card")})`, token(props.tone)],
				unknown: `color-mix(in srgb, ${token(props.tone)} 8%, ${token("card")})`,
			}}
			accessibilityLabel={props.label}
			motion={motion}
			appearGeneration={1}
			onHoverChange={({ index }) => props.onHover(index)}
			style={{ aspectRatio: weeks().length / 7 }}
		>
			<Cell
				x="week"
				y="weekday"
				value="value"
				stagger={0.6}
				cornerRadii={1}
				hoverCellClass="outline outline-foreground outline-offset-1"
			/>
		</Plot>
	);
}
