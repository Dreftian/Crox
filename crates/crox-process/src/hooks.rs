//! Crox 1.7: motor propio de hooks inline x86 (RE Revelations 2 v5.00).
//! No usa binarios de Wand/WeMod ni ejecuta Auto Assembler arbitrario: cada receta
//! es una plantilla x86 auditada con bytes esperados, RVA de build y stub corto
//! que devuelve el flujo al juego. La instalacion es transaccional.

use std::ffi::c_void;

#[derive(Debug, Clone, Copy)]
pub struct HookRecipe {
    pub mod_id: &'static str,
    pub label: &'static str,
    pub rva: u32,
    pub overwrite_len: usize,
    pub expected: &'static [u8],
    /// Bytes immediately after the patched region in the verified build. They let
    /// attach/install distinguish a stale Crox trampoline (left by a killed
    /// Crox process) from unrelated code or another tool's hook.
    pub trailer: &'static [u8],
    pub kind: HookKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookKind { NoReload, UnlimitedItems, FastKill, SkillPoints, SkillZeroOnUse, SubWeaponOnThrow }

pub const RE2_HOOKS: &[HookRecipe] = &[
    HookRecipe { mod_id: "9qtu0axl", label: "Sin Recargar", rva: 0x313585, overwrite_len: 5,
        expected: &[0x89, 0x47, 0x0C, 0x5F, 0x5E],
        trailer: &[0x59, 0xC2, 0x08, 0x00, 0xCC, 0xCC, 0x53], kind: HookKind::NoReload },
    HookRecipe { mod_id: "7ce0se0e", label: "Objetos ilimitados", rva: 0x5951AA, overwrite_len: 5,
        expected: &[0x83, 0xC4, 0x04, 0x84, 0xC0],
        trailer: &[0x74, 0x05, 0x83, 0xC8, 0xFF, 0xEB, 0x03], kind: HookKind::UnlimitedItems },
    // Unlimited Items also covers sub-weapons and skills, matching the public table group:
    // those use two different code paths than reading a healing item on use.
    HookRecipe { mod_id: "7ce0se0e", label: "Objetos: uso de habilidades", rva: 0x2DEF3F, overwrite_len: 6,
        expected: &[0x83, 0x78, 0x0C, 0x00, 0x74, 0x11],
        trailer: &[0xF6, 0x40, 0x24, 0x01, 0x74, 0x09], kind: HookKind::SkillZeroOnUse },
    HookRecipe { mod_id: "7ce0se0e", label: "Objetos: lanzar subarma", rva: 0x3152C8, overwrite_len: 5,
        expected: &[0x89, 0x47, 0x0C, 0x85, 0xC0],
        trailer: &[0x7F, 0x19, 0x8B, 0x0D, 0x68, 0xE6, 0x5D, 0x01], kind: HookKind::SubWeaponOnThrow },
    HookRecipe { mod_id: "l79xdb9y", label: "Matar Rapido", rva: 0x42AFD3, overwrite_len: 7,
        expected: &[0xF3, 0x0F, 0x2C, 0xC0, 0x01, 0x43, 0x04],
        trailer: &[0x8B, 0x84, 0x24, 0xFC], kind: HookKind::FastKill },
];

/// True only when the bytes at a recipe site look exactly like the 5-byte E9
/// trampoline written by Crox (relative jump + NOP padding) and the untouched
/// trailer still matches this verified game build. Used to recover after a
/// previous Crox was terminated without running its RAII detach.
pub fn looks_like_crox_patch(recipe: &HookRecipe, bytes: &[u8]) -> bool {
    let tail = recipe.overwrite_len + recipe.trailer.len();
    bytes.len() >= tail
        && recipe.overwrite_len >= 5
        && bytes[0] == 0xE9
        && bytes[5..recipe.overwrite_len].iter().all(|b| *b == 0x90)
        && bytes[recipe.overwrite_len..tail] == *recipe.trailer
}

pub fn recipe_for(mod_id: &str) -> Option<&'static HookRecipe> {
    RE2_HOOKS.iter().find(|r| r.mod_id == mod_id)
}

/// Todas las recetas auditadas que pertenecen a un mod (algunos mods, como
/// Objetos ilimitados, necesitan varios hooks para cubrir todos sus caminos).
pub fn recipes_for(mod_id: &str) -> Vec<&'static HookRecipe> {
    RE2_HOOKS.iter().filter(|r| r.mod_id == mod_id).collect()
}

#[derive(Debug)]
pub struct InstalledHook {
    pub mod_id: &'static str,
    pub label: &'static str,
    pub kind: HookKind,
    pub hook_va: usize,
    pub overwrite_len: usize,
    pub original: Vec<u8>,
    pub stub_addr: usize,
}

fn write_rel32(code: &mut [u8], rel_pos: usize, next_ip: usize, target: usize) -> Result<(), String> {
    let delta = target as i64 - next_ip as i64;
    if delta < i32::MIN as i64 || delta > i32::MAX as i64 {
        return Err(format!("salto rel32 fuera de rango: 0x{next_ip:X} -> 0x{target:X}"));
    }
    code[rel_pos..rel_pos + 4].copy_from_slice(&(delta as i32).to_le_bytes());
    Ok(())
}

fn reserve_jcc(code: &mut Vec<u8>, opcode2: u8) -> usize {
    code.push(0x0F); code.push(opcode2);
    let pos = code.len(); code.extend_from_slice(&[0u8; 4]); pos
}

fn patch_internal(code: &mut [u8], rel_pos: usize, target_pos: usize) {
    let delta = target_pos as i64 - (rel_pos as i64 + 4);
    code[rel_pos..rel_pos + 4].copy_from_slice(&(delta as i32).to_le_bytes());
}

fn emit_jmp_va(code: &mut Vec<u8>, stub_va: usize, target_va: usize) -> Result<(), String> {
    code.push(0xE9);
    let pos = code.len(); code.extend_from_slice(&[0u8; 4]);
    write_rel32(code, pos, stub_va + pos + 4, target_va)
}

/// Genera los bytes x86 del stub. Funcion pura: se prueba con bytes conocidos.
pub fn build_re2_stub(kind: HookKind, module_base: usize, stub_va: usize, ret_va: usize) -> Result<Vec<u8>, String> {
    let base32 = u32::try_from(module_base).map_err(|_| "modulo x86 fuera de rango de 32 bits")?;
    let mut c: Vec<u8> = Vec::with_capacity(128);
    match kind {
        HookKind::NoReload => {
            c.extend_from_slice(&[0x83, 0xF8, 0x01]); // cmp eax,1
            let jge = reserve_jcc(&mut c, 0x8D);      // jge .store
            c.extend_from_slice(&[0xB8, 0x01, 0x00, 0x00, 0x00]); // mov eax,1
            let store = c.len(); patch_internal(&mut c, jge, store);
            c.extend_from_slice(&[0x89, 0x47, 0x0C, 0x5F, 0x5E]); // mov [edi+0C],eax; pop edi; pop esi
            emit_jmp_va(&mut c, stub_va, ret_va)?;
        }
        HookKind::SkillPoints => {
            c.extend_from_slice(&[0xC7, 0x80, 0xEC, 0x00, 0x00, 0x00, 0x63, 0x00, 0x00, 0x00]); // mov dword [eax+EC],99
            c.extend_from_slice(&[0x8B, 0x80, 0xEC, 0x00, 0x00, 0x00]); // mov eax,[eax+EC]
            emit_jmp_va(&mut c, stub_va, ret_va)?;
        }
        HookKind::UnlimitedItems => {
            c.extend_from_slice(&[0x83, 0xC4, 0x04, 0x84, 0xC0]); // add esp,4; test al,al
            let jne_back = reserve_jcc(&mut c, 0x85);
            c.push(0x9C); // pushfd
            c.extend_from_slice(&[0x80, 0x7E, 0x05, 0x02]); // cmp byte [esi+5],2
            let mut to_apply = vec![reserve_jcc(&mut c, 0x84)];
            c.extend_from_slice(&[0x80, 0x7E, 0x05, 0x01]); // cmp byte [esi+5],1
            to_apply.push(reserve_jcc(&mut c, 0x84));
            for id in [301u32, 304, 305] {
                c.extend_from_slice(&[0x81, 0x7E, 0x04]); c.extend_from_slice(&id.to_le_bytes());
                to_apply.push(reserve_jcc(&mut c, 0x84));
            }
            let jne_done = reserve_jcc(&mut c, 0x85);
            let apply = c.len(); for j in to_apply { patch_internal(&mut c, j, apply); }
            c.extend_from_slice(&[0x39, 0x7E, 0x0C]); // cmp [esi+0C],edi
            let jg_done = reserve_jcc(&mut c, 0x8F);
            c.extend_from_slice(&[0x89, 0x7E, 0x0C, 0xFF, 0x46, 0x0C]); // mov [esi+0C],edi; inc dword [esi+0C]
            let done = c.len(); patch_internal(&mut c, jne_done, done); patch_internal(&mut c, jg_done, done);
            c.push(0x9D); // popfd
            let back = c.len(); patch_internal(&mut c, jne_back, back);
            emit_jmp_va(&mut c, stub_va, ret_va)?;
        }
        HookKind::SkillZeroOnUse => {
            // cmp dword [eax+0C], -1 -> je orig (los usos infinitos -1 se respetan)
            c.extend_from_slice(&[0x83, 0x78, 0x0C, 0xFF]);
            let jneg1 = reserve_jcc(&mut c, 0x84);
            // cmp dword [eax+0C], 2 -> jge orig
            c.extend_from_slice(&[0x83, 0x78, 0x0C, 0x02]);
            let jge2 = reserve_jcc(&mut c, 0x8D);
            // mov dword [eax+0C], 2
            c.extend_from_slice(&[0xC7, 0x40, 0x0C, 0x02, 0x00, 0x00, 0x00]);
            let orig = c.len(); patch_internal(&mut c, jneg1, orig); patch_internal(&mut c, jge2, orig);
            emit_jmp_va(&mut c, stub_va, ret_va)?;
        }
        HookKind::SubWeaponOnThrow => {
            // cmp byte [edi+5],1 -> jne orig
            c.extend_from_slice(&[0x80, 0x7F, 0x05, 0x01]);
            let jne_orig = reserve_jcc(&mut c, 0x85);
            // cmp eax,1 -> jge orig
            c.extend_from_slice(&[0x83, 0xF8, 0x01]);
            let jge_orig = reserve_jcc(&mut c, 0x8D);
            // mov eax,1
            c.extend_from_slice(&[0xB8, 0x01, 0x00, 0x00, 0x00]);
            let orig = c.len(); patch_internal(&mut c, jne_orig, orig); patch_internal(&mut c, jge_orig, orig);
            // original: mov [edi+0C],eax; test eax,eax (los flags vuelven al jcc del juego)
            c.extend_from_slice(&[0x89, 0x47, 0x0C, 0x85, 0xC0]);
            emit_jmp_va(&mut c, stub_va, ret_va)?;
        }
        HookKind::FastKill => {
            c.extend_from_slice(&[0x8B, 0x44, 0x24, 0x60, 0x85, 0xC0]); // mov eax,[esp+60]; test eax,eax
            let jz_orig = reserve_jcc(&mut c, 0x84);
            c.extend_from_slice(&[0x3B, 0x05]); c.extend_from_slice(&(base32.wrapping_add(0x1167EAC)).to_le_bytes()); // cmp eax,[pPlayers]
            let je_p1 = reserve_jcc(&mut c, 0x84);
            c.extend_from_slice(&[0x3B, 0x05]); c.extend_from_slice(&(base32.wrapping_add(0x1167EB0)).to_le_bytes()); // cmp eax,[pPlayers+4]
            let je_p2 = reserve_jcc(&mut c, 0x84);
            c.extend_from_slice(&[0x8B, 0x44, 0x24, 0x2C, 0x85, 0xC0]); // mov eax,[esp+2C]; test eax,eax
            let jz2_orig = reserve_jcc(&mut c, 0x84);
            c.extend_from_slice(&[0xF7, 0xC0, 0x00, 0x00, 0x00, 0x80]); // test eax,0x80000000
            let jneg_orig = reserve_jcc(&mut c, 0x85);
            c.extend_from_slice(&[0x25, 0x00, 0x00, 0x80, 0x7F, 0x3D, 0x00, 0x00, 0x80, 0x7F]); // and eax,0x7F800000; cmp eax,0x7F800000
            let jnonfinite_orig = reserve_jcc(&mut c, 0x84);
            // Load the boosted damage constant from a literal embedded in the stub itself.
            // The earlier draft reused [esp+0x2C], which is a game-owned local variable (the original
            // damage float); clobbering it could corrupt caller state. Absolute movss leaves the
            // stack untouched.
            c.extend_from_slice(&[0xF3, 0x0F, 0x10, 0x05]); // movss xmm0, [abs32]
            let const_operand = c.len();
            c.extend_from_slice(&[0u8; 4]);
            let orig = c.len();
            for j in [jz_orig, je_p1, je_p2, jz2_orig, jneg_orig, jnonfinite_orig] { patch_internal(&mut c, j, orig); }
            c.extend_from_slice(&[0xF3, 0x0F, 0x2C, 0xC0, 0x01, 0x43, 0x04]); // original: cvttss2si; add [ebx+4],eax
            emit_jmp_va(&mut c, stub_va, ret_va)?;
            let const_off = c.len();
            let stub32 = u32::try_from(stub_va).map_err(|_| "stub x86 fuera de rango de 32 bits")?;
            let const_va = stub32.checked_add(const_off as u32).ok_or("direccion de constante desbordada")?;
            c[const_operand..const_operand + 4].copy_from_slice(&const_va.to_le_bytes());
            c.extend_from_slice(&100_000.0_f32.to_le_bytes());
            if c.len() > 256 { return Err("stub FastKill excede los 256 bytes reservados".into()); }
        }
    }
    Ok(c)
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::runtime::platform::ProcessMemory;
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{VirtualFreeEx, MEM_RELEASE};

    pub fn install(mem: &ProcessMemory, recipe: &HookRecipe) -> Result<InstalledHook, String> {
        if recipe.expected.len() != recipe.overwrite_len || recipe.overwrite_len < 5 { return Err("receta de hook invalida".into()); }
        let hook_va = mem.module_base.checked_add(recipe.rva as usize).ok_or("VA de hook desbordada")?;
        if recipe.rva as usize + recipe.overwrite_len > mem.module_size as usize { return Err("el hook cae fuera de la imagen del modulo".into()); }
        let raw = mem.read_bytes(hook_va, recipe.overwrite_len + recipe.trailer.len())?;
        let mut original = raw[..recipe.overwrite_len].to_vec();
        if original.as_slice() != recipe.expected {
            if !looks_like_crox_patch(recipe, &raw) {
                return Err(format!("{}: los bytes del juego no coinciden con la build esperada; NO se instala el hook.", recipe.label));
            }
            // Recuperacion segura: el sitio contiene un salto E9 de una instancia
            // anterior de Crox que murio sin restaurar. El trailer intacto confirma
            // la build; restauramos los bytes originales verificados antes de
            // instalar un stub nuevo (el stub antiguo queda huerfano en el juego).
            let threads = mem.suspend_other_threads();
            let old_prot = match mem.protect(hook_va, recipe.overwrite_len, 0x40) {
                Ok(p) => p, Err(e) => { drop(threads); return Err(format!("{}: no se pudo recuperar el parche previo: {e}", recipe.label)); }
            };
            let mut recovered = true; let mut recover_err: Option<String> = None;
            if let Err(e) = mem.write_bytes(hook_va, recipe.expected) { recovered = false; recover_err = Some(e); }
            else if let Err(e) = mem.flush_icache(hook_va, recipe.overwrite_len) { recovered = false; recover_err = Some(e); }
            else { match mem.read_bytes(hook_va, recipe.overwrite_len) { Ok(now) if now == recipe.expected => {}, Ok(_) => { recovered = false; recover_err = Some("la verificacion al recuperar el parche previo fallo".into()); }, Err(e) => { recovered = false; recover_err = Some(e); } } }
            let _ = mem.protect(hook_va, recipe.overwrite_len, old_prot);
            drop(threads);
            if !recovered { return Err(format!("{}: no se pudo recuperar el parche anterior de Crox: {}", recipe.label, recover_err.unwrap_or_default())); }
            // El rollback debe restaurar los bytes reales del juego, no el salto E9 huerfano.
            original = recipe.expected.to_vec();
        }
        let ret_va = hook_va + recipe.overwrite_len;
        let stub_addr = mem.alloc_exec(256)?;
        let stub = match build_re2_stub(recipe.kind, mem.module_base, stub_addr, ret_va) {
            Ok(s) => s, Err(e) => { let _ = mem.free_exec(stub_addr); return Err(e); }
        };
        let rel = stub_addr as i64 - (hook_va as i64 + 5);
        if stub.len() > 256 || rel < i32::MIN as i64 || rel > i32::MAX as i64 {
            let _ = mem.free_exec(stub_addr);
            return Err("stub fuera del alcance rel32 o demasiado grande".into());
        }
        let mut patch = vec![0xE9]; patch.extend_from_slice(&(rel as i32).to_le_bytes()); patch.resize(recipe.overwrite_len, 0x90);
        if let Err(e) = mem.write_bytes(stub_addr, &stub) { let _ = mem.free_exec(stub_addr); return Err(e); }
        if let Err(e) = mem.flush_icache(stub_addr, stub.len()) { let _ = mem.free_exec(stub_addr); return Err(e); }

        let threads = mem.suspend_other_threads();
        let old_prot = match mem.protect(hook_va, recipe.overwrite_len, 0x40) {
            Ok(p) => p, Err(e) => { drop(threads); let _ = mem.free_exec(stub_addr); return Err(e); }
        };
        let mut installed = false; let mut error: Option<String> = None;
        if let Err(e) = mem.write_bytes(hook_va, &patch) { error = Some(e); }
        else if let Err(e) = mem.flush_icache(hook_va, recipe.overwrite_len) { error = Some(e); }
        else {
            match mem.read_bytes(hook_va, recipe.overwrite_len) {
                Ok(now) if now == patch => installed = true,
                Ok(_) => error = Some(format!("{}: la verificacion del parche fallo tras escribir", recipe.label)),
                Err(e) => error = Some(e),
            }
        }
        if !installed { let _ = mem.write_bytes(hook_va, &original); let _ = mem.flush_icache(hook_va, recipe.overwrite_len); }
        let _ = mem.protect(hook_va, recipe.overwrite_len, old_prot);
        drop(threads);
        if !installed { let _ = mem.free_exec(stub_addr); return Err(error.unwrap_or_else(|| format!("{}: no se pudo instalar el hook", recipe.label))); }
        Ok(InstalledHook { mod_id: recipe.mod_id, label: recipe.label, kind: recipe.kind, hook_va, overwrite_len: recipe.overwrite_len, original, stub_addr })
    }

    pub fn disable(mem: &ProcessMemory, h: &InstalledHook) -> Result<(), String> {
        let threads = mem.suspend_other_threads();
        let old_prot = match mem.protect(h.hook_va, h.overwrite_len, 0x40) { Ok(p) => p, Err(e) => { drop(threads); return Err(e); } };
        let res = (|| -> Result<(), String> {
            mem.write_bytes(h.hook_va, &h.original)?;
            mem.flush_icache(h.hook_va, h.overwrite_len)?;
            let now = mem.read_bytes(h.hook_va, h.overwrite_len)?;
            if now != h.original { return Err(format!("{}: no se pudieron restaurar los bytes originales", h.label)); }
            Ok(())
        })();
        let _ = mem.protect(h.hook_va, h.overwrite_len, old_prot);
        drop(threads);
        res
    }

    pub fn release_stub(mem: &ProcessMemory, h: &InstalledHook) {
        // Se libera solo tras restaurar los bytes y fuera de la ventana de parcheo.
        unsafe { let _ = VirtualFreeEx(mem.raw_handle(), h.stub_addr as *mut c_void, 0, MEM_RELEASE); }
        unsafe { let _ = FlushInstructionCache(mem.raw_handle(), std::ptr::null(), 0); }
    }
}

#[cfg(windows)]
pub use win::{disable, install, release_stub};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn re2_has_three_audited_hooks() {
        assert_eq!(RE2_HOOKS.len(), 5);
        for r in RE2_HOOKS { assert_eq!(r.expected.len(), r.overwrite_len); assert!(recipe_for(r.mod_id).is_some()); }
        let items = recipes_for("7ce0se0e");
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].rva, 0x5951AA);
        assert_eq!(items[1].rva, 0x2DEF3F);
        assert_eq!(items[1].overwrite_len, 6);
        assert_eq!(items[2].rva, 0x3152C8);
        assert!(recipe_for("l79xdb9y").is_some());
        assert!(recipe_for("jjd84fso").is_none());
        assert!(recipe_for("7huorm9n").is_none()); // SP ahora es escritura de datos verificada en runtime.rs
        // Regresión 1.10.1: el AOB público con sufijo CC CC 53 apunta a la función B (gasto de munición al disparar).
        // 0x3134BD es la salida de la función A (otra ruta) y no arreglaba «Sin Recargar».
        let nr = recipe_for("9qtu0axl").expect("NoReload");
        assert_eq!(nr.rva, 0x313585);
        assert_eq!(nr.expected, &[0x89, 0x47, 0x0C, 0x5F, 0x5E]);
    }

    #[test]
    fn rel32_math_is_checked() {
        let mut b = [0u8; 4];
        write_rel32(&mut b, 0, 0x1000, 0x1050).unwrap();
        assert_eq!(i32::from_le_bytes(b), 0x50);
        assert!(write_rel32(&mut b, 0, 0x1000, 0x9000_0000).is_err());
    }

    #[test]
    fn noreload_stub_jumps_to_ret() {
        let (base, stub_va, ret) = (0x400000usize, 0x1000_0000usize, 0x400000usize + 0x31358A);
        let a = build_re2_stub(HookKind::NoReload, base, stub_va, ret).unwrap();
        assert_eq!(&a[..3], &[0x83, 0xF8, 0x01]);
        assert_eq!(&a[3..5], &[0x0F, 0x8D]);
        assert_eq!(i32::from_le_bytes(a[5..9].try_into().unwrap()), 5);
        assert_eq!(&a[9..17], &[0xB8, 1, 0, 0, 0, 0x89, 0x47, 0x0C]);
        assert_eq!(&a[17..19], &[0x5F, 0x5E]);
        assert_eq!(a[19], 0xE9);
        let rel = i32::from_le_bytes(a[20..24].try_into().unwrap()) as i64;
        assert_eq!(stub_va as i64 + 24 + rel, ret as i64);
    }

    #[test]
    fn all_stubs_encode_original_and_patches() {
        let base = 0x400000usize; let stub_va = 0x1000_0000usize;
        let sp = build_re2_stub(HookKind::SkillPoints, base, stub_va, base + 0x605D05).unwrap();
        assert_eq!(&sp[..10], &[0xC7, 0x80, 0xEC, 0, 0, 0, 0x63, 0, 0, 0]);
        assert_eq!(&sp[10..16], &[0x8B, 0x80, 0xEC, 0, 0, 0]); assert_eq!(sp[16], 0xE9);
        let items = build_re2_stub(HookKind::UnlimitedItems, base, stub_va, base + 0x5951AF).unwrap();
        assert_eq!(&items[..5], &[0x83, 0xC4, 0x04, 0x84, 0xC0]);
        assert!(items.windows(4).any(|w| w == [0x80, 0x7E, 0x05, 0x02]));
        assert!(items.windows(4).any(|w| w == [0x80, 0x7E, 0x05, 0x01]));
        assert!(items.windows(7).any(|w| w == [0x81, 0x7E, 0x04, 0x2D, 0x01, 0, 0]));
        assert!(items.windows(7).any(|w| w == [0x81, 0x7E, 0x04, 0x30, 0x01, 0, 0]));
        assert!(items.windows(7).any(|w| w == [0x81, 0x7E, 0x04, 0x31, 0x01, 0, 0]));
        assert!(items.windows(4).any(|w| w == [0x89, 0x7E, 0x0C, 0xFF]));
        assert!(items.contains(&0x9C) && items.contains(&0x9D));
        let fk = build_re2_stub(HookKind::FastKill, base, stub_va, base + 0x42AFDA).unwrap();
        assert_eq!(&fk[..4], &[0x8B, 0x44, 0x24, 0x60]);
        assert!(fk.windows(6).any(|w| w == [0x3B, 0x05, 0xAC, 0x7E, 0x56, 0x01]));
        assert!(fk.windows(6).any(|w| w == [0x3B, 0x05, 0xB0, 0x7E, 0x56, 0x01]));
        // The stub must not reuse the game stack local [esp+2C] for its 100000.0f constant.
        assert!(!fk.windows(8).any(|w| w == [0xC7, 0x44, 0x24, 0x2C, 0x00, 0x50, 0xC3, 0x47]));
        assert!(!fk.windows(7).any(|w| w == [0xF3, 0x0F, 0x10, 0x44, 0x24, 0x2C, 0xF3]));
        // It loads xmm0 from an absolute literal embedded at the end of the stub.
        let load = fk.windows(4).position(|w| w == [0xF3, 0x0F, 0x10, 0x05]).expect("movss xmm0,[abs32]");
        let const_off = fk.len() - 4;
        let literal_va = u32::from_le_bytes(fk[load + 4..load + 8].try_into().unwrap()) as usize;
        assert_eq!(literal_va, stub_va + const_off);
        assert_eq!(f32::from_le_bytes(fk[const_off..].try_into().unwrap()), 100_000.0);
        assert!(fk.windows(7).any(|w| w == [0xF3, 0x0F, 0x2C, 0xC0, 0x01, 0x43, 0x04]));
    }
    #[test]
    fn unlimited_items_extra_stubs_cover_skill_and_throw_paths() {
        let base = 0x400000usize; let stub_va = 0x1000_0000usize;
        let sk = build_re2_stub(HookKind::SkillZeroOnUse, base, stub_va, base + 0x2DEF45).unwrap();
        assert_eq!(&sk[..4], &[0x83, 0x78, 0x0C, 0xFF]);
        assert!(sk.windows(7).any(|w| w == [0xC7, 0x40, 0x0C, 0x02, 0x00, 0x00, 0x00]));
        assert_eq!(sk[sk.len() - 5], 0xE9);
        let th = build_re2_stub(HookKind::SubWeaponOnThrow, base, stub_va, base + 0x3152CD).unwrap();
        assert_eq!(&th[..4], &[0x80, 0x7F, 0x05, 0x01]);
        assert_eq!(&th[th.len() - 10..th.len() - 5], &[0x89, 0x47, 0x0C, 0x85, 0xC0]);
        assert_eq!(th[th.len() - 5], 0xE9);
        // El testigo de retorno no debe coincidir con los bytes originales del juego.
        assert_ne!(&sk[..6], &[0x83, 0x78, 0x0C, 0x00, 0x74, 0x11]);
        assert_ne!(&th[..5], &[0x89, 0x47, 0x0C, 0x85, 0xC0]);
    }

}
