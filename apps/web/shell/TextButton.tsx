import { Text } from "nsh";
import { Button } from "nsh/base";
import { focusClass } from "./navigation";

export const buttonClass = `h-8 items-center justify-center rounded-lg border border-input px-3 hover:bg-hover ${focusClass}`;

export function TextButton(props: { label: string; onPress: () => void }) {
	return (
		<Button onPress={props.onPress} class={`self-start ${buttonClass}`}>
			<Text class="text-[13px] font-medium text-foreground">{props.label}</Text>
		</Button>
	);
}
