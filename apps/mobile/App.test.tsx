import { type HealthDay, type HealthHistory, localDate } from "my-status-ui";
import { open, test } from "nsh/test";

const DAY = 86_400_000;

const days: HealthDay[] = Array.from({ length: 200 }, (_, index) => ({
	date: localDate(Date.now() - (199 - index) * DAY),
	stepCount: index === 199 ? 4300 : 12_000,
	asleepMinutes: index === 199 ? null : 440,
	appleExerciseMinutes: 30,
}));

const now = new Date();

const history: HealthHistory = {
	days,
	nights: [],
	months: Array.from({ length: 14 }, (_, index) => ({
		start: localDate(new Date(now.getFullYear(), now.getMonth() - 13 + index, 1).getTime()),
		averageStepCount: 5000 + index * 100,
		averageAsleepMinutes: 440,
		averageAppleExerciseMinutes: 30,
	})),
};

const server = { "PhoneSync.server": async () => "https://status.example" };

const answer = (body: HealthHistory | null) => ({
	"GET https://status.example/api/health": { body: JSON.stringify(body) },
});

const signedIn = (result: string) => ({
	"phone-sync": {
		...server,
		"PhoneSync.signedIn": async () => true,
		"PhoneSync.sync": async () => result,
	},
});

test("sign-in", async () => {
	const answers = ["notOwner", "synced"];
	const app = await open("./App.tsx", {
		network: answer(history),
		modules: {
			"phone-sync": {
				...server,
				"PhoneSync.signedIn": async () => answers.length === 0,
				"PhoneSync.signIn": async () => String(answers.shift()),
			},
		},
	});
	await app.press("Sign in with my-auth");
	await app.waitFor("This account does not own this page");
	await app.press("Sign in with my-auth");
	await app.waitFor("Average 7 h 20 min");
});

test("trends", async () => {
	const app = await open("./App.tsx", { network: answer(history), modules: signedIn("synced") });
	await app.waitFor("7 h 20 min");
	await app.waitFor("Average 11,743");
	await app.press("90 days");
	await app.waitFor("Average 11,914");
	await app.press("All");
	await app.waitFor("Average 5,650");
	await app.press("Sync");
	await app.waitFor("Synced");
});

test("unreachable server", async () => {
	const app = await open("./App.tsx", { network: {}, modules: signedIn("unreachable") });
	await app.waitFor("Cannot connect");
	await app.waitFor("The status page did not answer");
});

test("hidden health data", async () => {
	const app = await open("./App.tsx", { network: answer(null), modules: signedIn("synced") });
	await app.waitFor("The status page has no health data to show");
});

test("ended session", async () => {
	const answers = [true, false];
	const app = await open("./App.tsx", {
		network: answer(history),
		modules: {
			"phone-sync": {
				...server,
				"PhoneSync.signedIn": async () => answers.shift() === true,
				"PhoneSync.sync": async () => "signedOut",
			},
		},
	});
	await app.waitFor("Not signed in");
	await app.waitFor("Sign in with my-auth");
});
