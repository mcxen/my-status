# Data and privacy

Raw data stays on the device or account it came from. What leaves is decided on the device, checked again by the Worker, and reduced once more before it is public.

## Path

| Step   | Mac                                             | iPhone                                                 | Monzo                                            |
| ------ | ----------------------------------------------- | ------------------------------------------------------ | ------------------------------------------------ |
| Read   | `apps/mac/src/reading`                          | `crates/health`                                        | Worker, when Monzo calls it and every 10 minutes |
| Reduce | `Rules::apply` in `crates/device`               | Daily summaries in `crates/health` and `crates/device` | `Spending::of` in `crates/protocol`              |
| Send   | `PUT /api/presence`, `POST /api/presence/clear` | `PUT /api/health/records`                              | none                                             |
| Keep   | memory of a Durable Object, up to 120 seconds   | D1, one row per type and day                           | D1, one row per transaction                      |
| Public | `GET /api/status`                               | `GET /api/health`, three types                         | `GET /api/purchases`, counts only                |

`Observation` and `CategorySample` hold raw readings. They implement neither `Serialize` nor `Debug`, so code that tries to send or log one does not compile.

## What is shared

| Raw                                                                           | Sent                                                                                                                    | Public                                                                                                                   |
| ----------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| Front app                                                                     | Name and icon from the owner's list, with its App Store category. Nothing for other apps                                | Same                                                                                                                     |
| Window title                                                                  | Never read                                                                                                              |                                                                                                                          |
| Chrome tab address                                                            | The owner's label for the site, such as `GitHub`. Nothing for other sites                                               | Same                                                                                                                     |
| Incognito windows, Safari                                                     | Never read. Safari does not tell scripts whether a window is private                                                    |                                                                                                                          |
| Song in QQ Music                                                              | Title, artist, playing or paused. Dropped after 5 minutes of pause                                                      | Same                                                                                                                     |
| CPU, memory and disk of the Mac                                               | Percent of the CPU, bytes used and in total. No process names                                                           | Same                                                                                                                     |
| Locked screen, or 10 minutes without input while nothing keeps the display on | A clear request                                                                                                         | Away                                                                                                                     |
| Position of the iPhone                                                        | The cell it is in, see [Place](#place)                                                                                  | Same, and a map with the name of the city                                                                                |
| Steps                                                                         | Daily total                                                                                                             | The last 371 days, and an average per month for the whole history                                                        |
| Sleep                                                                         | Count and minutes per stage and day, and the order of the stages of the longest sleep. No bedtime and no time of waking | Minutes asleep, for the same time as steps, and the order of the stages of the last 14 nights                            |
| Exercise                                                                      | Daily total                                                                                                             | Minutes, for the same time as steps                                                                                      |
| Every other Health type                                                       | A summary per day, see [Health history](#health-history)                                                                | Nothing                                                                                                                  |
| Transactions                                                                  |                                                                                                                         | Number of purchases per category and day, for the 31 days that end on the last complete day. No amount, merchant or time |

The owner's list is `~/Library/Application Support/my-status/rules.json` on the Mac, opened with `my-status edit`. It is never sent. The command reads it again every 5 seconds, sends a change at once and otherwise repeats itself every 30 seconds. A list it cannot read clears what is shown, and so does `my-status stop`.

## Who can see what

| Who       | Can do                                                                                                                                 |
| --------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| Anyone    | Read `GET /api/status`, `GET /api/map`, `GET /api/health`, `GET /api/purchases` and the public feeds                                   |
| The owner | Also read every Health type, the ledger with amounts and the DeepSeek balance, hide sections, connect Monzo, write presence and health |

Signing in never makes a device send more: the Worker has no other data than this. [API.md](API.md) describes the routes.

The owner signs in through [my-auth](https://auth.yiming1234.cn) with OpenID Connect and PKCE, in the browser, on the Mac and on the iPhone. The Worker compares the user id with `OWNER_ID` and refuses every other account. D1 keeps only the SHA-256 hash of a session, and nothing of an access token.

| Credential   | Kept in                      | Sent as                | Lasts              |
| ------------ | ---------------------------- | ---------------------- | ------------------ |
| Browser      | An `HttpOnly` cookie         | Cookie                 | 30 days            |
| Mac, iPhone  | The Keychain, device only    | `Authorization` header | 1 year             |
| Access token | Whoever asked my-auth for it | `Authorization` header | As my-auth decides |

A device opens `GET /auth/device`, gets the code back at an address of its own, and trades it for its session with `POST /auth/device`. The iPhone uses the system sign-in sheet and `my-status://signed-in`, the Mac the browser and a free port of `127.0.0.1` ([RFC 8252](https://www.rfc-editor.org/rfc/rfc8252#section-7.3)). Neither ever holds a token of my-auth.

## Presence

A Durable Object keeps the last snapshot in memory and never writes it to storage. It holds a timer until the lease ends, because an object with nothing pending is [removed from memory](https://developers.cloudflare.com/durable-objects/concepts/durable-object-lifecycle/) after 10 idle seconds. A restart shows the owner as away until the next heartbeat.

## Place

The iPhone rounds its position to a tenth of a degree before it sends it, so what leaves the phone is a cell of 11 km from north to south and 7 km from west to east in England. The cells are fixed: random noise would average out over many readings. The Worker refuses anything more precise. D1 keeps one row, the last cell, without a time or a history.

iOS reports a move of about 500 metres or more, also when the app is closed, if location access is set to Always. When the owner takes the access back, the app removes the place at its next start.

The page shows the cell on a map and names nothing but the city. The Worker reads the four [OpenFreeMap](https://openfreemap.org) tiles around the cell, keeps built-up areas, woods, water and larger roads as SVG paths, and answers them at `GET /api/map`. OpenFreeMap learns which cell was asked for, not by whom.

## Health history

The point of health data is change over years, so every type is kept for its whole history. D1 stores it under the type identifiers of HealthKit, as summaries per day and not as single readings.

| Type                | Stored per day                                                                                                                      | Table             |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------- |
| Cumulative quantity | Sum, with the watch and the phone merged by HealthKit                                                                               | `health_quantity` |
| Discrete quantity   | Average, minimum and maximum                                                                                                        | `health_quantity` |
| Category            | Count and minutes per value. Overlapping samples count once, and a sleep stage wins over plain asleep                               | `health_category` |
| Night               | The stages of the longest sleep in order, with their minutes, from the first minute asleep. A nap an hour or more apart is left out | `health_night`    |
| Workout             | Count and minutes per [activity type](https://developer.apple.com/documentation/healthkit/hkworkoutactivitytype)                    | `health_category` |

`crates/protocol/src/health/catalog.rs` lists the types and their units, from `HKTypeIdentifiers.h` of the iOS SDK. When a new SDK adds a type, add it there. The Sleep Score of Health is missing, because HealthKit does not give it to other apps. The app does not read workout routes, electrocardiograms, single heartbeats, audiograms, medication, state of mind, clinical records or the date of birth.

The `health_day` view picks the three public types. It rounds each sleep stage before it adds them up, as Health does.

1. The first sync reads everything Health has and uploads it in batches of 50 days. An interrupted upload goes on from the last batch that arrived.
2. Later syncs start 7 days before the last one, because a watch can deliver readings late. An upload replaces every stored day from its first to its last, so what the owner deletes in Health in that time also disappears here.
3. iOS wakes the app at most once an hour when new steps, sleep or workouts arrive. Each sync sends every type. Background App Refresh has to be on, and Health cannot be read while the phone is locked.

When iOS asks how much to share, choose All Recorded Data. With Past 30 Days the app receives no older readings and cannot tell that they exist.

iOS keeps the session in the Keychain when the app is deleted, but not the Health permission. Every sync the owner starts asks for it, and iOS shows the sheet only when something is undecided.

Of the days before the last 371, only the monthly averages are public.

## Monzo

The Worker registers its own webhook once the owner has approved the access, and deletes it on disconnect. Monzo does not [sign its calls](https://docs.monzo.com/#webhooks), so the address ends in a random key, of which D1 keeps the hash, and a call only starts an import. What it says is not read. The answer does not wait for the import. The timer imports as well, for calls that got lost, imports that failed and amounts that settle late: every import reads the last 30 days again and writes only what changed. It is also the only one to renew the access, because Monzo accepts a refresh token once. Disconnecting deletes the webhook and [logs out](https://docs.monzo.com/#log-out), so the token is void at once.

Monzo's own categories are coarse, so [Jev](https://developers.cloudflare.com/ai/models/typesafe/jev/) sorts each new purchase into the categories of the owner's ledger. For that, the merchant, the description, the amount and Monzo's category go to TypeSafe through Cloudflare's AI Gateway, which keeps no log of it. Nothing says whose purchase it is. Jev is asked once per purchase. If it does not answer, nothing is stored and the timer tries again. Transfers and refunds are `other` without asking.

## Outside services

The Worker asks these services, so a visitor's browser contacts no third party. Answers stay in the edge cache and never reach D1.

| Route              | Shows                                                | Source                                                                                          | Cached    |
| ------------------ | ---------------------------------------------------- | ----------------------------------------------------------------------------------------------- | --------- |
| `GET /api/map`     | The map around the place                             | [OpenMapTiles](https://openmaptiles.org/schema/) of OpenStreetMap, served by OpenFreeMap        | 7 days    |
| `GET /api/rates`   | What one pound buys, for 30 working days             | [ECB reference rates](https://data.ecb.europa.eu/help/api/data), published once per working day | 1 hour    |
| `GET /api/quotas`  | OpenCode Go: percent left and reset time per window  | `usage` of the gateway provider `custom-opencode`                                               | 5 minutes |
|                    | Command Code: percent left and reset time per window | `billing/credits` of `custom-commandcode-api`, undocumented, used by its CLI                    |           |
| `GET /api/balance` | DeepSeek: total balance per currency                 | [Get User Balance](https://api-docs.deepseek.com/api/get-user-balance)                          | 5 minutes |

Quotas and the balance are read through the AI Gateway `default`, which holds the keys of the services. The Worker only has the gateway token, `CF_AIG_TOKEN`. Plan names, credit amounts and usage in currency are dropped. In `Quotas` a service that fails is `null` and shows "No answer". The other routes answer 502 when their source fails. The balance is hidden from everyone but the owner until the owner shows it.

The ECB quotes against the euro, so a pound rate is one quote divided by the other.

## Transport

- HTTPS only, except to `127.0.0.1`. Redirects are not followed, so a key is never passed on.
- Keys are Worker secrets and are not stored in the repository.
- Every body is refused when it has an unknown field, exceeds 16 KB (2 MB for Health records), or holds a value outside the rules above. A label that looks like an address or a path is refused as well.
- Presence is sent when it changes and every 30 seconds. It expires after 90 seconds without a heartbeat.
- `sequence` only increases, so a late snapshot cannot bring back what a clear removed.
- Request logging is off, because the sign-in and Monzo addresses carry a code or a key.

## Structures

`crates/protocol` defines every structure once. `packages/ui/src/types/protocol.ts` is generated from it by `cargo test`. Types that only the interface needs are next to it.

- A date is a `CalendarDate`, a real day in the owner's time zone. Sleep belongs to the day it ends on, counted from 18:00 the evening before.
- `HealthRecord` is what the phone sends for a day, and what the owner reads back. `HealthDay` is what the page shows of it.
- `null` in `HealthDay` means there was no reading, which is not zero.
- `GET /api/quotas` and `GET /api/balance` answer `null` when they are hidden.
- `HealthHistory` has `days`, the last 371 stored days, and `months`, one average per calendar month. It is `null` when health is hidden or empty.
- `Spending` has `date`, the last complete day, and `days`, the purchase counts per category for each day with purchases in the 31 days that end on `date`. With Monzo the last complete day is the one before the last import. Without it, it is the newest day in the ledger before today.
- `Category` is one list for both sources of the ledger. `MonthSpending` has the amounts per month and category, for the owner only.
- A ledger `Entry` has the fields every source knows. What only Monzo knows (`created`, `settled`, `merchant`) exists only on Monzo entries.
- `GET /api/admin` answers `null`, not an error, to anyone who is not the owner.
- In `Status`, a section that is `null` is hidden. `presence.projection` is `null` when the owner is away.

## Goals

The first card rates each of the last 30 days: 7 hours of sleep, 5,000 steps, 30 minutes of exercise, and at most 5 purchases. The browser works it out from the public answers above, so nothing more is sent. Below it is what only has a state now: whether the Mac is online, the last day the phone sent, and the lowest quota of each AI plan. The calendar shows the same four for any day of the last year, and purchases for the 31 days that are public.

## Sharing

A receipt shows a day, a week or a month from the public answers alone, so it never says more than the page, not even to the owner. The browser draws it. No picture is uploaded.

## Contracts

Presence follows Companion Presence v2 by Innei: [schema](https://github.com/mx-space/core/blob/master/apps/core/src/modules/companion/companion.schema.ts), [specification](https://github.com/Innei/ProcessReporter/blob/main/YOHAKU_COMPANION_PRODUCT_SPEC.md). Names, states, clear reasons and lease limits are the same. Left out: device pairing, window titles, and the media timeline, which QQ Music does not provide.

Other fields keep the names and units of their source.

| Data             | Source                                                                                                                                                    |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Front app        | [NSWorkspace.frontmostApplication](https://developer.apple.com/documentation/appkit/nsworkspace/frontmostapplication)                                     |
| App category     | [LSApplicationCategoryType](https://developer.apple.com/documentation/bundleresources/information-property-list/lsapplicationcategorytype)                |
| Input idle time  | [CGEventSource.secondsSinceLastEventType](<https://developer.apple.com/documentation/coregraphics/cgeventsource/secondssincelasteventtype(_:eventtype:)>) |
| Display kept on  | [IOPMCopyAssertionsStatus](https://developer.apple.com/documentation/iokit/iopmlib_h)                                                                     |
| QQ Music         | [AXUIElement](https://developer.apple.com/documentation/applicationservices/axuielement)                                                                  |
| Chrome tab       | [Chrome AppleScript](https://www.chromium.org/developers/design-documents/applescript/)                                                                   |
| Position         | [CLLocationManager](<https://developer.apple.com/documentation/corelocation/cllocationmanager/startmonitoringsignificantlocationchanges()>)               |
| Steps            | [stepCount](https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/stepcount)                                                       |
| Exercise         | [appleExerciseTime](https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/appleexercisetime)                                       |
| Sleep            | [sleepAnalysis](https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier/sleepanalysis)                                               |
| Other quantities | [HKQuantityTypeIdentifier](https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier)                                                  |
| Other categories | [HKCategoryTypeIdentifier](https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier)                                                  |
| Workouts         | [HKWorkout](https://developer.apple.com/documentation/healthkit/hkworkout)                                                                                |
| Transactions     | [Monzo API](https://docs.monzo.com/#transactions)                                                                                                         |
