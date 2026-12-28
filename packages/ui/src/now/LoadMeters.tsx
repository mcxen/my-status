import { View } from "nsh";
import { Meter } from "../shared/Meter";
import type { Load } from "../types";
import { loadLabels } from "./labels";

const FULL = 90;

export function LoadMeters(props: { load: Load }) {
	return (
		<View class="flex-row flex-wrap gap-x-6 gap-y-2 pt-1">
			<Each of={loadLabels(props.load)} key={({ name }) => name}>
				{(label) => (
					<View class="w-40">
						<Meter
							name={label().name}
							value={label().value}
							percent={label().percent}
							low={label().percent >= FULL}
						/>
					</View>
				)}
			</Each>
		</View>
	);
}
