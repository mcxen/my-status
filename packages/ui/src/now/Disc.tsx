import { Animated, Canvas, createAnimatedValue, Easing, effect, reduceMotion, token } from "nsh";

export function Disc(props: { playing: boolean }) {
	const angle = createAnimatedValue(0);
	const turning = Animated.keyframes(angle, {
		keyframes: [0, 360],
		duration: 4000,
		easing: Easing.linear,
		iterations: "infinite",
	});
	effect(() => {
		if (props.playing && !reduceMotion()) void turning.start();
		else turning.stop();
	});
	return (
		<Canvas
			accessibilityElementsHidden
			class="size-5 shrink-0"
			style={{ transform: [{ rotate: angle }] }}
			draw={(cx, { width }) => {
				const center = width / 2;
				const ring = (radius: number) => {
					cx.beginPath();
					cx.arc(center, center, radius * center, 0, Math.PI * 2);
				};
				cx.fillStyle = token("foreground");
				ring(1);
				cx.fill();
				cx.strokeStyle = token("card");
				cx.beginPath();
				cx.arc(center, center, center * 0.72, -0.9, 0.1);
				cx.stroke();
				cx.fillStyle = token("clay");
				ring(0.4);
				cx.fill();
			}}
		/>
	);
}
