import { t } from "nsh/i18n";
import { usageLabel } from "../shared/format";
import type { Application, Load, LoadLabel, Media, Place, Usage } from "../types";

// Memory is counted in powers of two and disks in powers of ten, as macOS shows them.
const MEMORY_GB = 1024 ** 3;
const DISK_GB = 1000 ** 3;

export function activityLabel({ activity }: Application): string {
	if (activity === null) return t("status.presence.using");
	const { key, customLabel } = activity;
	const kind = key === null ? t("status.presence.using") : t(`status.app.${key}`);
	return customLabel === null ? kind : `${customLabel} · ${kind}`;
}

export function songLabel({ title, artist }: Media): string {
	return artist === null ? String(title) : `${title} – ${artist}`;
}

export function placeLabel({ latitude, longitude }: Place): string {
	const [north, east] = [Math.abs(latitude).toFixed(1), Math.abs(longitude).toFixed(1)];
	return [
		latitude < 0 ? t("status.place.south", { degrees: north }) : t("status.place.north", { degrees: north }),
		longitude < 0 ? t("status.place.west", { degrees: east }) : t("status.place.east", { degrees: east }),
	].join(" ");
}

const percentOf = ({ used, total }: Usage) => (used / total) * 100;

export const loadLabels = ({ cpuPercent, memory, disk }: Load): LoadLabel[] => [
	{ name: "CPU", value: `${cpuPercent}%`, percent: cpuPercent },
	{ name: t("status.load.memory"), value: usageLabel(memory, MEMORY_GB), percent: percentOf(memory) },
	{ name: t("status.load.disk"), value: usageLabel(disk, DISK_GB), percent: percentOf(disk) },
];
