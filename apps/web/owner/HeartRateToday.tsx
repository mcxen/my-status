import { cleanup, computed, effect, lifecycle, resource, signal, Text, View } from "nsh";
import { Area, Grid, Line, Plot, PlotAxis } from "nsh/base/plot";
import { t } from "nsh/i18n";
import {
	Card,
	clockLabel,
	crossLineClass,
	dayLabel,
	type HeartRate,
	type HeartRateSpan,
	localDate,
	motion,
	Note,
} from "my-status-ui";
import { read } from "../api";

const REFRESH = 5 * 60_000;
const HOUR = 3_600_000;
const SPAN = HOUR / 2;
const HOURS = [0, 6, 12, 18, 24];
const RATES = [50, 100, 150, 200];
const LOWEST = 40;
const RESTING_TOP = 110;

export function HeartRateToday() {
	const day = resource(({ signal: abort }) => read<HeartRate>("/api/health/heart-rate", abort));
	effect(() => {
		if (lifecycle() === "background") return;
		const timer = setInterval(() => day.refetch(), REFRESH);
		cleanup(() => clearInterval(timer));
	});
	return (
		<If when={day()}>
			{(current) => <If when={current().spans.length > 0}>{() => <Curve spans={current().spans} />}</If>}
		</If>
	);
}

function Curve(props: { spans: HeartRateSpan[] }) {
	const hovered = signal<number | null>(null);
	const latest = () => props.spans.length - 1;
	const shown = () => {
		const index = hovered();
		return props.spans[index === null ? latest() : Math.min(index, latest())];
	};
	const midnight = computed(() => new Date(props.spans[0].start).setHours(0, 0, 0, 0));
	const caption = () => {
		const { start } = shown();
		return `${dayLabel(localDate(start))} ${clockLabel(start)}–${clockLabel(start + SPAN)}`;
	};
	const highest = () => Math.max(RESTING_TOP, ...props.spans.map(({ maximum }) => maximum));
	const ticks = () => RATES.filter((rate) => rate <= highest());
	return (
		<Card icon="lock" title={t("measure.heartRate")} aside={<Note text={caption()} />}>
			<View class="gap-4 md:flex-row md:gap-6">
				<View class="flex-row items-baseline gap-2 md:w-24 md:flex-col">
					<Text class="text-[28px] font-semibold leading-none tracking-tight tabular-nums text-foreground">
						{String(Math.round(shown().average))}
					</Text>
					<Note text={`${Math.round(shown().minimum)}–${Math.round(shown().maximum)}`} />
				</View>
				<View class="md:flex-1">
					<Plot
						data={props.spans}
						x={({ start }: HeartRateSpan) => (start + SPAN / 2 - midnight()) / HOUR}
						y="average"
						xScale={{ type: "linear", domain: [0, 24] }}
						yScale={{ type: "linear", domain: [LOWEST, highest()] }}
						accessibilityLabel={t("measure.heartRate")}
						motion={motion}
						appearGeneration={1}
						crossLineClass={crossLineClass}
						dotClass="size-2 rounded-full bg-clay"
						onHoverChange={({ index }) => hovered.set(index)}
						class="mb-6 ml-10 h-20"
					>
						<Grid y={ticks()} class="stroke-border" />
						<Area y1="maximum" y0="minimum" class="fill-clay/15" hoverDotClass="hidden" />
						<Line class="stroke-clay stroke-[1.5px]" />
						<PlotAxis
							placement="left"
							tickValues={ticks()}
							labelClass="pr-3 text-xs tabular-nums text-foreground/70"
						/>
						<PlotAxis
							tickValues={HOURS}
							format={(hour) => `${hour}:00`}
							labelClass="pt-2 text-xs tabular-nums text-foreground/70"
						/>
					</Plot>
				</View>
			</View>
		</Card>
	);
}
