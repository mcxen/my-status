import { computed, resource } from "nsh";
import { t } from "nsh/i18n";
import {
	Card,
	type FigureGroup,
	FigureTable,
	type HealthRecord,
	type HealthRecords as Records,
	meanOf,
	missing,
	monthLabel,
	Note,
	recentDays,
} from "my-status-ui";
import { read } from "../api";
import type { Measure } from "../types";
import { measureGroups } from "./measures";

const DAYS = 184;
const MONTHS = 6;

export function HealthRecords() {
	const [from] = recentDays(DAYS);
	const records = resource(async ({ signal: abort }) => {
		const body = await read<Records>(`/api/health/records?from=${from}`, abort);
		return body.days;
	});
	return (
		<If when={records()}>
			{(days) => <If when={days().length > 0}>{() => <RecordTable days={days()} />}</If>}
		</If>
	);
}

function RecordTable(props: { days: HealthRecord[] }) {
	const months = computed(() => [...new Set(props.days.map(({ date }) => date.slice(0, 7)))].slice(-MONTHS));
	const groups = computed((): FigureGroup[] =>
		measureGroups
			.map(({ name, measures }) => ({
				title: t(`measure.group.${name}`),
				rows: measures.flatMap((measure) => measureRow(measure, props.days, months())),
			}))
			.filter(({ rows }) => rows.length > 0),
	);
	return (
		<Card icon="activity" title={t("measure.title")} aside={<Note text={t("measure.note")} />}>
			<FigureTable
				label={t("measure.title")}
				columns={[
					t("status.health.latest"),
					t("status.health.week"),
					t("status.health.range.month"),
					...months().map((month) => monthLabel(`${month}-01`)),
				]}
				groups={groups()}
				totals={[]}
			/>
		</Card>
	);
}

function measureRow({ name, read, label }: Measure, days: HealthRecord[], months: string[]) {
	const known = days.flatMap((day) => {
		const value = read(day);
		return value === null ? [] : [{ date: day.date, value }];
	});
	const latest = known.pop();
	if (latest === undefined) return [];
	const readings = [...known, latest];
	const meanWhere = (included: (date: string) => boolean) => {
		const mean = meanOf(readings.filter(({ date }) => included(date)).map(({ value }) => value));
		return mean === null ? missing : label(mean);
	};
	const [week] = recentDays(7);
	const [month] = recentDays(30);
	return [
		{
			name: t(`measure.${name}`),
			tone: null,
			values: [
				label(latest.value),
				meanWhere((date) => date >= week),
				meanWhere((date) => date >= month),
				...months.map((start) => meanWhere((date) => date.startsWith(start))),
			],
		},
	];
}
