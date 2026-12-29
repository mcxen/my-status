# Deployment

The Worker `my-status` serves `status.kawa.ee`. `pnpm run build && pnpm run deploy` builds the page and the Worker and uploads both. The first deploy creates the D1 database.

## Database

`apps/worker/schema.sql` is the whole schema and can run again at any time. After the first run, hide the balance:

```sql
INSERT INTO hidden (section) VALUES ('balance');
```

## Secrets

Set them with `cf workers secrets update --worker my-status --type secret_text <name> --text <value>`. A missing one only stops the feature that needs it. They are not declared for production in `cloudflare.config.ts`, because a declared secret blocks the deploy until it is set.

| Secret                                   | From                                                                                                                            |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `CF_AIG_TOKEN`                           | A token of the AI Gateway `default` with the right to run requests. For quotas and the balance                                  |
| `MONZO_CLIENT_ID`, `MONZO_CLIENT_SECRET` | A confidential client at [developers.monzo.com](https://developers.monzo.com), redirect `https://status.kawa.ee/monzo/callback` |

The gateway keeps the keys of DeepSeek, `custom-opencode` and `custom-commandcode-api` in Provider Keys. Jev needs no key: the `AI` binding pays it from the account.

After connecting Monzo on the settings page, approve the access in the Monzo app within five minutes. Monzo asks again about every 90 days. The webhook needs no setup, see [DATA.md](DATA.md#monzo).

## Mac

```sh
SIGN_IDENTITY="Apple Development: …" pnpm run install:mac
my-status sign-in
my-status start
```

`my-status start` runs it after every login and restarts it when it fails. Run it again after an update. Always sign with the same identity, or macOS forgets its permissions and the session.

macOS asks for Chrome. The song needs more: add `my-status` under Privacy & Security, System & App Protection Override. That lets it control the whole Mac, and everything else works without it.

## Sign-in

my-auth has this site as the public PKCE client `my-status` in `oauthClient`, with three redirects:

- `https://status.kawa.ee/auth/callback` for the page
- `my-status://signed-in` for the iPhone
- `http://127.0.0.1/signed-in` for the Mac, on any port

For the [API](API.md), `src/server/resources.ts` of my-auth lists `https://status.kawa.ee` as a resource of the owner.
