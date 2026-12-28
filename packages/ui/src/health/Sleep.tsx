import { computed, signal, Text, token, View } from "nsh";
import { Bar, type ColorScale, Grid, Pie, Plot, PlotAxis } from "nsh/base/plot";
import { t } from "nsh/i18n";
import { Note } from "../shared/Card";
import { dayLabel, durationLabel, shortDate } from "../shared/format";
import { motion } from "../shared/motion";
import type { SleepNight, SleepStage, StageShare } from "../types";
import { asleepMinutes, stageShares, wholeMinutes } from "./stages";

const TICK_HOURS = 2;

const stageColors = (): Record<SleepStage, string> => ({
	asleepDeep: token("plum"),
	asleepCore: `color-mix(in srgb, ${token("plum")} 58%, ${token("card")})`,
	asleepREM: `color-mix(in srgb, ${token("plum")} 28%, ${token("card")})`,
	asleepUnspecified: `color-mix(in srgb, ${token("ash")} 50%, ${token("card")})`,
	awake: token("clay"),
});

const colorScale = (): ColorScale => ({
	type: "ordinal",
	domain: Object.keys(stageColors()),
	range: Object.values(stageColors()),
});

export function Sleep(props: { nights: SleepNight[] }) {
	const hovered = signal<number | null>(null);
	const chosen = () => {
		const index = hovered();
		return index === null ? props.nights : [props.nights[index]];
	};
	const shares = computed(() => stageShares(chosen()));
	const caption = () => {
		const index = hovered();
		return index === null ? t("status.sleep.average") : dayLabel(props.nights[index].date);
	};
	return (
		<View class="gap-4 border-t border-border pt-5">
			<View class="flex-row items-baseline justify-between gap-3">
				<Text class="text-sm font-medium text-foreground">{t("status.sleep.title")}</Text>
				<Note text={caption()} />
			</View>
			<View class="gap-6 md:flex-row md:items-center md:gap-10">
				<View class="md:flex-1">
					<NightPlot nights={props.nights} onHover={(index) => hovered.set(index)} />
				</View>
				<StageRing shares={shares()} />
			</View>
		</View>
	);
}

function NightPlot(props: { nights: SleepNight[]; onHover: (index: number | null) => void }) {
	const places = () =>
		Array.from({ length: Math.max(...props.nights.map(({ spans }) => spans.length)) }, (_, place) => place);
	const hours = () => Math.max(...props.nights.map(wholeMinutes)) / 60;
	const ticks = () =>
		Array.from({ length: Math.floor(hours() / TICK_HOURS) + 1 }, (_, index) => index * TICK_HOURS);
	const hourLabel = () => {
		const written = ticks().map((hour) =>
			hour === 0 ? t("status.sleep.start") : t("status.duration.hours", { hours: hour }),
		);
		return (hour: number) => written[hour / TICK_HOURS];
	};
	const dateLabel = () => {
		const written = props.nights.map(({ date }) => shortDate(date));
		return (index: number) => written[index];
	};
	return (
		<Plot
			data={props.nights}
			xScale={{ type: "band", paddingInner: 0.3, paddingOuter: 0.15, maxBandWidth: 44 }}
			yScale={{ type: "linear", domain: [0, hours()], reverse: true }}
			colorScale={colorScale()}
			accessibilityLabel={t("status.sleep.title")}
			motion={motion}
			appearGeneration={1}
			crossLineClass="h-full w-full rounded-sm bg-foreground/8"
			onHoverChange={({ index }) => props.onHover(index)}
			class="mb-6 ml-14 h-56"
		>
			<Grid y={ticks()} class="stroke-border" />
			<Each of={places()}>
				{(place) => (
					<Bar
						stack="night"
						value={({ spans }: SleepNight) => (place() < spans.length ? spans[place()].minutes / 60 : 0)}
						color={({ spans }: SleepNight) => (place() < spans.length ? spans[place()].stage : "awake")}
						stagger={0.6}
						inactiveOpacity={0.5}
					/>
				)}
			</Each>
			<PlotAxis
				placement="left"
				tickValues={ticks()}
				format={hourLabel()}
				labelClass="pr-3 text-xs tabular-nums text-foreground/70"
			/>
			<PlotAxis
				tickValues={[1, 3, 5].map((sixth) => Math.floor((props.nights.length * sixth) / 6))}
				format={dateLabel()}
				labelClass="pt-2 text-xs tabular-nums text-foreground/70"
			/>
		</Plot>
	);
}

function StageRing(props: { shares: StageShare[] }) {
	const total = () => props.shares.reduce((sum, { minutes }) => sum + minutes, 0);
	return (
		<View class="flex-row flex-wrap items-center justify-center gap-5">
			<Plot
				data={props.shares}
				colorScale={colorScale()}
				interactive={false}
				accessibilityLabel={t("status.sleep.title")}
				motion={motion}
				appearGeneration={1}
				class="size-32"
			>
				<Pie value="minutes" color="stage" innerRadius="74%" padAngle={0.03} cornerRadius={2} />
				<View class="absolute inset-0 items-center justify-center">
					<Text class="text-[15px] font-semibold tabular-nums text-foreground">
						{durationLabel(asleepMinutes(props.shares))}
					</Text>
				</View>
			</Plot>
			<View class="gap-1.5">
				<Each of={props.shares} key={({ stage }) => stage}>
					{(share) => (
						<View class="flex-row items-center gap-2">
							<View
								accessibilityElementsHidden
								class="size-2.5 rounded-[3px]"
								style={{ backgroundColor: stageColors()[share().stage] }}
							/>
							<Text class="w-12 text-[13px] text-muted-foreground">{t(`status.sleep.${share().stage}`)}</Text>
							<Text class="w-24 text-right text-[13px] font-medium tabular-nums text-foreground">
								{durationLabel(share().minutes)}
							</Text>
							<Text class="w-9 text-right text-[13px] tabular-nums text-muted-foreground">
								{`${Math.round((share().minutes / total()) * 100)}%`}
							</Text>
						</View>
					)}
				</Each>
			</View>
		</View>
	);
}
