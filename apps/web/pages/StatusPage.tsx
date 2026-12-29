import { cleanup, computed, effect, lifecycle, resource, signal, View } from "nsh";
import { t } from "nsh/i18n";
import {
	type Balance,
	DayCalendar,
	Health,
	type HealthHistory,
	healthSeries,
	known,
	Now,
	type PlaceMap,
	PoundRates,
	Purchases,
	type Quotas,
	QuotasLeft,
	type Rates,
	ShareReceipt,
	StatusTable,
	type Spending,
	type Status,
	timeLabel,
	Whereabouts,
} from "my-status-ui";
import { read } from "../api";
import { HealthRecords } from "../owner/HealthRecords";
import { HeartRateToday } from "../owner/HeartRateToday";
import { Ledger } from "../owner/Ledger";
import type { PanelName } from "../types";
import { Section } from "./Section";

const REFRESH = 10_000;

export function StatusPage(props: {
	owner: boolean;
	panel: PanelName | null;
	onOpen: (panel: PanelName) => void;
	onClose: () => void;
	onReturn: () => void;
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
	let hidden = false;
	effect(() => {
		if (lifecycle() === "background") {
			hidden = true;
			return;
		}
		if (hidden) {
			for (const part of [status, health, purchases, rates, quotas, balance]) part.refetch();
			props.onReturn();
		}
		hidden = false;
		const timer = setInterval(() => status.refetch(), REFRESH);
		cleanup(() => clearInterval(timer));
	});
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
		<View class="gap-4">
			<View class="pb-2">
				<Now presence={presence()} notice={notice()} note={note()} />
			</View>
			<Whereabouts map={known(map())} onCalendar={() => props.onOpen("calendar")} />
			<StatusTable source={source()} />
			<If when={props.owner || measured().length > 0}>
				<Section title={t("status.health.title")} owner={props.owner}>
					<If when={props.owner}>
						<HeartRateToday />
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
				<View class="gap-4 md:flex-row">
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
	);
}
