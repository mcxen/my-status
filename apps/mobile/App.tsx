import { mount, signal, Text, View } from "nsh";
import { Button } from "nsh/base";
import { t } from "nsh/i18n";
import { Haptics } from "nsh/mobile";
import { PhoneSync, type SyncResult } from "phone-sync";
import { dayLabel, localDate, timeLabel } from "my-status-ui";
import type { SyncState } from "./types";

function App() {
	const signedIn = signal<boolean | null>(null);
	const syncedAt = signal<number | null>(null);
	const state = signal<SyncState | null>(null);

	const refresh = async () => {
		signedIn.set(await PhoneSync.signedIn());
		syncedAt.set(await PhoneSync.syncedAt());
	};
	const run = async (action: () => Promise<SyncResult>) => {
		state.set("syncing");
		const result = await action();
		state.set(result);
		await refresh();
		return result;
	};
	const runByHand = async (action: () => Promise<SyncResult>) => {
		const result = await run(action);
		Haptics.notification(result === "synced" ? "success" : "error");
	};
	const open = async () => {
		await refresh();
		if (signedIn()) await run(() => PhoneSync.sync());
	};
	void open();

	const syncing = () => state() === "syncing";
	const failed = () => state() !== null && state() !== "synced" && !syncing();
	const note = () => {
		const current = state();
		return current === null ? "" : t(`sync.${current}`);
	};
	const time = () => {
		const seconds = syncedAt();
		if (seconds === null) return t("sync.never");
		return `${dayLabel(localDate(seconds * 1000))} ${timeLabel(seconds * 1000)}`;
	};
	return (
		<View
			class="flex-1 justify-between bg-background px-5"
			style={{
				paddingTop: "calc(env(safe-area-inset-top) + 24px)",
				paddingBottom: "calc(env(safe-area-inset-bottom) + 20px)",
			}}
		>
			<View class="gap-6">
				<Text role="header" class="text-[28px] font-semibold text-foreground">
					Status
				</Text>
				<Text class="text-base leading-relaxed text-muted-foreground">{t("sign_in.about")}</Text>
				<If when={signedIn()}>
					<View class="gap-1">
						<Text class="text-[13px] text-muted-foreground">{t("sync.last")}</Text>
						<Text class="text-[28px] font-semibold tabular-nums text-foreground">{time()}</Text>
					</View>
				</If>
				<Text
					accessibilityLiveRegion="polite"
					class="text-[15px] text-muted-foreground"
					classList={{ "text-warning": failed() }}
				>
					{note()}
				</Text>
			</View>
			<If when={signedIn() !== null}>
				<View class="gap-4">
					<If when={signedIn() === false}>
						<Text class="text-[13px] leading-relaxed text-muted-foreground">{t("sign_in.access")}</Text>
					</If>
					<Button
						disabled={syncing()}
						onPress={() => void runByHand(() => (signedIn() ? PhoneSync.sync() : PhoneSync.signIn()))}
						class="h-12 items-center justify-center rounded-md bg-primary active:opacity-80 disabled:opacity-40"
					>
						<Text class="text-base font-medium text-primary-foreground">
							{signedIn() ? t("sync.start") : t("sign_in.start")}
						</Text>
					</Button>
				</View>
			</If>
		</View>
	);
}

mount(App);
