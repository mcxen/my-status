import { Scroll, Text, View } from "nsh";
import type { FigureGroup, FigureRow } from "../types";
import { Swatch } from "./Swatch";

const nameCell = "sticky left-0 z-10 w-28 shrink-0 flex-row items-center gap-2 bg-card py-1 pr-3 md:w-36";
const valueCell =
	"min-w-[88px] md:min-w-[76px] flex-1 whitespace-nowrap py-1 text-right text-sm tabular-nums";

export function FigureTable(props: {
	label: string;
	columns: string[];
	groups: FigureGroup[];
	totals: FigureRow[];
}) {
	return (
		<Scroll horizontal contentClass="min-w-full">
			<View role="table" accessibilityLabel={props.label} class="grow">
				<View role="row" class="flex-row">
					<View role="cell" class={nameCell} />
					<Each of={props.columns}>
						{(column) => (
							<Text role="columnheader" class={`${valueCell} text-muted-foreground`}>
								{column()}
							</Text>
						)}
					</Each>
				</View>
				<Each of={props.groups} key={({ title }) => String(title)}>
					{(group) => (
						<>
							<If when={group().title}>
								{(title) => (
									<Text class="sticky left-0 border-t border-border pb-1 pt-2.5 text-[13px] font-medium text-muted-foreground">
										{title()}
									</Text>
								)}
							</If>
							<Rows rows={group().rows} weight="" />
						</>
					)}
				</Each>
				<Rows rows={props.totals} weight="font-semibold" />
			</View>
		</Scroll>
	);
}

function Rows(props: { rows: FigureRow[]; weight: string }) {
	return (
		<Each of={props.rows} key={({ name }) => name}>
			{(row) => (
				<View role="row" class="flex-row border-t border-border">
					<View role="cell" class={nameCell}>
						<If when={row().tone}>{(tone) => <Swatch tone={tone()} />}</If>
						<Text class={`shrink truncate text-sm text-foreground ${props.weight}`}>{row().name}</Text>
					</View>
					<Each of={row().values}>
						{(value) => (
							<Text role="cell" class={`${valueCell} text-foreground ${props.weight}`}>
								{value()}
							</Text>
						)}
					</Each>
				</View>
			)}
		</Each>
	);
}
