-- Sonda de solo lectura: comprueba el enlace con el proceso y lee la cabecera PE.
local base = crox.base()
local mz = crox.read_u32({0})
crox.log(string.format("base=0x%X", base))
return "MZ=" .. tostring(mz)
