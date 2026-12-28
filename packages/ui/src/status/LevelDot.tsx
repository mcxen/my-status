import { View } from "nsh";
import type { StatusLevel } from "../types";

const dots: Record<StatusLevel, string> = {
	ok: "bg-live",
	low: "bg-warning",
	pending: "bg-live/45",
	none: "bg-ash/40",
};

export const LevelDot = (props: { level: StatusLevel; size: "small" | "normal" }) => (
	<View
		accessibilityElementsHidden
		class={`rounded-full ${props.size === "small" ? "size-1" : "size-2"} ${dots[props.level]}`}
	/>
);
