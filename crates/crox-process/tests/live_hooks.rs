//! Prueba manual contra un RE Revelations 2 v5.00 en ejecución (ignorada por defecto).
//! Uso: $env:CROX_TEST_PID=<pid>; cargo test -p crox-process --test live_hooks -- --ignored --nocapture
use crox_process::NativeRuntime;
#[test]
#[ignore]
fn live_re2_hooks_install_and_rollback() {
    let pid: u32 = std::env::var("CROX_TEST_PID").expect("CROX_TEST_PID").parse().unwrap();
    let mut rt = NativeRuntime::new();
    let msg = rt.attach(pid, Some(287290)).expect("attach RE2");
    println!("ATTACH: {msg}");
    println!("BEFORE: {:?}", crox_process::runtime::probe_process(pid, 287290));
    for id in ["9qtu0axl", "7ce0se0e", "l79xdb9y", "7huorm9n"] {
        let on = rt.set_mod(287290, id, true);
        println!("ON {id}: {on:?} active={}", rt.active_count());
        assert!(on.is_ok(), "hook ON {id}: {on:?}");
        println!("PROBE_ON {id}: {:?}", crox_process::runtime::probe_process(pid, 287290));
        let off = rt.set_mod(287290, id, false);
        println!("OFF {id}: {off:?} active={}", rt.active_count());
        assert!(off.is_ok(), "hook OFF {id}: {off:?}");
        println!("PROBE_OFF {id}: {:?}", crox_process::runtime::probe_process(pid, 287290));
        assert_eq!(rt.active_count(), 0);
    }
    println!("AFTER: {:?}", crox_process::runtime::probe_process(pid, 287290));
    rt.detach();
}
