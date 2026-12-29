import { Text, View } from "nsh";
import { Switch } from "nsh/base";
import { t } from "nsh/i18n";
import { Card, Note, type Section, sections } from "my-status-ui";
import { partLabel } from "./parts";
import type { PageParts } from "../types";

export function PartsCard(props: {
	parts: PageParts;
	hidden: Section[];
	onShow: (section: Section, shown: boolean) => void;
}) {
	return (
		<Card icon="eye" title={t("parts.title")} aside={null}>
			<View>
				<Each of={sections}>
					{(section) => {
						const shown = () => !props.hidden.includes(section());
						return (
							<View class="min-h-16 flex-row items-center gap-4 border-t border-border py-2.5">
								<View class="flex-1 gap-0.5" classList={{ "opacity-50": !shown() }}>
									<Text class="text-[15px] font-medium text-foreground">{t(`parts.${section()}`)}</Text>
									<Note text={shown() ? partLabel(section(), props.parts) : t("parts.hidden")} />
								</View>
								<Switch
									checked={shown()}
									onChange={({ checked }) => props.onShow(section(), checked)}
									accessibilityLabel={t(`parts.${section()}`)}
									hitSlop={8}
									trackClass="w-[50px] rounded-full bg-input p-[3px] transition-colors checked:bg-live"
									thumbClass="size-6 rounded-full bg-white shadow-sm transition-transform checked:translate-x-5"
								/>
							</View>
						);
					}}
				</Each>
			</View>
		</Card>
	);
}
