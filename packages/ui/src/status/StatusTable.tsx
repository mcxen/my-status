import { computed, signal, Text, token, View } from "nsh";
import { Cell, Plot } from "nsh/base/plot";
import { t } from "nsh/i18n";
import { Card, Note } from "../shared/Card";
import { dayLabel } from "../shared/format";
import { Icon } from "../shared/Icon";
import { motion } from "../shared/motion";
import type { StatusGoal, StatusLevel, StatusSource } from "../types";
import { LevelDot } from "./LevelDot";
import { statusGoals, statusSignals } from "./rows";

const DAYS = 30;

const levels: StatusLevel[] = ["ok", "low", "pending", "none"];

const levelColors = () => [
	token("live"),
	token("warning"),
	`color-mix(in srgb, ${token("live")} 45%, ${token("card")})`,
	`color-mix(in srgb, ${token("ash")} 22%, ${token("card")})`,
];

const rowClass = "flex-row flex-wrap items-center gap-x-3 gap-y-1.5 py-1 md:flex-nowrap";
const nameCell = "w-24 flex-row items-center gap-2 md:w-28";
const latestCell = "min-w-28 flex-1 whitespace-nowrap text-right md:flex-none md:w-40";
const goalCell = "w-16 text-right text-[13px] tabular-nums text-muted-foreground md:w-20";
const metCell = "w-10 text-sm tabular-nums text-foreground md:w-14 md:text-right";
const daysCell = "min-w-48 flex-1 md:pl-3";

export function StatusTable(props: { source: StatusSource }) {
	const goals = computed(() => statusGoals(props.source, DAYS));
	const shownLevels = () =>
		levels.filter((level) => goals().some(({ days }) => days.some((day) => day.level === level)));
	return (
		<Card icon="status" title={t("status.table.title")} aside={<Legend levels={shownLevels()} />}>
			<View class="gap-3">
				<If when={goals().length > 0}>
					<View role="table" accessibilityLabel={t("status.table.title")}>
						<Header />
						<Each of={goals()} key={({ icon }) => icon}>
							{(goal) => <GoalRow goal={goal()} />}
						</Each>
					</View>
				</If>
				<View class="flex-row flex-wrap gap-x-6 gap-y-1.5 border-t border-border pt-3">
					<Each of={statusSignals(props.source)} key={({ name }) => name}>
						{(item) => (
							<View class="flex-row items-center gap-1.5">
								<LevelDot level={item().level} size="normal" />
								<Note text={item().name} />
								<Text class="text-[13px] font-medium tabular-nums text-foreground">{item().value}</Text>
							</View>
						)}
					</Each>
				</View>
			</View>
		</Card>
	);
}

function Header() {
	const label = "text-[13px] text-muted-foreground";
	return (
		<View role="row" class={`hidden md:flex ${rowClass}`}>
			<View role="cell" class={nameCell} />
			<Text role="columnheader" class={`${latestCell} ${label}`}>
				{t("status.health.latest")}
			</Text>
			<Text role="columnheader" class={goalCell}>
				{t("status.table.goal")}
			</Text>
			<Text role="columnheader" class={`${metCell} ${label}`}>
				{t("status.table.met")}
			</Text>
			<Text role="columnheader" class={`${daysCell} ${label}`}>
				{t("status.health.range.month")}
			</Text>
		</View>
	);
}

function GoalRow(props: { goal: StatusGoal }) {
	const hovered = signal<number | null>(null);
	const shown = () => {
		const index = hovered();
		return index === null ? props.goal.latest : props.goal.days[index];
	};
	return (
		<View role="row" class={`${rowClass} border-t border-border`}>
			<View role="cell" class={nameCell}>
				<Icon name={props.goal.icon} color="muted-foreground" />
				<Text class="shrink truncate text-sm text-foreground">{props.goal.name}</Text>
			</View>
			<Text role="cell" class={`${latestCell} text-sm font-semibold tabular-nums text-foreground`}>
				<Text class="text-[13px] font-normal text-muted-foreground">{`${dayLabel(shown().date)}  `}</Text>
				{shown().value}
			</Text>
			<Text role="cell" class={goalCell}>
				{props.goal.goal}
			</Text>
			<Text role="cell" class={metCell}>
				{props.goal.met}
			</Text>
			<View role="cell" class={daysCell}>
				<Plot
					data={props.goal.days}
					xScale={{ type: "band", paddingInner: 0.16, paddingOuter: 0 }}
					yScale={{ type: "band", domain: ["day"] }}
					colorScale={{ type: "ordinal", domain: levels, range: levelColors() }}
					accessibilityLabel={`${props.goal.name}, ${t("status.health.range.month")}`}
					motion={motion}
					appearGeneration={1}
					onHoverChange={({ index }) => hovered.set(index)}
					class="h-4 md:h-5"
				>
					<Cell x="date" y={() => "day"} color="level" stagger={0.6} cornerRadii={2} inactiveOpacity={0.55} />
				</Plot>
			</View>
		</View>
	);
}

function Legend(props: { levels: StatusLevel[] }) {
	return (
		<View class="flex-row flex-wrap gap-x-4 gap-y-1">
			<Each of={props.levels}>
				{(level) => (
					<View class="flex-row items-center gap-1.5">
						<LevelDot level={level()} size="normal" />
						<Note text={t(`status.table.${level()}`)} />
					</View>
				)}
			</Each>
		</View>
	);
}
