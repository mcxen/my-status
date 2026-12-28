use js_sys::{JSON, Reflect};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;
use wasm_bindgen::prelude::*;
use worker::{Env, Error, Headers, Result};

use crate::http;

const JEV: &str = "typesafe/jev";
const GATEWAY: &str = "default";

// The `Ai` of the worker crate can neither name a gateway nor reach one.
#[wasm_bindgen]
extern "C" {
    type Ai;

    #[wasm_bindgen(method, catch)]
    async fn run(
        this: &Ai,
        model: &str,
        input: JsValue,
        options: JsValue,
    ) -> std::result::Result<JsValue, JsValue>;

    #[wasm_bindgen(method)]
    fn gateway(this: &Ai, id: &str) -> Gateway;

    type Gateway;

    #[wasm_bindgen(method, catch, js_name = getUrl)]
    async fn url(this: &Gateway, provider: &str) -> std::result::Result<JsValue, JsValue>;
}

fn binding(env: &Env) -> Result<Ai> {
    Ok(Reflect::get(env, &"AI".into())?.unchecked_into())
}

fn js(value: &impl Serialize) -> Result<JsValue> {
    Ok(JSON::parse(&serde_json::to_string(value)?)?)
}

/// What Jev decides about `state`. The gateway keeps no log of it, since it holds purchases.
pub async fn decide<T: DeserializeOwned>(
    env: &Env,
    state: &impl Serialize,
    questions: &impl Serialize,
) -> Result<T> {
    let input = js(&json!({ "state": state, "questions": questions }))?;
    let options = js(&json!({ "gateway": { "id": GATEWAY, "collectLog": false } }))?;
    let answer = binding(env)?.run(JEV, input, options).await?;
    Ok(serde_json::from_str(&String::from(JSON::stringify(&answer)?))?)
}

/// Asks a provider with the key that the gateway keeps for it.
pub async fn provider<T: DeserializeOwned>(env: &Env, provider: &str, path: &str) -> Result<T> {
    let url = binding(env)?.gateway(GATEWAY).url(provider).await?;
    let url = url.as_string().ok_or_else(|| Error::RustError("the gateway has no address".into()))?;
    let headers = Headers::new();
    headers.set("cf-aig-authorization", &format!("Bearer {}", env.secret("CF_AIG_TOKEN")?))?;
    let address = format!("{}/{path}", url.trim_end_matches('/'));
    http::ok(http::get_with(&address, headers).await?)?.json().await
}
