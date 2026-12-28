import { computed, signal, Text, View } from "nsh";
import { t } from "nsh/i18n";
import { Haptics } from "nsh/mobile";
import {
	averageLabel,
	type HealthHistory,
	type HealthRange,
	HealthRanges,
	healthRanges,
	healthReading,
	type HealthSeries,
	healthSeries,
	healthTrend,
	TrendPlot,
} from "my-status-ui";

export function Trends(props: { history: HealthHistory }) {
	const range = signal(healthRanges[0]);
	const measured = computed(() => healthSeries(props.history));
	const choose = (chosen: HealthRange) => {
		range.set(chosen);
		Haptics.selection();
	};
	return (
		<View class="gap-9">
			<HealthRanges range={range()} onChange={choose} />
			<Each of={measured()} key={({ kind }) => kind.metric}>
				{(series) => <Trend series={series()} range={range()} />}
			</Each>
		</View>
	);
}

function Trend(props: { series: HealthSeries; range: HealthRange }) {
	const hovered = signal<number | null>(null);
	const trend = computed(() => healthTrend(props.series, props.range));
	const reading = () => healthReading(trend(), hovered());
	const name = () => t(`status.health.${props.series.kind.metric}`);
	return (
		<View class="gap-3">
			<View>
				<View class="flex-row items-baseline justify-between">
					<Text role="header" class="text-[15px] font-medium text-foreground">
						{name()}
					</Text>
					<Text class="text-[13px] tabular-nums text-muted-foreground">{reading().date}</Text>
				</View>
				<View class="flex-row items-baseline justify-between">
					<Text class="text-[28px] font-semibold leading-tight tabular-nums text-foreground">
						{reading().value}
					</Text>
					<Text class="text-[13px] tabular-nums text-muted-foreground">{averageLabel(trend())}</Text>
				</View>
			</View>
			<TrendPlot
				trend={trend()}
				label={`${name()}, ${t(`status.health.range.${props.range.name}`)}`}
				onHover={(index) => hovered.set(index)}
			/>
		</View>
	);
}
