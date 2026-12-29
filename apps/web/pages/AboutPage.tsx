import { Text, View } from "nsh";
import { t } from "nsh/i18n";
import { Card, Device, type DeviceKind } from "my-status-ui";
import { PageLink } from "../shell/navigation";
import type { NeverShown } from "../types";

const kept: NeverShown[] = ["place", "titles", "sites", "health", "amounts"];

export function AboutPage() {
	return (
		<View class="mx-auto w-full max-w-3xl gap-4">
			<View class="items-start gap-2 pb-3">
				<Text role="header" accessibilityLevel={1} class="text-2xl font-semibold text-foreground">
					{t("about.title")}
				</Text>
				<Text class="text-base text-foreground">{t("about.subtitle")}</Text>
				<PageLink href="/" label={null} class="rounded-sm hover:opacity-70">
					<Text class="text-base text-foreground underline">{t("about.live")}</Text>
				</PageLink>
			</View>
			<Card icon="sources" title={t("about.sources")} aside={null}>
				<View>
					<Source devices={["mac"]} text={t("about.mac.text")} />
					<Source devices={["watch", "phone"]} text={t("about.phone.text")} />
					<Source devices={[]} text={t("about.bank.text")} />
				</View>
			</Card>
			<Card icon="hidden" title={t("about.kept.title")} aside={null}>
				<View>
					<Each of={kept}>
						{(item) => (
							<Text class="border-t border-border py-2.5 text-sm text-foreground">
								{t(`about.kept.${item()}`)}
							</Text>
						)}
					</Each>
				</View>
			</Card>
			<Text class="text-[13px] text-muted-foreground">{t("about.built")}</Text>
		</View>
	);
}

function Source(props: { devices: DeviceKind[]; text: string }) {
	return (
		<View class="gap-2 border-t border-border py-3 md:flex-row md:gap-4">
			<View class="gap-1 md:w-52">
				<Each of={props.devices}>{(kind) => <Device kind={kind()} />}</Each>
				<If when={props.devices.length === 0}>
					<Text class="text-[13px] text-muted-foreground">{t("about.bank.title")}</Text>
				</If>
			</View>
			<Text class="flex-1 text-sm text-foreground">{props.text}</Text>
		</View>
	);
}
