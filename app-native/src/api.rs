use crate::db::{
    self, BootstrapData, NewAttachment, NewPaper, PaperQuery, UpdateAttachment, UpdatePaper,
    UpdateSettings,
};
use crate::lan;
use crate::pdf_meta::extract_pdf_metadata;
use crate::storage;
use axum::{
    body::Body,
    extract::{ConnectInfo, DefaultBodyLimit, Multipart, Path as AxumPath, Query, Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    routing::{get, patch, post},
    Json, Router,
};
use futures_util::stream::Stream;
use rusqlite::Connection;
use rust_embed::RustEmbed;
use serde::Deserialize;
use serde_json::json;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt as _;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(RustEmbed)]
#[folder = "../dist"]
struct FrontendAssets;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    pub data_dir: PathBuf,
    pub events_tx: broadcast::Sender<String>,
    pub port: u16,
}

impl AppState {
    pub fn emit(&self, kind: &str) {
        let payload = json!({
            "type": kind,
            "ts": chrono::Utc::now().timestamp_millis()
        })
        .to_string();
        let _ = self.events_tx.send(payload);
    }
}

fn is_loopback_request(req: &Request) -> bool {
    req.extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip().is_loopback())
        .unwrap_or(false)
}

fn extract_pin_from_request(req: &Request) -> Option<String> {
    if let Some(v) = req.headers().get("x-lit-pin").and_then(|h| h.to_str().ok()) {
        if !v.trim().is_empty() {
            return Some(v.trim().to_string());
        }
    }
    if let Some(q) = req.uri().query() {
        for pair in q.split('&') {
            if let Some(val) = pair.strip_prefix("pin=") {
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    if let Some(cookie) = req.headers().get(header::COOKIE).and_then(|h| h.to_str().ok()) {
        for part in cookie.split(';') {
            let trimmed = part.trim();
            if let Some(val) = trimmed.strip_prefix("lit_pin=") {
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

async fn lan_guard(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let is_local = is_loopback_request(&req);

    if is_local || !path.starts_with("/api/") {
        return next.run(req).await;
    }

    if path == "/api/health" || path == "/api/auth/verify" {
        return next.run(req).await;
    }

    let (lan_enabled, pin_enabled, pin) = {
        let conn = state.db.lock().unwrap();
        match db::get_settings(&conn) {
            Ok(s) => (s.lan_enabled, s.lan_pin_enabled, s.lan_pin),
            Err(_) => (true, false, String::new()),
        }
    };

    if !lan_enabled {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "局域网访问已在电脑端关闭" })),
        )
            .into_response();
    }

    if pin_enabled && !pin.is_empty() {
        let supplied = extract_pin_from_request(&req).unwrap_or_default();
        if supplied != pin {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "需要访问密码", "pin_required": true })),
            )
                .into_response();
        }
    }

    next.run(req).await
}

fn api_err(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

fn require_local(req: &Request) -> Option<Response> {
    if is_loopback_request(req) {
        None
    } else {
        Some(api_err(StatusCode::FORBIDDEN, "此操作仅限电脑本地执行"))
    }
}

pub fn create_router(state: AppState) -> Router {
    let api_routes = Router::new()
        .route("/health", get(health))
        .route("/auth/verify", post(verify_pin))
        .route("/events", get(sse_events))
        .route("/bootstrap", get(bootstrap))
        .route("/papers", get(list_papers))
        .route("/papers/import", post(import_papers_multipart))
        .route("/papers/import-paths", post(import_papers_paths))
        .route(
            "/papers/:id",
            get(get_paper).patch(patch_paper).delete(delete_paper),
        )
        .route("/papers/:id/open", post(open_paper))
        .route("/papers/:id/reveal", post(reveal_paper))
        .route("/papers/:id/file", get(serve_paper_file))
        .route("/papers/:id/attachments", post(import_attachment_multipart))
        .route(
            "/papers/:id/attachments/import-paths",
            post(import_attachments_paths),
        )
        .route(
            "/attachments/:id",
            patch(patch_attachment).delete(delete_attachment),
        )
        .route("/attachments/:id/open", post(open_attachment))
        .route("/attachments/:id/reveal", post(reveal_attachment))
        .route("/attachments/:id/file", get(serve_attachment_file))
        .route("/categories", get(list_categories).post(create_category))
        .route(
            "/categories/:id",
            patch(patch_category).delete(delete_category),
        )
        .route("/settings", get(get_settings).patch(patch_settings))
        .route("/lan/info", get(get_lan_info));

    Router::new()
        .nest("/api", api_routes)
        .fallback(serve_frontend)
        .layer(middleware::from_fn_with_state(state.clone(), lan_guard))
        .layer(CorsLayer::permissive())
        .layer(DefaultBodyLimit::max(512 * 1024 * 1024))
        .with_state(state)
}

async fn health(State(state): State<AppState>) -> impl IntoResponse {
    let (pin_required, lan_enabled) = {
        let conn = state.db.lock().unwrap();
        match db::get_settings(&conn) {
            Ok(s) => (s.lan_pin_enabled && !s.lan_pin.is_empty(), s.lan_enabled),
            Err(_) => (false, true),
        }
    };
    Json(json!({
        "ok": true,
        "port": state.port,
        "pin_required": pin_required,
        "lan_enabled": lan_enabled
    }))
}

#[derive(Deserialize)]
struct VerifyPinBody {
    pin: String,
}

async fn verify_pin(State(state): State<AppState>, Json(body): Json<VerifyPinBody>) -> Response {
    let (pin_enabled, pin) = {
        let conn = state.db.lock().unwrap();
        match db::get_settings(&conn) {
            Ok(s) => (s.lan_pin_enabled, s.lan_pin),
            Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        }
    };

    if !pin_enabled || pin.is_empty() || body.pin.trim() == pin {
        let mut resp = Json(json!({ "ok": true })).into_response();
        let cookie_val = format!(
            "lit_pin={}; Path=/; Max-Age=2592000; SameSite=Lax",
            body.pin.trim()
        );
        if let Ok(hv) = HeaderValue::from_str(&cookie_val) {
            resp.headers_mut().append(header::SET_COOKIE, hv);
        }
        resp
    } else {
        api_err(StatusCode::UNAUTHORIZED, "访问密码不正确")
    }
}

async fn sse_events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = state.events_tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|res| match res {
        Ok(msg) => Some(Ok(Event::default().data(msg))),
        Err(_) => None,
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

async fn bootstrap(
    State(state): State<AppState>,
    Query(query): Query<PaperQuery>,
    req: Request,
) -> Response {
    let is_local = is_loopback_request(&req);
    let conn = state.db.lock().unwrap();
    let papers = match db::list_papers(&conn, &query) {
        Ok(p) => p,
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let categories = match db::list_categories(&conn) {
        Ok(c) => c,
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let stats = match db::get_stats(&conn) {
        Ok(s) => s,
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let mut settings = match db::get_settings(&conn) {
        Ok(s) => s,
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    if !is_local {
        settings.lan_pin = String::new();
    }
    Json(BootstrapData {
        papers,
        categories,
        stats,
        settings,
        is_local,
        lan_port: state.port,
        data_dir: if is_local {
            state.data_dir.to_string_lossy().to_string()
        } else {
            String::new()
        },
    })
    .into_response()
}

async fn list_papers(State(state): State<AppState>, Query(query): Query<PaperQuery>) -> Response {
    let conn = state.db.lock().unwrap();
    match db::list_papers(&conn, &query) {
        Ok(papers) => {
            let stats = db::get_stats(&conn).ok();
            let categories = db::list_categories(&conn).ok();
            Json(json!({ "papers": papers, "stats": stats, "categories": categories }))
                .into_response()
        }
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn get_paper(State(state): State<AppState>, AxumPath(id): AxumPath<String>) -> Response {
    let conn = state.db.lock().unwrap();
    match db::get_paper(&conn, &id) {
        Ok(Some(p)) => Json(p).into_response(),
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该文献"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct ImportPathsBody {
    paths: Vec<String>,
    category_id: Option<String>,
}

async fn import_papers_paths(
    State(state): State<AppState>,
    req: Request,
) -> Response {
    if let Some(resp) = require_local(&req) {
        return resp;
    }
    let body_bytes = match axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let body: ImportPathsBody = match serde_json::from_slice(&body_bytes) {
        Ok(b) => b,
        Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()),
    };

    let storage_mode = {
        let conn = state.db.lock().unwrap();
        db::get_settings(&conn)
            .map(|s| s.storage_mode)
            .unwrap_or_else(|_| "managed".to_string())
    };

    let mut created = Vec::new();
    let mut errors = Vec::new();

    for raw_path in body.paths {
        let src = PathBuf::from(raw_path.trim());
        if !src.exists() || !src.is_file() {
            errors.push(format!("文件不存在: {}", raw_path));
            continue;
        }
        let orig_name = src
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("paper.pdf")
            .to_string();

        let id = Uuid::new_v4().to_string();
        let meta = extract_pdf_metadata(&src);
        let (fallback_title, fallback_year) = storage::clean_filename_to_title_and_year(&orig_name);
        let title = meta.title.unwrap_or(fallback_title);
        let authors = meta.author.unwrap_or_default();
        let year = meta.year.or(fallback_year);

        let (stored_path, stored_name, file_size, final_mode) = if storage_mode == "managed" {
            match storage::copy_managed_paper(&state.data_dir, &id, &src) {
                Ok((rel, sname, sz)) => (rel, sname, sz, "managed".to_string()),
                Err(e) => {
                    errors.push(format!("复制失败 {}: {}", orig_name, e));
                    continue;
                }
            }
        } else {
            let sz = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
            (
                src.to_string_lossy().to_string(),
                orig_name.clone(),
                sz,
                "linked".to_string(),
            )
        };

        let np = NewPaper {
            id,
            title,
            authors,
            year,
            venue: String::new(),
            file_path: stored_path,
            storage_mode: final_mode,
            file_name: stored_name,
            file_size: file_size as i64,
            page_count: meta.page_count,
            category_id: body.category_id.clone().filter(|s| !s.is_empty()),
        };

        let res = {
            let conn = state.db.lock().unwrap();
            db::insert_paper(&conn, &np)
        };
        match res {
            Ok(p) => created.push(p),
            Err(e) => errors.push(format!("写入数据库失败 {}: {}", orig_name, e)),
        }
    }

    if !created.is_empty() {
        state.emit("papers_changed");
    }

    Json(json!({ "created": created, "errors": errors })).into_response()
}

async fn import_papers_multipart(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Response {
    let mut category_id: Option<String> = None;
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "category_id" {
            if let Ok(txt) = field.text().await {
                let t = txt.trim().to_string();
                if !t.is_empty() {
                    category_id = Some(t);
                }
            }
            continue;
        }
        let filename = field
            .file_name()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "paper.pdf".to_string());
        match field.bytes().await {
            Ok(bytes) if !bytes.is_empty() => files.push((filename, bytes.to_vec())),
            _ => {}
        }
    }

    if files.is_empty() {
        return api_err(StatusCode::BAD_REQUEST, "未收到任何文件");
    }

    let mut created = Vec::new();
    let mut errors = Vec::new();

    for (orig_name, bytes) in files {
        let id = Uuid::new_v4().to_string();
        let (rel, stored_name, size, abs_path) =
            match storage::save_managed_paper_bytes(&state.data_dir, &id, &orig_name, &bytes) {
                Ok(v) => v,
                Err(e) => {
                    errors.push(format!("保存失败 {}: {}", orig_name, e));
                    continue;
                }
            };

        let meta = extract_pdf_metadata(&abs_path);
        let (fallback_title, fallback_year) = storage::clean_filename_to_title_and_year(&orig_name);
        let np = NewPaper {
            id,
            title: meta.title.unwrap_or(fallback_title),
            authors: meta.author.unwrap_or_default(),
            year: meta.year.or(fallback_year),
            venue: String::new(),
            file_path: rel,
            storage_mode: "managed".to_string(),
            file_name: stored_name,
            file_size: size as i64,
            page_count: meta.page_count,
            category_id: category_id.clone(),
        };

        let res = {
            let conn = state.db.lock().unwrap();
            db::insert_paper(&conn, &np)
        };
        match res {
            Ok(p) => created.push(p),
            Err(e) => errors.push(format!("写入数据库失败 {}: {}", orig_name, e)),
        }
    }

    if !created.is_empty() {
        state.emit("papers_changed");
    }

    Json(json!({ "created": created, "errors": errors })).into_response()
}

async fn patch_paper(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(upd): Json<UpdatePaper>,
) -> Response {
    let res = {
        let conn = state.db.lock().unwrap();
        db::update_paper(&conn, &id, &upd)
    };
    match res {
        Ok(Some(p)) => {
            state.emit("papers_changed");
            Json(p).into_response()
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该文献"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn delete_paper(State(state): State<AppState>, AxumPath(id): AxumPath<String>) -> Response {
    let res = {
        let conn = state.db.lock().unwrap();
        db::delete_paper(&conn, &id)
    };
    match res {
        Ok(Some(paper)) => {
            storage::remove_paper_dir(&state.data_dir, &paper.id);
            state.emit("papers_changed");
            Json(json!({ "ok": true, "id": paper.id })).into_response()
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该文献"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

fn open_with_system(path: &PathBuf) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("文件不存在或已被移动: {}", path.display()));
    }
    open::that(path).map_err(|e| format!("无法打开文件: {}", e))
}

fn reveal_in_explorer(path: &PathBuf) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("文件不存在或已被移动: {}", path.display()));
    }
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("打开文件夹失败: {}", e))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        if let Some(parent) = path.parent() {
            open::that(parent).map_err(|e| format!("打开文件夹失败: {}", e))?;
        }
        Ok(())
    }
}

async fn open_paper(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    req: Request,
) -> Response {
    if let Some(resp) = require_local(&req) {
        return resp;
    }
    let paper = {
        let conn = state.db.lock().unwrap();
        db::get_paper(&conn, &id)
    };
    match paper {
        Ok(Some(p)) => {
            let abs = storage::resolve_abs_path(&state.data_dir, &p.file_path, &p.storage_mode);
            match open_with_system(&abs) {
                Ok(()) => Json(json!({ "ok": true })).into_response(),
                Err(e) => api_err(StatusCode::NOT_FOUND, e),
            }
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该文献"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn reveal_paper(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    req: Request,
) -> Response {
    if let Some(resp) = require_local(&req) {
        return resp;
    }
    let paper = {
        let conn = state.db.lock().unwrap();
        db::get_paper(&conn, &id)
    };
    match paper {
        Ok(Some(p)) => {
            let abs = storage::resolve_abs_path(&state.data_dir, &p.file_path, &p.storage_mode);
            match reveal_in_explorer(&abs) {
                Ok(()) => Json(json!({ "ok": true })).into_response(),
                Err(e) => api_err(StatusCode::NOT_FOUND, e),
            }
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该文献"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct FileServeQuery {
    download: Option<String>,
}

async fn serve_disk_file(abs: PathBuf, download_name: &str, force_download: bool) -> Response {
    if !abs.exists() || !abs.is_file() {
        return api_err(StatusCode::NOT_FOUND, "文件不存在或已被移动");
    }
    let bytes = match tokio::fs::read(&abs).await {
        Ok(b) => b,
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let mime = mime_guess::from_path(&abs)
        .first_or_octet_stream()
        .to_string();
    let disposition = if force_download { "attachment" } else { "inline" };
    let encoded = urlencoding::encode(download_name);
    let cd = format!("{}; filename*=UTF-8''{}", disposition, encoded);

    let mut resp = Response::new(Body::from(bytes));
    if let Ok(ct) = HeaderValue::from_str(&mime) {
        resp.headers_mut().insert(header::CONTENT_TYPE, ct);
    }
    if let Ok(cd_val) = HeaderValue::from_str(&cd) {
        resp.headers_mut()
            .insert(header::CONTENT_DISPOSITION, cd_val);
    }
    resp
}

async fn serve_paper_file(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<FileServeQuery>,
) -> Response {
    let paper = {
        let conn = state.db.lock().unwrap();
        db::get_paper(&conn, &id)
    };
    match paper {
        Ok(Some(p)) => {
            let abs = storage::resolve_abs_path(&state.data_dir, &p.file_path, &p.storage_mode);
            let force_dl = q.download.as_deref() == Some("1");
            serve_disk_file(abs, &p.file_name, force_dl).await
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该文献"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn import_attachment_multipart(
    State(state): State<AppState>,
    AxumPath(paper_id): AxumPath<String>,
    mut multipart: Multipart,
) -> Response {
    let exists = {
        let conn = state.db.lock().unwrap();
        db::get_paper(&conn, &paper_id).ok().flatten().is_some()
    };
    if !exists {
        return api_err(StatusCode::NOT_FOUND, "未找到对应文献");
    }

    let mut kind_override: Option<String> = None;
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "kind" {
            if let Ok(txt) = field.text().await {
                let t = txt.trim().to_string();
                if !t.is_empty() && t != "auto" {
                    kind_override = Some(t);
                }
            }
            continue;
        }
        let filename = field
            .file_name()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "attachment".to_string());
        match field.bytes().await {
            Ok(bytes) if !bytes.is_empty() => files.push((filename, bytes.to_vec())),
            _ => {}
        }
    }

    if files.is_empty() {
        return api_err(StatusCode::BAD_REQUEST, "未收到附件文件");
    }

    let mut created = Vec::new();
    let mut errors = Vec::new();

    for (orig_name, bytes) in files {
        let id = Uuid::new_v4().to_string();
        let (rel, display_name, size) =
            match storage::save_managed_attachment_bytes(&state.data_dir, &paper_id, &orig_name, &bytes)
            {
                Ok(v) => v,
                Err(e) => {
                    errors.push(format!("保存附件失败 {}: {}", orig_name, e));
                    continue;
                }
            };
        let kind = kind_override
            .clone()
            .unwrap_or_else(|| storage::guess_attachment_kind(&display_name).to_string());

        let na = NewAttachment {
            id,
            paper_id: paper_id.clone(),
            name: display_name,
            kind,
            file_path: rel,
            storage_mode: "managed".to_string(),
            file_size: size as i64,
        };
        let res = {
            let conn = state.db.lock().unwrap();
            db::insert_attachment(&conn, &na)
        };
        match res {
            Ok(a) => created.push(a),
            Err(e) => errors.push(format!("写入附件失败 {}: {}", orig_name, e)),
        }
    }

    if !created.is_empty() {
        state.emit("papers_changed");
    }

    Json(json!({ "created": created, "errors": errors })).into_response()
}

#[derive(Deserialize)]
struct ImportAttachmentsPathsBody {
    paths: Vec<String>,
    kind: Option<String>,
}

async fn import_attachments_paths(
    State(state): State<AppState>,
    AxumPath(paper_id): AxumPath<String>,
    req: Request,
) -> Response {
    if let Some(resp) = require_local(&req) {
        return resp;
    }
    let body_bytes = match axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let body: ImportAttachmentsPathsBody = match serde_json::from_slice(&body_bytes) {
        Ok(b) => b,
        Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()),
    };

    let (exists, storage_mode) = {
        let conn = state.db.lock().unwrap();
        let ex = db::get_paper(&conn, &paper_id).ok().flatten().is_some();
        let sm = db::get_settings(&conn)
            .map(|s| s.storage_mode)
            .unwrap_or_else(|_| "managed".to_string());
        (ex, sm)
    };
    if !exists {
        return api_err(StatusCode::NOT_FOUND, "未找到对应文献");
    }

    let kind_override = body
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "auto")
        .map(|s| s.to_string());

    let mut created = Vec::new();
    let mut errors = Vec::new();

    for raw_path in body.paths {
        let src = PathBuf::from(raw_path.trim());
        if !src.exists() || !src.is_file() {
            errors.push(format!("文件不存在: {}", raw_path));
            continue;
        }
        let orig_name = src
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("attachment")
            .to_string();
        let id = Uuid::new_v4().to_string();

        let (stored_path, display_name, file_size, final_mode) = if storage_mode == "managed" {
            match storage::copy_managed_attachment(&state.data_dir, &paper_id, &src) {
                Ok((rel, dname, sz)) => (rel, dname, sz, "managed".to_string()),
                Err(e) => {
                    errors.push(format!("复制附件失败 {}: {}", orig_name, e));
                    continue;
                }
            }
        } else {
            let sz = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
            (
                src.to_string_lossy().to_string(),
                orig_name.clone(),
                sz,
                "linked".to_string(),
            )
        };

        let kind = kind_override
            .clone()
            .unwrap_or_else(|| storage::guess_attachment_kind(&display_name).to_string());

        let na = NewAttachment {
            id,
            paper_id: paper_id.clone(),
            name: display_name,
            kind,
            file_path: stored_path,
            storage_mode: final_mode,
            file_size: file_size as i64,
        };
        let res = {
            let conn = state.db.lock().unwrap();
            db::insert_attachment(&conn, &na)
        };
        match res {
            Ok(a) => created.push(a),
            Err(e) => errors.push(format!("写入附件失败 {}: {}", orig_name, e)),
        }
    }

    if !created.is_empty() {
        state.emit("papers_changed");
    }

    Json(json!({ "created": created, "errors": errors })).into_response()
}

async fn patch_attachment(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(upd): Json<UpdateAttachment>,
) -> Response {
    let res = {
        let conn = state.db.lock().unwrap();
        db::update_attachment(&conn, &id, &upd)
    };
    match res {
        Ok(Some(a)) => {
            state.emit("papers_changed");
            Json(a).into_response()
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该附件"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn delete_attachment(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    let res = {
        let conn = state.db.lock().unwrap();
        db::delete_attachment(&conn, &id)
    };
    match res {
        Ok(Some(att)) => {
            storage::remove_managed_file(&state.data_dir, &att.file_path, &att.storage_mode);
            state.emit("papers_changed");
            Json(json!({ "ok": true, "id": att.id })).into_response()
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该附件"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn open_attachment(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    req: Request,
) -> Response {
    if let Some(resp) = require_local(&req) {
        return resp;
    }
    let att = {
        let conn = state.db.lock().unwrap();
        db::get_attachment(&conn, &id)
    };
    match att {
        Ok(Some(a)) => {
            let abs = storage::resolve_abs_path(&state.data_dir, &a.file_path, &a.storage_mode);
            match open_with_system(&abs) {
                Ok(()) => Json(json!({ "ok": true })).into_response(),
                Err(e) => api_err(StatusCode::NOT_FOUND, e),
            }
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该附件"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn reveal_attachment(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    req: Request,
) -> Response {
    if let Some(resp) = require_local(&req) {
        return resp;
    }
    let att = {
        let conn = state.db.lock().unwrap();
        db::get_attachment(&conn, &id)
    };
    match att {
        Ok(Some(a)) => {
            let abs = storage::resolve_abs_path(&state.data_dir, &a.file_path, &a.storage_mode);
            match reveal_in_explorer(&abs) {
                Ok(()) => Json(json!({ "ok": true })).into_response(),
                Err(e) => api_err(StatusCode::NOT_FOUND, e),
            }
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该附件"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn serve_attachment_file(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<FileServeQuery>,
) -> Response {
    let att = {
        let conn = state.db.lock().unwrap();
        db::get_attachment(&conn, &id)
    };
    match att {
        Ok(Some(a)) => {
            let abs = storage::resolve_abs_path(&state.data_dir, &a.file_path, &a.storage_mode);
            let force_dl = q.download.as_deref() == Some("1");
            serve_disk_file(abs, &a.name, force_dl).await
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该附件"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn list_categories(State(state): State<AppState>) -> Response {
    let conn = state.db.lock().unwrap();
    match db::list_categories(&conn) {
        Ok(c) => Json(c).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct CategoryBody {
    name: Option<String>,
    color: Option<String>,
}

async fn create_category(State(state): State<AppState>, Json(body): Json<CategoryBody>) -> Response {
    let name = body.name.unwrap_or_default().trim().to_string();
    if name.is_empty() {
        return api_err(StatusCode::BAD_REQUEST, "分类名称不能为空");
    }
    let res = {
        let conn = state.db.lock().unwrap();
        db::create_category(&conn, &name, body.color.as_deref())
    };
    match res {
        Ok(cat) => {
            state.emit("categories_changed");
            Json(cat).into_response()
        }
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn patch_category(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<CategoryBody>,
) -> Response {
    let res = {
        let conn = state.db.lock().unwrap();
        db::update_category(&conn, &id, body.name.as_deref(), body.color.as_deref())
    };
    match res {
        Ok(Some(cat)) => {
            state.emit("categories_changed");
            Json(cat).into_response()
        }
        Ok(None) => api_err(StatusCode::NOT_FOUND, "未找到该分类"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn delete_category(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    let res = {
        let conn = state.db.lock().unwrap();
        db::delete_category(&conn, &id)
    };
    match res {
        Ok(true) => {
            state.emit("categories_changed");
            state.emit("papers_changed");
            Json(json!({ "ok": true })).into_response()
        }
        Ok(false) => api_err(StatusCode::NOT_FOUND, "未找到该分类"),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn get_settings(State(state): State<AppState>, req: Request) -> Response {
    let is_local = is_loopback_request(&req);
    let conn = state.db.lock().unwrap();
    match db::get_settings(&conn) {
        Ok(mut s) => {
            if !is_local {
                s.lan_pin = String::new();
            }
            Json(s).into_response()
        }
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn patch_settings(
    State(state): State<AppState>,
    req: Request,
) -> Response {
    let is_local = is_loopback_request(&req);
    let body_bytes = match axum::body::to_bytes(req.into_body(), 1024 * 1024).await {
        Ok(b) => b,
        Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let mut upd: UpdateSettings = match serde_json::from_slice(&body_bytes) {
        Ok(u) => u,
        Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()),
    };

    // Remote devices can only switch theme
    if !is_local {
        upd.storage_mode = None;
        upd.lan_enabled = None;
        upd.lan_pin_enabled = None;
        upd.lan_pin = None;
        upd.preferred_ip = None;
    }

    let res = {
        let conn = state.db.lock().unwrap();
        db::update_settings(&conn, &upd)
    };
    match res {
        Ok(mut s) => {
            if !is_local {
                s.lan_pin = String::new();
            }
            state.emit("settings_changed");
            Json(s).into_response()
        }
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn get_lan_info(State(state): State<AppState>, req: Request) -> Response {
    if let Some(resp) = require_local(&req) {
        return resp;
    }
    let settings = {
        let conn = state.db.lock().unwrap();
        db::get_settings(&conn)
    };
    match settings {
        Ok(s) => {
            let info = lan::build_lan_info(
                s.lan_enabled,
                state.port,
                &s.preferred_ip,
                s.lan_pin_enabled,
                &s.lan_pin,
            );
            Json(info).into_response()
        }
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn serve_frontend(req: Request) -> Response {
    let raw_path = req.uri().path().trim_start_matches('/');
    if raw_path.starts_with("api/") {
        return api_err(StatusCode::NOT_FOUND, "API 不存在");
    }

    let path = if raw_path.is_empty() {
        "index.html"
    } else {
        raw_path
    };

    let asset = FrontendAssets::get(path).or_else(|| FrontendAssets::get("index.html"));
    let Some(content) = asset else {
        return (
            StatusCode::NOT_FOUND,
            "Frontend dist not embedded. Please run pnpm build first.",
        )
            .into_response();
    };

    let actual_path = if FrontendAssets::get(path).is_some() {
        path
    } else {
        "index.html"
    };
    let mime = if actual_path.ends_with(".webmanifest") {
        "application/manifest+json".to_string()
    } else {
        mime_guess::from_path(actual_path)
            .first_or_octet_stream()
            .to_string()
    };

    let mut resp = Response::new(Body::from(content.data.into_owned()));
    if let Ok(ct) = HeaderValue::from_str(&mime) {
        resp.headers_mut().insert(header::CONTENT_TYPE, ct);
    }
    resp
}
