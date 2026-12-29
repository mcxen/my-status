import { createAnimatedValue, Easing, effect, Image, reduceMotion, Scroll, View } from "nsh";
import type { ReceiptImage } from "../types";

const WIDTH = 300;
const LINE = 14;
const SPEED = 4;

export function Printer(props: { image: ReceiptImage; label: string }) {
	const height = () => WIDTH / props.image.ratio;
	const hidden = createAnimatedValue(0);
	effect(() => {
		const from = -height();
		if (reduceMotion()) hidden.set(0);
		else
			void hidden.keyframes([from, 0], {
				duration: -from * SPEED,
				easing: Easing.steps(Math.round(-from / LINE)),
			});
	});
	return (
		<>
			<View
				accessibilityElementsHidden
				class="z-10 h-2.5 w-[330px] max-w-full shrink-0 rounded-full bg-[#2b2a28] dark:bg-[#5a5751]"
			/>
			<Scroll class="-mt-1 shrink self-stretch" contentClass="items-center overflow-hidden pb-4">
				<Image
					src={props.image.src}
					accessibilityLabel={props.label}
					class="drop-shadow-md"
					style={{ width: WIDTH, height: height(), transform: [{ translateY: hidden }] }}
				/>
			</Scroll>
		</>
	);
}
