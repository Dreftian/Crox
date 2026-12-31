//! Prueba manual contra un proceso real: cargo test -p crox-process --test live_lua -- --ignored --nocapture
//! Requiere CROX_TEST_PID con un RE Revelations 2 abierto (Steam 287290).
use crox_process::LuaEngine;

#[test]
#[ignore]
fn lua_reads_header_from_real_process() {
    let pid: u32 = std::env::var("CROX_TEST_PID").expect("CROX_TEST_PID").parse().expect("pid");
    let mut e = LuaEngine::new().expect("lua");
    let out = e.run_for_process(pid, 287290, r#"
        local base = crox.base()
        local mz = crox.read_u32({0})
        crox.log(string.format("base=0x%X", base))
        return "MZ=" .. tostring(mz)
    "#).expect("script should run on verified process");
    println!("{out}");
    assert!(out.contains("MZ=9460301") && out.contains("base=0x400000"), "cabecera MZ inesperada: {out}");
}
