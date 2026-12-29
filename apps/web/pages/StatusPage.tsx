import { computed, type Resource, resource, signal, View } from "nsh";
import { t } from "nsh/i18n";
import {
	type Balance,
	DayCalendar,
	Health,
	type HealthHistory,
	healthSeries,
	HeartRateCurve,
	known,
	HALF_HOUR,
	Note,
	Now,
	type PlaceMap,
	PoundRates,
	Purchases,
	type Quotas,
	QuotasLeft,
	type Rates,
	refreshEvery,
	ShareReceipt,
	StatusTable,
	type Spending,
	type Status,
	timeLabel,
	Whereabouts,
} from "my-status-ui";
import { read } from "../api";
import { HealthRecords } from "../owner/HealthRecords";
import { Ledger } from "../owner/Ledger";
import type { PanelName } from "../types";
import { Section } from "./Section";

const REFRESH = 30_000;

const answered = <Answer,>(part: Resource<Answer>) => part() !== undefined || part.error() !== undefined;

export function StatusPage(props: {
	owner: boolean;
	panel: PanelName | null;
	onOpen: (panel: PanelName) => void;
	onClose: () => void;
}) {
	const updated = signal<number | null>(null);
	const status = resource(async ({ signal: abort }) => {
		const body = await read<Status>("/api/status", abort);
		updated.set(Date.now());
		return body;
	});
	const cell = computed(() => {
		const current = status();
		return current === undefined || current.place === null
			? null
			: `${current.place.latitude} ${current.place.longitude}`;
	});
	const map = resource(cell, (_, { signal: abort }) => read<PlaceMap | null>("/api/map", abort));
	const health = resource(({ signal: abort }) => read<HealthHistory | null>("/api/health", abort));
	const purchases = resource(({ signal: abort }) => read<Spending | null>("/api/purchases", abort));
	const rates = resource(({ signal: abort }) => read<Rates>("/api/rates", abort));
	const quotas = resource(({ signal: abort }) => read<Quotas | null>("/api/quotas", abort));
	const balance = resource(({ signal: abort }) => read<Balance[] | null>("/api/balance", abort));
	refreshEvery(REFRESH, () => status.refetch());
	refreshEvery(HALF_HOUR, () => {
		for (const part of [health, purchases, rates, quotas, balance]) part.refetch();
	});
	// Drawn at once: parts that come one by one push each other down.
	const ready = () => answered(status) && answered(health) && answered(purchases);
	const placed = () => cell() !== null && (Boolean(map()) || !answered(map));
	const presence = () => {
		const current = status();
		if (current === undefined || current.presence === null || current.presence.projection === null)
			return null;
		const { projection } = current.presence;
		return status.error() && Date.parse(projection.expiresAt) <= Date.now() ? null : projection;
	};
	const notice = () => {
		const current = status();
		return current === undefined ? null : current.notice;
	};
	const measured = computed(() => {
		const history = health();
		return history ? healthSeries(history) : [];
	});
	const nights = () => {
		const history = health();
		return history ? history.nights : [];
	};
	const heartRate = () => {
		const history = health();
		return history ? history.heartRate : [];
	};
	const source = () => ({
		presence: presence(),
		measured: measured(),
		spending: known(purchases()),
		quotas: known(quotas()),
	});
	const note = () => {
		const at = updated();
		if (status.error()) return at === null ? t("page.unreachable") : t("page.stale", { time: timeLabel(at) });
		return at === null ? t("page.loading") : t("page.updated", { time: timeLabel(at) });
	};
	return (
		<If when={ready()} else={<Note text={t("page.loading")} />}>
			<View class="gap-3">
				<View class="pb-1">
					<Now presence={presence()} notice={notice()} note={note()} />
				</View>
				<Whereabouts placed={placed()} map={known(map())} onCalendar={() => props.onOpen("calendar")} />
				<StatusTable source={source()} />
				<If when={props.owner || measured().length > 0}>
					<Section title={t("status.health.title")} owner={props.owner}>
						<If when={heartRate().length > 0}>
							<HeartRateCurve spans={heartRate()} />
						</If>
						<If when={measured().length > 0}>
							<Health measured={measured()} nights={nights()} />
						</If>
						<If when={props.owner}>
							<HealthRecords />
						</If>
					</Section>
				</If>
				<If when={props.owner || purchases()}>
					<Section title={t("status.spending.title")} owner={props.owner}>
						<If when={purchases()}>{(spending) => <Purchases spending={spending()} />}</If>
						<If when={props.owner}>
							<Ledger />
						</If>
					</Section>
				</If>
				<Section title={t("page.services")} owner={false}>
					<View class="gap-3 md:flex-row">
						<If when={quotas() || balance()}>
							<View class="md:flex-1">
								<QuotasLeft quotas={known(quotas())} balances={known(balance())} />
							</View>
						</If>
						<If when={rates()}>
							{(current) => (
								<View class="md:flex-1">
									<PoundRates rates={current()} />
								</View>
							)}
						</If>
					</View>
				</Section>
				<DayCalendar open={props.panel === "calendar"} source={source()} onOpenChange={props.onClose} />
				<ShareReceipt
					open={props.panel === "receipt"}
					source={{
						presence: presence(),
						notice: notice(),
						map: known(map()),
						history: known(health()),
						spending: known(purchases()),
						quotas: known(quotas()),
						rates: known(rates()),
					}}
					onOpenChange={props.onClose}
				/>
			</View>
		</If>
	);
}
