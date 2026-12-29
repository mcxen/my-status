import { Canvas, type CanvasRenderingContext2D, Text, token, View } from "nsh";
import { Note } from "../shared/Card";
import { clockLabel, weekdayLabel } from "../shared/format";

const FACE = 200;
const TURN = Math.PI * 2;

export function Clock(props: { time: number }) {
	const label = () => clockLabel(props.time);
	return (
		<View class="size-full items-center justify-center gap-3 rounded-[14px] border border-border bg-card p-4 md:flex-row md:gap-6">
			<Canvas
				accessibilityElementsHidden
				class="size-28 md:size-36"
				draw={(cx, { width }) => {
					const [hour, minute] = label().split(":").map(Number);
					const second = new Date(props.time).getSeconds();
					cx.scale(width / FACE, width / FACE);
					cx.translate(FACE / 2, FACE / 2);
					cx.lineCap = "round";
					for (let mark = 0; mark < 12; mark++) {
						const quarter = mark % 3 === 0;
						hand(cx, mark / 12, quarter ? 78 : 86, 94, quarter ? 5 : 3, quarter ? "foreground" : "ash");
					}
					hand(cx, (hour + minute / 60) / 12, 0, 48, 8, "foreground");
					hand(cx, (minute + second / 60) / 60, 0, 74, 6, "foreground");
					hand(cx, second / 60, -16, 82, 2.5, "clay");
					cx.fillStyle = token("clay");
					cx.beginPath();
					cx.arc(0, 0, 6, 0, TURN);
					cx.fill();
				}}
			/>
			<View class="items-center gap-0.5 md:items-start">
				<Text class="text-[28px] font-semibold leading-tight tracking-tight tabular-nums text-foreground">
					{label()}
				</Text>
				<Note text={weekdayLabel(props.time)} />
			</View>
		</View>
	);
}

function hand(
	cx: CanvasRenderingContext2D,
	turn: number,
	from: number,
	to: number,
	width: number,
	colour: "foreground" | "ash" | "clay",
) {
	const [x, y] = [Math.sin(turn * TURN), -Math.cos(turn * TURN)];
	cx.strokeStyle = token(colour);
	cx.lineWidth = width;
	cx.beginPath();
	cx.moveTo(x * from, y * from);
	cx.lineTo(x * to, y * to);
	cx.stroke();
}
