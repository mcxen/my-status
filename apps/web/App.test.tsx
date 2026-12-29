import {
	type Admin,
	type HealthRecords,
	type HeartRate,
	type MonthSpending,
	type PlaceMap,
	type Spending,
	type Entry,
	type HealthHistory,
	localDate,
	monthLabel,
	type Quotas,
	type Rates,
	type Status,
} from "my-status-ui";
import { expect, open, test } from "nsh/test";

const status: Status = {
	presence: {
		projection: {
			availability: "active",
			updatedAt: "2026-01-02T12:00:00.000Z",
			expiresAt: "2026-01-02T12:01:30.000Z",
			application: { displayName: "Ghostty", activity: null, icon: null },
			media: null,
			load: {
				cpuPercent: 12,
				memory: { used: 12_025_908_428, total: 17_179_869_184 },
				disk: { used: 210_400_000_000, total: 494_384_795_648 },
			},
		},
	},
	place: { latitude: 51.5, longitude: -0.1 },
	notice: "In the library",
};

const history: HealthHistory = {
	nights: [
		{
			date: localDate(Date.now()),
			spans: [
				{ stage: "asleepCore", minutes: 200 },
				{ stage: "asleepDeep", minutes: 70 },
			],
		},
	],
	days: [{ date: localDate(Date.now()), stepCount: 4000, asleepMinutes: null, appleExerciseMinutes: null }],
	months: [
		{
			start: "2026-01-01",
			averageStepCount: 5000,
			averageAsleepMinutes: null,
			averageAppleExerciseMinutes: null,
		},
	],
};

const admin: Admin = { hidden: ["spending"], notice: null, monzo: "disconnected" };

const entries: Entry[] = [
	{
		source: "vesper",
		id: "1",
		date: "2026-01-02",
		amount: -340,
		currency: "GBP",
		description: "Coffee",
		category: "coffee",
	},
];

const spending: Spending = {
	date: localDate(Date.now()),
	days: [{ date: localDate(Date.now()), categories: [{ category: "groceries", count: 3 }] }],
};

const months: MonthSpending[] = [
	{ start: "2026-01-01", categories: [{ category: "coffee", amount: 340, count: 1 }] },
];

const records: HealthRecords = {
	days: [
		{
			date: localDate(Date.now()),
			quantities: {
				HKQuantityTypeIdentifierOxygenSaturation: { average: 0.965, minimum: 0.9, maximum: 1 },
				HKQuantityTypeIdentifierDistanceCycling: { sum: 5200 },
			},
			categories: { HKCategoryTypeIdentifierSleepAnalysis: [{ value: 4, count: 3, minutes: 61.4 }] },
			night: [],
		},
	],
};

const rates: Rates = { days: [{ date: "2026-01-02", cny: 8.5416, usd: 1.2781, eur: 1.1971 }] };

const quotas: Quotas = {
	opencodeGo: [{ period: "week", percentLeft: 87, resetsAt: Date.now() + 7_200_000 }],
	commandCode: null,
};

const map: PlaceMap = {
	width: 720,
	height: 480,
	cellWidth: 228,
	cellHeight: 366,
	built: "",
	green: "",
	water: "M560 300L700 320L680 420Z",
	rivers: "",
	roads: "",
	mainRoads: "M360 0L340 480",
	city: { name: "London", x: 360, y: 240 },
};

const json = <Body,>(body: Body) => ({ body: JSON.stringify(body) });

const visitor = {
	"GET */api/status": json(status),
	"GET */api/map": json(map),
	"GET */api/health": json(history),
	"GET */api/purchases": json(spending),
	"GET */api/rates": json(rates),
	"GET */api/quotas": json(quotas),
	"GET */api/balance": json([{ currency: "CNY", amount: 42.5 }]),
	"GET */api/admin": json(null),
};

test("visitor", async () => {
	const app = await open("./App.tsx", { network: visitor });
	await app.waitFor("Ghostty");
	await app.waitFor("In the library");
	await app.waitFor("label:Place, London");
	for (const text of [
		"4,000",
		"Groceries",
		"8.5416",
		"87%",
		"resets in 2 h",
		"No answer",
		"4 h 30 min",
		"1 h 10 min",
		"CN¥42.50",
	])
		await app.waitFor(text);
});

const midnight = new Date().setHours(0, 0, 0, 0);
const heartRate: HeartRate = {
	spans: [
		{ start: midnight, average: 54.4, minimum: 49, maximum: 66 },
		{ start: midnight + 30 * 60_000, average: 71.6, minimum: 58, maximum: 104 },
	],
};

const signedIn = {
	...visitor,
	"GET */api/admin": json(admin),
	"GET */api/ledger*": json(entries),
	"GET */api/spending*": json(months),
	"GET */api/health/records*": json(records),
	"GET */api/health/heart-rate": json(heartRate),
	"PUT */api/hidden": { status: 500 },
};

test("owner", async () => {
	const app = await open("./App.tsx", { network: signedIn });
	for (const text of [
		"Largest purchases",
		"-£3.40",
		"£3.40",
		"Blood oxygen",
		"96.5%",
		"5.2 km",
		"1 h 1 min",
		"72",
		"58–104",
	])
		await app.waitFor(text);
	await expect(app.press("label:Sign in")).rejects.toThrow();
});

test("settings", async () => {
	const app = await open("./App.tsx", { network: signedIn });
	await app.press("label:Settings");
	await app.press("label:Show health");
	await app.waitFor("That did not work. Try again");
	await app.waitFor("Monzo is not connected");
});

test("calendar", async () => {
	const app = await open("./App.tsx", { network: visitor, locale: "en" });
	await app.waitFor("4,000");
	await app.press("label:Calendar");
	await app.waitFor("Groceries 3");
	await app.press("label:Close");
	expect(app.texts()).not.toContain("Groceries 3");
	await app.press(`label:Calendar, ${monthLabel(localDate(Date.now()))}`);
	await app.waitFor("Groceries 3");
});

test("sharing", async () => {
	const app = await open("./App.tsx", { network: visitor });
	await app.waitFor("4,000");
	await app.press("label:Share a receipt");
	await app.waitFor("This month");
	await app.press("label:Close");
	expect(app.texts()).not.toContain("This month");
});

test("unreachable server", async () => {
	const app = await open("./App.tsx", { network: { "GET */api/*": { status: 500 } } });
	await app.waitFor("Cannot connect. Trying again shortly");
});

test("about page", async () => {
	const app = await open("./App.tsx", { network: visitor });
	await app.press("label:About");
	await app.waitFor("What it never shows");
	await app.press("Pleasure1234");
	await app.waitFor("Ghostty");
});

test("language and theme", async () => {
	const app = await open("./App.tsx", { network: visitor, locale: "en", colorScheme: "light" });
	await app.waitFor("Health");
	await app.press("label:Switch to 中文");
	await app.waitFor("健康");
	await app.waitUntil(() => !app.texts().some((text) => /^Dec \d/.test(text)));
	await app.press("label:切换到深色");
	expect(app.storage()).toEqual({ language: "zh", theme: "dark" });
});

test("kept language", async () => {
	const app = await open("./App.tsx", { network: visitor, locale: "en", storage: { language: "ja" } });
	await app.waitFor("達成");
});
