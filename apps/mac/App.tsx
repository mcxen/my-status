import { cleanup, effect, mount, openUrl, signal, Storage } from "nsh";
import { Application, Tray, Window } from "nsh/desktop";
import { t } from "nsh/i18n";
import { MacPresence, type PresenceStatus, type SignInResult } from "mac-presence";
import { StatusWindow } from "./StatusWindow";
import icon from "./tray.svg";

const PAGE = "https://status.kawa.ee";
const REFRESH = 5_000;

function App() {
	const status = signal<PresenceStatus>("signedOut");
	const paused = signal(false);
	const atLogin = signal(false);
	const signInResult = signal<SignInResult | null>(null);
	const shown = signal(false);
	const signedOut = () => status() === "signedOut" || status() === "notOwner";

	const refresh = async () => {
		const next = await MacPresence.status();
		if (next === "signedOut" && status() !== "signedOut") shown.set(true);
		status.set(next);
	};
	const openAtLogin = async (next: boolean) => {
		await Application.setLaunchAtLogin(next);
		atLogin.set(await Application.launchAtLogin());
	};
	const signIn = async () => {
		signInResult.set(null);
		const result = await MacPresence.signIn();
		signInResult.set(result);
		await refresh();
		if (result === "signedIn") await openAtLogin(true);
		else shown.set(true);
	};
	const pause = async (next: boolean) => {
		paused.set(next);
		await MacPresence.setPaused(next);
		await Storage.setItem("paused", String(next));
		await refresh();
	};
	const start = async () => {
		paused.set((await Storage.getItem("paused")) === "true");
		await MacPresence.start(paused());
		shown.set(!(await MacPresence.signedIn()));
		atLogin.set(await Application.launchAtLogin());
		await refresh();
	};
	void start();

	const timer = setInterval(() => void refresh(), REFRESH);
	cleanup(() => clearInterval(timer));
	Application.on("quit", () => MacPresence.stop());
	Application.on("reopen", () => shown.set(true));

	effect(() => {
		const note = t(`status.${status()}`);
		Tray.set({
			icon,
			tooltip: note,
			menu: [
				{ label: note, disabled: true },
				{ label: t("window.open"), onSelect: () => shown.set(true) },
				{ type: "separator" },
				signedOut()
					? { label: t("menu.sign_in"), onSelect: () => void signIn() }
					: { label: t("menu.share"), checked: !paused(), onSelect: () => void pause(!paused()) },
				{ label: t("menu.list"), onSelect: () => void MacPresence.editList() },
				{ label: t("menu.page"), onSelect: () => void openUrl(PAGE) },
				{ type: "separator" },
				{ label: t("menu.login"), checked: atLogin(), onSelect: () => void openAtLogin(!atLogin()) },
				{ label: t("menu.quit"), onSelect: () => Application.quit() },
			],
		});
	});
	return (
		<Window
			id="main"
			title="Status"
			open={shown()}
			defaultSize={{ width: 360, height: 320 }}
			sizeToContent="height"
			resizable={false}
			closeOnPress={false}
			onClosePress={() => shown.set(false)}
		>
			<StatusWindow
				status={status()}
				signedOut={signedOut()}
				signInResult={signInResult()}
				paused={paused()}
				atLogin={atLogin()}
				onSignIn={() => void signIn()}
				onPause={(next) => void pause(next)}
				onOpenAtLogin={(next) => void openAtLogin(next)}
				onEditList={() => void MacPresence.editList()}
				onOpenPage={() => void openUrl(PAGE)}
			/>
		</Window>
	);
}

mount(App);
