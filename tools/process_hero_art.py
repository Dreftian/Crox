import sys, os
sys.path.insert(0, r"C:\Users\Dreitz\.dsh\dsh-runtimes\dsh-primary-runtime\dependencies\python\Lib\site-packages")
from PIL import Image, ImageDraw, ImageFont, ImageFilter
COV = r"C:\Users\Dreitz\Desktop\Projects\Crox\assets\covers"
EMB = r"C:\Users\Dreitz\Desktop\Projects\Crox\assets\embedded"
W,H = 884,496
def cover(path, size=(W,H)):
    im = Image.open(path).convert("RGB"); tw,th=size; r=max(tw/im.width, th/im.height)
    nw,nh = int(round(im.width*r)), int(round(im.height*r)); im=im.resize((nw,nh), Image.LANCZOS)
    x=(nw-tw)//2; y=(nh-th)//2; return im.crop((x,y,x+tw,y+th))
# 1) Cyberpunk: official Night City screenshot #15 + official transparent logo
h = cover(os.path.join(COV,"shots_1091500","15.jpg")).convert("RGBA")
logo = Image.open(os.path.join(COV,"1091500_logo.png")).convert("RGBA")
bbox = logo.getchannel("A").getbbox(); logo = logo.crop(bbox)
lw = 380; lh = int(logo.height * lw / logo.width); logo = logo.resize((lw,lh), Image.LANCZOS)
lx = 38; ly = H - lh - 34
# subtle soft shadow behind logo to lift it from the street
sh = Image.new("RGBA",(W,H),(0,0,0,0)); sh.paste((0,0,0,150), (lx+3,ly+4,lx+3+lw,ly+4+lh), logo)
sh = sh.filter(ImageFilter.GaussianBlur(5)); h = Image.alpha_composite(h, sh)
h.alpha_composite(logo, (lx,ly)); h.convert("RGB").save(os.path.join(EMB,"hero_1091500.jpg"), quality=90)
# 2) Phantom Blade Zero: rainy bridge official screenshot #6 + spaced serif title
h = cover(os.path.join(COV,"shots_4115450","6.jpg")).convert("RGBA")
layer = Image.new("RGBA",(W,H),(0,0,0,0)); dr = ImageDraw.Draw(layer)
title = "PHANTOM BLADE ZERO"; fsize = 25; tracking = 7
font = ImageFont.truetype(r"C:\Windows\Fonts\georgia.ttf", fsize)
tw = sum(dr.textlength(ch, font=font) for ch in title) + tracking*(len(title)-1)
tx = 42; ty = H - 76
x = tx
for ch in title:
    dr.text((x+2, ty+2), ch, font=font, fill=(0,0,0,150))
    x += dr.textlength(ch, font=font) + tracking
x = tx
for ch in title:
    dr.text((x, ty), ch, font=font, fill=(246,247,243,245))
    x += dr.textlength(ch, font=font) + tracking
h = Image.alpha_composite(h, layer); h.convert("RGB").save(os.path.join(EMB,"hero_4115450.jpg"), quality=90)
# 3) Sidebar icons: original UI squashes each 460x215 header into its 21x21 tile
ids = [2050650,3764200,2531310,3378960,287290,2373990,2246340,2515020,2651280,1196590,2909400,1030840,1817190,4115450,1091500,2272360,394360,1623730,1245620,739630,2622380,3164330,1272320,1657630,5489350,2248760,1304930]
CACHE = os.path.join(COV, "steam_icons")  # 32x32 icons cached by the Steam client (exact source used by Wand)
for a in ids:
    cached = os.path.join(CACHE, f"{a}.jpg")
    src = cached if os.path.exists(cached) else os.path.join(EMB, f"{a}.jpg")
    im = Image.open(src).convert("RGB").resize((84,84), Image.LANCZOS)
    im.save(os.path.join(EMB, f"icon_{a}.jpg"), quality=96)
# preview sheet of new heroes
sheet = Image.new("RGB",(3*450+10, 270),(24,26,30))
for i,a in enumerate([4115450,1091500,2272360]):
    im = Image.open(os.path.join(EMB, f"hero_{a}.jpg")).resize((442,248), Image.LANCZOS)
    sheet.paste(im, (8+i*448, 10))
sheet.save(os.path.join(r"C:\Users\Dreitz\AppData\Local\Temp\crox_inspect", "new_heroes.jpg"), quality=92)
print("hero_4115450", os.path.getsize(os.path.join(EMB,"hero_4115450.jpg")), "hero_1091500", os.path.getsize(os.path.join(EMB,"hero_1091500.jpg")))
print("icons", len(ids))