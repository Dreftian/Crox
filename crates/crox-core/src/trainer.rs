use crate::model::ModEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrainerStatus {
    Detached,
    Attached { game_id: String, pid: Option<u32>, mode: String },
}

/// Clean Rust abstraction replacing Wand's `TrainerHost_*.exe` + `TrainerLib_*.dll`.
/// Implementations can bind to legitimate local modding APIs, save editors, or simulations.
pub trait TrainerBackend {
    fn name(&self) -> &str;
    fn status(&self) -> &TrainerStatus;
    fn attach(&mut self, game_id: &str, pid: Option<u32>) -> Result<(), String>;
    fn detach(&mut self);
    fn apply_mod(&mut self, entry: &ModEntry) -> Result<String, String>;
}

/// Default safe backend: manages state locally with zero process memory injection.
pub struct SafeLocalBackend {
    status: TrainerStatus,
}

impl Default for SafeLocalBackend {
    fn default() -> Self {
        Self { status: TrainerStatus::Detached }
    }
}

impl TrainerBackend for SafeLocalBackend {
    fn name(&self) -> &str {
        "SafeLocalBackend (modo seguro sin inyección)"
    }

    fn status(&self) -> &TrainerStatus {
        &self.status
    }

    fn attach(&mut self, game_id: &str, pid: Option<u32>) -> Result<(), String> {
        self.status = TrainerStatus::Attached {
            game_id: game_id.to_string(),
            pid,
            mode: if pid.is_some() { "proceso detectado (solo lectura)" } else { "sesión simulada" }.to_string(),
        };
        Ok(())
    }

    fn detach(&mut self) {
        self.status = TrainerStatus::Detached;
    }

    fn apply_mod(&mut self, entry: &ModEntry) -> Result<String, String> {
        Ok(format!("Mod registrado localmente: {} ({})", entry.name_es, entry.hotkey))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::curated_catalog;

    #[test]
    fn safe_backend_lifecycle() {
        let mut backend = SafeLocalBackend::default();
        assert_eq!(backend.status(), &TrainerStatus::Detached);
        backend.attach("cyberpunk-2077", Some(1234)).unwrap();
        assert!(matches!(backend.status(), TrainerStatus::Attached { pid: Some(1234), .. }));
        let st = curated_catalog();
        let msg = backend.apply_mod(&st[0].mods[0]).unwrap();
        assert!(msg.contains("registrado localmente"));
        backend.detach();
        assert_eq!(backend.status(), &TrainerStatus::Detached);
    }
}
