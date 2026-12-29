import { Canvas, Path2D, token } from "nsh";
import {
	Activity,
	ArrowDownWideNarrow,
	BedDouble,
	ChartColumn,
	CalendarDays,
	Check,
	ChevronDown,
	ChevronLeft,
	ChevronRight,
	ChevronUp,
	CircleCheck,
	Copy,
	Database,
	Dumbbell,
	ExternalLink,
	Eye,
	EyeOff,
	Footprints,
	Gauge,
	HeartPulse,
	History,
	type IconNode,
	Info,
	Languages,
	LogIn,
	Moon,
	PoundSterling,
	ReceiptText,
	RefreshCw,
	Settings,
	ShoppingBag,
	Sun,
	UserRound,
	X,
} from "lucide";
import type { IconColor, IconName } from "../types";

const GRID = 24;

const icons: Record<IconName, IconNode> = {
	activity: Activity,
	calendar: CalendarDays,
	check: Check,
	close: X,
	copy: Copy,
	exercise: Dumbbell,
	eye: Eye,
	health: HeartPulse,
	hidden: EyeOff,
	history: History,
	info: Info,
	language: Languages,
	largest: ArrowDownWideNarrow,
	less: ChevronUp,
	months: ChartColumn,
	moon: Moon,
	more: ChevronDown,
	next: ChevronRight,
	open: ExternalLink,
	pound: PoundSterling,
	previous: ChevronLeft,
	purchases: ShoppingBag,
	quotas: Gauge,
	receipt: ReceiptText,
	settings: Settings,
	sign_in: LogIn,
	sleep: BedDouble,
	sources: Database,
	status: CircleCheck,
	steps: Footprints,
	sun: Sun,
	sync: RefreshCw,
	user: UserRound,
};

// NSH ships no image files of a shared package, so the shapes are drawn.
export function Icon(props: { name: IconName; color: IconColor }) {
	return (
		<Canvas
			accessibilityElementsHidden
			class="size-4 shrink-0"
			draw={(cx, { width }) => {
				cx.scale(width / GRID, width / GRID);
				cx.lineWidth = 2;
				cx.lineCap = "round";
				cx.lineJoin = "round";
				cx.strokeStyle = token(props.color);
				for (const shape of icons[props.name]) cx.stroke(outline(shape));
			}}
		/>
	);
}

function outline([tag, attributes]: IconNode[number]): Path2D {
	const size = (name: string) => Number(attributes[name]);
	const path = new Path2D();
	switch (tag) {
		case "path":
			return new Path2D(String(attributes.d));
		case "circle":
			path.arc(size("cx"), size("cy"), size("r"), 0, 2 * Math.PI);
			return path;
		case "ellipse":
			path.ellipse(size("cx"), size("cy"), size("rx"), size("ry"), 0, 0, 2 * Math.PI);
			return path;
		case "rect":
			path.roundRect(size("x"), size("y"), size("width"), size("height"), size("rx"));
			return path;
		default:
			throw new Error(`No drawing for ${tag}`);
	}
}
