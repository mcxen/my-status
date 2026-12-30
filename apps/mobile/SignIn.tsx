import { signal, Text, View } from "nsh";
import { Button, Input } from "nsh/base";
import { t } from "nsh/i18n";

export function SignIn(props: { note: string; busy: boolean; onSignIn: (token: string) => void }) {
	const token = signal("");
	return (
		<View class="flex-1 justify-between gap-6">
			<View class="gap-4">
				<Text class="text-base leading-relaxed text-muted-foreground">{t("sign_in.about")}</Text>
				<Text accessibilityLiveRegion="polite" class="text-[15px] text-warning">
					{props.note}
				</Text>
			</View>
			<View class="gap-4">
				<Text class="text-[13px] leading-relaxed text-muted-foreground">{t("sign_in.access")}</Text>
				<Input value={token()} onChange={({ value }) => token.set(value)} placeholder="Owner passphrase" accessibilityLabel="Owner passphrase" class="h-12 rounded-lg border border-input px-3 text-base text-foreground" />
				<Button
					disabled={props.busy}
					onPress={() => props.onSignIn(token())}
					class="h-12 items-center justify-center rounded-lg bg-primary active:opacity-80 disabled:opacity-40"
				>
					<Text class="text-base font-medium text-primary-foreground">{t("sign_in.start")}</Text>
				</Button>
			</View>
		</View>
	);
}
