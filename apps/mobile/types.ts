import type { Balance, HealthHistory, PlaceMap, Quotas, Spending, Status } from "my-status-ui";
import type { SyncResult } from "phone-sync";

export type SyncState = SyncResult | "syncing";

export type Preset = "eating" | "out" | "studying" | "resting";

export type NoticeSpan = "hour" | "today" | "always";

/** What the page shows. A part is null until it is loaded and while it is hidden. */
export type PageParts = {
	status: Status | null;
	map: PlaceMap | null;
	health: HealthHistory | null;
	purchases: Spending | null;
	quotas: Quotas | null;
	balance: Balance[] | null;
};

export interface Refetchable {
	refetch: () => void;
}
