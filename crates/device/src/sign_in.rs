use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use protocol::DeviceSignIn;
use sha2::{Digest, Sha256};
use url::{Url, form_urlencoded};

pub struct SignIn {
    state: String,
    verifier: String,
    redirect_uri: String,
}

impl SignIn {
    pub fn new(redirect_uri: String) -> Result<Self, String> {
        Ok(Self { state: random()?, verifier: random()?, redirect_uri })
    }

    pub fn address(&self, origin: &str) -> String {
        let challenge = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(&self.verifier));
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("redirect_uri", &self.redirect_uri);
        query.append_pair("state", &self.state);
        query.append_pair("code_challenge", &challenge);
        format!("{origin}/auth/device?{}", query.finish())
    }

    pub fn answer(self, callback: &str) -> Option<DeviceSignIn> {
        let callback = Url::parse(callback).ok()?;
        let value = |name| callback.query_pairs().find(|(key, _)| key == name).map(|(_, value)| value);
        (value("state")? == self.state).then_some(DeviceSignIn {
            code: value("code")?.into_owned(),
            verifier: self.verifier,
            redirect_uri: self.redirect_uri,
        })
    }
}

fn random() -> Result<String, String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(BASE64_URL_SAFE_NO_PAD.encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign_in() -> SignIn {
        // The example of RFC 7636, appendix B.
        SignIn {
            state: "s".into(),
            verifier: "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".into(),
            redirect_uri: "my-status://signed-in".into(),
        }
    }

    #[test]
    fn address() {
        assert_eq!(
            sign_in().address("https://example.com"),
            "https://example.com/auth/device?redirect_uri=my-status%3A%2F%2Fsigned-in&state=s&code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn answers() {
        let answer = sign_in().answer("my-status://signed-in?code=a%2Bb&state=s").unwrap();
        assert_eq!((answer.code.as_str(), answer.verifier), ("a+b", sign_in().verifier));
        for refused in
            ["my-status://signed-in?code=a&state=x", "my-status://signed-in?error=access_denied&state=s", ""]
        {
            assert_eq!(sign_in().answer(refused), None, "{refused}");
        }
    }

    #[test]
    fn fresh_secrets() {
        let verifier = || SignIn::new("my-status://signed-in".into()).unwrap().verifier;
        assert_ne!(verifier(), verifier());
    }
}
