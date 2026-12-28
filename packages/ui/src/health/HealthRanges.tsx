import { t } from "nsh/i18n";
import { Choices } from "../shared/Choices";
import type { HealthRange, HealthRangeName } from "../types";
import { healthRanges } from "./series";

export function HealthRanges(props: { range: HealthRange; onChange: (range: HealthRange) => void }) {
	const choose = (chosen: HealthRangeName) => {
		for (const range of healthRanges) if (range.name === chosen) props.onChange(range);
	};
	return (
		<Choices
			label={t("status.health.range")}
			choices={healthRanges.map(({ name }) => ({ name, label: t(`status.health.range.${name}`) }))}
			chosen={props.range.name}
			onChange={choose}
		/>
	);
}
