//! Ejecutor de scripts Lua de Crox contra un proceso con perfil verificado.
//! Uso: cargo run -p crox-process --example run_script -- <pid> <steam_app_id> <archivo.lua>
use crox_process::LuaEngine;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("Uso: run_script <pid> <steam_app_id> <archivo.lua>");
        std::process::exit(2);
    }
    let pid: u32 = args[1].parse().unwrap_or_else(|_| { eprintln!("PID inválido"); std::process::exit(2); });
    let app: u32 = args[2].parse().unwrap_or_else(|_| { eprintln!("Steam AppID inválido"); std::process::exit(2); });
    let source = std::fs::read_to_string(&args[3]).unwrap_or_else(|e| { eprintln!("No se pudo leer el script: {e}"); std::process::exit(2); });
    let mut engine = LuaEngine::new().unwrap_or_else(|e| { eprintln!("Lua no disponible: {e}"); std::process::exit(1); });
    match engine.run_for_process(pid, app, &source) {
        Ok(out) => println!("{out}"),
        Err(e) => { eprintln!("ERROR: {e}"); std::process::exit(1); }
    }
}
