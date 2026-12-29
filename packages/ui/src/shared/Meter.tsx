import { Text, View } from "nsh";
import { Progress } from "nsh/base";
import { Note } from "./Card";

export function Meter(props: {
	name: string;
	value: string;
	percent: number;
	low: boolean;
	stacked: boolean;
}) {
	return (
		<View class="gap-1">
			<View classList={{ "flex-row items-baseline justify-between gap-1": !props.stacked }}>
				<Note text={props.name} />
				<Text
					class="text-sm font-semibold tabular-nums"
					classList={{ "text-warning": props.low, "text-foreground": !props.low }}
				>
					{props.value}
				</Text>
			</View>
			<Progress
				value={props.percent}
				accessibilityLabel={props.name}
				trackClass="h-1.5 overflow-hidden rounded-full bg-muted"
				indicatorClass={`h-full rounded-full transition-all duration-500 ${props.low ? "bg-warning" : "bg-foreground/70"}`}
			/>
		</View>
	);
}
