use serde::{Serialize, de::DeserializeOwned};
use worker::{Cache, Error, Fetch, Headers, Method, Request, RequestInit, Response, ResponseBuilder, Result};

pub fn query(fields: &[(&str, &str)]) -> Result<String> {
    serde_urlencoded::to_string(fields).map_err(|error| Error::RustError(error.to_string()))
}

pub async fn post_form(url: &str, form: String, key: Option<&str>) -> Result<Response> {
    let headers = authorization(key)?;
    headers.set("content-type", "application/x-www-form-urlencoded")?;
    send(url, RequestInit::new().with_method(Method::Post).with_headers(headers).with_body(Some(form.into())))
        .await
}

pub async fn get(url: &str, key: Option<&str>) -> Result<Response> {
    get_with(url, authorization(key)?).await
}

pub async fn get_with(url: &str, headers: Headers) -> Result<Response> {
    send(url, RequestInit::new().with_headers(headers)).await
}

pub async fn delete(url: &str, key: &str) -> Result<Response> {
    send(url, RequestInit::new().with_method(Method::Delete).with_headers(authorization(Some(key))?)).await
}

fn authorization(key: Option<&str>) -> Result<Headers> {
    let headers = Headers::new();
    if let Some(key) = key {
        headers.set("authorization", &format!("Bearer {key}"))?;
    }
    Ok(headers)
}

async fn send(url: &str, init: &RequestInit) -> Result<Response> {
    Fetch::Request(Request::new_with_init(url, init)?).send().await
}

pub fn ok(response: Response) -> Result<Response> {
    match response.status_code() {
        200 => Ok(response),
        status => Err(Error::RustError(format!("HTTP {status}"))),
    }
}

pub async fn cached<T: Serialize + DeserializeOwned>(
    address: &str,
    seconds: u32,
    read: impl Future<Output = Result<T>>,
) -> Result<T> {
    let cache = Cache::default();
    if let Some(mut kept) = cache.get(address, false).await? {
        return kept.json().await;
    }
    let answer = read.await?;
    let response = ResponseBuilder::new()
        .with_header("cache-control", &format!("max-age={seconds}"))?
        .from_json(&answer)?;
    cache.put(address, response).await?;
    Ok(answer)
}
