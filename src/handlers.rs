use crate::{
    auth_sigv4::verify_s3_auth,
    config::StorageConfig,
    s3_xml::{
        xml_complete_multipart, xml_copy_object, xml_error, xml_initiate_multipart,
        xml_list_buckets, xml_list_objects_v2,
    },
    storage_fs::FsObjectEngine,
};
use axum::{
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use std::sync::Arc;

pub struct AppState {
    pub cfg: StorageConfig,
    pub engine: FsObjectEngine,
}

#[derive(Debug, Deserialize, Default)]
pub struct S3QueryParams {
    pub prefix: Option<String>,
    pub uploads: Option<String>,
    #[serde(rename = "uploadId")]
    pub upload_id: Option<String>,
    #[serde(rename = "partNumber")]
    pub part_number: Option<u32>,
}

fn xml_response(status: StatusCode, body: String) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert("content-type", HeaderValue::from_static("application/xml"));
    (status, headers, body).into_response()
}

fn parse_byte_range(range_hdr: &str) -> Option<(u64, Option<u64>)> {
    let spec = range_hdr.strip_prefix("bytes=")?;
    let (s, e) = spec.split_once('-')?;
    let start = s.parse::<u64>().ok()?;
    let end = if e.is_empty() {
        None
    } else {
        Some(e.parse::<u64>().ok()?)
    };
    Some((start, end))
}

pub async fn handle_s3_request(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    Query(params): Query<S3QueryParams>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let path = uri.path();
    let query = uri.query().unwrap_or("");

    if let Err(err_msg) = verify_s3_auth(
        &headers,
        method.as_str(),
        path,
        query,
        &state.cfg.access_key,
        &state.cfg.secret_key,
    ) {
        return xml_response(
            StatusCode::FORBIDDEN,
            xml_error("AccessDenied", err_msg, path),
        );
    }

    let trimmed = path.trim_start_matches('/');
    if trimmed.is_empty() {
        return match method {
            Method::GET => match state.engine.list_buckets().await {
                Ok(buckets) => xml_response(StatusCode::OK, xml_list_buckets(&buckets)),
                Err(code) => xml_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    xml_error(code, "Failed to list buckets", path),
                ),
            },
            _ => xml_response(
                StatusCode::METHOD_NOT_ALLOWED,
                xml_error("MethodNotAllowed", "Unsupported root method", path),
            ),
        };
    }

    let (bucket, opt_key) = match trimmed.split_once('/') {
        Some((b, k)) if !k.is_empty() => (b, Some(k)),
        Some((b, _)) => (b, None),
        None => (trimmed, None),
    };

    match (method, opt_key) {
        (Method::PUT, None) => match state.engine.create_bucket(bucket).await {
            Ok(()) => StatusCode::OK.into_response(),
            Err(code) => xml_response(
                StatusCode::BAD_REQUEST,
                xml_error(code, "Bucket creation failed", path),
            ),
        },
        (Method::DELETE, None) => match state.engine.delete_bucket(bucket).await {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(code) => xml_response(
                StatusCode::CONFLICT,
                xml_error(code, "Bucket deletion failed", path),
            ),
        },
        (Method::GET, None) => {
            let prefix = params.prefix.unwrap_or_default();
            match state.engine.list_objects(bucket, &prefix).await {
                Ok(objs) => {
                    xml_response(StatusCode::OK, xml_list_objects_v2(bucket, &prefix, &objs))
                }
                Err(code) => xml_response(
                    StatusCode::NOT_FOUND,
                    xml_error(code, "Bucket not found", path),
                ),
            }
        }
        (Method::HEAD, None) => match state.engine.list_objects(bucket, "").await {
            Ok(_) => StatusCode::OK.into_response(),
            Err(code) => xml_response(
                StatusCode::NOT_FOUND,
                xml_error(code, "Bucket not found", path),
            ),
        },
        (Method::POST, Some(key)) if params.uploads.is_some() || query.contains("uploads") => {
            match state.engine.create_multipart_upload(bucket, key).await {
                Ok(uid) => xml_response(StatusCode::OK, xml_initiate_multipart(bucket, key, &uid)),
                Err(code) => xml_response(
                    StatusCode::NOT_FOUND,
                    xml_error(code, "Multipart init failed", path),
                ),
            }
        }
        (Method::POST, Some(key)) if params.upload_id.is_some() => {
            let uid = params.upload_id.as_deref().unwrap_or("");
            match state
                .engine
                .complete_multipart_upload(bucket, key, uid)
                .await
            {
                Ok(etag) => {
                    xml_response(StatusCode::OK, xml_complete_multipart(bucket, key, &etag))
                }
                Err(code) => xml_response(
                    StatusCode::BAD_REQUEST,
                    xml_error(code, "Multipart complete failed", path),
                ),
            }
        }
        (Method::PUT, Some(key)) if params.upload_id.is_some() && params.part_number.is_some() => {
            let uid = params.upload_id.as_deref().unwrap_or("");
            let pnum = params.part_number.unwrap_or(0);
            match state
                .engine
                .upload_part(bucket, key, uid, pnum, &body)
                .await
            {
                Ok(etag) => {
                    let mut h = HeaderMap::new();
                    if let Ok(hv) = HeaderValue::from_str(&format!("\"{etag}\"")) {
                        h.insert("etag", hv);
                    }
                    (StatusCode::OK, h).into_response()
                }
                Err(code) => xml_response(
                    StatusCode::BAD_REQUEST,
                    xml_error(code, "Part upload failed", path),
                ),
            }
        }
        (Method::PUT, Some(key)) => {
            if let Some(copy_src) = headers
                .get("x-amz-copy-source")
                .and_then(|v| v.to_str().ok())
            {
                let src_trim = copy_src.trim_start_matches('/');
                if let Some((sb, sk)) = src_trim.split_once('/') {
                    return match state.engine.copy_object(sb, sk, bucket, key).await {
                        Ok((etag, lm)) => xml_response(StatusCode::OK, xml_copy_object(&etag, &lm)),
                        Err(code) => xml_response(
                            StatusCode::NOT_FOUND,
                            xml_error(code, "CopyObject failed", path),
                        ),
                    };
                }
            }
            match state.engine.put_object(bucket, key, &body).await {
                Ok(etag) => {
                    let mut h = HeaderMap::new();
                    if let Ok(hv) = HeaderValue::from_str(&format!("\"{etag}\"")) {
                        h.insert("etag", hv);
                    }
                    (StatusCode::OK, h).into_response()
                }
                Err(code) => xml_response(
                    StatusCode::NOT_FOUND,
                    xml_error(code, "Object upload failed", path),
                ),
            }
        }
        (Method::GET, Some(key)) => {
            if let Some(range_str) = headers.get("range").and_then(|v| v.to_str().ok())
                && let Some((start, end_opt)) = parse_byte_range(range_str)
            {
                return match state
                    .engine
                    .get_object_range(bucket, key, start, end_opt)
                    .await
                {
                    Ok((slice, s, e, total)) => {
                        let mut h = HeaderMap::new();
                        h.insert(
                            "content-type",
                            HeaderValue::from_static("application/octet-stream"),
                        );
                        h.insert("accept-ranges", HeaderValue::from_static("bytes"));
                        if let Ok(hv) = HeaderValue::from_str(&format!("bytes {s}-{e}/{total}")) {
                            h.insert("content-range", hv);
                        }
                        (StatusCode::PARTIAL_CONTENT, h, slice).into_response()
                    }
                    Err(code) => xml_response(
                        StatusCode::RANGE_NOT_SATISFIABLE,
                        xml_error(code, "Invalid byte range", path),
                    ),
                };
            }
            match state.engine.get_object(bucket, key).await {
                Ok((data, etag)) => {
                    let mut h = HeaderMap::new();
                    h.insert(
                        "content-type",
                        HeaderValue::from_static("application/octet-stream"),
                    );
                    h.insert("accept-ranges", HeaderValue::from_static("bytes"));
                    if let Ok(hv) = HeaderValue::from_str(&format!("\"{etag}\"")) {
                        h.insert("etag", hv);
                    }
                    (StatusCode::OK, h, data).into_response()
                }
                Err(code) => xml_response(
                    StatusCode::NOT_FOUND,
                    xml_error(code, "Object not found", path),
                ),
            }
        }
        (Method::HEAD, Some(key)) => match state.engine.head_object(bucket, key).await {
            Ok((len, etag)) => {
                let mut h = HeaderMap::new();
                h.insert("accept-ranges", HeaderValue::from_static("bytes"));
                if let Ok(hv) = HeaderValue::from_str(&len.to_string()) {
                    h.insert("content-length", hv);
                }
                if let Ok(hv) = HeaderValue::from_str(&format!("\"{etag}\"")) {
                    h.insert("etag", hv);
                }
                (StatusCode::OK, h).into_response()
            }
            Err(code) => xml_response(
                StatusCode::NOT_FOUND,
                xml_error(code, "Object not found", path),
            ),
        },
        (Method::DELETE, Some(_key)) if params.upload_id.is_some() => {
            let uid = params.upload_id.as_deref().unwrap_or("");
            match state.engine.abort_multipart_upload(bucket, uid).await {
                Ok(()) => StatusCode::NO_CONTENT.into_response(),
                Err(code) => xml_response(
                    StatusCode::NOT_FOUND,
                    xml_error(code, "Abort multipart failed", path),
                ),
            }
        }
        (Method::DELETE, Some(key)) => match state.engine.delete_object(bucket, key).await {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(code) => xml_response(
                StatusCode::BAD_REQUEST,
                xml_error(code, "Object delete failed", path),
            ),
        },
        _ => xml_response(
            StatusCode::METHOD_NOT_ALLOWED,
            xml_error("MethodNotAllowed", "Unsupported S3 operation", path),
        ),
    }
}
