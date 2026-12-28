import { type JSX, Text, View } from "nsh";
import { Note } from "./Card";

export function Figure(props: { label: string; value: string }) {
	return (
		<FigureSlot label={props.label}>
			<FigureValue text={props.value} />
		</FigureSlot>
	);
}

export function FigureSlot(props: { label: string; children: JSX.Element }) {
	return (
		<View class="gap-0.5">
			<Note text={props.label} />
			{props.children}
		</View>
	);
}

export function FigureValue(props: { text: string }) {
	return (
		<Text class="text-[22px] font-semibold leading-tight tracking-tight tabular-nums text-foreground">
			{props.text}
		</Text>
	);
}
