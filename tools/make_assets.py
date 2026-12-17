#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#2fbf71"; ACCENT2 = "#b08d57"; HERO = "fichas"
LABELS = ['MINUTES 1742', 'BAPTISM 1690', 'LEDGER 1820', 'TRAM 1912']; SIDE = [('RECORDS', '5'), ('URGENT', '2'), ('MEAN RISK', '48.5')]
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), hx("#07130c")); d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT) + (52,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT2) + (44,))
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), "ARA 1387 · Historic Cities Archive", font=font(25, True), fill=(240,248,255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(10,16,20) if i == 0 else (225,240,250))
    d.text((52, 118), "Filing cards", font=font(30, True), fill=(240,250,255))
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255,255,255,14), outline=(255,255,255,48), width=2)
    vals = [78, 64, 88, 52]
    if HERO == "fichas":
        for i, lab in enumerate(LABELS):
            x = 84 + (i % 2) * 300; y = 226 + (i // 2) * 216
            d.rounded_rectangle([x, y, x+272, y+182], 18, fill=(255,255,255,20), outline=(255,255,255,70), width=2)
            d.rounded_rectangle([x, y, x+128, y+30], 10, fill=hx(ACCENT) if i % 2 == 0 else hx(ACCENT2))
            d.text((x+22, y+52), lab, font=font(21, True), fill=(255,255,255))
            d.text((x+22, y+86), f"{vals[i]*(0.9+0.1*t):.1f}", font=font(46, True), fill=hx(ACCENT))
            d.rounded_rectangle([x+22, y+146, x+250, y+162], 8, fill=(255,255,255,36))
            d.rounded_rectangle([x+22, y+146, x+22+228*vals[i]/100, y+162], 8, fill=hx(ACCENT2))
    elif HERO == "mapa":
        pts = [(140, 600), (300, 430), (430, 510), (590, 300)]
        for i in range(len(pts)-1):
            for s in range(14):
                x = pts[i][0] + (pts[i+1][0]-pts[i][0]) * s/14; y = pts[i][1] + (pts[i+1][1]-pts[i][1]) * s/14
                d.ellipse([x-4, y-4, x+4, y+4], fill=hx(ACCENT) + (200,))
        for i, (x, y) in enumerate(pts):
            r = 20 + int(4*math.sin(t*6+i))
            d.ellipse([x-r, y-r, x+r, y+r], fill=hx(ACCENT) if i % 2 == 0 else hx(ACCENT2), outline=(255,255,255), width=3)
            d.text((x-40, y+30), LABELS[i], font=font(19, True), fill=(235,245,255))
    elif HERO == "maquete":
        heights = [330, 260, 380, 210]
        for i, lab in enumerate(LABELS):
            x = 96 + i * 148; h = heights[i] * (0.94 + 0.06*t); y = 650 - h
            d.polygon([(x, y), (x+58, y-52), (x+116, y)], fill=hx(ACCENT2))
            d.rounded_rectangle([x, y, x+116, 650], 8, fill=hx(ACCENT) if i % 2 == 0 else hx(ACCENT2))
            for wy in range(int(y)+26, 620, 44):
                d.rounded_rectangle([x+18, wy, x+44, wy+24], 4, fill=(255,240,210,220))
                d.rounded_rectangle([x+68, wy, x+94, wy+24], 4, fill=(255,240,210,160))
            d.text((x+4, 656), lab, font=font(17, True), fill=(240,248,255))
    else:  # vitrine
        for i, lab in enumerate(LABELS):
            x = 84 + (i % 2) * 300; y = 226 + (i // 2) * 216
            d.rounded_rectangle([x, y, x+272, y+182], 22, fill=(255,255,255,16), outline=hx(ACCENT) + (230,) if i < 2 else (255,255,255,80), width=3)
            d.line([(x+18, y+150), (x+120, y+18)], fill=(255,255,255,70), width=10)
            d.ellipse([x+96, y+44, x+176, y+124], fill=hx(ACCENT2) + (210,))
            d.text((x+22, y+136), lab, font=font(21, True), fill=(255,255,255))
            d.text((x+196, y+30), f"{vals[i]:.0f}", font=font(34, True), fill=hx(ACCENT))
    for i, (lab, val) in enumerate(SIDE):
        y = 180 + i * 132
        d.rounded_rectangle([732, y, 1152, y+112], 28, fill=(255,255,255,18), outline=(255,255,255,45))
        d.text((762, y+18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((762, y+48), val, font=font(38, True), fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
