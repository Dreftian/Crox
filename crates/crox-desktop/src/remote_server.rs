use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone)]
pub struct RemoteModItem {
    pub id: String,
    pub name: String,
    pub hotkey: String,
    pub kind: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RemoteSnapshot {
    pub pin: String,
    pub game_id: String,
    pub game_title: String,
    pub mods: Vec<RemoteModItem>,
}

#[derive(Debug, Clone)]
pub enum RemoteCommand {
    ToggleMod { game_id: String, mod_id: String },
}

pub struct RemoteServer {
    #[allow(dead_code)]
    pub port: u16,
    stop: Arc<AtomicBool>,
    snapshot: Arc<Mutex<RemoteSnapshot>>,
    rx: Receiver<RemoteCommand>,
}

impl RemoteServer {
    pub fn start(port: u16, initial: RemoteSnapshot) -> Result<Self, String> {
        let listener = TcpListener::bind(("0.0.0.0", port))
            .map_err(|e| format!("No se pudo abrir puerto {port}: {e}"))?;
        let _ = listener.set_nonblocking(true);
        let stop = Arc::new(AtomicBool::new(false));
        let snapshot = Arc::new(Mutex::new(initial));
        let (tx, rx): (Sender<RemoteCommand>, Receiver<RemoteCommand>) = mpsc::channel();

        let stop_bg = stop.clone();
        let snap_bg = snapshot.clone();
        thread::spawn(move || {
            while !stop_bg.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let s_ref = snap_bg.clone();
                        let tx_ref = tx.clone();
                        thread::spawn(move || handle_client(stream, s_ref, tx_ref));
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(std::time::Duration::from_millis(60));
                    }
                    Err(_) => thread::sleep(std::time::Duration::from_millis(120)),
                }
            }
        });

        Ok(Self { port, stop, snapshot, rx })
    }

    pub fn update_snapshot(&self, snap: RemoteSnapshot) {
        if let Ok(mut guard) = self.snapshot.lock() {
            *guard = snap;
        }
    }

    pub fn poll_commands(&self) -> Vec<RemoteCommand> {
        let mut out = Vec::new();
        while let Ok(cmd) = self.rx.try_recv() {
            out.push(cmd);
        }
        out
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for RemoteServer {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn local_lan_ip() -> String {
    if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

fn handle_client(mut stream: TcpStream, snap: Arc<Mutex<RemoteSnapshot>>, tx: Sender<RemoteCommand>) {
    let mut buf = [0u8; 4096];
    let Ok(n) = stream.read(&mut buf) else { return };
    if n == 0 { return; }
    let req = String::from_utf8_lossy(&buf[..n]);
    let first = req.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path = parts.next().unwrap_or("/");

    let (route, query) = match path.split_once('?') {
        Some((r, q)) => (r, q),
        None => (path, ""),
    };

    let pin_param = get_query(query, "pin").unwrap_or_default();
    let current = snap.lock().map(|g| g.clone()).unwrap_or_default();

    if route == "/api/state" {
        if pin_param != current.pin {
            respond(&mut stream, "401 Unauthorized", "application/json", r#"{"error":"PIN incorrecto"}"#);
            return;
        }
        let mut mods_json = String::from("[");
        for (i, m) in current.mods.iter().enumerate() {
            if i > 0 { mods_json.push(','); }
            mods_json.push_str(&format!(
                r#"{{"id":"{}","name":"{}","hotkey":"{}","kind":"{}","enabled":{}}}"#,
                esc(&m.id), esc(&m.name), esc(&m.hotkey), esc(&m.kind), m.enabled
            ));
        }
        mods_json.push(']');
        let body = format!(
            r#"{{"game_id":"{}","game_title":"{}","mods":{}}}"#,
            esc(&current.game_id), esc(&current.game_title), mods_json
        );
        respond(&mut stream, "200 OK", "application/json", &body);
        return;
    }

    if route == "/api/toggle" && method == "POST" {
        if pin_param != current.pin {
            respond(&mut stream, "401 Unauthorized", "application/json", r#"{"error":"PIN incorrecto"}"#);
            return;
        }
        let mod_id = get_query(query, "mod").unwrap_or_default();
        if !mod_id.is_empty() && !current.game_id.is_empty() {
            let _ = tx.send(RemoteCommand::ToggleMod {
                game_id: current.game_id.clone(),
                mod_id,
            });
        }
        respond(&mut stream, "200 OK", "application/json", r#"{"ok":true}"#);
        return;
    }

    respond(&mut stream, "200 OK", "text/html; charset=utf-8", MOBILE_HTML);
}

fn get_query(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(v.replace("%20", " "));
            }
        }
    }
    None
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn respond(stream: &mut TcpStream, status: &str, ctype: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

const MOBILE_HTML: &str = r##"<!doctype html>
<html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Crox Remote</title>
<style>
*{box-sizing:border-box;font-family:system-ui,-apple-system,sans-serif}
body{margin:0;background:#0d0f12;color:#f0f5f5;padding:18px}
.card{background:#131417;border:1px solid #2b2f39;border-radius:12px;padding:14px;margin-bottom:12px}
.accent{color:#e7ff0c}
input{width:100%;padding:12px;border-radius:8px;border:1px solid #2b2f39;background:#0d0f12;color:#fff;font-size:18px;text-align:center;letter-spacing:3px}
button{width:100%;padding:12px;border-radius:8px;border:0;background:#e7ff0c;color:#0d0f12;font-weight:700;font-size:15px;margin-top:10px;cursor:pointer}
.mod{display:flex;justify-content:space-between;align-items:center;padding:12px;background:#1a1c22;border:1px solid #2b2f39;border-radius:10px;margin-top:8px}
.mod.on{border-color:#e7ff0c;background:#262912}
.hk{font-size:11px;color:#8c96a8;margin-top:2px}
.pill{padding:6px 12px;border-radius:99px;font-size:12px;font-weight:700;border:0;width:auto;margin:0}
</style></head><body>
<h2 style="margin:0 0 4px"><span class="accent">CROX</span> REMOTE</h2>
<p style="margin:0 0 14px;color:#8c96a8;font-size:13px">Control local en tu red Wi-Fi</p>
<div id="auth" class="card"><input id="pin" placeholder="000-000"><button onclick="connect()">Conectar</button><p id="err" style="color:#ff5a4d;font-size:12px"></p></div>
<div id="panel" style="display:none"><div class="card"><div style="color:#8c96a8;font-size:11px">JUEGO ACTIVO</div><h3 id="title" style="margin:4px 0 0" class="accent">—</h3></div><div id="mods"></div></div>
<script>
let PIN="";
async function load(){
 const r=await fetch("/api/state?pin="+encodeURIComponent(PIN));
 if(!r.ok){document.getElementById("err").innerText="PIN incorrecto";return;}
 const d=await r.json();
 document.getElementById("auth").style.display="none";
 document.getElementById("panel").style.display="block";
 document.getElementById("title").innerText=d.game_title||"Sin juego seleccionado";
 const box=document.getElementById("mods");box.innerHTML="";
 d.mods.forEach(m=>{
  const div=document.createElement("div");div.className="mod"+(m.enabled?" on":"");
  div.innerHTML=`<div><strong>${m.name}</strong><div class="hk">${m.hotkey} · ${m.kind}</div></div>`;
  const b=document.createElement("button");b.className="pill";b.innerText=m.enabled?"ON":"OFF";
  b.style.background=m.enabled?"#e7ff0c":"#2b2f39";b.style.color=m.enabled?"#0d0f12":"#f0f5f5";
  b.onclick=async()=>{await fetch("/api/toggle?pin="+encodeURIComponent(PIN)+"&mod="+encodeURIComponent(m.id),{method:"POST"});load();};
  div.appendChild(b);box.appendChild(div);
 });
}
function connect(){PIN=document.getElementById("pin").value.trim();load();setInterval(load,2000);}
</script></body></html>"##;
