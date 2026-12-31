//! Motor de memoria real (Fase 1: Resident Evil Revelations 2, Steam v5.00).
//!
//! Este módulo NO carga DLLs de Wand/WeMod ni redistribuye binarios de terceros.
//! Usa las APIs documentadas de Windows (OpenProcess / ReadProcessMemory /
//! WriteProcessMemory / K32GetModuleInformation) sobre perfiles propios.
//! Cada perfil está ligado a un tamaño de imagen verificado; si el ejecutable
//! cambia de versión, el motor se niega a escribir en vez de corromper memoria.

use std::collections::BTreeMap;
use std::time::Instant;
use crate::hooks::{self, HookKind};

/// Operación de memoria verificada para un mod concreto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryOp {
    /// Congela la salud actual de uno o varios jugadores al valor máximo (+max_offset).
    FreezeHealthToMax { chains: &'static [&'static [u32]], max_offset: u32 },
    /// Mantiene un valor de economía/experiencia en `target` (solo datos, sin hooks de código).
    FreezeValue { chain: &'static [u32], width: ValueWidth, target: u64, label: &'static str },
    /// Hook inline x86 con receta auditada y rollback (ver modulo hooks).
    Hook(HookKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueWidth { U32, U64 }

#[derive(Debug)]
pub struct MemoryProfile {
    pub steam_app_id: u32,
    pub exe_name: &'static str,
    pub game_title: &'static str,
    pub build_label: &'static str,
    /// Tamaño de imagen del módulo principal (K32GetModuleInformation.SizeOfImage).
    pub image_size: u32,
    /// Identificadores reales del catálogo de Crox (uuid del mod) → operación.
    pub mods: &'static [(&'static str, MemoryOp)],
}

pub const RE_REVELATIONS2_CHAIN_P1: &[u32] = &[0x1167EAC, 0x20, 0x1A08];
pub const RE_REVELATIONS2_CHAIN_P2: &[u32] = &[0x1167EAC, 0x24, 0x1A08];
pub const RE_REVELATIONS2_CHAINS: &[&[u32]] = &[RE_REVELATIONS2_CHAIN_P1, RE_REVELATIONS2_CHAIN_P2];

/// Perfiles verificados en vivo contra Steam v5.00 (build de 32 bits, tamaño de
/// imagen 18.939.904 bytes). Solo se listan mods cuya escritura fue comprobada.
pub const PROFILES: &[MemoryProfile] = &[
    MemoryProfile {
        steam_app_id: 287290,
        exe_name: "rerev2.exe",
        game_title: "Resident Evil Revelations 2",
        build_label: "Steam v5.00 · x86",
        image_size: 18_939_904,
        mods: &[
            // Verificados en vivo contra PID 20004 (Steam v5.00) el 2026-12-28:
            // salud p1=540→1000 y p2=700/700; BP=757.969; oro=956.575 (i64).
            ("jjd84fso", MemoryOp::FreezeHealthToMax { chains: RE_REVELATIONS2_CHAINS, max_offset: 4 }),
            ("btiie89b", MemoryOp::FreezeValue { chain: &[0x117D120, 0xE88], width: ValueWidth::U32, target: 9_999_999, label: "BP" }),
            ("9qhqe2ql", MemoryOp::FreezeValue { chain: &[0x117D120, 0xBA08], width: ValueWidth::U64, target: 9_999_999, label: "Oro" }),
            // Crox 1.7: hooks inline propios (recetas en hooks.rs; se instalan solo si RVA+bytes coinciden).
            ("9qtu0axl", MemoryOp::Hook(HookKind::NoReload)),
            ("7ce0se0e", MemoryOp::Hook(HookKind::UnlimitedItems)),
            ("l79xdb9y", MemoryOp::Hook(HookKind::FastKill)),
            // SP: entrada «Claire's SP» de la tabla pública (pRaidBase + C1D8), congelada como dato.
            ("7huorm9n", MemoryOp::FreezeValue { chain: &[0x117D120, 0xC1D8], width: ValueWidth::U32, target: 9_999_999, label: "SP" }),
        ],
    },
];

pub fn profile_for(steam_app_id: u32) -> Option<&'static MemoryProfile> {
    PROFILES.iter().find(|p| p.steam_app_id == steam_app_id)
}

pub fn operation_for(steam_app_id: u32, mod_id: &str) -> Option<MemoryOp> {
    profile_for(steam_app_id)?.mods.iter().find(|(id, _)| *id == mod_id).map(|(_, op)| *op)
}

#[derive(Debug, Clone)]
pub struct RuntimeInfo {
    pub pid: u32,
    pub steam_app_id: u32,
    pub title: String,
    pub build_label: String,
    pub verified_mods: usize,
    pub active_mods: usize,
}

#[derive(Debug, Default)]
pub struct NativeRuntime {
    attached: Option<Attached>,
    active: BTreeMap<(u32, String), ActiveMod>,
    pending_error: Option<String>,
    last_tick: Option<Instant>,
    ticks_ok: u64,
    writes: u64,
}

#[derive(Debug)]
struct Attached {
    mem: platform::ProcessMemory,
    profile: &'static MemoryProfile,
}

#[derive(Debug)]
enum ActiveMod {
    Data(MemoryOp),
    Hooks(Vec<hooks::InstalledHook>),
}

impl NativeRuntime {
    pub fn new() -> Self { Self::default() }

    /// Intenta abrir el proceso indicado. Si el juego no tiene perfil verificado
    /// devuelve error y NO se marca como conectado.
    pub fn attach(&mut self, pid: u32, steam_app_id: Option<u32>) -> Result<String, String> {
        self.detach();
        let Some(app_id) = steam_app_id else {
            return Err("Este juego no tiene AppID de Steam; no hay perfil de memoria verificado.".into());
        };
        let Some(profile) = profile_for(app_id) else {
            let msg = format!("Motor real disponible, pero aún no hay perfiles de memoria verificados para este juego (AppID {app_id}). Los mods no se marcarán como activos.");
            return Err(msg);
        };
        let mem = platform::ProcessMemory::open(pid, profile.image_size)
            .map_err(|e| format!("No se pudo abrir {} (PID {pid}): {e}", profile.exe_name))?;
        if profile.steam_app_id == 287290 {
            let ts = mem.read_pe_timestamp().map_err(|e| format!("No se pudo verificar la cabecera PE del juego: {e}"))?;
            if ts != 0x5C9057AC {
                return Err(format!("Build de RE Revelations 2 no verificada (TimeDateStamp 0x{ts:08X}; esperado 0x5C9057AC). No se escribe memoria."));
            }
        }
        self.attached = Some(Attached { mem, profile });
        Ok(format!("Motor real conectado: {} · {} · PID {pid} · {} mods con parche o hook verificado en memoria", profile.game_title, profile.build_label, profile.mods.len()))
    }

    pub fn detach(&mut self) {
        if let Some(a) = self.attached.as_ref() {
            let previous = std::mem::take(&mut self.active);
            for (_, m) in previous {
                if let ActiveMod::Hooks(hs) = m {
                    for h in hs.iter().rev() {
                        let _ = hooks::disable(&a.mem, h);
                        hooks::release_stub(&a.mem, h);
                    }
                }
            }
        }
        self.active.clear();
        self.attached = None;
        self.pending_error = None;
        self.ticks_ok = 0;
        self.writes = 0;
    }

    pub fn is_attached(&self) -> bool { self.attached.is_some() }

    pub fn info(&self) -> Option<RuntimeInfo> {
        let a = self.attached.as_ref()?;
        Some(RuntimeInfo {
            pid: a.mem.pid,
            steam_app_id: a.profile.steam_app_id,
            title: a.profile.game_title.to_string(),
            build_label: a.profile.build_label.to_string(),
            verified_mods: a.profile.mods.len(),
            active_mods: self.active.len(),
        })
    }

    /// Diagnóstico de solo lectura: cuántos mods tienen operación verificada.
    pub fn verified_mods(&self, steam_app_id: u32) -> usize {
        profile_for(steam_app_id).map(|p| p.mods.len()).unwrap_or(0)
    }
    pub fn mod_is_supported(steam_app_id: u32, mod_id: &str) -> bool {
        operation_for(steam_app_id, mod_id).is_some()
    }
    pub fn mod_is_active(&self, steam_app_id: u32, mod_id: &str) -> bool {
        self.active.contains_key(&(steam_app_id, mod_id.to_string()))
    }
    pub fn active_count(&self) -> usize { self.active.len() }
    pub fn ticks_ok(&self) -> u64 { self.ticks_ok }
    pub fn writes(&self) -> u64 { self.writes }
    pub fn take_error(&mut self) -> Option<String> { self.pending_error.take() }

    /// Activa o desactiva un mod real. Solo devuelve Ok si la escritura se
    /// realizó y se verificó releyendo la memoria; si no, el estado queda OFF.
    pub fn set_mod(&mut self, steam_app_id: u32, mod_id: &str, enabled: bool) -> Result<String, String> {
        let key = (steam_app_id, mod_id.to_string());
        if !enabled {
            if let Some(active) = self.active.remove(&key) {
                if let ActiveMod::Hooks(hs) = active {
                    let Some(a) = self.attached.as_ref() else { return Err("No hay sesión conectada para restaurar el hook.".into()); };
                    for h in hs.iter().rev() {
                        if let Err(e) = hooks::disable(&a.mem, h) {
                            // Devolvemos la entrada a la sesión: un siguiente intento puede restaurar el resto.
                            self.active.insert(key, ActiveMod::Hooks(hs));
                            return Err(e);
                        }
                    }
                    for h in &hs { hooks::release_stub(&a.mem, h); }
                    self.writes += 1;
                    return Ok(format!("{}: {} hook(s) desactivado(s); bytes originales restaurados y verificados.", hs[0].label, hs.len()));
                }
            }
            return Ok("desactivado (se dejan de aplicar cambios)".into());
        }
        let Some(op) = operation_for(app_id_or(steam_app_id), mod_id) else {
            return Err("Este mod todavía no tiene un parche de memoria verificado para tu versión del juego; NO se ha activado.".into());
        };
        let Some(a) = self.attached.as_ref() else {
            return Err("No hay sesión con motor real conectada. Pulsa Jugar con el juego abierto para conectar. El mod sigue OFF.".into());
        };
        if a.profile.steam_app_id != steam_app_id {
            return Err("La sesión conectada pertenece a otro juego. Detén la sesión y vuelve a pulsar Jugar.".into());
        }
        match op {
            MemoryOp::Hook(kind) => {
                // Un mod puede necesitar varios hooks (Objetos ilimitados cubre uso de objetos,
                // habilidades y lanzamiento de subarmas). Instalamos en bloque y deshacemos todo
                // si una receta falla, para no dejar el mod a medias.
                let recipes = hooks::recipes_for(mod_id);
                if recipes.is_empty() {
                    return Err("Este hook todavía no tiene receta auditada para tu versión del juego; NO se ha activado.".into());
                }
                let mut installed: Vec<hooks::InstalledHook> = Vec::new();
                for recipe in &recipes {
                    match hooks::install(&a.mem, recipe) {
                        Ok(h) => installed.push(h),
                        Err(e) => {
                            for prev in installed.iter().rev() {
                                let _ = hooks::disable(&a.mem, prev);
                                hooks::release_stub(&a.mem, prev);
                            }
                            return Err(format!("{e} (no se dejó ningún parche a medias)"));
                        }
                    }
                }
                let rvas = recipes.iter().map(|r| format!("0x{:X}", r.rva)).collect::<Vec<_>>().join(", ");
                let summary = format!("{}: {} hook(s) x86 instalado(s) y verificado(s) en memoria (RVA {rvas}; restaurables al desactivar). Prueba su efecto en partida.", recipes[0].label, installed.len());
                let _ = kind; // el conjunto de recetas del mod es la fuente de verdad
                self.active.insert(key, ActiveMod::Hooks(installed));
                self.writes += 1;
                Ok(summary)
            }
            _ => {
                let summary = apply_op(&a.mem, op)?;
                self.active.insert(key, ActiveMod::Data(op));
                self.writes += 1;
                Ok(summary)
            }
        }
    }

    /// Debe llamarse periódicamente (p. ej. cada ~80 ms desde egui) mientras haya
    /// sesión activa. Reaplica los mods activos y detecta si el proceso murió.
    pub fn tick(&mut self) {
        let Some(a) = self.attached.as_ref() else { return };
        if self.active.is_empty() { return; }
        if let Some(last) = self.last_tick {
            if last.elapsed().as_millis() < 60 { return; }
        }
        self.last_tick = Some(Instant::now());
        let ops: Vec<MemoryOp> = self.active.values().filter_map(|m| match m { ActiveMod::Data(op) => Some(*op), ActiveMod::Hooks(_) => None }).collect();
        if ops.is_empty() { return; }
        let mut first_err: Option<String> = None;
        for op in ops {
            if let Err(e) = apply_op(&a.mem, op) {
                if first_err.is_none() { first_err = Some(e); }
            } else {
                self.ticks_ok += 1;
            }
        }
        if let Some(e) = first_err {
            if self.pending_error.is_none() { self.pending_error = Some(e); }
        }
    }
}

fn app_id_or(x: u32) -> u32 { x }

/// Comprueba por lectura que el proceso vivo tiene el módulo esperado;
/// útil para mostrar diagnóstico sin escribir nada.
pub fn probe_process(pid: u32, steam_app_id: u32) -> Result<String, String> {
    let Some(profile) = profile_for(steam_app_id) else { return Err("sin perfil verificado".into()) };
    let mem = platform::ProcessMemory::open(pid, profile.image_size)
        .map_err(|e| format!("proceso no accesible: {e}"))?;
    let mut out = Vec::new();
    for (id, op) in profile.mods {
        match op {
            MemoryOp::FreezeHealthToMax { chains, max_offset } => {
                for (i, chain) in chains.iter().enumerate() {
                    let addr = mem.resolve_chain(chain)?;
                    let cur = mem.read_u32(addr)?;
                    let max = mem.read_u32(addr.wrapping_add(*max_offset as usize))?;
                    out.push(format!("{id}[J{}] @0x{addr:08X}: actual={cur} máximo={max}", i + 1));
                }
            }
            MemoryOp::FreezeValue { chain, width, target, label } => {
                let addr = mem.resolve_chain(chain)?;
                let cur = match width { ValueWidth::U32 => mem.read_u32(addr)? as u64, ValueWidth::U64 => mem.read_u64(addr)? };
                out.push(format!("{id}[{label}] @0x{addr:08X}: actual={cur} objetivo={target}"));
            }
            MemoryOp::Hook(kind) => {
                let _ = kind;
                for r in hooks::recipes_for(id) {
                    let va = mem.module_base.wrapping_add(r.rva as usize);
                    let raw = mem.read_bytes(va, r.overwrite_len + r.trailer.len())?;
                    let bytes = &raw[..r.overwrite_len];
                    let verdict = if bytes == r.expected { "coincide" } else if hooks::looks_like_crox_patch(r, &raw) { "parche Crox previo (se recupera al activar)" } else { "NO coincide" };
                    out.push(format!("{id}[hook {}] @0x{va:08X}: {} (bytes {})", r.label, verdict, bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")));
                }
            }
        }
    }
    Ok(out.join(" | "))
}

fn apply_op(mem: &platform::ProcessMemory, op: MemoryOp) -> Result<String, String> {
    match op {
        MemoryOp::FreezeHealthToMax { chains, max_offset } => {
            let mut report = Vec::new();
            let mut wrote_any = false;
            for (idx, chain) in chains.iter().enumerate() {
                let addr = mem.resolve_chain(chain).map_err(|e| format!("Salud: no se pudo resolver la cadena del jugador {}: {e}", idx + 1))?;
                let current = mem.read_u32(addr).map_err(|e| format!("Salud: lectura falló: {e}"))?;
                let max = mem.read_u32(addr.wrapping_add(max_offset as usize)).map_err(|e| format!("Salud: no se pudo leer el máximo: {e}"))?;
                if max == 0 || max > 1_000_000 {
                    return Err(format!("Salud: máximo inválido ({max}) en la dirección 0x{:08X}; no se escribe", addr.wrapping_add(max_offset as usize)));
                }
                if current == 0 {
                    report.push(format!("Jugador {}: 0 (sin escritura para no resucitar)", idx + 1));
                    continue;
                }
                if current != max {
                    mem.write_u32(addr, max).map_err(|e| format!("Salud: escritura falló: {e}"))?;
                    let after = mem.read_u32(addr).map_err(|e| format!("Salud: verificación falló: {e}"))?;
                    if after != max {
                        return Err(format!("Salud: la escritura no persistió (0x{addr:08X} leído {after}, esperado {max})"));
                    }
                    wrote_any = true;
                    report.push(format!("Jugador {}: {current}→{after}/{max}", idx + 1));
                } else {
                    report.push(format!("Jugador {}: {after_cur}/{max} (ya al máximo)", idx + 1, after_cur = current));
                }
            }
            Ok(format!("Salud ilimitada activa: {} [{}]", report.join(", "), if wrote_any { "memoria escrita y verificada" } else { "sin cambios necesarios" }))
        }
        MemoryOp::FreezeValue { chain, width, target, label } => {
            let addr = mem.resolve_chain(chain).map_err(|e| format!("{label}: no se pudo resolver la dirección: {e}"))?;
            let (cur, now) = match width {
                ValueWidth::U32 => {
                    if target > u32::MAX as u64 { return Err(format!("{label}: objetivo fuera de rango u32")); }
                    let t = target as u32;
                    let cur = mem.read_u32(addr).map_err(|e| format!("{label}: lectura falló: {e}"))?;
                    if cur != t {
                        mem.write_u32(addr, t).map_err(|e| format!("{label}: escritura falló: {e}"))?;
                        let now = mem.read_u32(addr).map_err(|e| format!("{label}: verificación falló: {e}"))?;
                        if now != t { return Err(format!("{label}: la escritura no persistió (leído {now}, esperado {t})")); }
                    }
                    (cur as u64, mem.read_u32(addr).map_err(|e| format!("{label}: lectura final falló: {e}"))? as u64)
                }
                ValueWidth::U64 => {
                    let cur = mem.read_u64(addr).map_err(|e| format!("{label}: lectura falló: {e}"))?;
                    if cur != target {
                        mem.write_u64(addr, target).map_err(|e| format!("{label}: escritura falló: {e}"))?;
                        let now = mem.read_u64(addr).map_err(|e| format!("{label}: verificación falló: {e}"))?;
                        if now != target { return Err(format!("{label}: la escritura no persistió (leído {now}, esperado {target})")); }
                    }
                    (cur, mem.read_u64(addr).map_err(|e| format!("{label}: lectura final falló: {e}"))?)
                }
            };
            Ok(format!("{label} ilimitado activo: {cur}→{now} @0x{addr:08X} [memoria escrita y verificada]"))
        }
        MemoryOp::Hook(_) => Err("Los hooks de código se instalan y verifican mediante el motor de hooks, no con apply_op.".into()),
    }
}

impl Drop for NativeRuntime {
    fn drop(&mut self) { self.detach(); }
}

#[cfg(windows)]
pub(crate) mod platform {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::Debug::{FlushInstructionCache, ReadProcessMemory, WriteProcessMemory};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Thread32First, Thread32Next, THREADENTRY32, TH32CS_SNAPTHREAD};
    use windows_sys::Win32::System::Memory::{VirtualAllocEx, VirtualFreeEx, VirtualProtectEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE};
    use windows_sys::Win32::System::ProcessStatus::{K32EnumProcessModules, K32GetModuleInformation, MODULEINFO};
    use windows_sys::Win32::System::Threading::{OpenProcess, OpenThread, ResumeThread, SuspendThread, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE, THREAD_SUSPEND_RESUME};

    pub struct ProcessMemory {
        pub pid: u32,
        handle: HANDLE,
        pub module_base: usize,
        pub module_size: u32,
    }
    impl std::fmt::Debug for ProcessMemory {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("ProcessMemory").field("pid", &self.pid).field("module_base", &format_args!("0x{:X}", self.module_base)).field("module_size", &self.module_size).finish()
        }
    }
    impl Drop for ProcessMemory {
        fn drop(&mut self) {
            if !self.handle.is_null() { unsafe { CloseHandle(self.handle); } }
        }
    }
    impl ProcessMemory {
        pub fn open(pid: u32, expected_image_size: u32) -> Result<Self, String> {
            let access = PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE;
            let handle = unsafe { OpenProcess(access, 0, pid) };
            if handle.is_null() {
                return Err("OpenProcess rechazado (¿juego cerrado, elevado o protegido?)".into());
            }
            let mut modules: [HANDLE; 1] = [std::ptr::null_mut(); 1];
            let mut needed = 0u32;
            let ok = unsafe { K32EnumProcessModules(handle, modules.as_mut_ptr(), std::mem::size_of_val(&modules) as u32, &mut needed) };
            if ok == 0 || needed == 0 || modules[0].is_null() {
                unsafe { CloseHandle(handle); }
                return Err("no se pudo enumerar el módulo principal".into());
            }
            let mut info: MODULEINFO = unsafe { std::mem::zeroed() };
            let ok = unsafe { K32GetModuleInformation(handle, modules[0], &mut info, std::mem::size_of::<MODULEINFO>() as u32) };
            if ok == 0 {
                unsafe { CloseHandle(handle); }
                return Err("no se pudo leer el módulo principal".into());
            }
            if info.SizeOfImage != expected_image_size {
                unsafe { CloseHandle(handle); }
                return Err(format!("versión no verificada: SizeOfImage {} (esperado {}). No se escribe memoria.", info.SizeOfImage, expected_image_size));
            }
            Ok(Self { pid, handle, module_base: info.lpBaseOfDll as usize, module_size: info.SizeOfImage })
        }

        pub(crate) fn raw_handle(&self) -> HANDLE { self.handle }
        pub fn read_bytes(&self, addr: usize, len: usize) -> Result<Vec<u8>, String> {
            let mut v = vec![0u8; len]; self.read_exact(addr, &mut v)?; Ok(v)
        }
        pub fn write_bytes(&self, addr: usize, data: &[u8]) -> Result<(), String> { self.write_exact(addr, data) }
        fn read_u16(&self, addr: usize) -> Result<u16, String> { let mut b = [0u8; 2]; self.read_exact(addr, &mut b)?; Ok(u16::from_le_bytes(b)) }
        /// Firma PE + TimeDateStamp de la cabecera mapeada; detecta builds no soportadas.
        pub fn read_pe_timestamp(&self) -> Result<u32, String> {
            let base = self.module_base;
            if self.read_u16(base)? != 0x5A4D { return Err("cabecera MZ ausente".into()); }
            let e_lfanew = self.read_u32(base.wrapping_add(0x3C))? as usize;
            if e_lfanew > self.module_size as usize || self.read_u32(base.wrapping_add(e_lfanew))? != 0x0000_4550 { return Err("firma PE ausente".into()); }
            self.read_u32(base.wrapping_add(e_lfanew + 8))
        }
        pub(crate) fn protect(&self, addr: usize, len: usize, new_protect: u32) -> Result<u32, String> {
            let mut old = 0u32;
            let ok = unsafe { VirtualProtectEx(self.handle, addr as *const c_void, len, new_protect, &mut old) };
            if ok == 0 { Err(format!("VirtualProtectEx falló en 0x{addr:08X}: {}", std::io::Error::last_os_error())) } else { Ok(old) }
        }
        pub(crate) fn alloc_exec(&self, size: usize) -> Result<usize, String> {
            let p = unsafe { VirtualAllocEx(self.handle, std::ptr::null(), size, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) };
            if p.is_null() { Err(format!("VirtualAllocEx falló: {}", std::io::Error::last_os_error())) } else { Ok(p as usize) }
        }
        pub(crate) fn free_exec(&self, addr: usize) -> Result<(), String> {
            let ok = unsafe { VirtualFreeEx(self.handle, addr as *mut c_void, 0, MEM_RELEASE) };
            if ok == 0 { Err(format!("VirtualFreeEx falló en 0x{addr:X}: {}", std::io::Error::last_os_error())) } else { Ok(()) }
        }
        pub(crate) fn flush_icache(&self, addr: usize, len: usize) -> Result<(), String> {
            let ok = unsafe { FlushInstructionCache(self.handle, addr as *const c_void, len) };
            if ok == 0 { Err(format!("FlushInstructionCache falló en 0x{addr:X}: {}", std::io::Error::last_os_error())) } else { Ok(()) }
        }
        /// Suspende los hilos del proceso destino (no los de Crox) durante la escritura del parche.
        pub(crate) fn suspend_other_threads(&self) -> ThreadSuspension {
            let mut handles: Vec<HANDLE> = Vec::new();
            unsafe {
                let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
                if snap.is_null() || snap == INVALID_HANDLE_VALUE { return ThreadSuspension { handles }; }
                let mut te: THREADENTRY32 = std::mem::zeroed(); te.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
                if Thread32First(snap, &mut te) != 0 {
                    loop {
                        if te.th32OwnerProcessID == self.pid {
                            let th = OpenThread(THREAD_SUSPEND_RESUME, 0, te.th32ThreadID);
                            if !th.is_null() {
                                if SuspendThread(th) != u32::MAX { handles.push(th); } else { CloseHandle(th); }
                            }
                        }
                        if Thread32Next(snap, &mut te) == 0 { break; }
                    }
                }
                CloseHandle(snap);
            }
            ThreadSuspension { handles }
        }
        fn read_exact(&self, addr: usize, buf: &mut [u8]) -> Result<(), String> {
            let mut read = 0usize;
            let ok = unsafe { ReadProcessMemory(self.handle, addr as *const c_void, buf.as_mut_ptr() as *mut c_void, buf.len(), &mut read) };
            if ok == 0 || read != buf.len() {
                return Err(format!("ReadProcessMemory falló en 0x{addr:08X} (leídos {read}/{}), error {}", buf.len(), std::io::Error::last_os_error()));
            }
            Ok(())
        }
        fn write_exact(&self, addr: usize, buf: &[u8]) -> Result<(), String> {
            let mut written = 0usize;
            let ok = unsafe { WriteProcessMemory(self.handle, addr as *const c_void, buf.as_ptr() as *const c_void, buf.len(), &mut written) };
            if ok == 0 || written != buf.len() {
                return Err(format!("WriteProcessMemory falló en 0x{addr:08X} (escritos {written}/{}), error {}", buf.len(), std::io::Error::last_os_error()));
            }
            Ok(())
        }
        pub fn read_u32(&self, addr: usize) -> Result<u32, String> {
            let mut b = [0u8; 4];
            self.read_exact(addr, &mut b)?;
            Ok(u32::from_le_bytes(b))
        }
        pub fn write_u32(&self, addr: usize, value: u32) -> Result<(), String> {
            self.write_exact(addr, &value.to_le_bytes())
        }
        pub fn read_u64(&self, addr: usize) -> Result<u64, String> {
            let mut b = [0u8; 8];
            self.read_exact(addr, &mut b)?;
            Ok(u64::from_le_bytes(b))
        }
        pub fn write_u64(&self, addr: usize, value: u64) -> Result<(), String> {
            self.write_exact(addr, &value.to_le_bytes())
        }
        /// Cadena de punteros de 32 bits dentro del proceso x86:
        /// `[root_offset, off1, ..., offN]` → root = base+root_offset;
        /// p = u32(root); para cada offset intermedio p = u32(p+off); resultado p+último offset.
        pub fn resolve_chain(&self, chain: &[u32]) -> Result<usize, String> {
            let Some((&root, rest)) = chain.split_first() else { return Err("cadena vacía".into()) };
            let mut ptr = self.module_base.wrapping_add(root as usize);
            if rest.is_empty() { return Ok(ptr); }
            ptr = self.read_u32(ptr)? as usize;
            if ptr == 0 { return Err("puntero raíz nulo (¿el juego aún está cargando?)".into()); }
            for &off in &rest[..rest.len() - 1] {
                ptr = self.read_u32(ptr.wrapping_add(off as usize))? as usize;
                if ptr == 0 { return Err("puntero intermedio nulo (¿carga o cambio de escena?)".into()); }
            }
            Ok(ptr.wrapping_add(*rest.last().unwrap() as usize))
        }
    }
    /// RAII: reanuda y cierra los hilos suspendidos aunque haya errores o pánicos lógicos.
    pub(crate) struct ThreadSuspension { handles: Vec<HANDLE> }
    impl Drop for ThreadSuspension {
        fn drop(&mut self) {
            for h in self.handles.drain(..) { unsafe { ResumeThread(h); CloseHandle(h); } }
        }
    }
}

#[cfg(not(windows))]
mod platform {
    #[derive(Debug)]
    pub struct ProcessMemory { pub pid: u32, pub module_base: usize, pub module_size: u32 }
    impl ProcessMemory {
        pub fn open(_pid: u32, _expected: u32) -> Result<Self, String> { Err("El motor de memoria solo está disponible en Windows.".into()) }
        pub fn read_u32(&self, _addr: usize) -> Result<u32, String> { Err("no disponible".into()) }
        pub fn write_u32(&self, _addr: usize, _v: u32) -> Result<(), String> { Err("no disponible".into()) }
        pub fn read_u64(&self, _addr: usize) -> Result<u64, String> { Err("no disponible".into()) }
        pub fn write_u64(&self, _addr: usize, _v: u64) -> Result<(), String> { Err("no disponible".into()) }
        pub fn resolve_chain(&self, _chain: &[u32]) -> Result<usize, String> { Err("no disponible".into()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn re2_profile_exposes_four_data_mods_and_three_x86_hooks() {
        // 4 escrituras de datos (Salud, BP, Oro, SP) + 3 hooks inline con receta auditada.
        assert_eq!(profile_for(287290).map(|p| p.mods.len()), Some(7));
        for id in ["jjd84fso", "btiie89b", "9qhqe2ql", "9qtu0axl", "7ce0se0e", "l79xdb9y", "7huorm9n"] {
            assert!(NativeRuntime::mod_is_supported(287290, id), "mod {id}");
        }
        // Mega XP sigue siendo una hipótesis sin validar: no se expone.
        assert!(!NativeRuntime::mod_is_supported(287290, "hrqefz6m"));
        assert!(!NativeRuntime::mod_is_supported(2050650, "anything"));
    }
    #[test]
    fn unattached_runtime_refuses_to_activate() {
        let mut rt = NativeRuntime::new();
        let err = rt.set_mod(287290, "jjd84fso", true).unwrap_err();
        assert!(err.contains("No hay sesión"));
        assert_eq!(rt.active_count(), 0);
    }
    #[test]
    fn attach_without_verified_profile_fails_closed() {
        let mut rt = NativeRuntime::new();
        assert!(rt.attach(1234, Some(2050650)).is_err());
        assert!(!rt.is_attached());
    }
}
