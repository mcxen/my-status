import { type CanvasRenderingContext2D, OffscreenCanvas } from "nsh";
import { t } from "nsh/i18n";
import type { Receipt, ReceiptImage, ReceiptRow, ReceiptSection, SleepSpan, SleepStage } from "../types";

type Line = { height: number; draw: (cx: CanvasRenderingContext2D, y: number) => void };

const WIDTH = 380;
const MARGIN = 28;
const INNER = WIDTH - 2 * MARGIN;
const TOOTH = 10;
const SCALE = 3;

// Paper keeps its colours in the dark.
const PAPER = "#fbfaf6";
const INK = "#2a2926";

const FONT = 'ui-monospace, "SF Mono", Menlo, Consolas, monospace';
const TALL = 1.7;

export async function receiptImage(receipt: Receipt): Promise<ReceiptImage> {
	const lines = linesOf(receipt);
	const height = lines.reduce((sum, line) => sum + line.height, 0);
	const canvas = new OffscreenCanvas(WIDTH, height);
	const cx = canvas.getContext("2d");
	drawPaper(cx, height);
	let y = 0;
	for (const line of lines) {
		line.draw(cx, y);
		y += line.height;
	}
	wearInk(cx, height);
	const bytes = new Uint8Array(await (await canvas.convertToBlob({ scale: SCALE })).arrayBuffer());
	const binary = Array.from(bytes, (byte) => String.fromCharCode(byte)).join("");
	return { src: `data:image/png;base64,${btoa(binary)}`, ratio: WIDTH / height };
}

function linesOf({ number, printed, dates, sections, steps, night }: Receipt): Line[] {
	return [
		space(26),
		tall("PLEASURE1234", "center", 24),
		words("my-status.imsalt.workers.dev"),
		space(10),
		row({ name: `NO.${number}`, value: "" }),
		row({ name: printed, value: dates }),
		rule("="),
		...sections.flatMap((section, index) => [...(index === 0 ? [] : [rule("-")]), ...sectionLines(section)]),
		rule("="),
		space(8),
		...(night.length === 0 ? [] : [stages(night), words(t("status.receipt.night")), space(8)]),
		...(steps.length === 0
			? []
			: [bars(steps), words(t("status.receipt.steps", { days: steps.length })), space(8)]),
		words(`*** ${t("status.receipt.thanks")} ***`),
		space(28),
	];
}

function sectionLines({ title, rows, total }: ReceiptSection): Line[] {
	return [words(`[ ${title} ]`), ...rows.map(row), ...(total === null ? [] : [space(4), totalRow(total)])];
}

const space = (height: number): Line => ({ height, draw: () => {} });

const words = (text: string): Line => ({
	height: 22,
	draw: (cx, y) => write(cx, text, "center", y + 15, 13),
});

function tall(text: string, align: "left" | "right" | "center", size: number): Line {
	const height = size * TALL + 6;
	return {
		height,
		draw: (cx, y) => {
			cx.save();
			cx.translate(0, y + height - 10);
			cx.scale(1, TALL);
			write(cx, text, align, 0, size);
			cx.restore();
		},
	};
}

function totalRow({ name, value }: ReceiptRow): Line {
	const [left, right] = [tall(name, "left", 17), tall(value, "right", 17)];
	return {
		height: left.height,
		draw: (cx, y) => {
			left.draw(cx, y);
			right.draw(cx, y);
		},
	};
}

const row = ({ name, value }: ReceiptRow): Line => ({
	height: 21,
	draw: (cx, y) => {
		write(cx, name, "left", y + 15, 13);
		const taken = cx.measureText(name).width + 8;
		write(cx, shortened(cx, value, INNER - taken), "right", y + 15, 13);
	},
});

function shortened(cx: CanvasRenderingContext2D, text: string, width: number): string {
	if (cx.measureText(text).width <= width) return text;
	const letters = Array.from(new Intl.Segmenter().segment(text), ({ segment }) => segment);
	while (letters.length > 0 && cx.measureText(`${letters.join("")}…`).width > width) letters.pop();
	return `${letters.join("")}…`;
}

const rule = (letter: string): Line => ({
	height: 20,
	draw: (cx, y) => {
		cx.font = `13px ${FONT}`;
		const count = Math.floor(INNER / cx.measureText(letter).width);
		write(cx, letter.repeat(count), "center", y + 14, 13);
	},
});

function bars(steps: number[]): Line {
	const slot = INNER / steps.length;
	const most = Math.max(1, ...steps);
	return {
		height: 58,
		draw: (cx, y) => {
			cx.fillStyle = INK;
			steps.forEach((count, day) => cx.fillRect(MARGIN + day * slot, y, (count / most) * (slot - 1.5), 50));
		},
	};
}

const depths: Record<SleepStage, number> = {
	awake: 0,
	asleepREM: 1,
	asleepUnspecified: 2,
	asleepCore: 2,
	asleepDeep: 3,
};

function stages(night: SleepSpan[]): Line {
	const whole = night.reduce((sum, { minutes }) => sum + minutes, 0);
	const level = 13;
	return {
		height: 4 * level + 8,
		draw: (cx, y) => {
			cx.fillStyle = INK;
			let x = MARGIN;
			for (const { stage, minutes } of night) {
				const width = (minutes / whole) * INNER;
				cx.fillRect(x, y + depths[stage] * level, Math.max(1, width), level - 2);
				x += width;
			}
		},
	};
}

function write(
	cx: CanvasRenderingContext2D,
	text: string,
	align: "left" | "right" | "center",
	y: number,
	size: number,
) {
	const x = { left: MARGIN, center: WIDTH / 2, right: WIDTH - MARGIN };
	cx.font = `${size}px ${FONT}`;
	cx.textAlign = align;
	cx.fillStyle = INK;
	cx.fillText(text, x[align], y);
}

function drawPaper(cx: CanvasRenderingContext2D, height: number) {
	const half = TOOTH / 2;
	cx.fillStyle = PAPER;
	cx.beginPath();
	cx.moveTo(0, half);
	for (let x = 0; x < WIDTH; x += TOOTH) {
		cx.lineTo(x + half, 0);
		cx.lineTo(x + TOOTH, half);
	}
	cx.lineTo(WIDTH, height - half);
	for (let x = WIDTH; x > 0; x -= TOOTH) {
		cx.lineTo(x - half, height);
		cx.lineTo(x - TOOTH, height - half);
	}
	cx.fill();
}

// A thermal head heats unevenly: some rows of dots and some columns come out paler.
function wearInk(cx: CanvasRenderingContext2D, height: number) {
	cx.fillStyle = PAPER;
	for (let y = TOOTH; y < height - TOOTH; y += 1.5) {
		cx.globalAlpha = 0.34 * noise(y);
		cx.fillRect(MARGIN, y, INNER, 0.6);
	}
	for (let x = MARGIN; x < WIDTH - MARGIN; x += 3) {
		cx.globalAlpha = 0.3 * noise(x + height) ** 4;
		cx.fillRect(x, TOOTH, 1.4, height - 2 * TOOTH);
	}
	cx.globalAlpha = 1;
}

// The same for every drawing, so a receipt does not change when it is printed again.
function noise(seed: number): number {
	const value = Math.sin(seed * 127.1) * 43_758.5453;
	return value - Math.floor(value);
}
