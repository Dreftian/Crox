//! Servidor backend local `crox_desktop` (equivalente limpio en Rust puro al host-server
//! `wand_desktop`, `service-ports.json`, sondas de `WandAuxiliaryService` y collector OTLP
//! `127.0.0.1:4318/v1/*` descubiertos en Wand 12.82.0 mediante REA).
//!
//! - Se enlaza **solo a `127.0.0.1:0`** (loopback local, nunca expuesto a Internet/LAN).
//! - Publica `%APPDATA%\\Crox\\service-ports.json` con el mismo esquema de descubrimiento que Wand.
//! - No guarda tokens ni contraseñas, no llama servidores externos y limpia su entrada al cerrar.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use crox_process::HardwareProbe;
use serde_json::{json, Value};

pub const SERVICE_NAME: &str = "crox_desktop";

pub const API_ROUTES: &[(&str, &str, &str)] = &[
    ("GET", "/v3/ping", "Salud del daemon local, versión, PID, puerto y uptime"),
    ("GET", "/api/health", "Alias de /v3/ping"),
    ("GET", "/api/routes", "Catálogo autodescriptivo de rutas REST locales"),
    ("GET", "/v3/system/probe", "Sonda de hardware, RAM, CPU, uptime y antivirus"),
    ("GET", "/api/hardware", "Alias de /v3/system/probe"),
    ("GET", "/v3/account", "Resumen del perfil local (sin secretos ni correo)"),
    ("GET", "/v3/account/followed_games", "Juegos seguidos localmente"),
    ("GET", "/v3/games", "Biblioteca instalada (Steam/Epic/custom) con estado en vivo"),
    ("GET", "/v3/analytics/library_snapshot", "Instantánea agregada de la biblioteca"),
    ("GET", "/v3/games/:id/trainer", "Metadatos y estado en vivo de los mods de un juego"),
    ("GET", "/v3/game-sessions", "Historial local de sesiones"),
    ("GET", "/v3/analytics/game_sessions/user_stats", "Estadísticas agregadas de sesiones"),
    ("GET", "/v3/user/videos", "Clips/highlights registrados en local"),
    ("GET", "/v3/boost", "Saldo local de Boosts, racha y cola Pulse"),
    ("GET", "/v3/game_maps", "Juegos con soporte de mapa y conteos"),
    ("GET", "/v3/features", "Flags honestos de capacidades reales de esta compilación"),
    ("GET", "/v3/notification-feed", "Últimas notificaciones locales de la sesión"),
    ("GET", "/v3/runtime/status", "Estado actual del motor de memoria/hooks nativo"),
    ("POST", "/v1/traces", "Collector OTLP local (trazas en memoria, sin red externa)"),
    ("POST", "/v1/metrics", "Collector OTLP local (métricas en memoria, sin red externa)"),
    ("POST", "/v1/logs", "Collector OTLP local (logs en memoria, sin red externa)"),
];

#[derive(Debug, Clone, Default)]
pub struct OtlpStats {
    pub traces_received: u64,
    pub metrics_received: u64,
    pub logs_received: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Default)]
pub struct BackendSnapshot {
    pub version: String,
    pub account_name: String,
    pub language: String,
    pub theme: String,
    pub pro_demo_active: bool,
    pub pro_plan: String,
    pub boost_balance: u32,
    pub pulse_streak_days: u32,
    pub pulse_voted_ids: Vec<String>,
    pub hardware: HardwareProbe,
    pub runtime_json: Value,
    pub games_json: Vec<Value>,
    pub trainers_by_id: Vec<(String, Value)>,
    pub sessions_json: Vec<Value>,
    pub total_session_secs: u64,
    pub clips_json: Vec<Value>,
    pub queue_json: Vec<Value>,
    pub maps_json: Vec<Value>,
    pub notifications: Vec<String>,
}

pub struct LocalBackend {
    pub port: u16,
    pub pid: u32,
    #[allow(dead_code)]
    pub started_unix: u64,
    pub registry_path: Option<PathBuf>,
    stop: Arc<AtomicBool>,
    snapshot: Arc<Mutex<BackendSnapshot>>,
    otlp_traces: Arc<AtomicU64>,
    otlp_metrics: Arc<AtomicU64>,
    otlp_logs: Arc<AtomicU64>,
    otlp_bytes: Arc<AtomicU64>,
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn default_registry_path() -> Option<PathBuf> {
    crox_core::storage::state_path().parent().map(|d| d.join("service-ports.json"))
}

fn publish_registry(path: &Path, pid: u32, port: u16, started: u64) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let entry = json!([{"pid": pid, "service": SERVICE_NAME, "port": port, "target": SERVICE_NAME, "started": started}]);
    if let Ok(bytes) = serde_json::to_vec(&entry) {
        let _ = std::fs::write(path, bytes);
    }
}

fn clear_registry(path: &Path, pid: u32) {
    let Ok(raw) = std::fs::read_to_string(path) else { return; };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&raw) else { return; };
    let kept: Vec<Value> = items
        .into_iter()
        .filter(|v| v.get("pid").and_then(Value::as_u64) != Some(pid as u64))
        .collect();
    if kept.is_empty() {
        let _ = std::fs::remove_file(path);
    } else if let Ok(bytes) = serde_json::to_vec(&Value::Array(kept)) {
        let _ = std::fs::write(path, bytes);
    }
}

impl LocalBackend {
    pub fn start(initial: BackendSnapshot) -> Result<Self, String> {
        Self::start_with_registry(initial, default_registry_path())
    }

    pub fn start_with_registry(initial: BackendSnapshot, registry_path: Option<PathBuf>) -> Result<Self, String> {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .map_err(|e| format!("No se pudo iniciar el backend local: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let _ = listener.set_nonblocking(true);
        let pid = std::process::id();
        let started_unix = now_unix();
        if let Some(ref p) = registry_path {
            publish_registry(p, pid, port, started_unix);
        }

        let stop = Arc::new(AtomicBool::new(false));
        let snapshot = Arc::new(Mutex::new(initial));
        let otlp_traces = Arc::new(AtomicU64::new(0));
        let otlp_metrics = Arc::new(AtomicU64::new(0));
        let otlp_logs = Arc::new(AtomicU64::new(0));
        let otlp_bytes = Arc::new(AtomicU64::new(0));

        let (stop_bg, snap_bg) = (stop.clone(), snapshot.clone());
        let (t_bg, m_bg, l_bg, b_bg) = (otlp_traces.clone(), otlp_metrics.clone(), otlp_logs.clone(), otlp_bytes.clone());
        thread::spawn(move || {
            while !stop_bg.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                        let (s, tr, me, lo, by) = (snap_bg.clone(), t_bg.clone(), m_bg.clone(), l_bg.clone(), b_bg.clone());
                        thread::spawn(move || handle(stream, pid, port, started_unix, s, tr, me, lo, by));
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(std::time::Duration::from_millis(45));
                    }
                    Err(_) => thread::sleep(std::time::Duration::from_millis(120)),
                }
            }
        });

        Ok(Self { port, pid, started_unix, registry_path, stop, snapshot, otlp_traces, otlp_metrics, otlp_logs, otlp_bytes })
    }

    pub fn update(&self, snap: BackendSnapshot) {
        if let Ok(mut g) = self.snapshot.lock() {
            *g = snap;
        }
    }

    pub fn otlp_stats(&self) -> OtlpStats {
        OtlpStats {
            traces_received: self.otlp_traces.load(Ordering::Relaxed),
            metrics_received: self.otlp_metrics.load(Ordering::Relaxed),
            logs_received: self.otlp_logs.load(Ordering::Relaxed),
            total_bytes: self.otlp_bytes.load(Ordering::Relaxed),
        }
    }
}

impl Drop for LocalBackend {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(ref p) = self.registry_path {
            clear_registry(p, self.pid);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle(
    mut stream: TcpStream,
    pid: u32,
    port: u16,
    started_unix: u64,
    snap: Arc<Mutex<BackendSnapshot>>,
    otlp_traces: Arc<AtomicU64>,
    otlp_metrics: Arc<AtomicU64>,
    otlp_logs: Arc<AtomicU64>,
    otlp_bytes: Arc<AtomicU64>,
) {
    let mut buf = vec![0u8; 65_536];
    let Ok(n) = stream.read(&mut buf) else { return; };
    if n == 0 { return; }
    let raw = String::from_utf8_lossy(&buf[..n]);
    let first = raw.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path = parts.next().unwrap_or("/");
    let route = path.split_once('?').map(|(r, _)| r).unwrap_or(path);
    let body_bytes = raw.split_once("\r\n\r\n").map(|(_, b)| b.len() as u64).unwrap_or(0);

    if method == "POST" && matches!(route, "/v1/traces" | "/v1/metrics" | "/v1/logs") {
        otlp_bytes.fetch_add(body_bytes, Ordering::Relaxed);
        let kind = match route {
            "/v1/traces" => { otlp_traces.fetch_add(1, Ordering::Relaxed); "traces" }
            "/v1/metrics" => { otlp_metrics.fetch_add(1, Ordering::Relaxed); "metrics" }
            _ => { otlp_logs.fetch_add(1, Ordering::Relaxed); "logs" }
        };
        let resp = json!({ "ok": true, "sink": kind, "forwarded_externally": false, "bytes": body_bytes });
        send_json(&mut stream, "200 OK", &resp);
        return;
    }

    let s = snap.lock().map(|g| g.clone()).unwrap_or_default();
    let uptime_secs = now_unix().saturating_sub(started_unix);

    if route == "/v3/ping" || route == "/api/health" {
        send_json(&mut stream, "200 OK", &json!({
            "ok": true,
            "service": SERVICE_NAME,
            "version": s.version,
            "pid": pid,
            "port": port,
            "uptime_secs": uptime_secs,
            "bind": "127.0.0.1",
            "cloud_backend": false,
        }));
        return;
    }

    if route == "/api/routes" {
        let routes: Vec<Value> = API_ROUTES
            .iter()
            .map(|(m, p, d)| json!({ "method": m, "path": p, "description": d }))
            .collect();
        send_json(&mut stream, "200 OK", &json!({ "service": SERVICE_NAME, "routes": routes }));
        return;
    }

    if route == "/v3/system/probe" || route == "/api/hardware" {
        send_json(&mut stream, "200 OK", &s.hardware.to_json());
        return;
    }

    if route == "/v3/account" {
        let followed = s.games_json.iter().filter(|g| g.get("followed").and_then(Value::as_bool) == Some(true)).count();
        send_json(&mut stream, "200 OK", &json!({
            "mode": "local_only",
            "account_name": s.account_name,
            "language": s.language,
            "theme": s.theme,
            "pro_demo_active": s.pro_demo_active,
            "pro_plan": s.pro_plan,
            "boost_balance": s.boost_balance,
            "followed_games_count": followed,
        }));
        return;
    }

    if route == "/v3/account/followed_games" {
        let followed: Vec<Value> = s.games_json.iter()
            .filter(|g| g.get("followed").and_then(Value::as_bool) == Some(true))
            .cloned()
            .collect();
        send_json(&mut stream, "200 OK", &json!({ "items": followed }));
        return;
    }

    if route == "/v3/games" || route == "/v3/analytics/library_snapshot" {
        let playable = s.games_json.iter().filter(|g| g.get("mods_count").and_then(Value::as_u64).unwrap_or(0) > 0).count();
        send_json(&mut stream, "200 OK", &json!({
            "total": s.games_json.len(),
            "playable": playable,
            "items": s.games_json,
        }));
        return;
    }

    if let Some(rest) = route.strip_prefix("/v3/games/") {
        if let Some(game_id) = rest.strip_suffix("/trainer") {
            if let Some((_, val)) = s.trainers_by_id.iter().find(|(id, _)| id == game_id) {
                send_json(&mut stream, "200 OK", val);
                return;
            }
            send_json(&mut stream, "404 Not Found", &json!({ "error": "trainer_not_found", "game_id": game_id }));
            return;
        }
    }

    if route == "/v3/game-sessions" {
        send_json(&mut stream, "200 OK", &json!({ "total": s.sessions_json.len(), "items": s.sessions_json }));
        return;
    }

    if route == "/v3/analytics/game_sessions/user_stats" {
        send_json(&mut stream, "200 OK", &json!({
            "session_count": s.sessions_json.len(),
            "total_duration_secs": s.total_session_secs,
            "local_only": true,
        }));
        return;
    }

    if route == "/v3/user/videos" {
        send_json(&mut stream, "200 OK", &json!({ "total": s.clips_json.len(), "items": s.clips_json, "cloud_backup": false }));
        return;
    }

    if route == "/v3/boost" {
        send_json(&mut stream, "200 OK", &json!({
            "balance": s.boost_balance,
            "streak_days": s.pulse_streak_days,
            "voted_ids": s.pulse_voted_ids,
            "queue": s.queue_json,
            "local_demo": true,
        }));
        return;
    }

    if route == "/v3/game_maps" {
        send_json(&mut stream, "200 OK", &json!({ "total": s.maps_json.len(), "items": s.maps_json }));
        return;
    }

    if route == "/v3/features" {
        send_json(&mut stream, "200 OK", &json!({
            "local_api": true,
            "service_ports_registry": true,
            "otlp_local_sink": true,
            "hardware_probe": true,
            "av_detection": true,
            "memory_engine_x86": true,
            "re2_hooks_verified": true,
            "lua_sandbox_54": true,
            "lan_remote_control": true,
            "x64_hooks": false,
            "cloud_sync": false,
            "payments": false,
            "obs_capture": false,
            "discord_rpc": false,
        }));
        return;
    }

    if route == "/v3/notification-feed" {
        send_json(&mut stream, "200 OK", &json!({ "items": s.notifications }));
        return;
    }

    if route == "/v3/runtime/status" {
        send_json(&mut stream, "200 OK", &s.runtime_json);
        return;
    }

    send_json(&mut stream, "404 Not Found", &json!({ "error": "route_not_found", "path": route, "see": "/api/routes" }));
}

fn send_json(stream: &mut TcpStream, status: &str, value: &Value) {
    let body = value.to_string();
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn http(port: u16, req: &str) -> (String, Value) {
        let mut s = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        s.write_all(req.as_bytes()).expect("write");
        let mut out = String::new();
        s.read_to_string(&mut out).expect("read");
        let (head, body) = out.split_once("\r\n\r\n").expect("http split");
        let status = head.lines().next().unwrap_or("").to_string();
        let val: Value = serde_json::from_str(body).expect("valid json");
        (status, val)
    }

    #[test]
    fn local_backend_serves_routes_otlp_and_cleans_registry() {
        let dir = std::env::temp_dir().join(format!("crox-backend-test-{}", std::process::id()));
        let reg = dir.join("service-ports.json");
        let snap = BackendSnapshot {
            version: "1.15.0".into(),
            account_name: "TestUser".into(),
            games_json: vec![json!({ "id": "steam-287290", "title": "RE Revelations 2", "mods_count": 8, "followed": true })],
            trainers_by_id: vec![("steam-287290".into(), json!({ "game_id": "steam-287290", "mods": 8 }))],
            runtime_json: json!({ "attached": false }),
            boost_balance: 5,
            hardware: crox_process::probe_hardware(vec![]),
            ..Default::default()
        };
        let srv = LocalBackend::start_with_registry(snap, Some(reg.clone())).expect("start");
        let port = srv.port;
        assert!(reg.exists(), "service-ports.json should be published");
        let reg_val: Value = serde_json::from_str(&std::fs::read_to_string(&reg).unwrap()).unwrap();
        assert_eq!(reg_val[0]["service"], "crox_desktop");
        assert_eq!(reg_val[0]["port"], port);

        let (st, ping) = http(port, "GET /v3/ping HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(st.contains("200"));
        assert_eq!(ping["version"], "1.15.0");
        assert_eq!(ping["cloud_backend"], false);

        let (st, routes) = http(port, "GET /api/routes HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(st.contains("200"));
        assert!(routes["routes"].as_array().unwrap().len() >= 18);

        let (st, tr) = http(port, "GET /v3/games/steam-287290/trainer HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(st.contains("200"));
        assert_eq!(tr["mods"], 8);

        let (st, fol) = http(port, "GET /v3/account/followed_games HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(st.contains("200"));
        assert_eq!(fol["items"].as_array().unwrap().len(), 1);

        let (st, feat) = http(port, "GET /v3/features HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(st.contains("200"));
        assert_eq!(feat["local_api"], true);
        assert_eq!(feat["payments"], false);

        let payload = r#"{"resourceMetrics":[]}"#;
        let post = format!("POST /v1/metrics HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{payload}", payload.len());
        let (st, otlp) = http(port, &post);
        assert!(st.contains("200"));
        assert_eq!(otlp["forwarded_externally"], false);
        assert_eq!(srv.otlp_stats().metrics_received, 1);

        let (st, _) = http(port, "GET /no-such-route HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(st.contains("404"));

        drop(srv);
        assert!(!reg.exists(), "registry entry should be cleaned up on drop");
        let _ = std::fs::remove_dir_all(&dir);
    }
}