import { batch, effect, lifecycle, mount, openUrl, Scroll, signal, Text, View } from "nsh";
import { t } from "nsh/i18n";
import { Haptics } from "nsh/mobile";
import { PhoneSync, type SyncResult } from "phone-sync";
import { dayLabel, IconButton, localDate, Note, timeLabel } from "my-status-ui";
import { Board } from "./board/Board";
import { SignIn } from "./SignIn";
import type { SyncState } from "./types";

const PAGE = "https://my-status.imsalt.workers.dev";

function App() {
	const signedIn = signal<boolean | null>(null);
	const syncedAt = signal<number | null>(null);
	const state = signal<SyncState | null>(null);
	const round = signal(0);

	const refresh = async () => {
		const [session, last] = [await PhoneSync.signedIn(), await PhoneSync.syncedAt()];
		batch(() => {
			signedIn.set(session);
			syncedAt.set(last);
			round.set(round() + 1);
		});
	};
	const run = async (action: () => Promise<SyncResult>) => {
		state.set("syncing");
		const result = await action();
		state.set(result);
		await refresh();
		return result;
	};
	const manualRun = async (action: () => Promise<SyncResult>) => {
		const result = await run(action);
		Haptics.notification(result === "synced" ? "success" : "error");
	};
	const open = async () => {
		await refresh();
		if (signedIn()) await run(() => PhoneSync.sync());
	};
	let away = true;
	effect(() => {
		const now = lifecycle();
		if (now === "background") away = true;
		if (now !== "active" || !away) return;
		away = false;
		void open();
	});

	const syncing = () => state() === "syncing";
	const failed = () => state() !== null && state() !== "synced" && !syncing();
	const note = () => {
		const current = state();
		return current === null || current === "synced" ? "" : t(`sync.${current}`);
	};
	const last = () => {
		const seconds = syncedAt();
		if (seconds === null) return `${t("sync.last")} ${t("sync.never")}`;
		return `${t("sync.last")} ${dayLabel(localDate(seconds * 1000))} ${timeLabel(seconds * 1000)}`;
	};
	return (
		<Scroll
			class="flex-1 bg-background"
			contentClass="grow gap-5 px-4"
			contentStyle={{
				paddingTop: "calc(env(safe-area-inset-top) + 16px)",
				paddingBottom: "calc(env(safe-area-inset-bottom) + 16px)",
			}}
			keyboardDismissMode="on-drag"
			keyboardShouldPersistTaps="handled"
		>
			<View class="flex-row items-start pl-1">
				<View class="flex-1 gap-0.5" accessibilityLiveRegion="polite">
					<Text role="header" class="text-[28px] font-semibold text-foreground">
						Status
					</Text>
					<If when={signedIn()}>
						<If when={failed()} else={<Note text={syncing() ? t("sync.syncing") : last()} />}>
							<Text class="text-[13px] text-warning">{note()}</Text>
						</If>
					</If>
				</View>
				<If when={signedIn()}>
					<IconButton
						icon="sync"
						label={t("sync.start")}
						onPress={() => {
							if (!syncing()) void manualRun(() => PhoneSync.sync());
						}}
					/>
				</If>
				<IconButton icon="open" label={t("page.open")} onPress={() => void openUrl(PAGE)} />
			</View>
			<If when={signedIn()}>
				<Board round={round()} />
			</If>
			<If when={signedIn() === false}>
				<SignIn note={note()} busy={syncing()} onSignIn={(token) => void manualRun(() => PhoneSync.signIn(token))} />
			</If>
		</Scroll>
	);
}

mount(App);
