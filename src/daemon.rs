use std::{
    env, fs,
    path::PathBuf,
    sync::Arc,
    thread,
};

use tiny_http::{Header, Response, Server, StatusCode};
use uuid::Uuid;

use crate::{
    clipboard::{read_clipboard_image, write_clipboard_text},
    errors::AgClipError,
};

pub const DEFAULT_PORT: u16 = 18339;

pub fn token_path() -> PathBuf {
    let home = env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".cache").join("agclip").join("session.token")
}

pub fn get_or_create_token() -> Result<String, AgClipError> {
    let path = token_path();
    if path.exists() {
        if let Ok(content) = fs::read_to_string(&path) {
            let token = content.trim();
            if !token.is_empty() {
                return Ok(token.to_string());
            }
        }
    }

    let token = Uuid::new_v4().to_string();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| AgClipError::ConfigIo {
            path: path.clone(),
            source,
        })?;
    }
    fs::write(&path, &token).map_err(|source| AgClipError::ConfigIo {
        path: path.clone(),
        source,
    })?;
    Ok(token)
}

pub fn run_server(port: u16) -> Result<(), AgClipError> {
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr).map_err(|e| AgClipError::HttpError(e.to_string()))?;
    println!("agclip daemon listening on http://{addr}");

    let expected_token = Arc::new(get_or_create_token()?);

    for mut request in server.incoming_requests() {
        let expected_token = Arc::clone(&expected_token);
        thread::spawn(move || {
            let url = request.url().to_string();
            let method = request.method().as_str().to_string();

            // Validate token header if present
            let auth_header = request
                .headers()
                .iter()
                .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case("authorization"))
                .map(|h| h.value.as_str().to_string());

            let is_authorized = if let Some(ref auth) = auth_header {
                auth.strip_prefix("Bearer ").map(|t| t == *expected_token).unwrap_or(false)
            } else {
                // Allow local loopback probe without auth
                url == "/health"
            };

            if !is_authorized && url != "/health" {
                let _ = request.respond(Response::empty(StatusCode(401)));
                return;
            }

            match (method.as_str(), url.as_str()) {
                ("GET", "/health") => {
                    let _ = request.respond(Response::from_string("OK").with_status_code(200));
                }
                ("GET", "/clipboard/type") => {
                    match read_clipboard_image() {
                        Ok(img) => {
                            let json = format!(
                                "{{\"type\":\"image\",\"format\":\"png\",\"size\":{}}}",
                                img.size_bytes
                            );
                            let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
                            let _ = request.respond(Response::from_string(json).with_header(header));
                        }
                        Err(_) => {
                            let json = "{\"type\":\"text\"}";
                            let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
                            let _ = request.respond(Response::from_string(json).with_header(header));
                        }
                    }
                }
                ("GET", "/clipboard/image") => {
                    match read_clipboard_image() {
                        Ok(img) => {
                            if let Ok(bytes) = fs::read(img.file.path()) {
                                if !bytes.is_empty() {
                                    let header = Header::from_bytes(&b"Content-Type"[..], &b"image/png"[..]).unwrap();
                                    let _ = request.respond(Response::from_data(bytes).with_header(header));
                                    return;
                                }
                            }
                            let _ = request.respond(Response::empty(StatusCode(204)));
                        }
                        Err(_) => {
                            let _ = request.respond(Response::empty(StatusCode(204)));
                        }
                    }
                }
                ("POST", "/clipboard/text") => {
                    let mut body = String::new();
                    if request.as_reader().read_to_string(&mut body).is_ok() {
                        let _ = write_clipboard_text(&body);
                        let _ = request.respond(Response::empty(StatusCode(200)));
                    } else {
                        let _ = request.respond(Response::empty(StatusCode(400)));
                    }
                }
                _ => {
                    let _ = request.respond(Response::empty(StatusCode(404)));
                }
            }
        });
    }

    Ok(())
}
