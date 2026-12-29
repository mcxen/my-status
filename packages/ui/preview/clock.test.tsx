import { expect, test } from "nsh/test";
import { zoneClock, zoneWeekday } from "../src/shared/format";

test("time in other cities", () => {
	const evening = Date.parse("2026-12-29T18:30:00Z");
	const read = (timeZone: string) => `${zoneWeekday(evening, timeZone)} ${zoneClock(evening, timeZone)}`;
	expect(["Asia/Shanghai", "Europe/London", "America/New_York"].map(read)).toEqual([
		"Wed 02:30",
		"Tue 18:30",
		"Tue 13:30",
	]);
});
