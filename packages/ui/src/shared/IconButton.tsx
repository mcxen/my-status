import { Text } from "nsh";
import { Button, Tooltip } from "nsh/base";
import type { IconName } from "../types";
import { Icon } from "./Icon";

export const iconButtonClass =
	"size-9 items-center justify-center rounded-lg hover:bg-hover focus-visible:outline-2 focus-visible:outline-ring";

export function IconButton(props: { icon: IconName; label: string; onPress: () => void }) {
	return (
		<Button
			accessibilityLabel={props.label}
			onPress={props.onPress}
			tooltip={<Hint text={props.label} />}
			class={iconButtonClass}
		>
			<Icon name={props.icon} color="foreground" />
		</Button>
	);
}

export function Hint(props: { text: string }) {
	return (
		<Tooltip
			placement="bottom"
			class="rounded-md bg-primary px-2 py-1 transition-opacity duration-100"
			startingClass="opacity-0"
			endingClass="opacity-0"
		>
			<Text class="text-xs text-primary-foreground">{props.text}</Text>
		</Tooltip>
	);
}
