use axum::http::HeaderMap;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

/// Verifica la firma AWS SigV4 (o AccessKey) sull'header Authorization.
pub fn verify_s3_auth(
    headers: &HeaderMap,
    method: &str,
    path: &str,
    query: &str,
    expected_ak: &str,
    expected_sk: &str,
) -> Result<(), &'static str> {
    let Some(auth_val) = headers.get("authorization").and_then(|v| v.to_str().ok()) else {
        return Err("Missing Authorization header");
    };

    if !auth_val.starts_with("AWS4-HMAC-SHA256 ") {
        return Err("Unsupported Authorization scheme (expected AWS4-HMAC-SHA256)");
    }

    let mut credential = "";
    let mut signed_headers_str = "";
    let mut signature_hex = "";

    for part in auth_val["AWS4-HMAC-SHA256 ".len()..].split(',') {
        let trimmed = part.trim();
        if let Some(c) = trimmed.strip_prefix("Credential=") {
            credential = c;
        } else if let Some(sh) = trimmed.strip_prefix("SignedHeaders=") {
            signed_headers_str = sh;
        } else if let Some(sig) = trimmed.strip_prefix("Signature=") {
            signature_hex = sig;
        }
    }

    let cred_parts: Vec<&str> = credential.split('/').collect();
    if cred_parts.len() != 5 {
        return Err("Malformed SigV4 Credential scope");
    }

    let ak = cred_parts[0];
    let date_stamp = cred_parts[1];
    let region = cred_parts[2];
    let service = cred_parts[3];

    if ak.as_bytes().ct_eq(expected_ak.as_bytes()).unwrap_u8() != 1 {
        return Err("Invalid AccessKeyId");
    }

    let amz_date = headers
        .get("x-amz-date")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let payload_hash = headers
        .get("x-amz-content-sha256")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("UNSIGNED-PAYLOAD");

    let mut canonical_headers = String::new();
    for h_name in signed_headers_str.split(';') {
        let val = headers
            .get(h_name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .trim();
        canonical_headers.push_str(h_name);
        canonical_headers.push(':');
        canonical_headers.push_str(val);
        canonical_headers.push('\n');
    }

    let canonical_request = format!(
        "{method}\n{path}\n{query}\n{canonical_headers}\n{signed_headers_str}\n{payload_hash}"
    );
    let scope = format!("{date_stamp}/{region}/{service}/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );

    let k_date = hmac_sha256(
        format!("AWS4{expected_sk}").as_bytes(),
        date_stamp.as_bytes(),
    );
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, service.as_bytes());
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let computed_sig = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));

    if computed_sig
        .as_bytes()
        .ct_eq(signature_hex.as_bytes())
        .unwrap_u8()
        != 1
    {
        return Err("SignatureDoesNotMatch");
    }

    Ok(())
}
