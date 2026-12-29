import { type JSX, Text, View } from "nsh";
import { t } from "nsh/i18n";
import { Icon, Note } from "my-status-ui";

export function Section(props: { title: string; owner: boolean; children: JSX.Element }) {
	return (
		<View class="gap-3 pt-3">
			<View class="flex-row items-center justify-between gap-4">
				<Text role="header" class="text-lg font-semibold tracking-tight text-foreground">
					{props.title}
				</Text>
				<If when={props.owner}>
					<View class="flex-row items-center gap-1.5">
						<Icon name="lock" color="muted-foreground" />
						<Note text={t("owner.private")} />
					</View>
				</If>
			</View>
			{props.children}
		</View>
	);
}
