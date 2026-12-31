-- Crox 1.7 · fija la salud actual de ambos jugadores a su máximo (escritura única).
-- Requiere perfil RE Revelations 2 verificado y una partida cargada.
-- No escribe si la salud actual es 0 (evita resucitar un jugador derrotado).
local function curar(jugador, cadenaActual, cadenaMax)
  local actual = crox.read_u32(cadenaActual)
  local maximo = crox.read_u32(cadenaMax)
  if actual == 0 or maximo == 0 then
    crox.log(jugador .. ": sin escritura (salud actual o máxima = 0)")
    return actual
  end
  if actual < maximo then
    crox.write_u32(cadenaActual, maximo)
    crox.log(string.format("%s: %d -> %d", jugador, actual, maximo))
  else
    crox.log(string.format("%s: ya al máximo (%d)", jugador, actual))
  end
  return maximo
end
local a = curar("Jugador 1", {0x1167EAC, 0x20, 0x1A08}, {0x1167EAC, 0x20, 0x1A0C})
local b = curar("Jugador 2", {0x1167EAC, 0x24, 0x1A08}, {0x1167EAC, 0x24, 0x1A0C})
return { j1 = a, j2 = b }
