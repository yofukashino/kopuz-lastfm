use crate::requests::signed_request;
use std::collections::BTreeMap;

pub fn get_mobile_session_request(
    api_key: &str,
    secret: &str,
    username: &str,
    password: &str,
) -> BTreeMap<String, String> {
    return signed_request(
        "auth.getMobileSession",
        api_key,
        secret,
        None,
        &[
            ("username", username.to_owned()),
            ("password", password.to_owned()),
        ],
    );
}

pub fn parse_session_key(body: &serde_json::Value) -> Option<String> {
    return body.get("session")?.get("key")?.as_str().map(str::to_owned);
}

pub fn form_encode_pairs(params: &BTreeMap<String, String>) -> Vec<(String, String)> {
    return params.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
}
