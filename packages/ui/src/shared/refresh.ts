import { cleanup, effect, lifecycle } from "nsh";

export const HALF_HOUR = 30 * 60_000;

export function refreshEvery(period: number, refresh: () => void) {
	let last = Date.now();
	const run = () => {
		last = Date.now();
		refresh();
	};
	effect(() => {
		if (lifecycle() === "background") return;
		if (Date.now() - last >= period) run();
		const timer = setInterval(run, period);
		cleanup(() => clearInterval(timer));
	});
}
