use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use serde::Deserialize;
use worker::{Env, Result};

use crate::{ORIGIN, http};

const KEYS_SECONDS: u32 = 300;

#[derive(Deserialize)]
struct Claims {
    sub: String,
}

/// Access tokens that my-auth issues for this site (RFC 9068).
pub async fn is_owner(token: &str, env: &Env) -> Result<bool> {
    let Some(kid) = decode_header(token).ok().and_then(|header| header.kid) else {
        return Ok(false);
    };
    let issuer = env.var("AUTH")?.to_string();
    let address = format!("{issuer}/jwks");
    let keys: JwkSet = http::cached(&address, KEYS_SECONDS, async {
        http::ok(http::get(&address, None).await?)?.json().await
    })
    .await?;
    let Some(key) = keys.find(&kid).and_then(|key| DecodingKey::from_jwk(key).ok()) else {
        return Ok(false);
    };
    let mut rules = Validation::new(Algorithm::EdDSA);
    rules.set_issuer(&[&issuer]);
    rules.set_audience(&[ORIGIN]);
    rules.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    let owner = env.var("OWNER_ID")?.to_string();
    Ok(decode::<Claims>(token, &key, &rules).is_ok_and(|token| token.claims.sub == owner))
}
