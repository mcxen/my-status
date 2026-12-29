import { expect, open, test } from "nsh/test";

test("refresh while visible", async () => {
	const app = await open("./Counter.tsx", { clock: { time: Date.now() } });
	await app.wait(59_000);
	expect(app.texts()).toEqual(["0"]);
	await app.wait(1_000);
	expect(app.texts()).toEqual(["1"]);
	await app.setLifecycle("background");
	await app.wait(10_000);
	await app.setLifecycle("active");
	expect(app.texts()).toEqual(["1"]);
	await app.setLifecycle("background");
	await app.wait(600_000);
	expect(app.texts()).toEqual(["1"]);
	await app.setLifecycle("active");
	expect(app.texts()).toEqual(["2"]);
});
