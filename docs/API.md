# API

[`/api/openapi.json`](https://status.kawa.ee/api/openapi.json) describes every route. It is generated from the types in `crates/protocol`, and the tests of the Worker call every route it lists.

## Access

Public routes answer anyone, from any site. The others need `Authorization: Bearer <token>` with an access token that [my-auth](https://auth.yiming1234.cn) issued to the owner for the resource `https://status.kawa.ee`. [`/auth.md`](https://status.kawa.ee/auth.md) says how to get one.

The Worker checks a token itself: the signature against the keys my-auth publishes, then the issuer, the audience, the expiry and the user id ([RFC 9068](https://www.rfc-editor.org/rfc/rfc9068)). The session of a browser or an app works as well. A wrong token is refused everywhere a token matters, also where the answer without one would be public.

## Conventions

- An error is `{ "error": "…" }` with one of these status codes.

| Status | When                                                                |
| ------ | ------------------------------------------------------------------- |
| 400    | The query or the body has another shape, or a sign-in code is spent |
| 401    | The token is missing or wrong. `WWW-Authenticate` says where to go  |
| 403    | The account signed in to is not the owner's                         |
| 404    | There is no such route                                              |
| 405    | The route has other methods, listed in `Allow`                      |
| 409    | A newer presence was already accepted                               |
| 413    | The body is too large                                               |
| 422    | The shape is right, but a value is outside the rules                |
| 502    | A service this one asks did not answer                              |
| 503    | Monzo calls while its access is expired. It calls again later       |

- `HEAD` works wherever `GET` does.
- Routes with a period take `from` and `to`, both included. Without them they answer the last 30 days. A period has at most 366 days, so a longer history takes one call per year.
- `GET /api/health/records` answers the structure that `PUT` takes, under the type identifiers of HealthKit. `type` limits it to one of them.
- Amounts in the ledger are in minor units, and negative when money was spent.
- `GET /api/status` changes by the second and is the only route to poll. The others change once a day or are cached.
- Something that is hidden is `null`, not an error.

```sh
curl -H "Authorization: Bearer $TOKEN" \
  "https://status.kawa.ee/api/health/records?type=HKQuantityTypeIdentifierHeartRate&from=2026-01-01&to=2026-12-31"
```

## Code

| File            | Holds                                                             |
| --------------- | ----------------------------------------------------------------- |
| `src/routes.rs` | Every route. `owner` in front of a handler lets only the owner in |
| `src/answer.rs` | Answers, refusals and their status codes                          |
| `src/account`   | Sign-in, sessions and access tokens                               |
| `src/ledger`    | Purchases, the Monzo import and the sorting with Jev              |
| `src/services`  | The map, exchange rates, quotas, balance                          |
| `src/store`     | The queries, one file per part                                    |

Connecting Monzo is left out of the document, because it needs a browser.

## Discovery

| Path                                    | For                             |
| --------------------------------------- | ------------------------------- |
| `/api/openapi.json`                     | Clients                         |
| `/.well-known/oauth-protected-resource` | Finding my-auth (RFC 9728)      |
| `/.well-known/api-catalog`              | Finding the document (RFC 9727) |
| `/llms.txt`, `/auth.md`                 | Agents                          |
| `/robots.txt`, `/sitemap.xml`           | Search engines                  |

They are files in `apps/web/public`. `apps/web/build.ts` adds the title, description and preview image of each page to its HTML, since crawlers read that before the app has drawn anything.
