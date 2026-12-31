//! Crox 1.7: motor de scripts Lua 5.4 embebido y aislado (mlua, Lua MIT).
//!
//! Los scripts corren dentro de Crox con las librerias seguras de Lua y sin
//! acceso a ficheros, procesos, red ni depuracion (os/io/package/debug = nil,
//! load/dofile/loadfile/require = nil). Solo pueden usar la tabla crox para
//! leer/escribir memoria del perfil verificado y registrar mensajes.

#[cfg(windows)]
use std::sync::{Arc, Mutex};

pub struct LuaEngine {
    lua: mlua::Lua,
}

impl LuaEngine {
    pub fn new() -> Result<Self, String> {
        let lua = mlua::Lua::new();
        let g = lua.globals();
        for name in ["os", "io", "package", "debug", "dofile", "loadfile", "load", "require"] {
            g.set(name, mlua::Value::Nil).map_err(|e| e.to_string())?;
        }
        Ok(Self { lua })
    }

    /// Ejecuta codigo Lua puro en el sandbox (sin tabla crox) y devuelve el resultado.
    pub fn eval(&self, source: &str) -> Result<String, String> {
        self.eval_with_timeout(source, script_timeout_ms())
    }

    /// Igual que eval pero con limite de tiempo explicito (milisegundos).
    pub fn eval_with_timeout(&self, source: &str, timeout_ms: u64) -> Result<String, String> {
        if source.len() > 256 * 1024 { return Err("script demasiado grande (maximo 256 KB)".into()); }
        install_deadline_hook(&self.lua, timeout_ms);
        let result: mlua::Result<mlua::Value> = self.lua.load(source).set_name("crox_script").eval();
        self.lua.remove_hook();
        let value = result.map_err(|e| e.to_string())?;
        Ok(format_value(&value))
    }

    /// Ejecuta un script contra un proceso con perfil verificado. La tabla crox ofrece
    /// base(), read_u32/write_u32/read_u64/write_u64 con cadenas de punteros [rva, off...] y log().
    #[cfg(windows)]
    pub fn run_for_process(&mut self, pid: u32, steam_app_id: u32, source: &str) -> Result<String, String> {
        if source.len() > 256 * 1024 { return Err("script demasiado grande (maximo 256 KB)".into()); }
        let profile = crate::runtime::profile_for(steam_app_id).ok_or("sin perfil verificado para ese juego")?;
        let mem = crate::runtime::platform::ProcessMemory::open(pid, profile.image_size)?;
        if profile.steam_app_id == 287290 && mem.read_pe_timestamp()? != 0x5C9057AC {
            return Err("build de RE Revelations 2 no verificada para Lua".into());
        }
        let mem = Arc::new(mem);
        let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let crox = self.lua.create_table().map_err(|e| e.to_string())?;
        {
            let m = mem.clone();
            let f = self.lua.create_function(move |_, ()| Ok(m.module_base as u32)).map_err(|e| e.to_string())?;
            crox.set("base", f).map_err(|e| e.to_string())?;
        }
        {
            let m = mem.clone();
            let f = self.lua.create_function(move |_, chain: Vec<u32>| {
                let addr = m.resolve_chain(&chain).map_err(mlua::Error::runtime)?;
                m.read_u32(addr).map_err(mlua::Error::runtime)
            }).map_err(|e| e.to_string())?;
            crox.set("read_u32", f).map_err(|e| e.to_string())?;
        }
        {
            let m = mem.clone();
            let f = self.lua.create_function(move |_, (chain, value): (Vec<u32>, u32)| {
                let addr = m.resolve_chain(&chain).map_err(mlua::Error::runtime)?;
                m.write_u32(addr, value).map_err(mlua::Error::runtime)?;
                let after = m.read_u32(addr).map_err(mlua::Error::runtime)?;
                if after != value { return Err(mlua::Error::runtime(format!("escritura no persistio: leido {after}"))); }
                Ok(true)
            }).map_err(|e| e.to_string())?;
            crox.set("write_u32", f).map_err(|e| e.to_string())?;
        }
        {
            let m = mem.clone();
            let f = self.lua.create_function(move |_, chain: Vec<u32>| {
                let addr = m.resolve_chain(&chain).map_err(mlua::Error::runtime)?;
                m.read_u64(addr).map_err(mlua::Error::runtime)
            }).map_err(|e| e.to_string())?;
            crox.set("read_u64", f).map_err(|e| e.to_string())?;
        }
        {
            let m = mem.clone();
            let f = self.lua.create_function(move |_, (chain, value): (Vec<u32>, i64)| {
                if value < 0 { return Err(mlua::Error::runtime("valor negativo no permitido")); }
                let addr = m.resolve_chain(&chain).map_err(mlua::Error::runtime)?;
                m.write_u64(addr, value as u64).map_err(mlua::Error::runtime)?;
                let after = m.read_u64(addr).map_err(mlua::Error::runtime)?;
                if after != value as u64 { return Err(mlua::Error::runtime(format!("escritura no persistio: leido {after}"))); }
                Ok(true)
            }).map_err(|e| e.to_string())?;
            crox.set("write_u64", f).map_err(|e| e.to_string())?;
        }
        {
            let lg = logs.clone();
            let f = self.lua.create_function(move |_, msg: mlua::String| {
                let s = msg.to_str().map_err(mlua::Error::runtime)?.chars().take(240).collect::<String>();
                if let Ok(mut v) = lg.lock() { v.push(s); }
                Ok(())
            }).map_err(|e| e.to_string())?;
            crox.set("log", f).map_err(|e| e.to_string())?;
        }
        self.lua.globals().set("crox", crox).map_err(|e| e.to_string())?;
        let timeout_ms = script_timeout_ms();
        install_deadline_hook(&self.lua, timeout_ms);
        let result = self.lua.load(source).set_name("crox_script").eval::<mlua::Value>();
        self.lua.remove_hook();
        let logs_text = logs.lock().map(|v| v.join(" | ")).unwrap_or_default();
        match result {
            Ok(v) => Ok(if logs_text.is_empty() { format_value(&v) } else { format!("{} · log: {}", format_value(&v), logs_text) }),
            Err(e) => Err(format!("{e}{}", if logs_text.is_empty() { String::new() } else { format!(" · log: {logs_text}") })),
        }
    }

    #[cfg(not(windows))]
    pub fn run_for_process(&mut self, _pid: u32, _steam_app_id: u32, _source: &str) -> Result<String, String> {
        Err("El motor Lua contra procesos solo esta disponible en Windows.".into())
    }
}

fn script_timeout_ms() -> u64 {
    std::env::var("CROX_LUA_TIMEOUT_MS").ok().and_then(|v| v.parse::<u64>().ok()).map(|v| v.clamp(50, 30_000)).unwrap_or(3_000)
}

fn install_deadline_hook(lua: &mlua::Lua, timeout_ms: u64) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);
    lua.set_hook(mlua::HookTriggers::new().every_nth_instruction(10_000), move |_, _| {
        if std::time::Instant::now() >= deadline {
            Err(mlua::Error::runtime(format!("tiempo limite excedido ({timeout_ms} ms); el script fue detenido")))
        } else {
            Ok(mlua::VmState::Continue)
        }
    });
}

fn format_value(v: &mlua::Value) -> String {
    match v {
        mlua::Value::Nil => "nil".into(),
        mlua::Value::Boolean(b) => b.to_string(),
        mlua::Value::Integer(i) => i.to_string(),
        mlua::Value::Number(n) => n.to_string(),
        mlua::Value::String(s) => s.to_str().map(|x| x.to_string()).unwrap_or_else(|_| "<binario>".into()),
        mlua::Value::Table(t) => t.pairs::<mlua::Value, mlua::Value>().flatten().take(32)
            .map(|(k, v)| format!("{}={}", format_value(&k), format_value(&v))).collect::<Vec<_>>().join(", "),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sandbox_evaluates_and_hides_dangerous_libraries() {
        let e = LuaEngine::new().unwrap();
        assert_eq!(e.eval("return 21 * 2").unwrap(), "42");
        assert_eq!(e.eval("return os == nil and io == nil and package == nil and debug == nil").unwrap(), "true");
        assert_eq!(e.eval("return dofile == nil and loadfile == nil and load == nil and require == nil").unwrap(), "true");
        assert_eq!(e.eval("local t = {a=1, b=2}; return t.a + t.b").unwrap(), "3");
        assert!(e.eval("return function() end").is_err() == false);
        assert!(e.eval("error('boom')").unwrap_err().contains("boom"));
    }
    #[test]
    fn infinite_loop_is_stopped_by_deadline() {
        let e = LuaEngine::new().unwrap();
        let t = std::time::Instant::now();
        let err = e.eval_with_timeout("while true do end", 120).unwrap_err();
        assert!(err.contains("tiempo limite excedido"), "error inesperado: {err}");
        assert!(t.elapsed() < std::time::Duration::from_secs(2), "tardo demasiado: {:?}", t.elapsed());
        assert_eq!(e.eval("return 7 * 6").unwrap(), "42");
    }
    #[test]
    fn size_limit_is_enforced() {
        let e = LuaEngine::new().unwrap();
        let big = "return 1 -- ".to_string() + &"x".repeat(300 * 1024);
        assert!(e.eval(&big).unwrap_err().contains("demasiado grande"));
    }
}
