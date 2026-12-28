import type { PlotMotion } from "nsh/base/plot";

export const motion: PlotMotion = {
	appear: { duration: 700, easing: "easeOut" },
	update: { duration: 450, easing: "easeInOut" },
	enter: { duration: 120 },
	exit: { duration: 180 },
	pointer: { stiffness: 320, damping: 32 },
};

export const crossLineClass = "h-full w-px bg-foreground/25";
