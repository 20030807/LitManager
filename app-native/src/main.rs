#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod db;
mod lan;
mod pdf_meta;
mod storage;
mod ui;

use api::{create_router, AppState};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio::sync::broadcast;

fn find_and_bind(start_port: u16) -> (u16, std::net::TcpListener) {
    for port in start_port..=(start_port + 20) {
        if let Ok(listener) = std::net::TcpListener::bind(("0.0.0.0", port)) {
            let _ = listener.set_nonblocking(true);
            return (port, listener);
        }
    }
    let listener = std::net::TcpListener::bind(("0.0.0.0", 0)).expect("Failed to bind any port");
    let _ = listener.set_nonblocking(true);
    let port = listener.local_addr().unwrap().port();
    (port, listener)
}

fn load_viewport_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../../assets/icon-192.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let data_dir = storage::resolve_data_dir();
    let conn = db::init_db(&data_dir).expect("Failed to initialize SQLite database");
    let preferred_port = db::get_settings(&conn)
        .map(|s| s.lan_port)
        .unwrap_or(17890);

    let (port, std_listener) = find_and_bind(preferred_port);
    let (events_tx, _) = broadcast::channel::<String>(64);

    let app_state = AppState {
        db: Arc::new(Mutex::new(conn)),
        data_dir,
        events_tx: events_tx.clone(),
        port,
    };

    // Single-threaded Tokio runtime hosts both the LAN Axum HTTP/SSE server and the egui sync bridge
    let dirty = Arc::new(AtomicBool::new(false));
    let dirty_bg = dirty.clone();
    let mut rx = events_tx.subscribe();
    let ctx_slot: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
    let ctx_slot_bg = ctx_slot.clone();
    let server_state = app_state.clone();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to build Tokio runtime");
        rt.block_on(async move {
            tokio::spawn(async move {
                while rx.recv().await.is_ok() {
                    dirty_bg.store(true, Ordering::SeqCst);
                    if let Some(ref c) = *ctx_slot_bg.lock().unwrap() {
                        c.request_repaint();
                    }
                }
            });
            let listener = TcpListener::from_std(std_listener)
                .expect("Failed to convert std TcpListener to tokio");
            let router = create_router(server_state);
            let _ = axum::serve(
                listener,
                router.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
        });
    });

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("LitManager · 文献阅读管理")
        .with_inner_size([1340.0, 840.0])
        .with_min_inner_size([960.0, 640.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_drag_and_drop(true);
    if let Some(icon) = load_viewport_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "LitManager",
        options,
        Box::new(move |cc| {
            *ctx_slot.lock().unwrap() = Some(cc.egui_ctx.clone());
            Ok(Box::new(ui::LitManagerApp::new(cc, app_state, dirty)))
        }),
    )
}
