import { computed, signal, View } from "nsh";
import { Bar, Plot, PlotAxis } from "nsh/base/plot";
import { t } from "nsh/i18n";
import { Card, Note } from "../shared/Card";
import { FigureTable } from "../shared/FigureTable";
import { dayLabel, daysUntil, missing, shortDate } from "../shared/format";
import { crossLineClass, motion } from "../shared/motion";
import { toneFill } from "../shared/tones";
import type { BarPart, Category, Spending } from "../types";
import { FlowPlot } from "./FlowPlot";
import { spendingFlows } from "./flows";
import { GroupLegend } from "./GroupLegend";
import { groupParts, spendingCategories, spendingGroups } from "./groups";

const WEEK = 7;
const WEEKS = 4;

const total = (parts: BarPart[]) => parts.reduce((sum, { value }) => sum + value, 0);

const countLabel = (count: number) => (count === 0 ? missing : String(count));

export function Purchases(props: { spending: Spending }) {
	const dates = computed(() => daysUntil(props.spending.date, WEEK * WEEKS));
	const counts = computed(() => {
		const known = new Map(props.spending.days.map(({ date, categories }) => [date, categories]));
		return dates().map((date) => {
			const categories = known.get(date);
			return new Map(categories === undefined ? [] : categories.map((item) => [item.category, item.count]));
		});
	});
	const bought = (category: Category, first: number, days: number) =>
		counts()
			.slice(first, first + days)
			.reduce((sum, day) => sum + Number(day.get(category) === undefined ? 0 : day.get(category)), 0);
	const weeks = Array.from({ length: WEEKS }, (_, week) => week * WEEK);
	const weekName = (first: number) => t("status.day.from", { date: shortDate(dates()[first]) });
	const weekTotals = () =>
		weeks.map((first) => total(groupParts((category) => bought(category, first, WEEK))));
	const all = () => weekTotals().reduce((sum, count) => sum + count, 0);
	const flows = computed(() =>
		spendingFlows(
			weeks.map((first) => ({
				name: weekName(first),
				parts: groupParts((category) => bought(category, first, WEEK)),
			})),
			(category) => bought(category, 0, WEEK * WEEKS),
		),
	);
	const rows = () =>
		spendingCategories
			.map(({ category, tone }) => ({ category, tone, count: bought(category, 0, WEEK * WEEKS) }))
			.filter(({ count }) => count > 0)
			.map(({ category, tone, count }) => ({
				name: t(`status.spending.category.${category}`),
				tone,
				values: [
					...weeks.map((first) => countLabel(bought(category, first, WEEK))),
					String(count),
					`${Math.round((count / all()) * 100)}%`,
				],
			}));
	return (
		<Card icon="purchases" title={t("status.spending.title")} aside={<GroupLegend />}>
			<If when={all() > 0} else={<Note text={t("status.spending.none")} />}>
				<View class="gap-8 md:flex-row md:items-center">
					<View class="md:flex-1">
						<FlowPlot flows={flows()} label={t("status.spending.title")} />
					</View>
					<View class="md:flex-1">
						<Daily
							dates={dates()}
							days={dates().map((_, day) => groupParts((category) => bought(category, day, 1)))}
						/>
					</View>
				</View>
				<FigureTable
					label={t("status.spending.title")}
					columns={[...weeks.map(weekName), t("status.spending.total"), t("status.spending.share")]}
					groups={[{ title: null, rows: rows() }]}
					totals={[
						{
							name: t("status.spending.total"),
							tone: null,
							values: [...weekTotals().map(countLabel), String(all()), "100%"],
						},
					]}
				/>
			</If>
		</Card>
	);
}

function Daily(props: { dates: string[]; days: BarPart[][] }) {
	const hovered = signal<number | null>(null);
	const columns = computed(() =>
		props.days.map((parts) => Object.fromEntries(parts.map(({ tone, value }) => [tone, value]))),
	);
	const most = () => Math.max(1, ...props.days.map(total));
	const note = () => {
		const index = hovered();
		return index === null
			? t("status.spending.daily")
			: `${dayLabel(props.dates[index])}  ${t("status.spending.count", { count: total(props.days[index]) })}`;
	};
	const format = () => {
		const written = props.dates.map(shortDate);
		return (index: number) => written[index];
	};
	return (
		<View class="gap-2">
			<Note text={note()} />
			<Plot
				data={columns()}
				xScale={{ type: "band", paddingInner: 0.25, paddingOuter: 0 }}
				yScale={{ type: "linear", domain: [0, most()] }}
				accessibilityLabel={`${t("status.spending.title")}, ${t("status.spending.daily")}`}
				motion={motion}
				appearGeneration={1}
				crossLineClass={crossLineClass}
				onHoverChange={({ index }) => hovered.set(index)}
				class="mb-5 h-60"
			>
				<Each of={spendingGroups} key={({ name }) => name}>
					{(group) => (
						<Bar
							value={group().tone}
							stack="day"
							stagger={0.6}
							cornerRadii={1}
							inactiveOpacity={0.35}
							class={toneFill[group().tone]}
						/>
					)}
				</Each>
				<PlotAxis
					tickValues={[3, 10, 17, 24]}
					format={format()}
					labelClass="pt-1 text-xs tabular-nums text-muted-foreground"
				/>
			</Plot>
		</View>
	);
}
