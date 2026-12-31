//! Prueba manual: deja un parche Crox huerfano (simula un cierre abrupto) y comprueba
//! que una nueva sesion lo recupera, lo desactiva y deja los bytes originales del juego.
//! Uso: $env:CROX_TEST_PID=<pid>; cargo test -p crox-process --test live_stale_patch -- --ignored --nocapture
use crox_process::NativeRuntime;
const APP: u32 = 287290;
const MOD: &str = "l79xdb9y"; // Matar Rapido: no lo usa la sesion de la UI durante esta prueba
#[test]
#[ignore]
fn live_stale_crox_patch_is_recovered_and_fully_rolled_back() {
    let pid: u32 = std::env::var("CROX_TEST_PID").expect("CROX_TEST_PID").parse().unwrap();
    let mut first = NativeRuntime::new();
    first.attach(pid, Some(APP)).expect("attach inicial");
    let planted = first.set_mod(APP, MOD, true).expect("plantar parche Crox");
    println!("PLANTADO: {planted}");
    println!("PROBE_ORPHAN: {:?}", crox_process::runtime::probe_process(pid, APP));
    std::mem::forget(first); // sin Drop: queda el salto E9 y el stub huerfanos en el juego
    let orphan = crox_process::runtime::probe_process(pid, APP).expect("probe huerfano");
    let seg = |text: &str| text.split('|').find(|x| x.contains("l79xdb9y[")).unwrap_or("").to_string();
    assert!(seg(&orphan).contains("parche Crox previo"), "probe no detecta parche previo en Matar Rapido: {}", seg(&orphan));
    let mut second = NativeRuntime::new();
    second.attach(pid, Some(APP)).expect("attach de recuperacion");
    let recovered = second.set_mod(APP, MOD, true);
    println!("RECUPERACION ON: {recovered:?}");
    assert!(recovered.is_ok(), "no se recupero el parche huerfano: {recovered:?}");
    assert!(second.mod_is_active(APP, MOD));
    let probe_on = crox_process::runtime::probe_process(pid, APP).expect("probe on");
    println!("PROBE_ON: {probe_on}");
    assert!(seg(&probe_on).contains("parche Crox previo"), "el nuevo parche no esta presente en el sitio: {}", seg(&probe_on));
    let off = second.set_mod(APP, MOD, false);
    println!("OFF: {off:?}");
    assert!(off.is_ok(), "rollback fallo: {off:?}");
    assert_eq!(second.active_count(), 0);
    let after = crox_process::runtime::probe_process(pid, APP).expect("probe final");
    println!("PROBE_OFF: {after}");
    assert!(seg(&after).contains("coincide"), "no se restauraron los bytes originales de Matar Rapido: {}", seg(&after));
    assert!(!seg(&after).contains("previo"), "quedo un parche huerfano tras OFF: {}", seg(&after));
    second.detach();
}