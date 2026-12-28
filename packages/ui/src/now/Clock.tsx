import { cleanup, effect, signal } from "nsh";
import { Figure } from "../shared/Figure";
import { clockLabel, weekdayLabel } from "../shared/format";

export function Clock() {
	const now = signal(Date.now());
	effect(() => {
		const timer = setInterval(() => now.set(Date.now()), 10_000);
		cleanup(() => clearInterval(timer));
	});
	return <Figure label={weekdayLabel(now())} value={clockLabel(now())} />;
}
