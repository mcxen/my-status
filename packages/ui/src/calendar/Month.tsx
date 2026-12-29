import { computed, Text, View } from "nsh";
import { Button } from "nsh/base";
import { t } from "nsh/i18n";
import { monthLabel, weekdayIndex } from "../shared/format";
import { weekdayName } from "./names";

const WEEK = 7;
const weekdays = Array.from({ length: WEEK }, (_, day) => day + 1);

/** The month of `date`, with that day marked. */
export function Month(props: { date: string; onOpen: () => void }) {
	const weeks = computed(() => {
		const [year, month] = props.date.split("-").map(Number);
		const before = weekdayIndex(`${props.date.slice(0, 8)}01`);
		const length = new Date(year, month, 0).getDate();
		return Array.from({ length: Math.ceil((before + length) / WEEK) }, (_, week) =>
			weekdays.map((day) => week * WEEK + day - before).map((day) => (day < 1 || day > length ? null : day)),
		);
	});
	const today = () => Number(props.date.slice(8));
	return (
		<Button
			onPress={props.onOpen}
			accessibilityLabel={`${t("status.calendar.title")}, ${monthLabel(props.date)}`}
			class="size-full gap-1 rounded-[14px] border border-border bg-card p-4 hover:bg-hover focus-visible:outline-2 focus-visible:outline-ring"
		>
			<Text class="px-1 pb-1 text-sm font-semibold text-foreground">{monthLabel(props.date)}</Text>
			<View class="flex-row">
				<Each of={weekdays}>
					{(day) => (
						<Text class="flex-1 text-center text-[11px] text-muted-foreground">{weekdayName(day())}</Text>
					)}
				</Each>
			</View>
			<View class="grow justify-between">
				<Each of={weeks()}>
					{(week) => (
						<View class="flex-row">
							<Each of={week()}>
								{(day) => (
									<View class="flex-1 items-center">
										<View
											class="h-6 w-6 items-center justify-center rounded-full"
											classList={{ "bg-clay": day() === today() }}
										>
											<Text
												class="text-xs tabular-nums text-foreground"
												classList={{ "font-semibold text-white": day() === today() }}
											>
												{day() === null ? "" : String(day())}
											</Text>
										</View>
									</View>
								)}
							</Each>
						</View>
					)}
				</Each>
			</View>
		</Button>
	);
}
