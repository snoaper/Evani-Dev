"""Printed graphics: legends, displays, badges and rating plates. Invented names only."""
from PIL import Image, ImageDraw, ImageFont
import glob
_F = {}
def font(px, bold=False):
    if (px, bold) not in _F:
        c = [f for f in glob.glob('/usr/share/fonts/**/*.ttf', recursive=True) if ('LiberationSans-Bold.' if bold else 'LiberationSans-Regular.') in f] or \
            [f for f in glob.glob('/usr/share/fonts/**/*.ttf', recursive=True) if ('DejaVuSans-Bold.' if bold else 'DejaVuSans.') in f]
        _F[px, bold] = ImageFont.truetype(c[0], px)
    return _F[px, bold]
def canvas(w, h, bg=(0, 0, 0, 0)):
    im = Image.new('RGBA', (int(w), int(h)), bg); return im, ImageDraw.Draw(im)
def text(s, px=64, col=(235, 235, 235, 255), bold=False, track=0, pad=6):
    f = font(px, bold); w = sum(f.getlength(c)+track for c in s)-track
    im, d = canvas(w+2*pad, px*1.25+2*pad, (*col[:3], 0)); x = pad
    for c in s: d.text((x, pad), c, font=f, fill=col); x += f.getlength(c)+track
    return im
def dial(px, n, a0, a1, col, labels=None, dot=False, r=.40, fs=.075):
    """Tick marks round a knob, clockwise from a0 to a1 degrees (0 = up)."""
    import math
    im, d = canvas(px, px, (*col[:3], 0)); c = px/2; f = font(int(px*fs), True)
    for i in range(n):
        a = math.radians(a0+(a1-a0)*i/(n-1)); s, k = math.sin(a), -math.cos(a)
        d.line((c+s*px*(r-.045), c+k*px*(r-.045), c+s*px*r, c+k*px*r), fill=col, width=max(2, px//130))
        if labels and labels[i]: d.text((c+s*px*(r+.055), c+k*px*(r+.055)), labels[i], font=f, fill=col, anchor='mm')
    return im
def seven(d, x, y, s, h, col):
    """Seven-segment digits."""
    S = {'0': 'abcdef', '1': 'bc', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc', '7': 'abc', '8': 'abcdefg', '9': 'abcdfg', '-': 'g', ' ': ''}
    w, t = h*.5, h*.1
    for ch in s:
        if ch == ':':
            for q in (.3, .7): d.ellipse((x, y+h*q-t*.6, x+t*1.2, y+h*q+t*.6), fill=col)
            x += t*3.4; continue
        g = {'a': (t*.6, 0, w-t*.6, t), 'g': (t*.6, h/2-t/2, w-t*.6, h/2+t/2), 'd': (t*.6, h-t, w-t*.6, h), 'f': (0, t*.7, t, h/2-t*.3), 'b': (w-t, t*.7, w, h/2-t*.3), 'e': (0, h/2+t*.3, t, h-t*.7), 'c': (w-t, h/2+t*.3, w, h-t*.7)}
        for k in S[ch]: a = g[k]; d.rectangle((x+a[0], y+a[1], x+a[2], y+a[3]), fill=col)
        x += w+t*2.2
    return x
def plate(model, lines, w=600, h=360, bg=(205, 206, 206, 255)):
    im, d = canvas(w, h, bg); k = (30, 30, 32, 255)
    d.text((24, 18), model, font=font(46, True), fill=k)
    for i, s in enumerate(lines): d.text((24, 88+i*36), s, font=font(26), fill=k)
    import random; r = random.Random(model); x = 24
    while x < w-150: q = r.choice((2, 3, 5)); d.rectangle((x, h-70, x+q, h-20), fill=k); x += q+r.choice((2, 4, 6))
    return im
