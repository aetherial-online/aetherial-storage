use crate::{
    auth_sigv4::verify_s3_auth,
    config::StorageConfig,
    s3_xml::{xml_error, xml_list_buckets, xml_list_objects_v2},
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
pub struct ListParams {
    pub prefix: Option<String>,
}

fn xml_response(status: StatusCode, body: String) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert("content-type", HeaderValue::from_static("application/xml"));
    (status, headers, body).into_response()
}

pub async fn handle_s3_request(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    Query(params): Query<ListParams>,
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
        // Operazioni sul Bucket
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

        // Operazioni sull'Oggetto
        (Method::PUT, Some(key)) => match state.engine.put_object(bucket, key, &body).await {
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
        },
        (Method::GET, Some(key)) => match state.engine.get_object(bucket, key).await {
            Ok((data, etag)) => {
                let mut h = HeaderMap::new();
                h.insert(
                    "content-type",
                    HeaderValue::from_static("application/octet-stream"),
                );
                if let Ok(hv) = HeaderValue::from_str(&format!("\"{etag}\"")) {
                    h.insert("etag", hv);
                }
                (StatusCode::OK, h, data).into_response()
            }
            Err(code) => xml_response(
                StatusCode::NOT_FOUND,
                xml_error(code, "Object not found", path),
            ),
        },
        (Method::HEAD, Some(key)) => match state.engine.head_object(bucket, key).await {
            Ok((len, etag)) => {
                let mut h = HeaderMap::new();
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
