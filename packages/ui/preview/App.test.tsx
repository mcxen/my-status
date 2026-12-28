import { expect, open, test } from "nsh/test";

const texts: Record<string, string[]> = {
	en: [
		"Away from the computer",
		"Google Chrome",
		"51.5° N 0.1° W",
		"GitHub · Productivity",
		"Song – Singer",
		"Playing",
		"Developer Tools",
		"Paused",
		"Eating out",
		"Every day",
		"75%",
		"12",
		"CN¥42.50",
		"resets in 30 min",
		"resets in 9 days",
		"No answer",
		"−0.7%",
	],
	zh: [
		"不在电脑前",
		"北纬 51.5° 西经 0.1°",
		"在听",
		"开发者工具",
		"已暂停",
		"合计",
		"2 小时 10 分",
		"9 天后刷新",
		"没有返回",
	],
	ja: [
		"合計",
		"北緯51.5° 西経0.1°",
		"再生中",
		"開発ツール",
		"一時停止",
		"外食",
		"パソコンから離れています",
		"応答なし",
	],
};

for (const [locale, expected] of Object.entries(texts)) {
	test(`status board in ${locale}`, async () => {
		const app = await open("./App.tsx", { locale });
		for (const text of expected) await app.waitFor(text);
	});
}

test("receipt", async () => {
	const app = await open("./App.tsx", { locale: "en" });
	await app.press("Share");
	await app.waitFor("Today");
	await app.waitFor("The picture could not be drawn");
	await expect(app.press("label:Copy image")).rejects.toThrow();
	await app.press("label:Close");
	expect(app.texts()).not.toContain("This month");
});
