import type { JSX } from "nsh";
import { Dialog } from "nsh/base";

export function Panel(props: {
	open: boolean;
	title: string;
	onOpenChange: (open: boolean) => void;
	children: JSX.Element;
}) {
	return (
		<Dialog
			open={props.open}
			animation="fade"
			accessibilityLabel={props.title}
			onOpenChange={({ open }) => props.onOpenChange(open)}
			backdropClass="bg-black/45"
			class="m-auto max-h-[94%] w-[380px] max-w-[94%] shrink overflow-hidden rounded-[14px] bg-popover"
		>
			{props.children}
		</Dialog>
	);
}
