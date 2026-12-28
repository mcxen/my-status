import { Canvas, type CanvasRenderingContext2D, token, View } from "nsh";
import type { DeviceKind } from "../types";
import { Note } from "./Card";

const names: Record<DeviceKind, string> = {
	mac: "Mac mini M4",
	watch: "Apple Watch Series 11",
	phone: "iPhone 17",
};

const GRID = 48;

export function Device(props: { kind: DeviceKind }) {
	return (
		<View class="flex-row items-center gap-1.5">
			<Canvas
				accessibilityElementsHidden
				class="size-5"
				draw={(cx, { width }) => {
					cx.scale(width / GRID, width / GRID);
					cx.lineWidth = 2.5;
					cx.lineCap = "round";
					cx.strokeStyle = token("foreground");
					drawings[props.kind](cx);
				}}
			/>
			<Note text={names[props.kind]} />
		</View>
	);
}

const drawings: Record<DeviceKind, (cx: CanvasRenderingContext2D) => void> = {
	mac: (cx) => {
		box(cx, 3, 14, 42, 18, 5, "card");
		box(cx, 10, 32, 28, 3, 1.5, "muted");
		line(cx, 11, 23, 11, 26);
		line(cx, 16, 23, 16, 26);
		dot(cx, 37, 24.5);
	},
	watch: (cx) => {
		box(cx, 16, 2, 16, 12, 3, "muted");
		box(cx, 16, 34, 16, 12, 3, "muted");
		box(cx, 10, 9, 27, 30, 8, "card");
		line(cx, 40, 18, 40, 23);
		cx.strokeStyle = token("clay");
		cx.beginPath();
		cx.arc(23.5, 24, 7, -Math.PI / 2, Math.PI);
		cx.stroke();
	},
	phone: (cx) => {
		box(cx, 13, 3, 23, 42, 6, "card");
		line(cx, 22, 8.5, 27, 8.5);
	},
};

function box(
	cx: CanvasRenderingContext2D,
	x: number,
	y: number,
	width: number,
	height: number,
	radius: number,
	fill: "card" | "muted",
) {
	cx.fillStyle = token(fill);
	cx.beginPath();
	cx.roundRect(x, y, width, height, radius);
	cx.fill();
	cx.stroke();
}

function line(cx: CanvasRenderingContext2D, x1: number, y1: number, x2: number, y2: number) {
	cx.beginPath();
	cx.moveTo(x1, y1);
	cx.lineTo(x2, y2);
	cx.stroke();
}

function dot(cx: CanvasRenderingContext2D, x: number, y: number) {
	cx.fillStyle = token("clay");
	cx.beginPath();
	cx.arc(x, y, 1.6, 0, Math.PI * 2);
	cx.fill();
}
