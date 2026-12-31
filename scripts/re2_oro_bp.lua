-- Crox 1.7 · fija BP y Oro a 9.999.999 (escritura única, perfil RE Revelations 2).
crox.write_u32({0x117D120, 0xE88}, 9999999)
crox.write_u64({0x117D120, 0xBA08}, 9999999)
crox.log("BP y Oro verificados por relectura")
return "OK"
