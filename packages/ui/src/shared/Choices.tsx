import { Text } from "nsh";
import { Tab, Tabs } from "nsh/base";
import type { Choice } from "../types";

export function Choices<Name extends string>(props: {
	label: string;
	choices: Choice<Name>[];
	chosen: Name;
	onChange: (name: Name) => void;
}) {
	return (
		<Tabs
			accessibilityLabel={props.label}
			indicatorClass="inset-y-0 rounded-md bg-card dark:bg-input"
			class="flex-row rounded-md bg-muted p-0.5"
		>
			<Each of={props.choices} key={({ name }) => name}>
				{(choice) => (
					<Tab
						selected={props.chosen === choice().name}
						onPress={() => props.onChange(choice().name)}
						class="h-9 grow items-center justify-center px-3.5 md:h-7"
					>
						<Text class="text-[13px] font-medium text-foreground">{choice().label}</Text>
					</Tab>
				)}
			</Each>
		</Tabs>
	);
}
