-- Crox 1.7 · RE Revelations 2 Steam v5.00 x86 (perfil verificado 287290).
-- Solo lectura. Úsalo con el juego cargado en una partida (no en el menú principal).
local hp1 = crox.read_u32({0x1167EAC, 0x20, 0x1A08})
local max1 = crox.read_u32({0x1167EAC, 0x20, 0x1A0C})
local hp2 = crox.read_u32({0x1167EAC, 0x24, 0x1A08})
local max2 = crox.read_u32({0x1167EAC, 0x24, 0x1A0C})
local bp = crox.read_u32({0x117D120, 0xE88})
local oro = crox.read_u64({0x117D120, 0xBA08})
crox.log(string.format("J1 %d/%d · J2 %d/%d · BP %d · Oro %d", hp1, max1, hp2, max2, bp, oro))
return { hp1 = hp1, max1 = max1, hp2 = hp2, max2 = max2, bp = bp, oro = oro }
