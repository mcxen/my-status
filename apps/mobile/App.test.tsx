import { open, test } from "nsh/test";

const SYNCED_AT = new Date(new Date().setHours(9, 41, 0, 0)).getTime() / 1000;

test("sign-in", async () => {
	const answers = ["notOwner", "synced"];
	const signedIn = () => answers.length === 0;
	const app = await open("./App.tsx", {
		modules: {
			"phone-sync": {
				"PhoneSync.signedIn": async () => signedIn(),
				"PhoneSync.syncedAt": async () => (signedIn() ? SYNCED_AT : null),
				"PhoneSync.signIn": async () => String(answers.shift()),
			},
		},
	});
	await app.press("Sign in with my-auth");
	await app.waitFor("This account does not own this page");
	await app.press("Sign in with my-auth");
	await app.waitFor("Synced");
	await app.waitFor("Today 09:41 AM");
});

test("sync", async () => {
	const answers = ["unreachable", "synced"];
	const app = await open("./App.tsx", {
		modules: {
			"phone-sync": {
				"PhoneSync.signedIn": async () => true,
				"PhoneSync.syncedAt": async () => null,
				"PhoneSync.sync": async () => String(answers.shift()),
			},
		},
	});
	await app.waitFor("Cannot connect");
	await app.waitFor("Never");
	await app.press("Sync");
	await app.waitFor("Synced");
});

test("ended session", async () => {
	const answers = [true, false];
	const app = await open("./App.tsx", {
		modules: {
			"phone-sync": {
				"PhoneSync.signedIn": async () => answers.shift() === true,
				"PhoneSync.syncedAt": async () => SYNCED_AT,
				"PhoneSync.sync": async () => "signedOut",
			},
		},
	});
	await app.waitFor("Not signed in");
	await app.waitFor("Sign in with my-auth");
});
