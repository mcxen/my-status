import { Clipboard, computed, resource, signal, View } from "nsh";
import { t } from "nsh/i18n";
import { Note } from "../shared/Card";
import { Choices } from "../shared/Choices";
import { IconButton } from "../shared/IconButton";
import { Panel } from "../shared/Panel";
import type { ReceiptPeriod, ReceiptSource } from "../types";
import { receiptOf, receiptText } from "./contents";
import { receiptImage } from "./paper";
import { Printer } from "./Printer";

const periods: ReceiptPeriod[] = ["day", "week", "month"];

export function ShareReceipt(props: {
	open: boolean;
	source: ReceiptSource;
	onOpenChange: (open: boolean) => void;
}) {
	return (
		<Panel open={props.open} title={t("status.receipt.title")} onOpenChange={props.onOpenChange}>
			<Paper source={props.source} onClose={() => props.onOpenChange(false)} />
		</Panel>
	);
}

function Paper(props: { source: ReceiptSource; onClose: () => void }) {
	const period = signal<ReceiptPeriod>("day");
	const copied = signal(false);
	const receipt = computed(() => receiptOf(period(), props.source));
	// Drawn before it is asked for: a browser takes an image only while it handles the click.
	const image = resource(receipt, receiptImage);
	const choose = (chosen: ReceiptPeriod) => {
		period.set(chosen);
		copied.set(false);
	};
	const copy = async (src: string) => {
		await Clipboard.writeImage(src);
		copied.set(true);
	};
	return (
		<>
			<View class="flex-row items-center gap-1 p-3">
				<View class="grow">
					<Choices
						label={t("status.receipt.period")}
						choices={periods.map((name) => ({ name, label: t(`status.receipt.${name}`) }))}
						chosen={period()}
						onChange={choose}
					/>
				</View>
				<If when={image()}>
					{(drawn) => (
						<IconButton
							icon={copied() ? "check" : "copy"}
							label={t("status.receipt.copy")}
							onPress={() => void copy(drawn().src)}
						/>
					)}
				</If>
				<IconButton icon="close" label={t("status.receipt.close")} onPress={props.onClose} />
			</View>
			<View class="min-h-32 shrink items-center bg-muted px-3 pt-4">
				<If when={image()} else={<Note text={image.error() ? t("status.receipt.failed") : ""} />}>
					{(drawn) => <Printer image={drawn()} label={receiptText(receipt())} />}
				</If>
			</View>
		</>
	);
}
