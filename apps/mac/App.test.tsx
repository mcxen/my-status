import { expect, open, test } from "nsh/test";

test("starts paused when it was left paused", async () => {
	const starts: boolean[] = [];
	const app = await open("./App.tsx", {
		platform: "macos",
		storage: { paused: "true" },
		modules: {
			"mac-presence": {
				"MacPresence.start": async (paused) => {
					starts.push(paused === true);
				},
				"MacPresence.signedIn": async () => true,
				"MacPresence.status": async () => "paused",
			},
		},
	});
	await app.waitUntil(() => starts.length === 1);
	expect(starts).toEqual([true]);
});

test("says why a sign-in failed", async () => {
	const results = ["unreachable", "signedIn"];
	let signedIn = false;
	const app = await open("./App.tsx", {
		platform: "macos",
		modules: {
			"mac-presence": {
				"MacPresence.start": async () => {},
				"MacPresence.signedIn": async () => false,
				"MacPresence.status": async () => (signedIn ? "shared" : "signedOut"),
				"MacPresence.signIn": async () => {
					const result = results.shift();
					signedIn = result === "signedIn";
					return result;
				},
			},
		},
	});
	await app.press("Sign in with my-auth");
	await app.waitFor("This Mac cannot reach status.kawa.ee");
	await app.press("Sign in with my-auth");
	await app.waitFor("Showing what you use");
	await app.waitFor("Sign in with my-auth", { state: "gone" });
});

test("runs without a window until it is opened again", async () => {
	const app = await open("./App.tsx", {
		platform: "macos",
		modules: {
			"mac-presence": {
				"MacPresence.start": async () => {},
				"MacPresence.signedIn": async () => true,
				"MacPresence.status": async () => "shared",
			},
		},
	});
	expect(app.windowIds()).toEqual([]);
	await app.reopen();
	expect(app.windowIds()).toEqual(["main"]);
	await app.window("main").pressClose();
	expect(app.windowIds()).toEqual([]);
});
