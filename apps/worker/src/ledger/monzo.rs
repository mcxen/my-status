use protocol::{CalendarDate, Category, Entry, Source};
use serde::{Deserialize, de::DeserializeOwned};
use worker::{Env, Error, Request, Response, Result, console_error, console_log};

use super::categories::{self, Purchase};
use crate::{
    ORIGIN,
    account::{SignInAnswer, hash, home, random, redirect},
    answer::{Refusal, Reply, done, private, query},
    clock, http,
    routes::Context,
    store::{Store, Tokens},
};

const MINUTE: i64 = 60_000;
// Monzo gives at most 90 days once five minutes have passed since the sign-in.
const FIRST_IMPORT: i64 = 89 * clock::DAY;
// Imports overlap, for amounts that settle late. A hotel or a petrol station can take weeks.
const OVERLAP: i64 = 30 * clock::DAY;
const PAGE: usize = 100;
// The timer looks every 10 minutes and is the only one to renew: Monzo accepts a refresh token once.
const RENEWAL: i64 = 15 * MINUTE;
const IMPORT_INTERVAL: i64 = 3 * 60 * MINUTE;

#[derive(Deserialize)]
struct Grant {
    access_token: String,
    refresh_token: String,
    expires_in: i64,
}

#[derive(Deserialize)]
struct Accounts {
    accounts: Vec<Account>,
}

#[derive(Deserialize)]
struct Account {
    id: String,
}

#[derive(Deserialize)]
struct Registration {
    webhook: Webhook,
}

#[derive(Deserialize)]
struct Webhook {
    id: String,
}

#[derive(Deserialize)]
struct Transactions {
    transactions: Vec<Transaction>,
}

#[derive(Deserialize)]
struct Transaction {
    id: String,
    created: String,
    amount: i64,
    currency: String,
    description: String,
    category: String,
    // The documentation does not say whether it can be null; money that moves without a merchant has none.
    merchant: Option<Merchant>,
    settled: String,
    decline_reason: Option<String>,
}

#[derive(Deserialize)]
struct Merchant {
    name: String,
}

impl Transaction {
    // The ledger holds what was spent, so money that comes in stays out, a refund as well.
    fn is_payment(&self) -> bool {
        self.amount < 0 && self.decline_reason.is_none()
    }

    fn purchase(&self) -> Option<Purchase<'_>> {
        let merchant = self.merchant.as_ref()?;
        Some(Purchase {
            merchant: &merchant.name,
            description: &self.description,
            pounds: -self.amount as f64 / 100.0,
            bank_category: &self.category,
        })
    }

    fn entry(self, date: CalendarDate, category: Category) -> Entry {
        Entry {
            id: self.id,
            date,
            amount: self.amount,
            currency: self.currency,
            description: self.description,
            category,
            source: Source::Monzo {
                created: self.created,
                settled: Some(self.settled).filter(|at| !at.is_empty()),
                merchant: self.merchant.map(|merchant| merchant.name),
            },
        }
    }
}

enum Answer<T> {
    Ok(T),
    Unapproved,
    SignedOut,
}

pub async fn connect(req: Request, ctx: Context) -> Reply {
    let env = &ctx.env;
    let state = Store::new(env)?.new_monzo_state(clock::now() + 10 * MINUTE).await?;
    let query = http::query(&[
        ("client_id", &env.secret("MONZO_CLIENT_ID")?.to_string()),
        ("redirect_uri", &redirect_uri(&req)?),
        ("response_type", "code"),
        ("state", &state),
    ])?;
    private(&format!("{}/?{query}", env.var("MONZO_AUTH")?))
}

pub async fn finish_sign_in(req: Request, ctx: Context) -> Reply {
    let (code, state) = match query(&req)? {
        SignInAnswer::Granted { code, state } => (code, state),
        SignInAnswer::Refused { error } => {
            console_log!("Monzo sign-in refused: {error:?}");
            return redirect(&home(&req)?, &[]);
        }
    };
    let store = Store::new(&ctx.env)?;
    if !store.take_monzo_state(&state, clock::now()).await? {
        return Err(Refusal::new(400, "Unknown or expired state"));
    }
    let redirect_uri = redirect_uri(&req)?;
    let grant = [("grant_type", "authorization_code"), ("redirect_uri", &redirect_uri), ("code", &code)];
    let Answer::Ok(_) = exchange(&ctx.env, &store, &grant).await? else {
        return Err(Refusal::new(400, "Monzo refused the sign-in"));
    };
    store.set_approved(false).await?;
    redirect(&home(&req)?, &[])
}

/// Monzo does not sign what it posts here, so a call only starts an import of what its API answers.
pub async fn receive(_req: Request, ctx: Context) -> Reply {
    let store = Store::new(&ctx.env)?;
    let key = ctx.param("key").map(|key| hash(key)).unwrap_or_default();
    if !store.is_webhook(&key).await? {
        return Err(Refusal::new(404, "Not found"));
    }
    let tokens = match store.tokens().await? {
        Some(tokens) if tokens.token_expires > clock::now() => tokens,
        _ => return Err(Refusal::new(503, "Monzo is signed out")),
    };
    // Monzo does not wait for an import. One that fails is made up for by the timer.
    let env = ctx.env.clone();
    ctx.data.wait_until(async move {
        if let Err(error) = import(&env, &store, &tokens.access_token, tokens.synced_at).await {
            console_error!("monzo webhook: {error}");
        }
    });
    done()
}

pub async fn disconnect(_req: Request, ctx: Context) -> Reply {
    let store = Store::new(&ctx.env)?;
    if let Some(tokens) = store.tokens().await? {
        // What is kept here goes first, so that Monzo being down does not keep the owner connected.
        store.forget_monzo().await?;
        sign_out(&ctx.env, &tokens).await?;
    }
    done()
}

async fn sign_out(env: &Env, tokens: &Tokens) -> Result<()> {
    let api = env.var("MONZO_API")?;
    if let Some(id) = &tokens.webhook_id {
        http::delete(&format!("{api}/webhooks/{id}"), &tokens.access_token).await?;
    }
    http::post_form(&format!("{api}/oauth2/logout"), String::new(), Some(&tokens.access_token)).await?;
    Ok(())
}

pub async fn sync(env: &Env) -> Result<()> {
    let store = Store::new(env)?;
    let Some(tokens) = store.tokens().await? else {
        return Ok(());
    };
    let (synced_at, webhook_id) = (tokens.synced_at, tokens.webhook_id.clone());
    let recent = synced_at.is_some_and(|at| clock::now() - at < IMPORT_INTERVAL);
    let current = recent && tokens.approved == 1 && webhook_id.is_some();
    let access = match access_token(env, &store, tokens).await? {
        Answer::Ok(token) => token,
        Answer::Unapproved | Answer::SignedOut => return store.forget_monzo().await,
    };
    if current {
        return Ok(());
    }
    let accounts = import(env, &store, &access, synced_at).await?;
    match (accounts.first(), webhook_id) {
        (Some(account), None) => register_webhook(env, &store, &access, account).await,
        _ => Ok(()),
    }
}

async fn register_webhook(env: &Env, store: &Store, access: &str, account: &Account) -> Result<()> {
    let key = random()?;
    let url = format!("{ORIGIN}/monzo/webhook/{key}");
    let form = http::query(&[("account_id", account.id.as_str()), ("url", &url)])?;
    let answer = http::post_form(&format!("{}/webhooks", env.var("MONZO_API")?), form, Some(access)).await?;
    let Registration { webhook } = http::ok(answer)?.json().await?;
    store.set_webhook(&webhook.id, &hash(&key)).await
}

/// The accounts it read, or none if Monzo gave no access.
async fn import(env: &Env, store: &Store, access: &str, synced_at: Option<i64>) -> Result<Vec<Account>> {
    let started = clock::now();
    let since = synced_at.map_or(started - FIRST_IMPORT, |at| at - OVERLAP);
    let covered = store.last_covered_date().await?;
    let accounts = match get::<Accounts>(env, access, "/accounts?account_type=uk_retail").await? {
        Answer::Ok(list) => list.accounts,
        Answer::Unapproved => {
            store.set_approved(false).await?;
            return Ok(Vec::new());
        }
        Answer::SignedOut => {
            store.expire_token().await?;
            return Ok(Vec::new());
        }
    };
    let mut imported = 0;
    for account in &accounts {
        let mut cursor = String::from(js_sys::Date::new(&(since as f64).into()).to_iso_string());
        loop {
            let query = http::query(&[
                ("account_id", account.id.as_str()),
                ("since", &cursor),
                ("limit", &PAGE.to_string()),
                ("expand[]", "merchant"),
            ])?;
            let page = match get::<Transactions>(env, access, &format!("/transactions?{query}")).await? {
                Answer::Ok(page) => page.transactions,
                Answer::Unapproved => {
                    store.set_approved(false).await?;
                    return Ok(Vec::new());
                }
                Answer::SignedOut => {
                    store.expire_token().await?;
                    return Ok(Vec::new());
                }
            };
            let (count, last) = (page.len(), page.last().map(|t| t.id.clone()));
            let mut dated = Vec::with_capacity(count);
            for transaction in page.into_iter().filter(Transaction::is_payment) {
                let created = js_sys::Date::parse(&transaction.created);
                let date = clock::local_date(env, created as i64)?;
                if covered.as_ref().is_none_or(|last| date > *last) {
                    dated.push((transaction, date));
                }
            }
            let entries = sorted(env, store, dated).await?;
            store.import(&entries).await?;
            imported += entries.len();
            match last {
                Some(id) if count == PAGE => cursor = id,
                _ => break,
            }
        }
    }
    store.set_synced(started).await?;
    console_log!("monzo: {imported} entries");
    Ok(accounts)
}

// Jev is asked once about each purchase: later imports keep what it said.
async fn sorted(env: &Env, store: &Store, dated: Vec<(Transaction, CalendarDate)>) -> Result<Vec<Entry>> {
    let mut known =
        store.monzo_categories(dated.iter().map(|(transaction, _)| transaction.id.as_str())).await?;
    let (ids, purchases): (Vec<_>, Vec<_>) = dated
        .iter()
        .filter(|(transaction, _)| !known.contains_key(&transaction.id))
        .filter_map(|(transaction, _)| Some((transaction.id.clone(), transaction.purchase()?)))
        .unzip();
    known.extend(ids.into_iter().zip(categories::sort(env, &purchases).await?));
    Ok(dated
        .into_iter()
        .map(|(transaction, date)| {
            let category = known.get(&transaction.id).copied().unwrap_or(Category::Other);
            transaction.entry(date, category)
        })
        .collect())
}

async fn access_token(env: &Env, store: &Store, tokens: Tokens) -> Result<Answer<String>> {
    if tokens.token_expires > clock::now() + RENEWAL {
        return Ok(Answer::Ok(tokens.access_token));
    }
    exchange(env, store, &[("grant_type", "refresh_token"), ("refresh_token", &tokens.refresh_token)]).await
}

// Monzo voids the old tokens at once, so the new ones are saved before anything else.
async fn exchange(env: &Env, store: &Store, grant: &[(&str, &str)]) -> Result<Answer<String>> {
    let (id, secret) =
        (env.secret("MONZO_CLIENT_ID")?.to_string(), env.secret("MONZO_CLIENT_SECRET")?.to_string());
    let form = http::query(&[grant, &[("client_id", &id), ("client_secret", &secret)]].concat())?;
    let response = http::post_form(&format!("{}/oauth2/token", env.var("MONZO_API")?), form, None).await?;
    // OAuth answers 400 to a grant that is spent or revoked (RFC 6749, 5.2).
    if response.status_code() == 400 {
        return Ok(Answer::SignedOut);
    }
    Ok(match read::<Grant>(response).await? {
        Answer::Ok(grant) => {
            let expires = clock::now() + grant.expires_in * 1000;
            store.save_tokens(&grant.access_token, &grant.refresh_token, expires).await?;
            Answer::Ok(grant.access_token)
        }
        Answer::Unapproved => Answer::Unapproved,
        Answer::SignedOut => Answer::SignedOut,
    })
}

async fn get<T: DeserializeOwned>(env: &Env, access: &str, path: &str) -> Result<Answer<T>> {
    read(http::get(&format!("{}{path}", env.var("MONZO_API")?), Some(access)).await?).await
}

async fn read<T: DeserializeOwned>(mut response: Response) -> Result<Answer<T>> {
    match response.status_code() {
        200 => Ok(Answer::Ok(response.json().await?)),
        403 => Ok(Answer::Unapproved),
        401 => Ok(Answer::SignedOut),
        status => Err(Error::RustError(format!("Monzo answered {status}"))),
    }
}

fn redirect_uri(req: &Request) -> Result<String> {
    Ok(req.url()?.join("/monzo/callback")?.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transaction(json: &str) -> Transaction {
        serde_json::from_str(json).unwrap()
    }

    fn entry(json: &str) -> Entry {
        transaction(json).entry("2015-08-22".to_owned().try_into().unwrap(), Category::EatingOut)
    }

    const DOCUMENTED: &str = r#"{
        "amount": -510, "created": "2015-08-22T12:20:18Z", "currency": "GBP",
        "description": "THE DE BEAUVOIR DELI C LONDON        GBR", "id": "tx_00008zIcpb1TB4yeIFXMzx",
        "merchant": {
            "address": {"address": "98 Southgate Road", "city": "London", "country": "GB", "latitude": 51.54151,
                "longitude": -0.08482400000002599, "postcode": "N1 3JD", "region": "Greater London"},
            "created": "2015-08-22T12:20:18Z", "group_id": "grp_00008zIcpbBOaAr7TTP3sv",
            "id": "merch_00008zIcpbAKe8shBxXUtl", "logo": "https://example.com/logo.jpeg", "emoji": "🍞",
            "name": "The De Beauvoir Deli Co.", "category": "eating_out"
        },
        "metadata": {}, "notes": "Salmon sandwich 🍞", "is_load": false, "settled": "2015-08-23T12:20:18Z",
        "category": "eating_out"
    }"#;

    #[test]
    fn documented_transaction() {
        let entry = entry(DOCUMENTED);
        assert_eq!((entry.amount, entry.category), (-510, Category::EatingOut));
        let source = Source::Monzo {
            created: "2015-08-22T12:20:18Z".into(),
            settled: Some("2015-08-23T12:20:18Z".into()),
            merchant: Some("The De Beauvoir Deli Co.".into()),
        };
        assert_eq!(entry.source, source);
        let kept = serde_json::to_string(&entry).unwrap();
        for private in ["Southgate", "51.54", "Salmon"] {
            assert!(!kept.contains(private), "{private}");
        }
    }

    #[test]
    fn unsettled() {
        let entry = entry(&DOCUMENTED.replace("2015-08-23T12:20:18Z", ""));
        assert!(matches!(entry.source, Source::Monzo { settled: None, .. }));
    }

    #[test]
    fn purchases() {
        let purchase = serde_json::to_value(transaction(DOCUMENTED).purchase()).unwrap();
        assert_eq!(
            purchase,
            serde_json::json!({
                "merchant": "The De Beauvoir Deli Co.",
                "description": "THE DE BEAUVOIR DELI C LONDON        GBR",
                "pounds": 5.1,
                "bank_category": "eating_out",
            })
        );
    }

    #[test]
    fn payments() {
        assert!(transaction(DOCUMENTED).is_payment());
        assert!(!transaction(&DOCUMENTED.replace("-510", "510")).is_payment());
    }
}
