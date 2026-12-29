import { computed, resource, View } from "nsh";
import { t } from "nsh/i18n";
import {
	Card,
	type FigureGroup,
	FigureTable,
	type HealthRecord,
	type HealthRecords as Records,
	meanOf,
	missing,
	Note,
	recentDays,
} from "my-status-ui";
import { read } from "../api";
import type { Measure } from "../types";
import { measureGroups } from "./measures";

const DAYS = 90;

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
	const groups = computed((): FigureGroup[] =>
		measureGroups
			.map(({ name, measures }) => ({
				title: t(`measure.group.${name}`),
				rows: measures.flatMap((measure) => measureRow(measure, props.days)),
			}))
			.filter(({ rows }) => rows.length > 0),
	);
	return (
		<Card icon="lock" title={t("measure.title")} aside={<Note text={t("measure.note")} />}>
			<View class="gap-4 md:flex-row md:gap-8">
				<Each of={halves(groups())}>
					{(half) => (
						<View class="min-w-0 md:flex-1">
							<FigureTable
								label={t("measure.title")}
								columns={[
									t("status.health.latest"),
									t("status.health.week"),
									t("status.health.range.month"),
									t("status.health.range.quarter"),
								]}
								groups={half()}
								totals={[]}
							/>
						</View>
					)}
				</Each>
			</View>
		</Card>
	);
}

function halves(groups: FigureGroup[]): FigureGroup[][] {
	const height = (some: FigureGroup[]) => some.reduce((sum, { rows }) => sum + rows.length + 1, 0);
	const uneven = (cut: number) => Math.abs(height(groups.slice(0, cut)) - height(groups.slice(cut)));
	const cuts = groups.map((_, index) => index + 1).sort((a, b) => uneven(a) - uneven(b));
	return [groups.slice(0, cuts[0]), groups.slice(cuts[0])].filter((half) => half.length > 0);
}

function measureRow({ name, read, label }: Measure, days: HealthRecord[]) {
	const known = days.flatMap((day) => {
		const value = read(day);
		return value === null ? [] : [{ date: day.date, value }];
	});
	const latest = known.pop();
	if (latest === undefined) return [];
	const readings = [...known, latest];
	const periodMean = (included: (date: string) => boolean) => {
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
				periodMean((date) => date >= week),
				periodMean((date) => date >= month),
				periodMean(() => true),
			],
		},
	];
}
