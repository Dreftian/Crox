//! Escáner de patrones de bytes (AOB) con comodines, base para perfiles versionados
//! que localizan instrucciones por firma en lugar de depender de una única RVA.
//! No se aplica todavía a ningún juego: solo es una utilidad verificada con pruebas.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern { pub bytes: Vec<u8>, pub mask: Vec<bool> }

impl Pattern {
    /// Acepta "F3 0F ?? 48 8B" o "F3 0F ? ?? 48". Lanza error si está vacío o mal formado.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut bytes = Vec::new();
        let mut mask = Vec::new();
        for token in text.split_whitespace() {
            if token.len() > 2 { return Err(format!("token AOB inválido: {token}")); }
            if token.chars().all(|c| c == '?') {
                bytes.push(0); mask.push(false);
            } else {
                let b = u8::from_str_radix(token, 16).map_err(|_| format!("byte hexadecimal inválido: {token}"))?;
                bytes.push(b); mask.push(true);
            }
        }
        if bytes.is_empty() { return Err("patrón AOB vacío".into()); }
        Ok(Self { bytes, mask })
    }
    pub fn matches_at(&self, data: &[u8], index: usize) -> bool {
        if index + self.bytes.len() > data.len() { return false; }
        self.mask.iter().enumerate().all(|(i, fixed)| !*fixed || data[index + i] == self.bytes[i])
    }
    /// Devuelve todas las posiciones (offset relativo al inicio de data) donde coincide.
    pub fn find_all(&self, data: &[u8]) -> Vec<usize> {
        if self.bytes.is_empty() || data.len() < self.bytes.len() { return Vec::new(); }
        let first = self.mask.iter().position(|m| *m);
        let mut out = Vec::new();
        let mut i = 0usize;
        let last_start = data.len() - self.bytes.len();
        while i <= last_start {
            if let Some(f) = first {
                if data[i + f] != self.bytes[f] { i += 1; continue; }
            }
            if self.matches_at(data, i) { out.push(i); }
            i += 1;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wildcard_pattern_finds_offsets() {
        let p = Pattern::parse("48 8B ?? ?? F3 0F 10 41 14").unwrap();
        let data = [0x00, 0x48, 0x8B, 0x11, 0x22, 0xF3, 0x0F, 0x10, 0x41, 0x14, 0x90, 0x48, 0x8B, 0xFF, 0xAA, 0xF3, 0x0F, 0x10, 0x41, 0x14];
        assert_eq!(p.find_all(&data), vec![1, 11]);
        assert_eq!(p.find_all(&data[..8]), Vec::<usize>::new());
    }
    #[test]
    fn rejects_bad_tokens_and_empty() {
        assert!(Pattern::parse("").is_err());
        assert!(Pattern::parse("ZZ").is_err());
        assert!(Pattern::parse("123").is_err());
        let p = Pattern::parse("89 55 48").unwrap();
        assert_eq!(p.find_all(&[1, 2, 0x89, 0x55, 0x48, 0x89, 0x55, 0x48]), vec![2, 5]);
    }
}
