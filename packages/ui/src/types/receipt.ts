import type {
	HealthHistory,
	PlaceMap,
	PresenceProjection,
	Quotas,
	Rates,
	SleepSpan,
	Spending,
} from "./protocol";

export type ReceiptPeriod = "day" | "week" | "month";

/** Only what everyone can read, so a receipt says no more than the page. */
export type ReceiptSource = {
	presence: PresenceProjection | null;
	notice: string | null;
	map: PlaceMap | null;
	history: HealthHistory | null;
	spending: Spending | null;
	quotas: Quotas | null;
	rates: Rates | null;
};

export type ReceiptRow = { name: string; value: string };

export type ReceiptSection = { title: string; rows: ReceiptRow[]; total: ReceiptRow | null };

export type Receipt = {
	number: string;
	printed: string;
	dates: string;
	sections: ReceiptSection[];
	steps: number[];
	/** The latest night, on the receipt of a day. */
	night: SleepSpan[];
};

export type ReceiptImage = { src: string; ratio: number };
