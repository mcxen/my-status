import { Text, View } from "nsh";
import type { BarRow } from "../types";
import { toneBackground } from "./tones";

const lengthOf = ({ parts }: BarRow) => parts.reduce((sum, { value }) => sum + value, 0);

export function BarRows(props: { rows: BarRow[] }) {
	const longest = () => Math.max(1, ...props.rows.map(lengthOf));
	return (
		<View accessibilityElementsHidden class="gap-1.5">
			<Each of={props.rows} key={({ name }) => name}>
				{(row) => (
					<View class="flex-row items-center gap-3">
						<Text class="w-24 shrink-0 truncate text-sm tabular-nums text-muted-foreground">
							{row().name}
						</Text>
						<View class="h-5 flex-1 flex-row">
							<View
								class="flex-row gap-0.5 overflow-hidden rounded"
								style={{ width: `${(lengthOf(row()) / longest()) * 100}%` }}
							>
								<Each of={row().parts.filter(({ value }) => value > 0)} key={({ tone }) => tone}>
									{(part) => (
										<View
											class={toneBackground[part().tone]}
											style={{ flexGrow: part().value, flexBasis: 0 }}
										/>
									)}
								</Each>
							</View>
						</View>
						<Text class="w-20 shrink-0 text-right text-sm font-semibold tabular-nums text-foreground">
							{row().total}
						</Text>
					</View>
				)}
			</Each>
		</View>
	);
}
