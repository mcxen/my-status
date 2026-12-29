import { cleanup, effect, lifecycle, linkedSignal, resource, signal, Text, View } from "nsh";
import { t } from "nsh/i18n";
import { Haptics } from "nsh/mobile";
import {
	type Admin,
	type Balance,
	type HealthHistory,
	known,
	type Notice,
	type PlaceMap,
	type Quotas,
	type Section,
	type Spending,
	type Status,
} from "my-status-ui";
import { read, write } from "../api";
import { NoticeCard } from "./NoticeCard";
import { PartsCard } from "./PartsCard";

const REFRESH = 10_000;

/** Loads everything again for each `round`. */
export function Board(props: { round: number }) {
	const round = () => props.round;
	const admin = resource(round, () => read<Admin | null>("/api/admin"));
	const status = resource(round, () => read<Status>("/api/status"));
	const map = resource(round, () => read<PlaceMap | null>("/api/map"));
	const health = resource(round, () => read<HealthHistory | null>("/api/health"));
	const purchases = resource(round, () => read<Spending | null>("/api/purchases"));
	const quotas = resource(round, () => read<Quotas | null>("/api/quotas"));
	const balance = resource(round, () => read<Balance[] | null>("/api/balance"));
	const all = [admin, status, map, health, purchases, quotas, balance];
	const failed = signal(false);

	// A switch moves at once and falls back to what the server holds.
	const settings = linkedSignal(() => known(admin()));
	const change = async (next: Admin, path: string, body: Section[] | Notice | null) => {
		const before = settings();
		settings.set(next);
		failed.set(false);
		try {
			await write(path, body);
		} catch {
			settings.set(before);
			failed.set(true);
			Haptics.notification("error");
			return;
		}
		Haptics.notification("success");
		for (const part of all) part.refetch();
	};

	effect(() => {
		if (lifecycle() === "background") return;
		const timer = setInterval(() => {
			admin.refetch();
			status.refetch();
		}, REFRESH);
		cleanup(() => clearInterval(timer));
	});

	return (
		<View class="gap-4">
			<If when={failed() || admin.error()}>
				<Text role="alert" class="text-[15px] text-warning">
					{t(failed() ? "board.not_saved" : "sync.unreachable")}
				</Text>
			</If>
			<If when={settings()}>
				{(current) => (
					<>
						<NoticeCard
							notice={current().notice}
							onChange={(notice) => void change({ ...current(), notice }, "/api/notice", notice)}
						/>
						<PartsCard
							hidden={current().hidden}
							parts={{
								status: known(status()),
								map: known(map()),
								health: known(health()),
								purchases: known(purchases()),
								quotas: known(quotas()),
								balance: known(balance()),
							}}
							onShow={(section, shown) => {
								const others = current().hidden.filter((hidden) => hidden !== section);
								const hidden = shown ? others : [...others, section];
								void change({ ...current(), hidden }, "/api/hidden", hidden);
							}}
						/>
					</>
				)}
			</If>
		</View>
	);
}
