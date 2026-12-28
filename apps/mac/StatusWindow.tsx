import { Text, View } from "nsh";
import { Button, Switch } from "nsh/base";
import { t } from "nsh/i18n";
import type { PresenceStatus, SignInResult } from "mac-presence";

const buttonClass = "h-9 items-center justify-center rounded-md px-4 active:opacity-80";

export function StatusWindow(props: {
	status: PresenceStatus;
	signedOut: boolean;
	signInResult: SignInResult | null;
	paused: boolean;
	atLogin: boolean;
	onSignIn: () => void;
	onPause: (paused: boolean) => void;
	onOpenAtLogin: (atLogin: boolean) => void;
	onEditList: () => void;
	onOpenPage: () => void;
}) {
	return (
		<View class="gap-5 bg-background p-6">
			<View class="gap-2">
				<View class="flex-row items-center gap-2">
					<View
						class="size-2.5 rounded-full bg-warning"
						classList={{ "bg-live": props.status === "shared" }}
					/>
					<Text role="header" accessibilityLiveRegion="polite" class="text-lg font-semibold text-foreground">
						{t(`status.${props.status}`)}
					</Text>
				</View>
				<Text class="text-[13px] leading-relaxed text-muted-foreground">{t("window.about")}</Text>
			</View>
			<If when={props.signedOut}>
				<View class="gap-2">
					<Button onPress={props.onSignIn} class={`${buttonClass} bg-primary`}>
						<Text class="text-sm font-medium text-primary-foreground">{t("menu.sign_in")}</Text>
					</Button>
					<If when={props.signInResult}>
						{(result) => <Text class="text-[13px] text-warning">{t(`sign_in.${result()}`)}</Text>}
					</If>
				</View>
			</If>
			<View class="rounded-md border border-border bg-card px-4">
				<Toggle label={t("menu.share")} checked={!props.paused} onChange={(share) => props.onPause(!share)} />
				<View class="h-px bg-border" />
				<Toggle label={t("menu.login")} checked={props.atLogin} onChange={props.onOpenAtLogin} />
			</View>
			<View class="flex-row gap-3">
				<Button onPress={props.onEditList} class={`${buttonClass} flex-1 bg-secondary`}>
					<Text class="text-sm text-foreground">{t("menu.list")}</Text>
				</Button>
				<Button onPress={props.onOpenPage} class={`${buttonClass} flex-1 bg-secondary`}>
					<Text class="text-sm text-foreground">{t("menu.page")}</Text>
				</Button>
			</View>
		</View>
	);
}

function Toggle(props: { label: string; checked: boolean; onChange: (checked: boolean) => void }) {
	return (
		<View class="h-11 flex-row items-center justify-between">
			<Text class="text-sm text-foreground">{props.label}</Text>
			<Switch
				checked={props.checked}
				onChange={({ checked }) => props.onChange(checked)}
				accessibilityLabel={props.label}
				trackClass="w-9 rounded-full bg-input p-0.5 transition-colors checked:bg-live"
				thumbClass="size-4 rounded-full bg-white shadow-sm transition-transform checked:translate-x-4"
			/>
		</View>
	);
}
