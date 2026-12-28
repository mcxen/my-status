import { computed, Scroll, signal, Text, View } from "nsh";
import { Calendar, type CalendarEntry } from "nsh/base";
import { t } from "nsh/i18n";
import { Note } from "../shared/Card";
import { weekdayLabel } from "../shared/format";
import { Icon } from "../shared/Icon";
import { IconButton } from "../shared/IconButton";
import { Panel } from "../shared/Panel";
import { categoriesOf } from "../spending/groups";
import { LevelDot } from "../status/LevelDot";
import { statusGoals } from "../status/rows";
import type { StatusDay, StatusSource } from "../types";
import { monthName, weekdayName } from "./names";

const DAYS = 365;

export function DayCalendar(props: {
	open: boolean;
	source: StatusSource;
	onOpenChange: (open: boolean) => void;
}) {
	return (
		<Panel open={props.open} title={t("status.calendar.title")} onOpenChange={props.onOpenChange}>
			<Days source={props.source} onClose={() => props.onOpenChange(false)} />
		</Panel>
	);
}

function Days(props: { source: StatusSource; onClose: () => void }) {
	const goals = computed(() => statusGoals(props.source, DAYS));
	const known = computed(() => {
		const days = new Map<string, StatusDay[]>();
		for (const goal of goals()) {
			for (const day of goal.days.filter(({ level }) => level !== "none")) {
				const others = days.get(day.date);
				days.set(day.date, others === undefined ? [day] : [...others, day]);
			}
		}
		return days;
	});
	const dates = computed(() => [...known().keys()].sort());
	const picked = signal<string | null>(null);
	const shown = () => {
		const date = picked();
		return date === null ? dates()[dates().length - 1] : date;
	};
	const bought = () => categoriesOf(props.source.spending, shown());
	return (
		<>
			<View class="flex-row items-center justify-between py-3 pl-5 pr-3">
				<Text role="header" class="text-base font-semibold text-foreground">
					{t("status.calendar.title")}
				</Text>
				<IconButton icon="close" label={t("status.receipt.close")} onPress={props.onClose} />
			</View>
			<If when={dates().length > 0} else={<Empty />}>
				<Scroll class="shrink" contentClass="gap-3 px-4 pb-4">
					<Calendar
						value={shown()}
						onChange={({ value }) => {
							if (value !== null && !Array.isArray(value)) picked.set(value);
						}}
						firstDayOfWeek={1}
						disabledMatcher={{ before: dates()[0], after: dates()[dates().length - 1] }}
						yearRange={[Number(dates()[0].slice(0, 4)), Number(dates()[dates().length - 1].slice(0, 4)) + 1]}
						previousAccessibilityLabel={t("status.calendar.previous")}
						nextAccessibilityLabel={t("status.calendar.next")}
						class="gap-1"
						headerClass="flex-row items-center justify-between"
						rowClass="flex-row"
						itemClass="group h-10 min-w-10 items-center justify-center rounded-lg hover:bg-hover focus-visible:outline-2 focus-visible:outline-ring selected:bg-primary selected:hover:bg-primary data-outside:opacity-35 disabled:opacity-35"
						renderItem={(item) => <Item entry={item} days={known()} />}
					/>
					<View class="border-t border-border pt-3">
						<Text class="pb-1 text-sm font-semibold text-foreground">
							{weekdayLabel(new Date(`${shown()}T12:00:00`).getTime())}
						</Text>
						<Each of={goals()} key={({ icon }) => icon}>
							{(goal) => {
								const day = () => goal().days.find(({ date }) => date === shown());
								return (
									<If when={day()}>
										{(found) => (
											<View class="flex-row items-center gap-2 py-1">
												<Icon name={goal().icon} color="muted-foreground" />
												<Text class="grow text-sm text-foreground">{goal().name}</Text>
												<Text class="text-sm font-semibold tabular-nums text-foreground">
													{found().value}
												</Text>
												<LevelDot level={found().level} size="normal" />
											</View>
										)}
									</If>
								);
							}}
						</Each>
						<If when={bought().length > 0}>
							<View class="pl-6">
								<Note
									text={bought()
										.map(({ category, count }) => `${t(`status.spending.category.${category}`)} ${count}`)
										.join("  ")}
								/>
							</View>
						</If>
					</View>
				</Scroll>
			</If>
		</>
	);
}

const Empty = () => (
	<View class="px-5 pb-5">
		<Note text={t("status.table.none")} />
	</View>
);

function Item(props: { entry: CalendarEntry; days: Map<string, StatusDay[]> }) {
	const { kind, value, date } = props.entry;
	if (kind === "previous" || kind === "next") return <Icon name={kind} color="foreground" />;
	if (kind === "weekday") return <Note text={weekdayName(value)} />;
	if (kind === "month" || kind === "monthToggle") return <Name text={monthName(value)} />;
	const levels = () => {
		const days = props.days.get(String(date));
		return days === undefined ? [] : days.map(({ level }) => level);
	};
	return (
		<View class="items-center">
			<Name text={String(value)} />
			<If when={kind === "day"}>
				<View class="h-1.5 flex-row items-center gap-0.5">
					<Each of={levels()}>{(level) => <LevelDot level={level()} size="small" />}</Each>
				</View>
			</If>
		</View>
	);
}

const Name = (props: { text: string }) => (
	<Text class="text-sm tabular-nums text-foreground group-selected:text-primary-foreground">
		{props.text}
	</Text>
);
