"""Style preview composer: one 1600x900 four-panel picture per style.

Splits a generated 2x2 concept grid into its four panels (finds the white
gutters), swaps in real Evani.dev renders where a style has them, and lays
the four panels out the same way for every style:
  top-left landscape, top-right racer, bottom-left platformer, bottom-right town.
Each panel carries a small honest tag: "Evani.dev render" or "Style concept".
Also writes a 600 px wide thumbnail.

  python compose.py <plan.json> <out dir>

plan.json: {"WK01": {"grid": "source/WK01-v1.png",
                     "real": {"landscape": {"file": "...png", "crop": [x0,y0,x1,y1]}}}, ...}
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

W, H = 1600, 900
GUT = 8
BG = (14, 14, 18)
SCENES = ["landscape", "racer", "platformer", "town"]
PW = (W - GUT * 3) // 2
PH = (H - GUT * 3) // 2


def font(size):
    for f in ("C:/Windows/Fonts/segoeuib.ttf", "C:/Windows/Fonts/arialbd.ttf"):
        try:
            return ImageFont.truetype(f, size)
        except OSError:
            pass
    return ImageFont.load_default()


def white_runs(profile, n, thresh):
    """Indices where the line is mostly near-white."""
    return [i for i in range(n) if profile[i] >= thresh]


def split_grid(img):
    img = img.convert("RGB")
    w, h = img.size
    px = img.load()
    step = 4

    def is_white(p):
        return p[0] > 235 and p[1] > 235 and p[2] > 235

    col = [sum(is_white(px[x, y]) for y in range(0, h, step)) / (h / step) for x in range(w)]
    row = [sum(is_white(px[x, y]) for x in range(0, w, step)) / (w / step) for y in range(h)]

    def gutter(profile, n):
        mid = [i for i in white_runs(profile, n, 0.9) if n * 0.3 < i < n * 0.7]
        if not mid:
            return n // 2, n // 2
        return min(mid), max(mid)

    gx0, gx1 = gutter(col, w)
    gy0, gy1 = gutter(row, h)

    def edge(profile, lo, hi, forward):
        rng = range(lo, hi) if forward else range(hi - 1, lo - 1, -1)
        for i in rng:
            if profile[i] < 0.9:
                return i
        return lo if forward else hi

    left, right = edge(col, 0, gx0, True), edge(col, gx1 + 1, w, False)
    top, bottom = edge(row, 0, gy0, True), edge(row, gy1 + 1, h, False)
    boxes = [
        (left, top, gx0, gy0),
        (gx1 + 1, top, right + 1, gy0),
        (left, gy1 + 1, gx0, bottom + 1),
        (gx1 + 1, gy1 + 1, right + 1, bottom + 1),
    ]
    inset = 3  # drop anti-aliased gutter edges
    return [img.crop((a + inset, b + inset, c - inset, d - inset)) for a, b, c, d in boxes]


def fit(img, w, h):
    """Centre-crop to w:h and resize."""
    iw, ih = img.size
    target = w / h
    if iw / ih > target:
        nw = round(ih * target)
        x0 = (iw - nw) // 2
        img = img.crop((x0, 0, x0 + nw, ih))
    else:
        nh = round(iw / target)
        y0 = (ih - nh) // 2
        img = img.crop((0, y0, iw, y0 + nh))
    return img.resize((w, h), Image.LANCZOS)


def tag(canvas, x, y, text, real):
    d = ImageDraw.Draw(canvas, "RGBA")
    f = font(15)
    tw = d.textlength(text, font=f)
    pad = 7
    bx0, by0 = x + 10, y + PH - 10 - 24
    fill = (20, 120, 70, 215) if real else (20, 20, 28, 190)
    d.rounded_rectangle((bx0, by0, bx0 + tw + pad * 2, by0 + 24), radius=12, fill=fill)
    d.text((bx0 + pad, by0 + 3), text, font=f, fill=(255, 255, 255, 240))


def compose(style_id, spec, base, out):
    grid = Image.open(base / spec["grid"])
    panels = split_grid(grid)
    canvas = Image.new("RGB", (W, H), BG)
    sources = {}
    for i, scene in enumerate(SCENES):
        real = spec.get("real", {}).get(scene)
        if real:
            src = Image.open(base / real["file"]).convert("RGB")
            if real.get("crop"):
                src = src.crop(tuple(real["crop"]))
            panel = fit(src, PW, PH)
        else:
            panel = fit(panels[i], PW, PH)
        x = GUT + (i % 2) * (PW + GUT)
        y = GUT + (i // 2) * (PH + GUT)
        canvas.paste(panel, (x, y))
        panel.save(out / "panels" / f"{style_id}-{scene}.png", optimize=True)  # untagged: the site labels it
        tag(canvas, x, y, "Evani.dev render" if real else "Style concept", bool(real))
        sources[scene] = "real-render" if real else "style-concept"
    out.mkdir(parents=True, exist_ok=True)
    canvas.save(out / f"{style_id}.png", optimize=True)
    thumb = canvas.resize((600, round(600 * H / W)), Image.LANCZOS)
    thumb.save(out / f"{style_id}-thumb.png", optimize=True)
    return sources


def main():
    plan_path, out = Path(sys.argv[1]), Path(sys.argv[2])
    plan = json.loads(plan_path.read_text(encoding="utf-8"))
    (out / "panels").mkdir(parents=True, exist_ok=True)
    only = set(sys.argv[3:])
    result = {}
    for sid, spec in plan.items():
        if only and sid not in only:
            continue
        result[sid] = compose(sid, spec, out, out)
        print(sid, result[sid])
    (out / ".compose-result.json").write_text(json.dumps(result, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
