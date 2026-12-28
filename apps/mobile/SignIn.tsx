import { Text, View } from "nsh";
import { Button } from "nsh/base";
import { t } from "nsh/i18n";

export function SignIn(props: { syncing: boolean; onSignIn: () => void }) {
	return (
		<View class="gap-6">
			<Text class="text-base leading-relaxed text-foreground">{t("sign_in.about")}</Text>
			<Button
				disabled={props.syncing}
				onPress={props.onSignIn}
				class="h-12 items-center justify-center rounded-md bg-primary active:opacity-80 disabled:opacity-40"
			>
				<Text class="text-base font-medium text-primary-foreground">
					{props.syncing ? t("sync.syncing") : t("sign_in.start")}
				</Text>
			</Button>
			<Text class="text-[13px] leading-relaxed text-muted-foreground">{t("sign_in.access")}</Text>
		</View>
	);
}
