# Crox 1.6 — Fuentes públicas, ejecución de scripts CE en Rust y plan de cobertura de trainers (13 juegos)

Fecha: 2026-12-28. Encargo: subagente trainer-research-16 para el proyecto Crox. Repositorio: C:\Users\Dreitz\Desktop\Projects\Crox (solo lectura; no se modificó ningún archivo del repo). Todos los artefactos de investigación están en %TEMP%\crox_inspect (C:\Users\Dreitz\AppData\Local\Temp\crox_inspect).

---

## 1. Resumen ejecutivo

1. **Se descargaron 19 tablas .CT reales** desde FearlessRevolution con acceso público de invitado (sin registro, sin tokens ajenos; solo HTTP y cookies de sesión propias): 4 de Resident Evil Revelations 2 (raíz de crox_inspect) y 15 de los otros 12 juegos (ct_tables). Los hashes SHA-256 están en el Apéndice A y el inventario en la sección 3.
2. **RE2 = Resident Evil Revelations 2 (Steam 287290, v5.00 x86).** Crox ya tiene 3 mods verificados (Salud, BP, Oro). De los 5 restantes:
   - **No Recargar, Objetos ilimitados, Matar Rápido y Puntos de Habilidad** tienen script/AOB, punto de hook, bytes originales, retorno y lógica de stub extraídos de la tabla Update13 y **confirmados contra el volcado de la build v5.00**. Ninguno se ha ejecutado todavía: son perfiles de hook listos para implementar.
   - **Mega XP** no tiene ningún script público localizado. La tabla Update13 sí contiene punteros de resultado de EXP (pRaidBase2 + 0x4798 y + 0x479C, ambos 4 bytes). Se propone un congelado doble a 9.999.999 cada ~80 ms como **hipótesis a validar en la pantalla de resultados Raid**; no hay hook verificado para Mega XP.
3. **Corrección de offsets (importante):** los campos matches del JSON re2_aobscan_20004.json son **RVAs** (offsets desde la base del módulo), no direcciones virtuales absolutas. El volcado re2_image_20004.bin se leyó desde base y su offset de archivo es la RVA (cabecera PE: ImageBase 0x400000, SizeOfImage 0x1210000, TimeDateStamp 0x5C9057AC). Por tanto **VA = base_del_módulo + RVA**; con base 0x400000 en esta build: hook de daño VA 0x82AFD3, hook de munición VA 0x713585, hook de SP VA 0xA05CFF, hook de objetos VA 0x9951AA. El campo hookRva del JSON es una RVA antigua comentada en la tabla y no coincide con esta build (ok:false en los 22 patrones con RVA esperada); no debe usarse.
4. **Diseño recomendado para Rust:** perfiles curados por juego/build con fingerprint estricto y **stubs estáticos generados en tiempo de compilación o de enable mediante iced-x86 (MIT)**, más un motor de hooks inline propio (scanner AOB con wildcards, allocator cercano, trampolín, relocación x64, parcheo transaccional con rollback). Un extractor **offline** de .CT produce inventario JSON y ayuda a portar los scripts; Crox **no** ejecuta Lua, CET/Manifold ni un intérprete CE general en runtime. No se debe portar el "Bypass Anti Cheat" de RE4 ni exigir REFramework/dinput8.dll para RE Requiem.
5. **Cobertura realista:** para 1.6, RE2 puede llegar a **8/8** (7 con hook propio + Mega XP condicionado a validación en vivo). Para los otros 12 juegos hay **0 controles verificados** hoy en Crox. Hay al menos una .CT pública descargada para 11 de los 12; la excepción es Solo Leveling: ARISE OVERDRIVE (solo trainers, sin CT pública). Tras implementar el motor x64 y portar perfiles manualmente, una horquilla realista es **~60–120 de los 392 controles** (≈15–30%) en varias semanas; no es una promesa y depende de versiones, Lua y licencias. MH Wilds, TLOU2R y Solo Leveling son los de peor relación esfuerzo/cobertura.

---

## 2. Método, límites y cumplimiento

- No se modificó el repositorio Crox; este informe es I+D y diseño.
- Solo se accedió a páginas y adjuntos públicos sin autenticación ni pago. FearlessRevolution sirvió las páginas de hilo y los adjuntos .CT con HTTP 200 como invitado (no se usaron cookies ajenas ni tokens).
- **OpenCheatTables:** opencheattables.com y opencheattables.org devolvieron 403 / "Just a moment..." (Cloudflare). Se agotaron los intentos permitidos (2) y no se intentó eludir el desafío. No hay datos descargados de OCT.
- **GitHub:** la API pública respondió y se consultó el repositorio https://github.com/bbfox0703/Mydev-Cheat-Engine-Tables (público, licencia GPLv3, tablas propias; incluye FF7 Rebirth y FFXVI). No se copió código GPL a Crox (MIT).
- **Wand/WeMod:** solo se consultaron catálogos y metadatos públicos (lista de funciones); no se usaron ni redistribuyeron sus DLL/binarios empaquetados. Las fuentes explotadas para scripts son las .CT comunitarias.
- **Nexus:** no se usó en esta ronda; no se confirmó acceso público sin login para sus descargas.
- No se ejecutó ningún hook, parche ni script en procesos de juego. La verificación de bytes es estática sobre el volcado de memoria existente re2_image_20004.bin y el análisis XML de las .CT.

---

## 3. Fuentes públicas y artefactos descargados

### 3.1 Cómo se obtuvieron

- Página de hilo: https://fearlessrevolution.com/viewtopic.php?t=ID (HTML público; guardado como web_sources/fr_tID.html).
- Adjunto: ./download/file.php?id=ID (resuelto contra https://fearlessrevolution.com/). Todos los .CT descargados abrieron como XML de Cheat Engine.
- Script de descarga reutilizable: web_sources/fr_dl.py; extracción de posts: web_sources/fr_posts.py; resumen de hilos: web_sources/fr_summary.py.

### 3.2 Inventario de .CT descargadas

Raíz %TEMP%\crox_inspect (RE2 / Resident Evil Revelations 2):

| Archivo | Bytes | Hilo FR / adjunto | Contenido relevante |
|---|---:|---|---|
| rerev2_update13_29385.CT | 873.869 | t=1032, adj. 29385 | Tabla Update13; fuente de los hooks de No Recargar, Objetos, Matar Rápido y SP; punteros EXP/SP/BP/Oro |
| rerev2_update12_1395.CT | 862.309 | t=1032, adj. 1395 | Versión Update12 |
| rerev2_hose10_9145.CT | 11.843 | t=1032, adj. 9145 | 8 scripts con RVAs de una build antigua; sin Mega XP |
| rerev2frf.CT | 2.108 | t=27324, adj. 55993 | Tabla de NidasBot v1.0; solo 3 scripts (Salud, Objetos, SP) |

ct_tables\ (otros juegos):

| Archivo | Bytes | Juego | Hilo FR / adjunto | Entradas / scripts |
|---|---:|---|---|---:|
| mafia_definitive_26482.CT | 625.536 | Mafia: Definitive Edition | t=13919, adj. 26482 | 36 / 4 |
| re8_16054_32105.CT | 77.266 | Resident Evil Village | t=16054, adj. 32105 | 43 / 22 |
| re8_simple_74783.CT | 296.268 | Resident Evil Village | t=37409, adj. 74783 | 6 / 3 |
| spiderman_mm_colon_46709.CT | 11.116 | Marvel's Spider-Man: Miles Morales | t=22065, adj. 46709 | 6 / 5 |
| spiderman_mm_n3rve_57594.CT | 1.227 | Marvel's Spider-Man: Miles Morales | t=28077, adj. 57594 | 2 / 2 |
| re4_oyyzj_77162.CT | 46.883 | Resident Evil 4 Remake | t=38560, adj. 77162 | 32 / 18 |
| ffxvi_64192.CT | 275.458 | Final Fantasy XVI | t=31326, adj. 64192 | 172 / 50 |
| ff7rebirth_cielos_67414.CT | 352.527 | Final Fantasy VII Rebirth | t=33423, adj. 67414 | 161 / 73 |
| ff7rebirth_nb_public_79183.CT | 225.787 | Final Fantasy VII Rebirth | t=37653, adj. 79183 | 356 / 114 |
| spiderman2_67282.CT | 13.507 | Marvel's Spider-Man 2 | t=33686, adj. 67282 | 17 / 16 |
| mhwilds_v571_83466.CT | 951.942 | Monster Hunter Wilds | t=34056, adj. 83466 | 823 / 258 |
| tlou2r_68868.CT | 3.574 | The Last of Us Part II Remastered | t=34530, adj. 68868 | 6 / 3 |
| lostsoulaside_neko_72547.CT | 24.438 | Lost Soul Aside | t=36291, adj. 72547 | 40 / 7 |
| requiem_frf_76799.CT | 2.251 | Resident Evil Requiem | t=38386, adj. 76799 | 2 / 2 |
| re9_jenaridev_80686.CT | 10.168 | Resident Evil Requiem | t=38394, adj. 80686 | 13 / 9 |

No se descargaron: adjuntos de punteros MilesMorales_Pointers.CT (46726/46724), save Spider-Man2_save.7z (67283), ItemData_EN.zip (72548), Instant Gun Focus.CT (76874), versiones antiguas de otras tablas, ni los trainers externos de Gamepressure. El relevamiento completo de nombres de scripts/entradas está en ct_survey.txt y ct_survey.json (generados por ct_survey.py).

---

## 4. RE2 (Resident Evil Revelations 2): offsets y scripts para los 5 mods restantes

### 4.1 Convención y verificación

- El volcado re2_image_20004.bin (18.939.904 bytes) es la imagen del módulo leída desde su base (re2_aobscan.py líneas 34–45). Su offset 0 corresponde a la RVA 0. La cabecera PE interna confirma MZ, ImageBase 0x400000, SizeOfImage 0x1210000 y TimeDateStamp 0x5C9057AC.
- Los patrones AOB y las direcciones hook de este informe se expresan como **RVA**. Para escribir en el proceso: VA = module_base + RVA (module_base se obtiene de K32GetModuleInformation; no hardcodear 0x400000 aunque en esta build coincida).
- Comprobación de bytes (script web_sources/verify_rva3.py):
  - RVA 0x42AFD3: F3 0F 2C C0 01 43 04 8B 84 ...
  - RVA 0x313585: 89 47 0C 5F 5E 59 C2 08 00 CC CC 53
  - RVA 0x605CFF: 8B 80 EC 00 00 00 5E C2 04 00 33 C0
  - RVA 0x5951AA: 83 C4 04 84 C0 74 05 83 C8 FF EB 03
  - RVA 0x5951B6: 8B 46 0C 3B C7 76 57 FF 76 04 E8 CB ...
  - RVA 0x315036: 29 86 08 1A 00 00 8B 86 08 1A 00 00
  - RVA 0x2F833D: 80 7C 24 1C 00 89 46 0C 74 0D 85 FF
  - RVA 0x2F40FA: 72 08 5D 5F 32 C0 5B C2 04 00 57 8B
- El patrón de objetos 8B 46 0C 3B C7 ?? ?? FF 76 04 tiene **un único match** en la RVA 0x5951B6 (la secuencia literal 8B 46 0C 3B C7 también aparece en 0x75D65B, pero allí los dos bytes comodín no son 76 57 y no satisface el patrón).

### 4.2 Tabla de los 5 mods

| Mod (ID Crox) | Fuente | AOB (RVA del match) | RVA hook / delta | Bytes originales sobrescritos | RVA retorno | Mecanismo propuesto | Estado |
|---|---|---|---|---|---|---|---|
| No Recargar (9qtu0axl) | Update13, 13_153_Inf_Ammo.asm | 89 47 0C 5F 5E 59 C2 08 00 CC CC 53 @ 0x313585 | 0x313585 / 0 | 5 B: 89 47 0C 5F 5E | 0x31358A | Hook: forzar clip mínimo 1 antes de escribir [edi+0C] | Script localizado, no ejecutado |
| Objetos ilimitados (7ce0se0e) | Update13, newmem6 de itemReadOnUse | 8B 46 0C 3B C7 ?? ?? FF 76 04 @ 0x5951B6 | 0x5951AA / -0xC | 5 B: 83 C4 04 84 C0 | 0x5951AF | Hook: add esp,4; test al,al; si al==0 reponer cantidad para contenedores; popfd; volver al je | Script localizado, no ejecutado |
| Matar Rápido (l79xdb9y) | Update13, 13_5_Scripts.asm | F3 0F 2C C0 01 43 04 @ 0x42AFD3 | 0x42AFD3 / 0 | 7 B: F3 0F 2C C0 01 43 04 | 0x42AFDA | Hook de daño: si la entidad atacada no es jugador, poner daño float 100000.0; copiar instrucciones originales | Script localizado, no ejecutado; offsets de pila a validar |
| Puntos de Habilidad (7huorm9n) | Update13 y NidasBot | 8B 80 EC 00 00 00 5E C2 04 00 @ 0x605CFF | 0x605CFF / 0 | 6 B: 8B 80 EC 00 00 00 | 0x605D05 | Hook: mov dword [eax+0xEC],99; mov eax,[eax+0xEC] | Script localizado, no ejecutado |
| Mega XP (hrqefz6m) | Sin script público; punteros en Update13 | — | — | — | — | Congelar dwords [RVA 0x117ED54]+0x4798 y +0x479C a 9.999.999 cada ~80 ms | Hipótesis; no validada |

Notas de dirección para base 0x400000 (solo referencia; calcular con module_base real): daño hook VA 0x82AFD3 / retorno 0x82AFDA; munición VA 0x713585 / retorno 0x71358A; SP VA 0xA05CFF / retorno 0xA05D05; objetos VA 0x9951AA / retorno 0x9951AF; pPlayers en RVA 0x1167EAC y 0x1167EB0 (VA 0x1567EAC/0x1567EB0); pRaidBase2 en RVA 0x117ED54 (VA 0x157ED54).

### 4.3 No Recargar (9qtu0axl)

- Script original (tabla Update13, 13_153_Inf_Ammo.asm): aobscanmodule con el patrón de 0x313585; el trampolín de la tabla hace cmp eax,1 / jge original / mov eax,1 y luego ejecuta la instrucción original mov [edi+0C],eax; pop edi; pop esi; salta al retorno (pop ecx; ret 8). Se sobrescriben 5 bytes, dejando intacto el pop ecx de 0x31358A.
- Stub clean-room propuesto (x86, sin clobber de flags relevantes más allá de los cmp):
~~~
.no_reload:
    cmp eax, 1
    jge .orig
    mov eax, 1
.orig:
    mov [edi+0C], eax
    pop edi
    pop esi
    jmp 0x31358A        ; RVA de retorno (relativo al stub)
~~~
- Efecto: el cargador nunca se escribe a 0 al disparar, por lo que no se dispara la recarga. El pop edi/pop esi debe ejecutarse en el stub porque los bytes originales que se reemplazan incluyen esos dos pops. Alternativa no necesaria: parche de 1 byte en RVA 0x2F40FA (72→EB, "Reload With Full Clip"), fuera de los 5 mods.

### 4.4 Puntos de Habilidad (7huorm9n)

- Hook en RVA 0x605CFF, 6 bytes originales 8B 80 EC 00 00 00 (mov eax,[eax+EC]); retorno en RVA 0x605D05 (5E C2 04 00). No hace falta capturar pSkillsBase para este mod: basta escribir 99 en [eax+0xEC] y devolver el valor leído.
~~~
.sp:
    mov dword ptr [eax+0xEC], 99
    mov eax, [eax+0xEC]
    jmp 0x605D05
~~~
- La tabla NidasBot usa 0x63 (99) con la misma instrucción; la tabla Update13 tiene un script Enable que captura pSkillsBase y otro que escribe [eax+EC], pero la versión mínima anterior es suficiente para mostrar SP ilimitado. Validar en la UI de habilidades y en la pantalla de mejoras.

### 4.5 Objetos ilimitados (7ce0se0e)

- AOB del match en RVA 0x5951B6; hook 0xC antes, RVA 0x5951AA (5 bytes 83 C4 04 84 C0 = add esp,4; test al,al); retorno RVA 0x5951AF.
- En la build real, a partir de 0x5951AF están los bytes 74 05 (je +5), 83 C8 FF (or eax,-1), EB 03 (jmp +3). Es decir: tras add esp,4; test al,al, si ZF=0 se ejecuta or eax,-1 y salta; si ZF=1 se salta el or eax,-1 y sigue en 0x5951BA.
- Lógica del stub (equivale al newmem6 de la tabla):
  1. add esp,4; test al,al; jne .back. Si al!=0 se vuelve a 0x5951AF con ZF=0: el je +5 no salta y se ejecuta or eax,-1; jmp +3, como el original.
  2. Si al==0: pushfd; comprobar tipo de contenedor: [esi+5]==2 (ammo pouch), [esi+5]==1 (subweapon), o [esi+4]==301 (hierba), 304 (tourniquet), 305 (desinfectante).
  3. Si aplica: cmp [esi+0C],edi; jg .skip; mov [esi+0C],edi; inc dword [esi+0C]; .skip: popfd; jmp 0x5951AF. Con ZF=1 restaurado, el je +5 salta el or eax,-1 y se continúa en 0x5951BA.
~~~
.items:
    add esp, 4
    test al, al
    jne .back                 ; ZF=0 -> en 0x5951AF el je no salta
    pushfd                    ; ZF=1 (al==0)
    cmp byte ptr [esi+5], 2   ; ammo pouch
    je .apply
    cmp byte ptr [esi+5], 1   ; subweapon
    je .apply
    cmp dword ptr [esi+4], 301
    je .apply
    cmp dword ptr [esi+4], 304
    je .apply
    cmp dword ptr [esi+4], 305
    jne .done
.apply:
    cmp dword ptr [esi+0C], edi
    jg .done
    mov dword ptr [esi+0C], edi
    inc dword ptr [esi+0C]
.done:
    popfd
.back:
    jmp 0x5951AF
~~~
- Cuidado: el hook se activa solo si el patrón con wildcards es único (lo es en la build actual) y si [esi]/[esi+4] tienen la estructura esperada. La comprobación de tipos reduce el riesgo de afectar objetos no previstos; aun así, validar en partida (hierbas, sprays, munición, subarmas) y no aplicarlo a objetos de misión si el juego los modela igual. No usar como fuente el script "easy kill" de hose10 que escribe 0 en [edi+1A08] sin distinguir jugadores.

### 4.6 Matar Rápido (l79xdb9y)

- Hook en RVA 0x42AFD3 con 7 bytes F3 0F 2C C0 01 43 04 (cvttss2si eax,xmm0; add [ebx+4],eax); retorno RVA 0x42AFDA. La tabla Update13 compara la entidad atacada con los dos punteros de jugador ([pPlayers] y [pPlayers+4], ranuras globales en RVA 0x1167EAC y +4) y, si no es jugador, aplica daño extra vía fadd/fmul sobre el float en [esp+0x2C] y lo recarga en xmm0.
- Propuesta clean-room para "Matar Rápido": mismo punto de hook y comprobación de jugador; si la entidad atacada no es 0, ni p1 ni p2, y el daño actual es un float finito > 0, escribir 100000.0f (0x47C35000) en [esp+0x2C] y movss xmm0,[esp+0x2C]; después ejecutar las dos instrucciones originales y saltar a 0x42AFDA. No modificar si el daño es <= 0 para no convertir misses o eventos sin daño en golpes letales.
~~~
.fastkill:
    push ecx
    mov eax, [esp+0x60]        ; entidad atacada (offset heredado de la tabla/target)
    test eax, eax
    jz .orig
    cmp eax, [pPlayers]        ; dword ptr [base+0x1167EAC]
    je .orig
    cmp eax, [pPlayers+4]      ; dword ptr [base+0x1167EB0]
    je .orig
    mov eax, [esp+0x2C]        ; bits del float de daño
    test eax, 0x7FFFFFFF
    jz .orig                   ; +0.0 / -0.0: no tocar
    test eax, 0x80000000
    jnz .orig                  ; negativo: no tocar
    mov dword ptr [esp+0x2C], 0x47C35000
    movss xmm0, [esp+0x2C]
.orig:
    pop ecx
    cvttss2si eax, xmm0
    add [ebx+4], eax
    jmp 0x42AFDA
~~~
- Advertencia: los offsets [esp+0x60] (entidad) y [esp+0x2C] (daño) provienen de la Versión cubierta por la tabla; el prólogo encaja con la build v5.00, pero deben validarse en vivo antes de exponer el mod. Si la pila cambia, usar el hook solo tras comprobar daño en un enemigo y no en el jugador. Alternativa más conservadora: multiplicar el daño original (como la tabla) en vez de fijar 100000.0.

### 4.7 Mega XP (hrqefz6m): evidencia y plan

- No se encontró script público de Mega XP ni en Update13/Update12, ni en hose10, ni en la tabla de NidasBot v1.0 (solo 3 scripts), ni en el hilo t=32218 (solo trainer de Cheat Evolution sin adjunto). El catálogo público de WeMod sí lista Mega Exp entre 8 cheats, pero es un binario empaquetado que no se usa ni redistribuye.
- En el XML de Update13 existen entradas (no scripts) que apuntan a la EXP de resultado: "EXP gained" ID 2295, Address pRaidBase2, Offset 0x4798, 4 Bytes, con hija ID 3303 también "EXP gained", Offset 0x479C, 4 Bytes. También Money Gained en +0x4788/0x478C/0x4790/0x4794 y SP en pSkillsBase+0xEC.
- pRaidBase2 es una ranura global de puntero en RVA 0x117ED54 (actualmente el motor resuelve cadenas análogas como [0x117D120, 0xE88] para BP y [0x117D120, 0xBA08] para Oro; pRaidBase está en RVA 0x117D120).
- **Plan A (sin hooks, barato):** añadir al motor una operación MemoryOp::FreezeDwords (o FreezeMany) con cadenas [0x117ED54,0x4798] y [0x117ED54,0x479C], ancho U32, objetivo 9.999.999 (o 0x0098967F), reaplicada en cada tick (~80 ms). Si son los contadores de EXP de resultado de los dos personajes, ambos quedan al máximo. Si fueran una pareja low/high de un entero de 64 bits, el valor combinado sería enorme (≈4,29e16) y probablemente se saturaría; validar cuál es la interpretación.
- **Plan B (si el juego recalcula o los campos son efímeros):** capturar el sitio de escritura con un watchpoint hardware propio (registros de depuración DR0–DR3 vía Get/SetThreadContext sobre un hilo y ventana de misión Raid) para localizar la instrucción que suma EXP, y luego crear un hook inline equivalente. No hay hook verificado todavía.
- Criterio de aceptación: en una misión Raid completada, la EXP total de la pantalla de resultados y/o la barra de nivel debe aumentar de forma observable. Si no ocurre, Mega XP queda OFF y no se anuncia como verificado. No validar solo leyendo 0 en reposo.

### 4.8 Otros datos RE2 de interés

- NidasBot (t=27324, adj. 55993) anuncia 8 funciones en el post, pero el .CT solo trae 3 scripts: Infinite Health (83 BE 08 1A 00 00 00 7E 38; fild [esi+1A0C]; fistp [esi+1A08]), Infinite Items (cmp [edi+0C],1; jng; mov eax,[edi+10]; mov [edi+0C],eax) e Infinite Skill Points. No sirve para Mega XP ni Fast Kill.
- hose10 (adj. 9145) tiene RVAs de una build antigua (0x1F8D68, 0x200FD0, 0x7033A5, 0x57ACD6, 0x5E6968) que no aplican a v5.00; su "easy kill" escribe 0 en [edi+1A08] al leer y podría afectar al jugador. Descartado.
- hilo t=32218: trainer externo de Cheat Evolution; sin archivo .CT descargable. No explotable como scripts.
- Scripts de referencia opcionales de Update13 no usados por los 5 mods: ammoClipWriteOnReload (AOB 80 7C 24 1C 00 89 46 0C 74 0D en RVA 0x2F833D), Reload With Full Clip (72 08 5D 5F 32 C0 5B C2 04 00 en RVA 0x2F40FA; parche 72→EB), healthWrite1 (RVA 0x315036), BPPush (RVA 0x55B6AF), healthChkZero2 (RVA 0x26E7C).

---

## 5. Diseño para ejecutar los scripts en Rust

### 5.1 Decisión de arquitectura

Se descarta construir un intérprete completo de Cheat Engine / Auto Assembler o incrustar Lua. Las razones: (a) la superficie de instrucciones y directivas es enorme (alloc, globalalloc, registersymbol, aobscanmodule, createThread, código x86/x64 arbitrario, estructuras, Lua); (b) ejecutar scripts .CT de terceros en runtime es código remoto no confiable; (c) tablas como MH Wilds dependen de Manifold/CET y Lua, fuera de alcance; (d) para los 5 mods de RE2 y los primeros puertos x64 las operaciones necesarias son un subconjunto pequeño y auditable.

**Arquitectura recomendada:** perfiles curados (fingerprint + lista de operaciones declarativas) → runtime propio con scanner AOB, asignador de stubs y hooks inline. Los stubs concretos se generan con iced-x86 (licencia MIT; ensamblador, decoder y BlockEncoder) a partir de plantillas por perfil, o se precompilan como bytes etiquetados. El extractor de .CT es una herramienta **offline de desarrollo** que nunca se envía ni se ejecuta en el proceso del juego; produce JSON y borradores para revisión humana.

### 5.2 Tipos y cambios necesarios sobre runtime.rs

El runtime actual (crates/crox-process/src/runtime.rs, 425 líneas) solo tiene MemoryOp::{FreezeHealthToMax, FreezeValue} y aplica escrituras de datos cada ≥60 ms (tick, líneas 176–195); process::open solo valida SizeOfImage (líneas 311–335); resolve_chain solo lee punteros u32 y solo la imagen principal (líneas 372–383). Para hooks:

- Mantener MemoryOp para congelados de datos y añadir, por ejemplo, MemoryOp::FreezeDwords { chains: &'static [&'static [u32]], width: ValueWidth, target: u64, label: &'static str } para Mega XP.
- Añadir un tipo paralelo para mods de código (no forzar Copy en el estado activo):
~~~
enum ModSpec {
    Memory(MemoryOp),
    Hook(HookSpec),      // AOB + delta + bytes originales + stub + slots de datos
    Patch(PatchSpec),    // parche estático de bytes (p. ej. 72→EB), si se decide exponerlo
}
struct HookSpec {
    aob: &'static [PatternByte], // patrón con wildcards
    delta: i32,                  // RVA_hook = RVA_match + delta
    overwrite_len: u8,           // N: bytes completos de instrucciones (>=5; RE2: 5, 6, 7)
    expected: &'static [u8],     // bytes originales que deben estar presentes
    stub: StubBuilder,           // plantilla + labels + slots de datos (VAs resueltas al activar)
}
~~~
- El mapa active actual (BTreeMap<(u32,String),MemoryOp>) debe pasar a guardar un estado por mod (Off / On(Memory) / On(HookHandle) / Error) y **set_mod(false)** debe llamar a disable y restaurar los bytes originales; hoy solo elimina la entrada (líneas 153–158). **detach()** y **Drop** deben restaurar todos los hooks antes de cerrar el handle (hoy detach líneas 114–120 solo limpia active). Si el proceso ya murió, la restauración falla de forma controlada y se liberan solo los recursos locales.
- operation_for/mod_is_supported deben contemplar ambos tipos. Actualizar los tests de runtime.rs líneas 405–410, que hoy afirman mods.len()==3 y que No Recargar/SP no están soportados.
- Fingerprint: además de SizeOfImage, guardar y comprobar PE TimeDateStamp leído de la cabecera en memoria (base + e_lfanew + 8) y opcionalmente SHA-256 del EXE en disco; añadir exe_name esperado. Para RER2 v5.00: SizeOfImage 0x1210000 y TimeDateStamp 0x5C9057AC.

### 5.3 Capa de proceso y APIs Windows

- Añadir a ProcessMemory: read_bytes/write_bytes genéricos, protect(addr,len,new_protect)->old, alloc(size, prefer_near), free(addr,size), flush_instruction_cache, read_ptr con ancho (u32/u64). La feature windows-sys 0.59 ya declarada en el workspace incluye Win32_System_Memory (VirtualAllocEx, VirtualProtectEx, VirtualFreeEx), Win32_System_Diagnostics_Debug (FlushInstructionCache) y Win32_System_Threading (hilos); puede requerirse añadir VirtualQueryEx (misma feature Memory) y funciones de hilos (OpenThread/SuspendThread/ResumeThread, THREAD_SUSPEND_RESUME) si se implementa la suspensión de hilos.
- Constantes: PAGE_EXECUTE_READWRITE al escribir stubs; restaurar la protección original al parchear el hook; MEM_COMMIT|MEM_RESERVE y MEM_RELEASE para el stub.
- **Allocator cercano:** para un salto relativo E9 rel32 el stub debe estar a ±2 GB del hook (x64) o dentro del rango firmado de 32 bits (x86). Implementar búsqueda con VirtualQueryEx de regiones libres alrededor de la dirección del hook, alineadas a 64 KiB, y reservar con VirtualAllocEx. Si no hay hueco cercano, fallar cerrado (no improvisar saltos que pisen registros). En x64, si overwrite_len >= 14 existe un fallback de salto absoluto de 14 bytes (FF 25 00 00 00 00 + qword); en x86 push imm32; ret ocupa 6 bytes y no vale para hooks de 5. La vía preferente siempre es la asignación cercana.
- x64 requiere ampliar resolve_chain a punteros de 64 bits y a módulos distintos del principal (los scripts usan referencias a módulos por nombre); no es necesario para RE2 pero sí para los 12 restantes.

### 5.4 Scanner AOB

- Parser de patrones: bytes hexadecimales separados por espacios y comodines ??, ** o * (wildcard de un byte). Convertir a una estructura PatternByte::Byte/Wildcard (no a regex en producción).
- Lectura remota por bloques (p. ej. 4 MiB con solapamiento pattern_len-1) de la imagen del módulo; para reducir coste, localizar la sección .text desde las cabeceras PE y escanearla primero; si el patrón no aparece, ampliar a la imagen completa o a las regiones solicitadas. En RE2, el volcado tiene 18,9 MB y los patrones son únicos en la imagen.
- aobscan(module, pattern) / aobscanmodule(module, process, pattern) del argsemántica CE: aobscan busca en toda la memoria del proceso/módulo; aobscanmodule restringe al módulo indicado. En Crox se restringirá al módulo principal del perfil salvo que el perfil declare otro módulo.
- Exigir **exactamente un match**; si hay 0 o >1, error y no se parchea. Aplicar delta, comprobar que hook RVA + overwrite_len no sale de la sección, y verificar que los bytes actuales coinciden con expected. Registrar en diagnóstico la RVA del match y la VA final.

### 5.5 Stubs, hooks inline y relocación

- **Estructura general del stub:** entrada de código generado (ensamblado con iced-x86 o bytes plantilla) que implementa la lógica del mod, ejecuta las instrucciones originales sobrescritas (relocalizadas si es necesario) y salta de vuelta a RVA_retorno = RVA_hook + N. Las direcciones absolutas (RVA de retorno, slots de datos como pPlayers) se resuelven al activar: las relativas se calculan al asignar el stub; las absolutas se parchean como inmediatos o slots.
- **Selección de N (overwrite_len):** decodificar instrucciones desde RVA_hook con iced-x86 hasta que la longitud acumulada sea ≥5; N es la frontera de instrucción alcanzada. En RE2: daño 7 B (2 instrucciones), munición 5 B (1 instrucción), SP 6 B (1 instrucción), objetos 5 B (1 instrucción). Si N>5, rellenar con NOP (0x90) los bytes restantes del parche. No se debe cortar una instrucción por la mitad.
- **Relocación de bytes originales:** en RE2 las instrucciones copiadas son simples (mov, cvttss2si, add, add esp, test al,al) y no contienen ramas relativas ni RIP-relativos; copiarlas y saltar de vuelta basta. En x64 usar iced-x86 BlockEncoder sobre el bloque de instrucciones sobrescritas para reubicar RIP-relativos, llamadas y saltos; si el bloque contiene un salto cuya instrucción continúa fuera del bloque o el encoder no puede garantizar seguridad, abortar la instalación.
- **Parche de 5 bytes:** E9 rel32 al stub + NOPs hasta N. Escribir tras VirtualProtectEx(PAGE_EXECUTE_READWRITE) y llamar FlushInstructionCache(handle, hook_va, N) (y también sobre el stub tras escribirlo).
- **Stubs concretos de RE2:** ver sección 4. Para no recargar, SP y objetos los stubs son autocontenidos; para Fast Kill el stub necesita leer los punteros pPlayers (RVA 0x1167EAC y +4) cuyos valores se leen al activar o en cada uso (p. ej. un slot de datos de 8 bytes con ambas VAs actualizadas o una dirección de slot global). Como pPlayers son punteros que cambian al cargar partida, si se guardan sus valores en el stub hay que refrescarlos o leerlos indirectamente desde [base+0x1167EAC] en cada hook; preferir leer el slot global (base+0x1167EAC es estable).
- **Símbolos y datos:** el equivalente a registersymbol/label se resuelve en tiempo de generación del stub; no hace falta un sistema de símbolos en runtime. Para valores que cambian (pPlayers) se usan slots en la imagen principal o en una página de datos propia.

### 5.6 Ciclo de vida, concurrencia y rollback

1. **Enable:** escanear AOB → validar unicidad y bytes → asignar stub cercano → escribir stub → flush → suspender hilos (recomendado) → guardar bytes originales → VirtualProtectEx RWX en la página del hook → escribir E9+NOPs → flush → restaurar protección → reanudar hilos → releer y verificar los N bytes. Si cualquier paso falla, restaurar lo tocado, liberar stub, devolver error y mantener el mod OFF. 
2. **Disable:** suspender hilos → restaurar los N bytes originales con la protección adecuada → flush → reanudar. **No liberar el stub inmediatamente** tras restaurar: un hilo podría estar aún dentro del stub; es más seguro retirar el stub al detach (o tras un periodo de gracia con los hilos suspendidos). Si se libera, hacerlo con los hilos suspendidos y tras confirmar que el parche ya no está.
3. **Exclusión:** llevar un registro de rangos [RVA, RVA+N) de hooks activos y rechazar solapamientos. No permitir dos mods que parcheen la misma instrucción (p. ej. No Recargar y un parche futuro en la misma zona).
4. **Concurrencia:** parchear código mientras otros hilos ejecutan es una carrera; para una primera versión basta la escritura + flush + verificación con el riesgo documentado, pero para robustez se recomienda enumerar hilos con CreateToolhelp32Snapshot/Thread32First/Thread32Next y suspender los demás hilos (no el actual) con OpenThread(THREAD_SUSPEND_RESUME)+SuspendThread durante la ventana de parcheo, con un guard que garantice ResumeThread. Tener en cuenta que el juego puede crear hilos nuevos. No ejecutar el parcheo en el hilo de UI del juego.
5. **Tick:** solo las operaciones de datos (freezes, Mega XP) se reaplican en tick. Los hooks no se reaplican; si un hook se desactiva, se restaura. Si el juego se cierra, detach/Drop intenta restaurar y libera handles sin entrar en pánico.
6. **Diagnóstico:** contadores de hooks instalados, bytes verificados, últimos errores; la UI debe mostrar OFF y el motivo si el fingerprint/AOB no coincide.

### 5.7 Extractor offline de tablas .CT

Herramienta de desarrollo (Python/script interno, fuera del binario Crox):
- Parsear el XML de Cheat Engine con ElementTree: CheatTable → CheatEntries → CheatEntry recursivo; capturar Description, ID, Address, Type, Offsets, AssemblerScript, LuaScript, CheatEntries hijas.
- Para cada AssemblerScript: separar [ENABLE] y [DISABLE], detectar Lua, extraer con expresiones regulares aobscan/aobscanmodule (nombre, módulo, patrón), alloc/globalalloc (tamaño), labels/registersymbol, líneas de parcheo db, y comentarios de RVA. Guardar un inventario JSON por tabla: sha256 del .CT, hilo/adjunto de origen, lista de scripts con AOBs, hook candidatos y la marca de Lua/CET/anti-cheat.
- El extractor nunca ejecuta el script. Un humano mapea las entradas del inventario a los IDs de mods de Crox, escribe el perfil (AOB, delta, N, stub, datos) y lo valida en vivo. El .CT original y el JSON quedan fuera del repo (o en documentación de procedencia si se decide), nunca se embebe Lua.

### 5.8 Mapeo de operaciones CE/Auto Assembler a Crox

| CE / tabla | Crox |
|---|---|
| [ENABLE] / [DISABLE] | Activación/desactivación transaccional del ModSpec; disable restaura |
| aobscan(module, patrón) | scanner de módulo/regiones con patrón propio; único match obligatorio |
| aobscanmodule(módulo, proceso, patrón) | scanner restringido al módulo (por defecto el principal) |
| alloc(newmem, tamaño, [cerca_de]) | VirtualAllocEx(via allocator cercano, RWX) |
| registersymbol / label / etiquetas | se resuelven al generar el stub; no hay tabla de símbolos en runtime |
| pointer / offsets de CheatEntry | resolve_chain extendido (u32/u64, módulo principal; x64: punteros de 64 bits) |
| freeze / value type | FreezeValue existente o FreezeDwords nuevo (tick ~80 ms) |
| mov, cmp, jcc, add, sub, push, pop, inc, test, pushfd, popfd, cvttss2si, movss, fld/fmul/fstp | instrucciones dentro de stubs iced-x86 o plantillas verificadas |
| db (parche de bytes) | PatchSpec con bytes originales esperados + verificación |
| createThread | no se traduce a CreateRemoteThread desde código arbitrario; los bucles se modelan como tick de datos en Crox |
| Lua / Manifold / CET | fuera de alcance; no se ejecuta ni se embebe |

### 5.9 Por qué no un intérprete general

Un intérprete CE completo requeriría assembler dinámico x86/x64, gestión de secciones de código, memoria ejecutable, símbolos, hilos y Lua; y aun así no cubriría tablas que dependen de frameworks Lua como MH Wilds o de scripts de Patreon. Ejecutar scripts .CT arbitrarios sería además una superficie de riesgo (código de terceros en el proceso del juego). La combinación "extractor offline + perfiles revisados + stubs iced-x86" da el mismo resultado con mucha menos superficie y permite auditar cada hook. Si en el futuro se quiere más generalidad, el paso intermedio sería un DSL propio de operaciones permitidas (scan, patch, hook con plantillas de stub, freeze), no un intérprete de Auto Assembler.

---

## 6. Los otros 12 juegos: fuentes públicas y cobertura realista

Datos de survey en ct_survey.txt; la estimación de cobertura es orientativa y presupone fingerprint correcto, motores x86/x64 implementados y validación en vivo; no cuenta los 3 mods ya verificados de RE2. Para el 1.6, los 12 juegos no llegan a cobertura verificada.

### 6.1 Mafia: Definitive Edition — 7 controles

- Fuente descargada: https://fearlessrevolution.com/viewtopic.php?t=13919 — adj. 26482, mafiade...3.CT, guardada como mafia_definitive_26482.CT (autor de la tabla original: l0wb1t; creditado en la cabecera del script Main Code).
- Contenido: 36 entradas, 4 scripts: "Mafia: Definitive Edition - Main Code" (Lua), DevCheats, NO RELOAD, PatchIDP. Punteros e indicadores de salud/infinita, munición, recarga, temporizador de carrera/posición; hay Lua para parte de la lógica.
- Portabilidad: media; los scripts de munición/salud y punteros pueden portarse a hooks x86-64; los que dependen de Lua se reescriben como operaciones de datos. Estimación: 4–5/7.

### 6.2 Resident Evil Village — 23 controles

- Fuentes descargadas: https://fearlessrevolution.com/viewtopic.php?t=16054 — adj. 32105, re8.CT → re8_16054_32105.CT (43 entradas, 22 scripts) y https://fearlessrevolution.com/viewtopic.php?t=37409 — adj. 74783, re8.CT → re8_simple_74783.CT (6 entradas, 3 scripts: Enable Health, Enable Ammo/Items, Enable Lei).
- La tabla simple (2025/2026, 296 KB) tiene 3 scripts con AOBs claros: healthpointer F3 0F 10 41 14 EB 03 0F 57 C0 0F 5A C8 F3 0F 10 43; ammoreserve 89 71 4C 48 8B 4B 50; lei 89 55 48 48 8B 46 50; usa alloc/globalalloc x64. La tabla antigua t=16054 tiene 22 scripts más (Inf Health, Inf Ammo, Explosives, Lockpicks, Walk Through Walls, No Tank Gun Cooldown, Modify Weapon Power/Fire Rate, Fast Reload, Max Lei, CP cost, Craft/Recipe checks, item pickups, Freeze Enemies, Save/Recall, Score, Mercenary Timer), algunos con Lua.
- Portabilidad: alta-media; la tabla simple es el mejor primer piloto x64 (3 scripts, AOBs cortos). Estimación: 5–10/23.

### 6.3 Marvel's Spider-Man: Miles Morales — 22 controles

- Fuentes descargadas: https://fearlessrevolution.com/viewtopic.php?t=22065 — adj. 46709, milesMorales.CT → spiderman_mm_colon_46709.CT; https://fearlessrevolution.com/viewtopic.php?t=28077 — adj. 57594, MilesMoralesfrf.CT → spiderman_mm_n3rve_57594.CT.
- Realidad: la tabla de t=22065 es una modificación de una tabla de Marvel's Spider-Man Remastered de ColonelRVH; su cabecera interna dice "Marvel's Spider-Man Remastered v1.812.1.0", el autor solo declara operativos God mode, Instant kill y Unlimited Gadget Ammo (5 scripts, 6 entradas) y en el hilo se duda del permiso del autor original. No conviene portarla sin aclarar licencia. La tabla de N3rve solo tiene 2 scripts (Unlimited Gadgets Ammo, Max Combo). Los adjuntos de punteros (46726/46724) no se descargaron. Hay trainers TioEdu/vgtimes y de terceros, no verificados como CT.
- Portabilidad: baja; probablemente 3–5/22 con estas fuentes, y con riesgo de licencia en la tabla modificada. Mejor buscar tabla propia de Miles Morales o hacer ingeniería inversa limpia.

### 6.4 Resident Evil 4 Remake — 57 controles

- Fuentes descargadas: https://fearlessrevolution.com/viewtopic.php?t=38560 — adj. 77162, re4-Oyyzj.CT → re4_oyyzj_77162.CT (32 entradas, 18 scripts; "Resident Evil 4 Remake Gold [STEAM]", probada en Hardcore el 2026-03-14). También existe el hilo de trainer t=23891 sin adjuntos.
- Contenido: "..Deactivate All Scripts", Item ID, "00. Bypass Anti Cheat" (aobscanmodule REprotec + db C3), inf Knife Durability, inf Armor, inf Weapon Clip, inf Grenades, inf Reload Ammo, Aim Cross, no Recoil, Save Number is 1, Freeze Game Timer, inf Craft, compra/venta (Attaché Case, Spinel, Treasure), Lake Monster one-hit. La tabla advierte que puede no funcionar en otras versiones.
- **Exclusión:** no implementar el bypass anti-cheat ni usarlo para saltar protecciones. Sin él, la tabla puede no ser estable en Steam actual; hay que validar versión y límites. Estimación: 12–20/57; x64 con scripts y Lua.
- Alternativa pública: tablas del repositorio bbfox0703 (público, GPLv3) y otras tablas comunitarias; no copiar código GPL a Crox.

### 6.5 Final Fantasy XVI — 26 controles

- Fuente descargada: https://fearlessrevolution.com/viewtopic.php?t=31326 — adj. 64192, ffxvi.CT → ffxvi_64192.CT (172 entradas, 50 scripts; "FINAL FANTASY XVI +10 (Update241012)"). Contenido: enable, undead, skill no cooldown, ignore limit break gauge, inf consumables, ignore ability points, ignore gil, fake materials, teclas de atajos, sprint/walk, game speed, comprobaciones de materiales/UI, etc.
- Fuente alternativa: https://github.com/bbfox0703/Mydev-Cheat-Engine-Tables (público, GPLv3; tablas propias, FFXVI y FF7 Rebirth incluidas; API de GitHub accesible). No se descargaron sus tablas en esta ronda.
- Portabilidad: media; requiere x64, punteros/estructuras de inventario, algunos AOBs con comodines. Estimación: 12–18/26.

### 6.6 Final Fantasy VII Rebirth — 58 controles

- Fuentes descargadas: https://fearlessrevolution.com/viewtopic.php?t=33423 — adj. 67414, ff7rebirth_.CT → ff7rebirth_cielos_67414.CT (161 entradas, 73 scripts; "FINAL FANTASY VII REBIRTH +15 (table Update.8)"); https://fearlessrevolution.com/viewtopic.php?t=37653 — adj. 79183, FF7R_Patreon (v1.0.1)_Public.CT → ff7rebirth_nb_public_79183.CT (356 entradas, 114 scripts; NidasBot; funciones Patreon-exclusive omitidas; cabecera "DO NOT DISTRIBUTE OR SHARE").
- Contenido: la tabla de Cielos tiene scripts de enable, undead, ignorar MP/ATB/sinergia/límite, limit al máximo, invocación y stagger instantáneos, unbridled strength keys, ignorar monedas/materiales, bloqueo perfecto, auto-block, cambio de personaje, etc.; la de NidasBot tiene punteros de jugador, salud, inventario, Damage Modifier, God Mode, Undying, One-Hit Kill, Perfect Block, Bypass MP/ATB/Limit, Instant Magic, No Skill Cooldown, estados benéficos, etc.; buena parte con Lua. Alternativa GitHub bbfox0703 (?); el repo se consultó para FFXVI/FF7R.
- Portabilidad: media-baja por volumen y Lua; no se puede redistribuir la tabla NB ni sus scripts. Estimación: 10–20/58 y solo con bastante trabajo de perfiles.

### 6.7 Marvel's Spider-Man 2 — 22 controles

- Fuente descargada: https://fearlessrevolution.com/viewtopic.php?t=33686 — adj. 67282, Spider-Man2.CT → spiderman2_67282.CT (17 entradas, 16 scripts; también adjunto 67283 save .7z no descargado). Contenido: Air Supply Spider-Bot Jump Jets, Challenge Mysterium Elapsed/Hits, Combat Combo Hits, Combat Damage One Hit Kill, Endurance Health, Timer Task, Upgrade Add/Unlock City Tokens/Hero Tokens/Level/Rare Tech Parts/Skill Points/Tech Parts/XP, Upgrade Use, Use Ability Cooldown, Combat/Full Focus Bar, Camouflage, Mega Venom Blast, Symbiote Surge, Gadgets cooldown. El hilo t=33694 es un trainer sin adjunto.
- Fuente alternativa encontrada (no descargada): Gamepressure, VampTY, "Marvel's Spider-Man 2 Cheat Table (CT for Cheat Engine) v.5022025": https://www.gamepressure.com/download/marvels-spider-man-2-cheat-table-ct-for-cheat-engine-v3022025-mo/zc150cc. Reputación/versión a verificar.
- Portabilidad: media; los scripts x64 de la tabla FR parecen autocontenidos; la versión Non-Steam/v1.31 frente a Steam es riesgo de fingerprint. Estimación: 10–15/22.

### 6.8 Monster Hunter Wilds — 59 controles

- Fuente descargada: https://fearlessrevolution.com/viewtopic.php?t=34056 — adj. 83466, MonsterHunterWilds_v5.7.1_Free.CT → mhwilds_v571_83466.CT (951.942 bytes, 823 entradas, 258 scripts). El hilo tiene otras versiones (v5.6.0, v5.5.0, etc.) no descargadas.
- Realidad: tabla enorme construida sobre framework Lua/CET/Manifold (estados de perfil, UI, teleporter, generación de menús, cientos de scripts con dependencias entre sí). Muchos autores imponen condiciones de no compartir/no usar sus scripts. No es portable con el motor propuesto sin reescribir el framework. Estimación realista: 2–5/59 solo con trabajo manual caso a caso; no recomendable para 1.6.

### 6.9 The Last of Us Part II Remastered — 31 controles

- Fuentes: https://fearlessrevolution.com/viewtopic.php?t=34530 — adj. 68868, tlou-ii.CT → tlou2r_68868.CT (6 entradas, 3 scripts: Toggle Dev Menu F1, Toggle Quick Menu F2/F3, manipulan MenuPTR+C0/80/78/88). El hilo https://fearlessrevolution.com/viewtopic.php?t=34515 es una petición sin tabla (pide salud infinita, one-hit kill, etc.).
- Realidad: no hay cheats de estadísticas directos; solo el menú de desarrollo. No hay fuente pública de script para salud/munición. Estimación: 0–2/31; requiere ingeniería inversa propia o esperar una tabla completa.

### 6.10 Lost Soul Aside — 39 controles

- Fuente descargada: https://fearlessrevolution.com/viewtopic.php?t=36291 — adj. 72547, 失落之魂_Public.ct → lostsoulaside_neko_72547.CT (40 entradas, 7 scripts; "AttachProcess", "GEngine init", "Add Item" con Lua, y scripts de donación; cabecera "未经授权,请勿转载"). El adjunto 72548 ItemData_EN.zip no se descargó. El t=36290 devolvió Cloudflare.
- Contenido: punteros Unreal (GEngine) para velocidades de movimiento, gravedad, salto, etc.; editor de inventario con Lua y datos de objetos. La parte de edición de objetos depende de Lua y archivos externos; los punteros de movimiento podrían servir para unos pocos mods. Estimación: 3–8/39.

### 6.11 Solo Leveling: ARISE OVERDRIVE — 19 controles

- Fuentes: no se encontró .CT pública. https://fearlessrevolution.com/viewtopic.php?t=37372 es un hilo de trainer sin adjuntos (15 posts; "Included in the Cheat Evolution app"; lista God Mode/Ignore Hits, Infinite HP/MP/Stamina/Ultimate Skill Charge/Awakening/Overdrive/Potion, Gold/Hunt Coin/Purple Token, Max on Use Items, One Hit Kill/Crash, multiplicadores, game speed; actualizado el 2026-12-13 a v1.1.110).
- Otras páginas públicas encontradas: Gamepressure trainer v1.1+ Plus 19 https://www.gamepressure.com/download/solo-leveling-arise-overdrive-trainer-v11-plus-19-29062026-updat/z615781 y listado https://www.gamepressure.com/games/solo-leveling-arise-overdrive/mods-trainers/z66e29 (no descargados). En búsquedas previas aparecen trainers FLiNG/Fullcodes y WeMod (solo catálogo); no son scripts portables.
- Estimación: 0/19 con fuentes actuales; haría falta ingeniería inversa propia (y el juego tiene componente online/servicios, con cautela ética). No incluirlo en 1.6.

### 6.12 Resident Evil Requiem — 29 controles

- Fuentes descargadas: https://fearlessrevolution.com/viewtopic.php?t=38386 — adj. 76799, requuimfrf.CT → requiem_frf_76799.CT (2 entradas/2 scripts: No Reload + publicidad); https://fearlessrevolution.com/viewtopic.php?t=38394 — adj. 80686, RE9_JenAriDev_CheatTable_1.1.1.CT → re9_jenaridev_80686.CT (13 entradas, 9 scripts: Ignore Reserved Ammo, No Reload, 999 on pickup + ignore consumption, Walk Key, Increase Inventory Slots, Remove Slot Restrictions, Dupe Items, Enable Stacking Items, Unlock All Crafting Recipes; versión 1.1.1; el adjunto 76874 Instant Gun Focus no se descargó).
- Nota crítica del hilo: la tabla de JenAriDev **requiere dinput8.dll de REFramework para no crashear por el anticheat** y tiene contraseña "re9". Crox no debe incluir ni cargar REFramework/DLL de terceros ni ayudar a evitar el anticheat. Solo cabría reimplementar de forma limpia, si el juego lo permite, scripts de inventario/munición muy concretos en modo offline y sin anticheat saltado. Estimación: 2–5/29 con mucha cautela legal/técnica; el resto fuera de alcance.

### 6.13 Cuadro resumen de cobertura

| Juego | Controles | CTs descargadas | Cobertura estimada (controles) | Prioridad |
|---|---:|---:|---:|---|
| RE2 / Revelations 2 | 8 | 4 (raíz) | 8 (3 verificados + 4 hooks + Mega XP) | 1.6, ya en curso |
| Resident Evil Village | 23 | 2 | 5–10 | Alta (piloto x64) |
| Mafia: Definitive Edition | 7 | 1 | 4–5 | Alta (pocas metas) |
| Spider-Man 2 | 22 | 1 | 10–15 | Alta |
| Final Fantasy XVI | 26 | 1 | 12–18 | Media-alta |
| Resident Evil 4 Remake | 57 | 1 | 12–20 | Media (excluye bypass) |
| Lost Soul Aside | 39 | 1 | 3–8 | Media-baja |
| Final Fantasy VII Rebirth | 58 | 2 | 10–20 | Media-baja (Lua/volumen) |
| Resident Evil Requiem | 29 | 2 | 2–5 | Baja (REFramework/anticheat) |
| Marvel's Spider-Man: Miles Morales | 22 | 2 | 3–5 | Baja (licencia/versión) |
| Monster Hunter Wilds | 59 | 1 | 2–5 | Muy baja (framework) |
| The Last of Us Part II Remastered | 31 | 1 | 0–2 | Muy baja |
| Solo Leveling: ARISE OVERDRIVE | 19 | 0 | 0 | Sin fuente CT |
| **Total otros 12** | **392** | **15** | **~60–120 (≈15–30%)** | — |

La suma por filas da 63–113; redondeo conservador 60–120. Son estimaciones de ingeniería, no resultados medidos. Para 1.6 la cifra realista es RE2 8/8 y 0/392 en los demás; cualquier ampliación a otros juegos necesita primero el motor x64 y fingerprints/versiones verificadas.

---

## 7. Plan de implementación por fases

| Fase | Contenido | Entregable / criterio de aceptación | Esfuerzo orientativo |
|---|---|---|---|
| 0. Hecho | 3 mods de datos RER2 verificados en vivo; 4 CT analizadas; offsets/hooks confirmados contra volcado | 3/8 verificados; este informe | — |
| 1. Mega XP y FreezeDwords | Añadir MemoryOp::FreezeDwords (cadenas U32, objetivo 9.999.999, tick ~80 ms); persistir cadena [0x117ED54]+0x4798/0x479C; probar en pantalla Raid Result | 8/8 si la EXP total sube de forma observable; si no, mantener OFF y registrar evidencia para Plan B (watchpoint) | 1–2 días |
| 2. Motor x86 + 4 hooks RE2 | Dependencia iced-x86 (MIT); ProcessMemory ampliado (protect/alloc/flush); scanner AOB; InlineHook x86; stubs de No Recargar, SP, Objetos y Matar Rápido; lifecycle con restore; ajustar tests/UI; validar en partida | 7/8 verificados (8 con Mega XP); desactivar restaura bytes idénticos; partida estable en transiciones de escena/menús | 3–5 días |
| 3. Base x64 y fingerprints | Punteros u64, resolución de módulos no principales, BlockEncoder x64, allocator cercano ±2 GB, TimeDateStamp/SHA-256 en fingerprint, perfiles genéricos HookSpec/PatchSpec; probar con un proceso de prueba propio y luego con RE Village (3 scripts) | RE Village con perfil verificado en versión concreta; tests unitarios de patrón/encoder/rollback | 1–2 semanas |
| 4. Catálogo de perfiles por juego | Orden: RE Village → Spider-Man 2 → FFXVI → Mafia DE → RE4 (sin bypass) → FF7 Rebirth → Miles Morales (si se aclara licencia) → Lost Soul Aside → RE Requiem (si aplica); por juego: fingerprint, AOBs únicos, validación en vivo, marcar OFF si no coincide | Perfiles nuevos verificados; objetivo realista 60–120 controles adicionales; sin incluir juegos de solo Lua/framework | Varias semanas (3–6) según alcance |
| 5. Calidad y cumplimiento | Registro de procedencia (URL, autor, fecha, versión, sha256 del .CT), revisión clean-room, nada de .CT/Lua/DLL en el instalador, pruebas de regresión, documentación de límites y mensajes de error | Checklist por perfil; auditoría legal básica | Transversal |

Notas de implementación:
- Antes de tocar runtime.rs, actualizar los tests de líneas 405–410 (hoy esperan 3 mods y rechazan SP/No Recargar) y el texto de attach (dice "mods con parche verificado en memoria"). Los tests nuevos deben cubrir: patrón con wildcards, unicidad de match, fallo si hay 2 matches, rollback si falla la verificación, disable restaura bytes, doble enable rechazado, solape rechazado, hook x64 con instrucción RIP-relativa reubicada (iced-x86), allocator cercano.
- Para pruebas sin juego, compilar un pequeño proceso de prueba (no dentro de Crox) con una función AOB conocida, instalar el hook y comprobar retorno; el repo solo debe contener los tests unitarios si el equipo lo decide.
- Cualquier perfil nuevo debe llevar versión del juego y fecha de verificación; si cambia SizeOfImage/TimeDateStamp/SHA-256, Crox se niega a activar. Para los juegos con actualizaciones frecuentes, esperar AOB rotos y volver a verificar.

---

## 8. Riesgos, licencias y advertencias

- **Nada de hooks probado en vivo.** Los stubs de RE2 son lógica extraída/adaptada de las tablas y verificada contra bytes; falta ejecutarlos en partida. Fast Kill depende de offsets de pila de la tabla y es el más sensible; validarlo primero con un enemigo y nunca en modo online.
- **Licencias de tablas:** son obras comunitarias; algunas prohíben distribución (NidasBot: "DO NOT DISTRIBUTE OR SHARE"; Lost Soul Aside: "未经授权,请勿转载"), otras tienen funciones Patreon. No se deben empaquetar .CT, JSON extraídos, scripts ni Lua en Crox. Este informe solo documenta fuentes; para cada perfil conviene atribuir autor/URL y, cuando el código derivado sea sustancial, pedir permiso o reimplementar desde comprensión del mecanismo. El repo bbfox0703 es GPLv3: no copiar su código a Crox MIT.
- **Anti-cheat y terceros:** no se implementa el "Bypass Anti Cheat" de RE4, no se carga REFramework/dinput8.dll para RE Requiem, no se usan DLLs de Wand/WeMod. Si un juego exige eludir protección, queda fuera de alcance.
- **Estabilidad:** parchear código en ejecución sin suspender hilos es intrínsecamente arriesgado; usar suspensión con guard y no liberar stubs mientras puedan estar en uso. Un AOB único no garantiza que la instrucción sea semánticamente la correcta: por eso se valida en vivo y se marca OFF por defecto hasta comprobarlo.
- **Mega XP:** la hipótesis de congelar dos dwords puede no funcionar si el juego recalcula la EXP desde otra variable; no anunciarlo hasta verlo en la pantalla de resultados.

---

## 9. Rutas de artefactos

- Informe: %TEMP%\crox_inspect\trainers_plan_16.md (este archivo).
- .CT RE2: %TEMP%\crox_inspect\rerev2_update13_29385.CT, rerev2_update12_1395.CT, rerev2_hose10_9145.CT, rerev2frf.CT.
- .CT otros juegos: %TEMP%\crox_inspect\ct_tables\ (15 archivos, lista en 3.2 y Apéndice A).
- Survey: %TEMP%\crox_inspect\ct_survey.txt y ct_survey.json; extracción de scripts: %TEMP%\crox_inspect\ct_scripts\ (subconjunto extraído; las .CT contienen todo).
- Evidencia AOB: %TEMP%\crox_inspect\re2_aobscan_20004.json; volcado: %TEMP%\crox_inspect\re2_image_20004.bin; script: re2_aobscan.py.
- Verificación de offsets: %TEMP%\crox_inspect\web_sources\verify_rva3.py (correcto; verify_rva.py y verify_rva2.py quedan obsoletos).
- Páginas de hilos y scripts de apoyo: %TEMP%\crox_inspect\web_sources\fr_t*.html, fr_dl.py, fr_probe.py, fr_posts.py, fr_summary.py, url_extract.py, fr_summary.py, ct_examples.py, etc.
- Informes previos relacionados: %TEMP%\crox_inspect\re2_research.md, re2_fr_thread.md, re2_aobscan_20004.json, wand_data_research.md, runtime_research.md.

---

## Apéndice A — SHA-256 de las .CT descargadas

ct_tables\ (15):
~~~
1761518c8900e98ced03c6a7af528c7b297f5a0fcd00898292dfbbb79d10cee7  ff7rebirth_cielos_67414.CT (352527 B)
adec09f2dcb79227410dc52cd6d21bb9bf9c648971c3fb82c332e7f3832c0d19  ff7rebirth_nb_public_79183.CT (225787 B)
2de682fb88a9db6a56191b4bdb1b8723a8ada2837910d387bb71fa6635655ed1  ffxvi_64192.CT (275458 B)
c8337ce087b8c52923031cc13d80f195c8219c97f4ed2d56963b91202501e3ea  lostsoulaside_neko_72547.CT (24438 B)
58375ce5e623ebc0ac8f9258c5ccedfc8fe612d20aea8920b776541e8f885e19  mafia_definitive_26482.CT (625536 B)
3b4523bca0e23f1b505f407bfb3c6b54c258afd064e7f2c9053e42dfec7a242c  mhwilds_v571_83466.CT (951942 B)
3c066db9098b0f75590eb4991c7520a6485ab9474410eb2a9bdce904ee9ea77a  re4_oyyzj_77162.CT (46883 B)
7f6595290496404d7811af9656493cd8418cd35339ac4d33e93d5315b652db5c  re8_16054_32105.CT (77266 B)
7d010a26beb032b837b8d0aec4320018c1ba1ebd079bfafc255c620e5ddec667  re8_simple_74783.CT (296268 B)
680e89637dcc12eb4580952afd9b008e484fe4438075fe54aa4ae2b874d6db7e  re9_jenaridev_80686.CT (10168 B)
112c4a18e97130745661931da578ffcda7a54be5a2151c643a94898d2c531b7c  requiem_frf_76799.CT (2251 B)
0850e5518269177b229295c87f56d64a7987a1e778378e1a52af7e52ce4279fb  spiderman_mm_colon_46709.CT (11116 B)
9b029ebe2d0512aba1d88c70392ce82672a67145f575dd2eb952e4b5b48bce01  spiderman_mm_n3rve_57594.CT (1227 B)
823fe32f37c2510c7e28cf648384158e3d63981dd90e87ac9fceb7a00dc8291f  spiderman2_67282.CT (13507 B)
316ef2117e09da35ea3762c929a5b8ae4c22c97d476c24f9de3bb9ad2b5980dd  tlou2r_68868.CT (3574 B)
~~~
Raíz (4):
~~~
13b4830c92a46bf3443f5b2d03a100b296d6cb996e3fc796b8c8039fbd298af2  rerev2_hose10_9145.CT (11843 B)
0eab53b35c7119de7cf3094b423573ec7d35c8c260cb5c4be8a93cd4d1e6163f  rerev2_update12_1395.CT (862309 B)
845972877a02299d296ebad47f5f07f1f9dddc3d57beca2ebc6de9200426fe69  rerev2_update13_29385.CT (873869 B)
1c984706c2d6c3169ff0cf79df846612b1d46cf2c3131241fd9864b91de3e907  rerev2frf.CT (2108 B)
~~~

## Apéndice B — URLs principales

- FearlessRevolution (páginas de hilo): 
  - RE2: t=1032, t=27324, t=32218.
  - Mafia DE: t=13919.
  - RE Village: t=16054, t=37409.
  - Spider-Man Miles Morales: t=22065, t=22073, t=28077.
  - RE4 Remake: t=23891, t=38560.
  - FFXVI: t=31326.
  - FFVII Rebirth: t=33423, t=37653.
  - Spider-Man 2: t=33686, t=33694.
  - Monster Hunter Wilds: t=34056.
  - TLOU2R: t=34515, t=34530.
  - Lost Soul Aside: t=36290, t=36291.
  - Solo Leveling: t=37372.
  - RE Requiem: t=38386, t=38394.
  Patrón: https://fearlessrevolution.com/viewtopic.php?t=ID ; adjuntos: https://fearlessrevolution.com/download/file.php?id=ID.
- GitHub: https://github.com/bbfox0703/Mydev-Cheat-Engine-Tables
- OpenCheatTables: https://opencheattables.com/ y https://opencheattables.org/ (bloqueadas por Cloudflare; sin datos).
- Gamepressure: Spider-Man 2 VampTY CT https://www.gamepressure.com/download/marvels-spider-man-2-cheat-table-ct-for-cheat-engine-v3022025-mo/zc150cc ; Solo Leveling trainer https://www.gamepressure.com/download/solo-leveling-arise-overdrive-trainer-v11-plus-19-29062026-updat/z615781 ; listado https://www.gamepressure.com/games/solo-leveling-arise-overdrive/mods-trainers/z66e29
- WeMod (solo catálogo): https://www.wemod.com/cheats/resident-evil-revelations-2-trainers#1

Fin del informe.
