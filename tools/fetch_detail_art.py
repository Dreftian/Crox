import sys, os, urllib.request
sys.path.insert(0, r"C:\Users\Dreitz\.dsh\dsh-runtimes\dsh-primary-runtime\dependencies\python\Lib\site-packages")
from PIL import Image
COV = r"C:\Users\Dreitz\Desktop\Projects\Crox\assets\covers"; EMB = r"C:\Users\Dreitz\Desktop\Projects\Crox\assets\embedded"
HDR = {"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"}
ids = [2050650,3764200,2531310,3378960,287290,2373990,2246340,2515020,2651280,1196590,2909400,1030840,1817190]
for a in ids:
    p = os.path.join(COV, f"{a}_library_hero.jpg")
    if not os.path.exists(p):
        for url in [f"https://cdn.cloudflare.steamstatic.com/steam/apps/{a}/library_hero.jpg", f"https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{a}/library_hero.jpg"]:
            try:
                data = urllib.request.urlopen(urllib.request.Request(url, headers=HDR), timeout=30).read(); open(p, "wb").write(data); break
            except Exception as e: pass
    if os.path.exists(p):
        im = Image.open(p).convert("RGB"); print("OK", a, im.size)
        # downscale to 1280 wide, crop to 16:6.7 banner-ish; keep 1280x440
        tw = 1280; th = round(im.height * tw / im.width); im = im.resize((tw, th), Image.LANCZOS)
        if th > 450:
            top = max(0, (th - 450)//2); im = im.crop((0, top, tw, top+450))
        out = os.path.join(EMB, f"detail_{a}.jpg"); im.save(out, quality=82, optimize=True)
        print("  ->", im.size, os.path.getsize(out))
    else: print("MISSING", a)