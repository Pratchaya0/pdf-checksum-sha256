use actix_multipart::Multipart;
use actix_web::{web, App, HttpResponse, HttpServer, middleware};
use futures_util::StreamExt;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

#[derive(Deserialize)]
struct ChecksumQuery {
    encoding: Option<String>,
    hmac_key: Option<String>,
}

#[derive(Serialize)]
struct ChecksumResponse {
    hash: String,
    filename: String,
    size: u64,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

async fn index() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(include_str!("../static/index.html"))
}

async fn favicon() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("image/svg+xml")
        .body(include_str!("../static/favicon.svg"))
}

async fn compute_checksum(
    mut payload: Multipart,
    query: web::Query<ChecksumQuery>,
) -> HttpResponse {
    let encoding = query.encoding.as_deref().unwrap_or("hex-lower");

    let mut filename = String::from("unknown");
    let mut size: u64 = 0;
    let mut hash_result: Option<Vec<u8>> = None;

    while let Some(item) = payload.next().await {
        let mut field = match item {
            Ok(f) => f,
            Err(e) => {
                return HttpResponse::BadRequest().json(ErrorResponse {
                    error: format!("Multipart error: {e}"),
                });
            }
        };

        if field.name() != Some("file") {
            continue;
        }

        if let Some(cd) = field.content_disposition() {
            if let Some(name) = cd.get_filename() {
                filename = name.to_string();
            }
        }

        if let Some(ref hmac_key) = query.hmac_key {
            if !hmac_key.is_empty() {
                let mut mac =
                    HmacSha256::new_from_slice(hmac_key.as_bytes()).expect("HMAC key error");
                while let Some(chunk) = field.next().await {
                    match chunk {
                        Ok(data) => {
                            size += data.len() as u64;
                            mac.update(&data);
                        }
                        Err(e) => {
                            return HttpResponse::BadRequest().json(ErrorResponse {
                                error: format!("Read error: {e}"),
                            });
                        }
                    }
                }
                hash_result = Some(mac.finalize().into_bytes().to_vec());
            } else {
                let mut hasher = Sha256::new();
                while let Some(chunk) = field.next().await {
                    match chunk {
                        Ok(data) => {
                            size += data.len() as u64;
                            hasher.update(&data);
                        }
                        Err(e) => {
                            return HttpResponse::BadRequest().json(ErrorResponse {
                                error: format!("Read error: {e}"),
                            });
                        }
                    }
                }
                hash_result = Some(hasher.finalize().to_vec());
            }
        } else {
            let mut hasher = Sha256::new();
            while let Some(chunk) = field.next().await {
                match chunk {
                    Ok(data) => {
                        size += data.len() as u64;
                        hasher.update(&data);
                    }
                    Err(e) => {
                        return HttpResponse::BadRequest().json(ErrorResponse {
                            error: format!("Read error: {e}"),
                        });
                    }
                }
            }
            hash_result = Some(hasher.finalize().to_vec());
        }

        break;
    }

    match hash_result {
        Some(bytes) => {
            let hash = match encoding {
                "hex-upper" => hex::encode_upper(&bytes),
                "base64" => base64::Engine::encode(
                    &base64::engine::general_purpose::STANDARD,
                    &bytes,
                ),
                _ => hex::encode(&bytes),
            };

            HttpResponse::Ok().json(ChecksumResponse {
                hash,
                filename,
                size,
            })
        }
        None => HttpResponse::BadRequest().json(ErrorResponse {
            error: "No file provided".to_string(),
        }),
    }
}

async fn health() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let bind = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let max_size: usize = std::env::var("MAX_UPLOAD_MB")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(512);

    eprintln!("SHA256 Checksum server listening on {bind}  (max upload {max_size} MiB)");

    HttpServer::new(move || {
        let payload_cfg = web::PayloadConfig::new(max_size * 1024 * 1024);
        let multipart_cfg = actix_multipart::form::MultipartFormConfig::default()
            .total_limit(max_size * 1024 * 1024);

        App::new()
            .wrap(middleware::Compress::default())
            .app_data(payload_cfg)
            .app_data(multipart_cfg)
            .route("/", web::get().to(index))
            .route("/favicon.svg", web::get().to(favicon))
            .route("/api/checksum", web::post().to(compute_checksum))
            .route("/api/health", web::get().to(health))
    })
    .bind(&bind)?
    .run()
    .await
}
