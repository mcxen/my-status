import { View } from "nsh";
import { t } from "nsh/i18n";
import { Note } from "../shared/Card";
import { Swatch } from "../shared/Swatch";
import { spendingGroups } from "./groups";

export function GroupLegend() {
	return (
		<View class="flex-row flex-wrap gap-x-4 gap-y-1">
			<Each of={spendingGroups} key={({ name }) => name}>
				{(group) => (
					<View class="flex-row items-center gap-1.5">
						<Swatch tone={group().tone} />
						<Note text={t(`status.spending.group.${group().name}`)} />
					</View>
				)}
			</Each>
		</View>
	);
}
