import { mount, resource, Scroll, signal, Text, View } from "nsh";
import { Button } from "nsh/base";
import { t } from "nsh/i18n";
import { Haptics } from "nsh/mobile";
import { PhoneSync, type SyncResult } from "phone-sync";
import type { HealthHistory } from "my-status-ui";
import { SignIn } from "./SignIn";
import { Trends } from "./Trends";
import type { SyncState } from "./types";

function App() {
	const signedIn = signal<boolean | null>(null);
	const state = signal<SyncState | null>(null);
	const history = resource(async ({ signal: abort }) => {
		const response = await fetch(`${await PhoneSync.server()}/api/health`, { signal: abort });
		const body: HealthHistory | null = await response.json();
		return body;
	});

	const run = async (action: () => Promise<SyncResult>) => {
		state.set("syncing");
		const result = await action();
		state.set(result);
		signedIn.set(await PhoneSync.signedIn());
		history.refetch();
		return result;
	};
	const runByHand = async (action: () => Promise<SyncResult>) => {
		const result = await run(action);
		Haptics.notification(result === "synced" ? "success" : "error");
	};
	const open = async () => {
		signedIn.set(await PhoneSync.signedIn());
		if (signedIn()) await run(() => PhoneSync.sync());
	};
	void open();

	const failed = () => state() !== null && state() !== "synced" && state() !== "syncing";
	const note = () => {
		const current = state();
		return current === null ? "" : t(`sync.${current}`);
	};
	return (
		<Scroll
			class="flex-1 bg-background"
			refreshing={signedIn() === true && state() === "syncing"}
			onRefresh={() => void open()}
		>
			<View
				class="gap-7 px-5"
				style={{
					paddingTop: "calc(env(safe-area-inset-top) + 16px)",
					paddingBottom: "calc(env(safe-area-inset-bottom) + 32px)",
				}}
			>
				<View class="flex-row items-center gap-3">
					<View class="flex-1 gap-0.5">
						<Text role="header" class="text-[28px] font-semibold text-foreground">
							{t("status.health.title")}
						</Text>
						<Text
							accessibilityLiveRegion="polite"
							class="text-[13px] tabular-nums text-muted-foreground"
							classList={{ "text-warning": failed() }}
						>
							{note()}
						</Text>
					</View>
					<If when={signedIn()}>
						<Button
							disabled={state() === "syncing"}
							onPress={() => void runByHand(() => PhoneSync.sync())}
							hitSlop={10}
							class="h-9 justify-center rounded-md bg-secondary px-4 active:opacity-70 disabled:opacity-40"
						>
							<Text class="text-[15px] font-medium text-foreground">{t("sync.start")}</Text>
						</Button>
					</If>
				</View>
				<If when={signedIn() === false}>
					<SignIn syncing={state() === "syncing"} onSignIn={() => void runByHand(() => PhoneSync.signIn())} />
				</If>
				<If when={signedIn()}>
					<If when={history()}>{(current) => <Trends history={current()} />}</If>
					<If when={history() === null || history.error()}>
						<Text class="text-base text-muted-foreground">
							{t(history.error() ? "trends.unreachable" : "trends.none")}
						</Text>
					</If>
				</If>
			</View>
		</Scroll>
	);
}

mount(App);
