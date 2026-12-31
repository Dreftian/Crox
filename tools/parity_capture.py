#!/usr/bin/env python3
"""Capturador y comparador automatico Wand 12.82.0 vs Crox (Windows).

Uso:  python tools/parity_capture.py [--out docs/paridad] [--only wand|crox]
Requisitos: Windows, Pillow y numpy (incluidos en el runtime de DSH).
LIMITACION CONOCIDA: los clics/arrastres sinteticos pueden dejar ventanas Electron/egui sin responder; reiniciar las apps antes de una ejecucion completa y verificar cada captura. En esta maquina la evidencia final se completo con CUA.\n\nRestaura y coloca ambas ventanas a 1440x825, recorre cada pantalla con clics
dirigidos a ventana (PostMessage) y captura con PrintWindow. No modifica el
estado de mods del juego ni envia entradas al juego.
"""
import argparse, ctypes, json, os, sys, time, shutil
from ctypes import wintypes as w
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import numpy as np

u = ctypes.windll.user32; gdi = ctypes.windll.gdi32
u.SetProcessDPIAware()
WM_MOUSEMOVE=0x200; WM_LBUTTONDOWN=0x201; WM_LBUTTONUP=0x202; WM_MOUSEWHEEL=0x020A

class BMI(ctypes.Structure):
    _fields_=[("biSize",w.DWORD),("biWidth",w.LONG),("biHeight",w.LONG),("biPlanes",w.WORD),("biBitCount",w.WORD),("biCompression",w.DWORD),("biSizeImage",w.DWORD),("biXPelsPerMeter",w.LONG),("biYPelsPerMeter",w.LONG),("biClrUsed",w.DWORD),("biClrImportant",w.DWORD)]

def find_windows():
    res={}
    CB=ctypes.WINFUNCTYPE(ctypes.c_bool,w.HWND,w.LPARAM)
    def cb(h,l):
        if not u.IsWindowVisible(h): return True
        b=ctypes.create_unicode_buffer(256); u.GetWindowTextW(h,b,256)
        if b.value in ("Wand","Crox"):
            pid=w.DWORD(); u.GetWindowThreadProcessId(h,ctypes.byref(pid))
            res[b.value]=int(h)
        return True
    u.EnumWindows(CB(cb),0)
    return res

def prepare(hwnd,x=30,y=30,W=1440,H=825):
    u.ShowWindow(hwnd,5); u.ShowWindow(hwnd,9); time.sleep(0.3)
    b=ctypes.create_unicode_buffer(64); u.GetWindowTextW(hwnd,b,64)
    # Wand tiene borde de 8 px por lado; se ajusta el tamano exterior para que el cliente sea 1440x825.
    ow,oh=(W+16,H+8) if b.value=="Wand" else (W,H)
    u.MoveWindow(hwnd,x,y,ow,oh,True); time.sleep(0.6)

def _client(hwnd,x,y):
    r=w.RECT(); u.GetWindowRect(hwnd,ctypes.byref(r)); pt=w.POINT(0,0); u.ClientToScreen(hwnd,ctypes.byref(pt))
    return int(x)-(pt.x-r.left), int(y)-(pt.y-r.top)

def click(hwnd,x,y,pause=0.7):
    if not u.IsWindowVisible(hwnd): u.ShowWindow(hwnd,5); time.sleep(0.3)
    cx,cy=_client(hwnd,x,y); cx=max(0,cx); cy=max(0,cy)
    lp=(cy<<16)|(cx&0xFFFF)
    u.PostMessageW(hwnd,WM_MOUSEMOVE,0,lp); time.sleep(0.03)
    u.PostMessageW(hwnd,WM_LBUTTONDOWN,1,lp); time.sleep(0.05)
    u.PostMessageW(hwnd,WM_LBUTTONUP,0,lp); time.sleep(pause)

def drag(hwnd,x1,y1,x2,y2,steps=12,pause=0.5):
    x1,y1=_client(hwnd,x1,y1); x2,y2=_client(hwnd,x2,y2)
    x1=max(0,min(1439,x1)); x2=max(0,min(1439,x2))
    def lp(x,y): return (int(y)<<16)|(int(x)&0xFFFF)
    u.PostMessageW(hwnd,WM_MOUSEMOVE,0,lp(x1,y1)); time.sleep(0.03)
    u.PostMessageW(hwnd,WM_LBUTTONDOWN,1,lp(x1,y1)); time.sleep(0.05)
    for i in range(1,steps+1):
        u.PostMessageW(hwnd,WM_MOUSEMOVE,1,lp(x1+(x2-x1)*i//steps,y1+(y2-y1)*i//steps)); time.sleep(0.02)
    u.PostMessageW(hwnd,WM_LBUTTONUP,0,lp(x2,y2)); time.sleep(pause)

def wheel(hwnd,x,y,notches):
    cx,cy=_client(hwnd,x,y); pt=w.POINT(cx,cy); u.ClientToScreen(hwnd,ctypes.byref(pt))
    for _ in range(abs(notches)):
        delta=120 if notches>0 else -120
        wp=((delta & 0xFFFF)<<16)
        lp=(pt.y<<16)|(pt.x&0xFFFF)
        u.PostMessageW(hwnd,WM_MOUSEWHEEL,wp,lp); time.sleep(0.12)
    time.sleep(0.4)

def capture(hwnd,path):
    r=w.RECT(); u.GetWindowRect(hwnd,ctypes.byref(r)); W=r.right-r.left; H=r.bottom-r.top
    hdc=u.GetWindowDC(hwnd); mdc=gdi.CreateCompatibleDC(hdc); bmp=gdi.CreateCompatibleBitmap(hdc,W,H); gdi.SelectObject(mdc,bmp)
    ok=u.PrintWindow(hwnd,mdc,2)
    bmi=BMI(); bmi.biSize=ctypes.sizeof(BMI); bmi.biWidth=W; bmi.biHeight=-H; bmi.biPlanes=1; bmi.biBitCount=32
    buf=ctypes.create_string_buffer(W*H*4); gdi.GetDIBits(mdc,bmp,0,H,buf,ctypes.byref(bmi),0)
    im=Image.frombuffer("RGBA",(W,H),buf,"raw","BGRA",0,1).convert("RGB")
    # Recortar solo el area cliente (sin el borde invisible de Windows).
    cr=w.RECT(); u.GetClientRect(hwnd,ctypes.byref(cr)); pt=w.POINT(0,0); u.ClientToScreen(hwnd,ctypes.byref(pt)); r2=w.RECT(); u.GetWindowRect(hwnd,ctypes.byref(r2))
    ox=max(0,pt.x-r2.left); oy=max(0,pt.y-r2.top); im=im.crop((ox,oy,min(W,ox+cr.right),min(H,oy+cr.bottom))); im.save(path)
    gdi.DeleteObject(bmp); gdi.DeleteDC(mdc); u.ReleaseDC(hwnd,hdc); return bool(ok)

class Session:
    def __init__(self,hwnd,out_dir): self.hwnd=hwnd; self.dir=Path(out_dir); self.dir.mkdir(parents=True,exist_ok=True); self.log=[]
    def snap(self,name,wait=0.9):
        if not u.IsWindowVisible(self.hwnd): u.ShowWindow(self.hwnd,5); time.sleep(0.4)
        time.sleep(wait); p=self.dir/f"{name}.png"; ok=capture(self.hwnd,p); self.log.append({"screen":name,"ok":ok}); print(f"  capturado {self.dir.name}/{name}.png (PrintWindow={ok})", flush=True)
    def click(self,x,y,pause=0.7): click(self.hwnd,x,y,pause)
    def drag(self,x1,y1,x2,y2,steps=12,pause=0.5): drag(self.hwnd,x1,y1,x2,y2,steps,pause)
    def wheel(self,x,y,notches): wheel(self.hwnd,x,y,notches)
    def home(self):
        # Escape cierra overlays/modales y Home vuelve al inicio.
        lp=1 | (0x01<<16)
        u.PostMessageW(self.hwnd,0x100,0x1B,lp); u.PostMessageW(self.hwnd,0x101,0x1B,lp); time.sleep(0.35)
        self.click(580,27,0.8); self.click(580,27,1.0)

def run_wand(hwnd,out):
    s=Session(hwnd,Path(out)/"wand")
    print("Wand 12.82.0...", flush=True); s.home()
    s.snap("01_inicio")
    s.click(1078,27,0.8); s.snap("02_menu_perfil"); s.click(1078,27,0.5)
    s.click(1230,375,1.0); s.snap("03_configuracion_general")
    s.click(1405,51,0.6); s.click(580,27,0.9)
    s.click(75,190,1.0); s.snap("04_biblioteca")
    s.drag(1434,200,1434,520,18,0.9); s.snap("05_biblioteca_iniciar_sin_mods")
    s.click(75,86,1.0); s.snap("06_mapas")
    s.click(500,360,1.4); s.snap("07_mapa_explorador")
    s.click(75,226,1.2); s.snap("08_pulse")
    s.click(95,122,1.2); s.snap("09_mejores_momentos")
    # Ficha RE2 desde la lista lateral (puede estar desplazada; usar búsqueda si hace falta).
    s.click(75,158,0.8)  # Wand Pro route
    time.sleep(2.5); s.snap("10_pro_wand_hero")
    s.drag(1434,120,1434,230,14,0.8); s.snap("11_pro_wand_tarjetas")
    s.drag(1434,230,1434,400,16,0.8); s.snap("12_pro_wand_planes")
    s.click(75,190,0.8); s.click(580,27,0.9)
    s.click(120,310,1.4); s.snap("13_ficha_re2")
    s.click(1210,27,3.0); s.snap("14_hazte_pro_overlay")
    return s.log

def run_crox(hwnd,out):
    s=Session(hwnd,Path(out)/"crox")
    print("Crox 1.12.1...", flush=True); s.home()
    s.snap("01_inicio")
    s.click(1114,27,0.9); s.snap("02_menu_perfil"); s.click(1114,27,0.4)
    s.click(1114,27,0.8); s.click(1230,402,1.0); s.snap("03_configuracion_general")
    s.click(1405,51,0.6); s.click(580,27,0.9)
    s.click(75,190,1.0); s.snap("04_biblioteca")
    s.wheel(900,640,-10); s.wheel(900,640,-10); s.snap("05_biblioteca_iniciar_sin_mods")
    s.click(75,82,1.0); s.snap("06_mapas")
    s.click(500,360,1.4); s.snap("07_mapa_explorador")
    s.click(75,226,1.2); s.snap("08_pulse")
    s.click(90,119,1.2); s.snap("09_mejores_momentos")
    s.click(1210,27,1.3); s.snap("14_hazte_pro_overlay")
    s.wheel(720,500,-10); s.wheel(720,500,-10); s.wheel(720,500,-10); s.snap("11_pro_wand_tarjetas")
    for _ in range(7): s.wheel(720,500,-10)
    s.snap("12_pro_planes")
    s.click(1394,40,0.7); s.click(580,27,0.8); s.click(120,436,1.3); s.snap("13_ficha_re2")
    return s.log

def compare(out):
    out=Path(out); comp=out/"comparaciones"; comp.mkdir(exist_ok=True)
    pairs=[("01_inicio","Inicio"),("02_menu_perfil","Menu de perfil"),("03_configuracion_general","Configuracion general"),("04_biblioteca","Biblioteca"),("05_biblioteca_iniciar_sin_mods","Iniciar sin mods"),("06_mapas","Mapas"),("07_mapa_explorador","Explorador de mapa"),("08_pulse","Pulse"),("09_mejores_momentos","Mejores momentos"),("13_ficha_re2","Ficha RE Revelations 2"),("14_hazte_pro_overlay","Hazte Pro / Crox Pro"),("11_pro_wand_tarjetas","Pro: tarjetas")]
    rows=[]; font_path=r"C:\Users\Dreitz\Desktop\Projects\Crox\assets\fonts\Inter-SemiBold.ttf"
    try: font=ImageFont.truetype(font_path,20); small=ImageFont.truetype(font_path,15)
    except Exception: font=ImageFont.load_default(); small=font
    for key,label in pairs:
        wa=out/"wand"/f"{key}.png"; cr=out/"crox"/f"{key}.png"
        if not wa.exists() or not cr.exists():
            rows.append({"pantalla":label,"clave":key,"estado":"captura faltante","mad":None,"pct_distintos":None}); continue
        a=Image.open(wa).convert("RGB"); b=Image.open(cr).convert("RGB")
        if b.size!=a.size: b=b.resize(a.size)
        A=np.asarray(a,dtype=np.int16); B=np.asarray(b,dtype=np.int16)
        mad=float(np.abs(A-B).mean()); pct=float((np.abs(A-B).max(axis=2)>32).mean()*100)
        ga=np.asarray(a.convert("L"),dtype=np.float32); gb=np.asarray(b.convert("L"),dtype=np.float32)
        corr=float(np.corrcoef(ga.flatten(),gb.flatten())[0,1]) if ga.std()>0 and gb.std()>0 else 0.0
        rows.append({"pantalla":label,"clave":key,"estado":"ok","mad":round(mad,2),"pct_distintos":round(pct,2),"correlacion_luma":round(corr,4)})
        W,H=a.size; pad=16; top=46; canvas=Image.new("RGB",(W*2+pad*3,H+top+pad),(14,16,21)); d=ImageDraw.Draw(canvas)
        d.text((pad,12),"WAND 12.82.0",font=font,fill=(255,255,255)); d.text((W+pad*2,12),"CROX 1.12.1",font=font,fill=(255,255,255))
        canvas.paste(a,(pad,top)); canvas.paste(b,(W+pad*2,top)); canvas.save(comp/f"{key}.jpg",quality=82)
    (out/"metricas.json").write_text(json.dumps(rows,ensure_ascii=False,indent=2),encoding="utf-8")
    lines=["# Comparacion automatica Wand 12.82.0 vs Crox 1.12.1","","Generado por `tools/parity_capture.py`. Cada par muestra Wand a la izquierda y Crox a la derecha.","","| Pantalla | MAD (0-255) | Pixeles distintos >32 (%) | Correlacion de luminancia | Comparacion |","|---|---:|---:|---:|---|"]
    for r in rows:
        if r["estado"]=="ok":
            lines.append("| {} | {} | {} | {} | [abrir](comparaciones/{}.jpg) |".format(r["pantalla"],r["mad"],r["pct_distintos"],r["correlacion_luma"],r["clave"]))
        else:
            lines.append("| {} | - | - | - | captura faltante |".format(r["pantalla"]))
    lines+=["","## Lectura honesta","","- MAD y porcentaje de pixeles distintos miden diferencias de imagen, no si una UI es mejor: articulos y fondos distintos (juegos, noticias, arte) tambien cuentan.","- La correlacion de luminancia indica parecido estructural global. Debe subir al alinear jerarquia, tamanos, margenes y color de paneles.","- Las capturas de cada app estan en `wand/` y `crox/`; el estado de cada paso en `sesion.json`.",""]
    (out/"README.md").write_text("\n".join(lines),encoding="utf-8")
    print(f"\nComparativa escrita en {out}; {sum(1 for r in rows if r[chr(101)+chr(115)+chr(116)+chr(97)+chr(100)+chr(111)]==chr(111)+chr(107))}/{len(rows)} pares capturados.", flush=True)
    return rows

def main():
    ap=argparse.ArgumentParser(); ap.add_argument("--out",default="docs/paridad"); ap.add_argument("--only",choices=["wand","crox"],default=None); ap.add_argument("--compare-only",action="store_true"); a=ap.parse_args()
    out=Path(a.out); out.mkdir(parents=True,exist_ok=True)
    if not a.compare_only:
        wins=find_windows(); print("ventanas:",wins,flush=True); log={}
        for key,fn in (("wand",run_wand),("crox",run_crox)):
            if a.only and a.only!=key: continue
            wkey="Wand" if key=="wand" else "Crox"
            if wkey not in wins: print(f"AVISO: no se encontro la ventana {wkey}; se omite",flush=True); continue
            prepare(wins[wkey]); log[key]=fn(wins[wkey],out)
        (out/"sesion.json").write_text(json.dumps(log,ensure_ascii=False,indent=2),encoding="utf-8")
    compare(out)

if __name__=="__main__": main()
