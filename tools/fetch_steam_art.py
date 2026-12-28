import json, os, sys, urllib.request
sys.path.insert(0, r"C:\Users\Dreitz\.dsh\dsh-runtimes\dsh-primary-runtime\dependencies\python\Lib\site-packages")
from PIL import Image
OUT = r"C:\Users\Dreitz\Desktop\Projects\Crox\assets\covers"
os.makedirs(OUT, exist_ok=True)
APPIDS = [
  # Installed library (13 from screenshot)
  2050650, 3764200, 2531310, 3378960, 287290, 2373990, 2246340, 2515020, 2651280, 1196590, 2909400, 1030840, 1817190,
  # Hero / storefront
  4115450, 1091500, 2272360,
  # Popular
  394360, 1623730, 1245620, 739630, 1304930,
  # Recently updated
  1285190, 1272320, 1657630, 5489350, 2248760, 1286680,
]
HDR = {"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"}
def fetch(url, dest):
    if os.path.exists(dest) and os.path.getsize(dest) > 2000: return True
    try:
        req = urllib.request.Request(url, headers=HDR)
        with urllib.request.urlopen(req, timeout=20) as r:
            data = r.read()
        if len(data) < 2000: return False
        with open(dest, "wb") as f: f.write(data)
        return True
    except Exception as e:
        print("FAIL", url, e); return False
ok = 0
for appid in APPIDS:
    baseurl = f"https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{appid}"
    hdr = os.path.join(OUT, f"{appid}_header.jpg")
    got_h = fetch(f"{baseurl}/header.jpg", hdr)
    cap = os.path.join(OUT, f"{appid}_capsule.jpg")
    got_c = fetch(f"{baseurl}/capsule_616x353.jpg", cap)
    if not got_c:
        # fallback: use header itself as capsule
        if got_h:
            import shutil; shutil.copyfile(hdr, cap); got_c = True
    if got_h and got_c:
        ok += 1
        hsize = Image.open(hdr).size
        csize = Image.open(cap).size
        print("OK", appid, "header", hsize, "capsule", csize)
    else:
        print("MISSING", appid, got_h, got_c)
print("TOTAL_OK", ok, "of", len(APPIDS))