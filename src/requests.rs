use md5::{Digest, Md5};
use std::collections::BTreeMap;


pub fn signed_request(
    method: &str,
    api_key: &str,
    secret: &str,
    session_key: Option<&str>,
    extra: &[(&str, String)],
) -> BTreeMap<String, String> {
    let mut params = BTreeMap::new();

    params.insert("method".into(), method.into());
    params.insert("api_key".into(), api_key.into());

    if let Some(sk) = session_key {
        params.insert("sk".into(), sk.into());
    }

    params.extend(extra.iter().map(|(k, v)| ((*k).to_owned(), v.clone())));

    let mut input = params
        .iter()
        .filter(|(k, _)| k.as_str() != "format" && k.as_str() != "callback")
        .fold(String::new(), |mut sig, (k, v)| {
            sig.push_str(k);
            sig.push_str(v);
            sig
        });

    input.push_str(secret);

    let signature = Md5::digest(input.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();

    params.insert("api_sig".into(), signature);
    params.insert("format".into(), "json".into());

    params
}
