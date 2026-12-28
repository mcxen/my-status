import type { Tone } from "../types";

export const toneFill: Record<Tone, string> = {
	clay: "fill-clay",
	sage: "fill-sage",
	plum: "fill-plum",
	ash: "fill-ash",
};

export const toneBackground: Record<Tone, string> = {
	clay: "bg-clay",
	sage: "bg-sage",
	plum: "bg-plum",
	ash: "bg-ash",
};

export const toneFlow: Record<Tone, string> = {
	clay: "fill-clay/30",
	sage: "fill-sage/30",
	plum: "fill-plum/30",
	ash: "fill-ash/30",
};
