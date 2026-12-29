import { cleanup, computed, effect, signal, View } from "nsh";
import { Month } from "../calendar/Month";
import { homeDate } from "../shared/format";
import type { PlaceMap } from "../types";
import { PlaceView } from "./PlaceView";
import { WorldClock } from "./WorldClock";

export function Whereabouts(props: { map: PlaceMap | null; onCalendar: () => void }) {
	const time = signal(Date.now());
	const date = computed(() => homeDate(time()));
	effect(() => {
		const timer = setInterval(() => time.set(Date.now()), 1000);
		cleanup(() => clearInterval(timer));
	});
	return (
		<View class="flex-row flex-wrap gap-3 md:flex-nowrap">
			<View class="min-w-[190px] flex-[3] md:flex-[7]">
				<Month date={date()} onOpen={props.onCalendar} />
			</View>
			<View class="flex-[2] md:flex-[11]">
				<WorldClock time={time()} />
			</View>
			<If when={props.map}>
				{(map) => (
					<View class="w-full md:w-auto md:flex-[9]">
						<PlaceView map={map()} />
					</View>
				)}
			</If>
		</View>
	);
}
