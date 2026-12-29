import { type JSX, Text, View } from "nsh";
import type { IconName } from "../types";
import { Icon } from "./Icon";

export function Card(props: { icon: IconName; title: string; aside: JSX.Element; children: JSX.Element }) {
	return (
		<View class="grow gap-3.5 rounded-[14px] border border-border bg-card p-4 md:p-5">
			<View class="flex-row flex-wrap items-center gap-x-4 gap-y-2">
				<View class="grow flex-row items-center gap-2">
					<Icon name={props.icon} color="muted-foreground" />
					<Text role="header" class="text-base font-semibold text-foreground">
						{props.title}
					</Text>
				</View>
				{props.aside}
			</View>
			{props.children}
		</View>
	);
}

export function Note(props: { text: string }) {
	return <Text class="text-[13px] tabular-nums text-muted-foreground">{props.text}</Text>;
}
