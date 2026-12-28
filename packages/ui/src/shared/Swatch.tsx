import { View } from "nsh";
import type { Tone } from "../types";
import { toneBackground } from "./tones";

export function Swatch(props: { tone: Tone }) {
	return <View accessibilityElementsHidden class={`size-2.5 rounded-[3px] ${toneBackground[props.tone]}`} />;
}
