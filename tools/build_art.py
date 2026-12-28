import os, sys
sys.path.insert(0, r"C:\Users\Dreitz\.dsh\dsh-runtimes\dsh-primary-runtime\dependencies\python\Lib\site-packages")
from PIL import Image
SRC = r"C:\Users\Dreitz\Desktop\Projects\Crox\assets\covers"
DST = r"C:\Users\Dreitz\Desktop\Projects\Crox\assets\embedded"
os.makedirs(DST, exist_ok=True)
def cover_crop(im, tw, th):
    sw, sh = im.size
    scale = max(tw/sw, th/sh)
    nw, nh = int(round(sw*scale)), int(round(sh*scale))
    im = im.resize((nw, nh), Image.LANCZOS)
    l = (nw - tw)//2; t = (nh - th)//2
    return im.crop((l, t, l+tw, t+th))
ROW_APPIDS = [2050650,3764200,2531310,3378960,287290,2373990,2246340,2515020,2651280,1196590,2909400,1030840,1817190,4115450,1091500,2272360,394360,1623730,1245620,739630,3164330,1272320,1657630,5489350,2248760,1304930]
CAPSULE_ROWS = {1623730: "1623730_capsule.jpg", 1272320: "1272320_capsule.jpg"}
for a in ROW_APPIDS:
    src = os.path.join(SRC, CAPSULE_ROWS.get(a, f"{a}_header.jpg"))
    im = Image.open(src).convert("RGB")
    out = cover_crop(im, 396, 188)
    dest = os.path.join(DST, f"{a}.jpg")
    out.save(dest, "JPEG", quality=88, optimize=True, progressive=False)
    print("row", a, os.path.getsize(dest), Image.open(dest).size)
HERO_SRC = {4115450: "4115450_capsule.jpg", 1091500: "1091500_hero_src.jpg", 2272360: "2272360_capsule.jpg"}
for a, fn in HERO_SRC.items():
    im = Image.open(os.path.join(SRC, fn)).convert("RGB")
    out = cover_crop(im, 884, 496)
    dest = os.path.join(DST, f"hero_{a}.jpg")
    out.save(dest, "JPEG", quality=88, optimize=True, progressive=False)
    print("hero", a, os.path.getsize(dest), Image.open(dest).size)
total = sum(os.path.getsize(os.path.join(DST,f)) for f in os.listdir(DST))
print("TOTAL_BYTES", total)