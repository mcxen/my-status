# my-status.imsalt.workers.dev auth.md

For agents that read or write the data of my-status.imsalt.workers.dev.

## Without a credential

`GET /api/status`, `/api/health`, `/api/purchases`, `/api/rates` and `/api/quotas` are open. They are rounded and show no
amounts, shops or window titles.

## With a credential

The full Health data, the ledger and every write need an access token. Access is personal: only the site
owner can approve it, and there is no sign-up for other people. An agent acting for the owner obtains a
token with OAuth 2.1:

1. Read `https://my-status.imsalt.workers.dev/.well-known/oauth-protected-resource` to find the authorization
   server, `https://auth.yiming1234.cn/api/auth`. Its metadata is at
   `https://auth.yiming1234.cn/api/auth/.well-known/oauth-authorization-server`.
2. Register a client with the `registration_endpoint` (Dynamic Client Registration, no credential needed).
3. Run the authorization code flow with PKCE (`S256`), scope `openid profile`, and
   `resource=https://my-status.imsalt.workers.dev`. The owner signs in and approves in a browser.
4. Send the access token as `Authorization: Bearer <token>`.

A `401` response means the token is missing, expired, or not the owner's. The routes are described in
`/api/openapi.json`.
