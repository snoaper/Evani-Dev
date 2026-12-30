"""Beds, each with simulated bedding."""
from joinery import *

MODELS = {}


def model(id, title, *tags, seed=1):
    def reg(f):
        MODELS[id] = (f, title, ['bed', 'bedroom', *tags], seed)
        return f
    return reg


@model('platform-bed-oak', 'Oak platform bed with linen bedding', 'double', 'oak', 'slatted', 'linen')
def platform_oak():
    m = OAK()
    W, L = 1.6, 2.0
    F = []
    for x in (-1, 1):
        F.append(board((.035, L+.05, .15), (x*(W/2+.0325), 0, .275), m, .004))
        F.append(board((.07, .07, 1.08), (x*(W/2+.015), L/2+.05, .54), m, .006, grain=2))
        F.append(board((.07, .07, .345), (x*(W/2+.015), -L/2-.04, .1725), m, .006, grain=2))
    F.append(board((W+.03, .035, .15), (0, -L/2-.04, .275), m, .004))
    for i in range(4):
        F.append(board((W-.04, .024, .13), (0, L/2+.05, .46+i*.165), m, .005))
    slats(W+.02, L, .30, PINE())
    made(W, L, .30, .24, COTTON(), LINEN('oat-linen', '#e6ded0'), LINEN('sage-linen', '#8b9882'), LINEN('oat-linen', '#e6ded0'), F, 4, seed=1, foot=.22,
         blanket=(WAFFLE('mustard-waffle', '#b98a3e'), -.62, .55, {'angle': 3}))


@model('panel-bed-walnut', 'Walnut panel bed with quilted cover', 'double', 'walnut', 'traditional', 'quilt')
def panel_walnut():
    m = WALNUT()
    W, L = 1.6, 2.0
    F = []
    for y, top in ((L/2+.05, 1.18), (-L/2-.05, .60)):
        for x in (-1, 1):
            F.append(board((.085, .07, top), (x*(W/2+.03), y, top/2), m, .005, grain=2))
            lathe(rounded([(.03, 0), (.045, .008), (.045, .014), (.028, .02), (.034, .035), (.04, .052), (.03, .068), (0, .074)], 3), (x*(W/2+.03), y, top), m)
        z0, h = .30, top-.36
        F.append(board((W-.02, .03, h), (0, y+.012, z0+h/2), m, .002, grain=0))
        n = 4
        for i in range(n):
            pw = (W-.06)/n
            front(-W/2+.03+pw*(i+.5), y-.030, z0+h/2, pw-.006, h-.02, 'raised', m, .03, stile=.06)
        cap = [(-.045, 0), (-.05, .008), (-.045, .016), (-.03, .02), (-.026, .034), (.026, .034), (.03, .02), (.045, .016), (.05, .008), (.045, 0)]
        F.append(sweep([(-W/2+.0, y, top-.075), (W/2-.0, y, top-.075)], cap, m))
    for x in (-1, 1):
        F.append(board((.03, L+.04, .20), (x*(W/2+.045), 0, .32), m, .004))
        sweep([(x*(W/2+.06), -x*(L/2), .405), (x*(W/2+.06), x*(L/2), .405)], [(0, 0), (-.008, 0), (-.008, .005), (-.003, .010), (0, .010)], m)
    slats(W+.03, L, .34, PINE())
    q = CLOTH('quilted-ivory', '#ddd3bf', n=160, slub=.12, quilt=(2, .009, 'diamond', 4))
    made(W, L, .34, .27, COTTON(), COTTON(), q, COTTON(), F, 2, euro=LINEN('clay-linen', '#a5705a'), seed=2, side=.33, extras=[(0, .5, .32, VELVET('rust-velvet', '#7a4a36'))])


@model('tufted-bed-linen', 'Button-tufted upholstered bed', 'double', 'upholstered', 'tufted', 'headboard')
def tufted():
    m = LINEN('stone-linen', '#a39a8c')
    W, L = 1.6, 2.0
    F = []
    y = L/2+.07
    headboard_pad(W+.02, .86, .13, (0, y, .84), m, 'tufted', n=9)
    F.append(board((W+.08, .04, 1.2), (0, y+.05, .70), m, .012))
    for x in (-1, 1):
        F.append(cushion((.085, .19, 1.25), (x*(W/2+.055), y-.02, .72), m, r=.035, step=.04, lump=.0015, name='wing'))
        F.append(cushion((.075, L+.02, .28), (x*(W/2+.04), -.02, .30), m, r=.028, step=.05, lump=.0015, name='rail'))
        # nail-head trim down each wing
        for k in range(34):
            lathe([(.0052, 0), (.0045, .002), (.0025, .0034), (0, .0038)], (x*(W/2+.055), y-.114, .14+k*.0355), BRASS(), (90, 0, 0), seg=10)
    F.append(cushion((W+.155, .075, .28), (0, -L/2-.04, .30), m, r=.028, step=.05, lump=.0015, name='rail'))
    for x in (-1, 1):
        for yy in (-L/2-.02, L/2+.05):
            taper(x*(W/2), yy, .165, .165, .055, .035, BLACK())
    slats(W, L, .30, PINE())
    made(W, L, .32, .28, COTTON(), COTTON(), WAFFLE('white-waffle', '#e4e0d8'), COTTON(), F, 4, seed=3, side=.28,
         extras=[(-.32, .45, .45, VELVET('teal-velvet', '#2b5a5e')), (.30, .45, .45, VELVET('teal-velvet', '#2b5a5e'))],
         blanket=(KNIT('charcoal-knit', '#4b4a4d'), -.55, .62, {'angle': -4}))


@model('channel-bed-velvet', 'Channelled velvet bed with brass feet', 'double', 'velvet', 'art-deco', 'upholstered')
def channel_velvet():
    m = VELVET('forest-velvet', '#274536')
    W, L = 1.6, 2.0
    F = []
    y = L/2+.07
    headboard_pad(W+.16, .92, .13, (0, y, .78), m, 'channel', n=13)
    F.append(board((W+.14, .03, 1.0), (0, y+.06, .70), m, .01))
    for x in (-1, 1):
        F.append(cushion((.08, L+.03, .24), (x*(W/2+.04), -.02, .27), m, r=.035, step=.04, lump=.002, name='rail'))
    F.append(cushion((W+.16, .08, .24), (0, -L/2-.045, .27), m, r=.035, step=.04, lump=.002, name='rail'))
    for x in (-1, 1):
        for yy in (-L/2-.01, L/2+.05):
            lathe([(.011, 0), (.013, .004), (.021, .15), (.021, .16)], (x*(W/2), yy, 0), BRASS(), seg=28)
    slats(W, L, .28, PINE())
    made(W, L, .30, .27, SATEEN('ivory-sateen', '#ece4d6'), SATEEN('ivory-sateen', '#ece4d6'), SATEEN('champagne-sateen', '#cdb797'),
         SATEEN('ivory-sateen', '#ece4d6'), F, 2, euro=SATEEN('champagne-sateen', '#cdb797'), seed=4, side=.26,
         extras=[(0, .55, .32, m)], mess=.045)


@model('iron-bed-victorian', 'Victorian iron bed with patchwork cover', 'double', 'iron', 'antique', 'brass')
def iron_bed():
    m, b = IRON(), BRASS()
    W, L = 1.37, 1.9
    F = []
    for y, top in ((L/2+.03, 1.30), (-L/2-.03, .88)):
        for x in (-1, 1):
            F.append(tube([(x*(W/2+.03), y, .03), (x*(W/2+.03), y, top)], .019, m, seg=20, smooth=False))
            lathe(rounded([(.012, 0), (.026, .004), (.026, .010), (.014, .016), (.02, .026), (.031, .044), (.031, .056), (.02, .074), (.006, .082), (0, .084)], 3), (x*(W/2+.03), y, top), b)
            lathe([(.024, 0), (.024, .012), (.016, .02), (.016, .03)], (x*(W/2+.03), y, 0), m)
        for z in (.34, top-.16):
            F.append(tube([(-W/2-.03, y, z), (W/2+.03, y, z)], .011, m, seg=16, smooth=False))
        a = top-.16
        tube([(-W/2-.03, y, top-.03), (-W*.3, y, top+.03), (0, y, top+.14), (W*.3, y, top+.03), (W/2+.03, y, top-.03)], .012, m, seg=16)
        n = 9
        for i in range(n):
            x = (i-(n-1)/2)*W/n
            tube([(x, y, .34), (x, y, a)], .0065, m, seg=12, smooth=False)
            lathe(rounded([(.007, 0), (.013, .005), (.016, .014), (.013, .023), (.007, .028)], 3), (x, y, (a+.34)/2-.014), b, seg=20)
        # scrollwork welded to a centre stem, the rail below and each other
        tube([(0, y, a), (0, y, top+.14)], .0065, m, seg=12, smooth=False)
        for s in (-1, 1):
            for cx, R, turns in ((.094, .088, 1.75), (.252, .070, 1.6)):
                n = 46
                c = []
                for k in range(n+1):
                    t = k/n
                    q = math.pi+t*turns*2*math.pi
                    r = R*(1-.72*max(0, t-.14)/.86)
                    c.append((s*(cx+r*math.cos(q)), y, a+R+r*math.sin(q)))
                tube(c, .0058, m, seg=10)
                e = c[-1]
                lathe([(0, -.009), (.007, -.006), (.0095, 0), (.007, .006), (0, .009)], e, m, seg=14)
                lathe(rounded([(.006, -.008), (.011, -.007), (.011, .007), (.006, .008)], 2), (s*(cx-R), y, a+R), b, seg=16)
        lathe(rounded([(0, 0), (.018, .004), (.024, .014), (.018, .024), (0, .028)], 3), (0, y-.014, top+.055), b, (90, 0, 0), seg=24)
    for x in (-1, 1):
        F.append(board((.035, L+.04, .035), (x*(W/2+.02), 0, .34), m, .002))
    slats(W+.02, L, .345, PINE())
    made(W, L, .345, .22, COTTON(), COTTON(), CLOTH('quilt-check', '#d9d0bd', n=160, size=.13, slub=.15, checks=('#8a3f38', 20), quilt=(4, .008, 'square', 4)), COTTON('cream-cotton', '#e3d9c3'), F, 2, seed=5, side=.34,
         blanket=(KNIT('oatmeal-knit', '#b7a78e'), -.5, .55, {'angle': 5}))


@model('four-poster-mahogany', 'Mahogany four-poster bed', 'double', 'mahogany', 'traditional', 'antique')
def four_poster():
    m = MAHOGANY()
    W, L = 1.6, 2.0
    F = []
    for x in (-1, 1):
        for y in (-L/2-.05, L/2+.05):
            px = x*(W/2+.05)
            F.append(board((.10, .10, .34), (px, y, .33), m, .006, grain=2))
            turned(px, y, 0, .165, .05, m, 'bun')
            F.append(turned(px, y, .50, 1.42, .05, m, 'bed', 44))
            lathe(rounded([(.02, 0), (.038, .006), (.038, .014), (.02, .022), (.024, .04), (.034, .066), (.036, .09), (.026, .125), (.012, .15), (0, .16)], 3), (px, y, 1.92), m)
        F.append(board((.035, L, .19), (x*(W/2+.055), 0, .34), m, .005))
    F.append(board((W, .035, .19), (0, -L/2-.05, .34), m, .005))
    pts = [(-W/2, .40), (W/2, .40), (W/2, .98)]
    pts += [(W/2*(1-2*i/40), 1.0+.24*math.sin(math.pi*i/40)**2+.03*math.cos(6*math.pi*i/40)) for i in range(1, 40)]+[(-W/2, .98)]
    F.append(prism(pts, .035, (0, L/2+.05, 0), m, bevel=.006, grain=0))
    sweep([(p[0]*.985, L/2+.034, p[1]) for p in pts[2:]], [(0, 0), (0, .010), (.006, .013), (.014, .010), (.018, 0)], m, up=(0, -1, 0))
    slats(W+.03, L, .36, PINE())
    made(W, L, .36, .30, COTTON(), COTTON(), CLOTH('blue-damask', '#45547a', n=240, size=.24, slub=.1, damask=.55, rough=.6), COTTON(), F, 4, seed=6, side=.40,
         extras=[(0, .58, .34, CLOTH('gold-damask', '#b08c4a', n=240, size=.24, slub=.1, damask=.6, rough=.55))])


@model('canopy-bed-black', 'Black steel canopy bed', 'king', 'canopy', 'metal', 'modern')
def canopy():
    m = METAL('black-powder-coat', '#1d1d1e', .46, .04, metallic=0.)
    W, L, H = 1.8, 2.0, 2.05
    F = []
    s = .035
    for x in (-1, 1):
        for y in (-1, 1):
            F.append(board((s, s, H), (x*(W/2+.03), y*(L/2+.03), H/2), m, .002))
        for z in (H-s/2, .29):
            F.append(board((s, L+.06-s, s if z > 1 else .06), (x*(W/2+.03), 0, z), m, .002))
    for y in (-1, 1):
        for z in (H-s/2, .29):
            F.append(board((W+.06-s, s, s if z > 1 else .06), (0, y*(L/2+.03), z), m, .002))
    headboard_pad(W-.0, .62, .07, (0, L/2+.0, .82), LEATHER('tan-leather', '#8a5a34'), 'channel', n=4)
    F.append(board((W+.02, .012, .64), (0, L/2+.045, .82), m, .002))
    slats(W+.03, L, .31, PINE())
    made(W, L-.05, .31, .28, COTTON('grey-cotton', '#c9c8c5'), COTTON('grey-cotton', '#c9c8c5'), LINEN('charcoal-linen', '#4d4e52'), COTTON('grey-cotton', '#c9c8c5'), F, 4, seed=7, side=.30, y=-.03,
         extras=[(.1, .5, .5, FLEECE('cream-boucle', '#e2d7c4'))], mess=.05, skew=.5)


@model('sleigh-bed-cherry', 'Cherry sleigh bed', 'double', 'cherry', 'traditional', 'curved')
def sleigh():
    m = CHERRY()
    W, L = 1.6, 2.0
    F = []
    for y, h, s in ((L/2+.04, 1.12, 1), (-L/2-.04, .72, -1)):
        prof = []
        n = 26
        for i in range(n+1):
            t = i/n
            z = .20+(h-.20)*t
            prof.append((s*(.02-.06*math.sin(math.pi*t)+.20*t**3), z))
        th = .028
        P = [Vector(p) for p in prof]
        nrm = []
        for i in range(n+1):
            d = (P[min(i+1, n)]-P[max(i-1, 0)]).normalized()
            nrm.append(Vector((d.y, -d.x)))
        out = [tuple(p+q*th/2) for p, q in zip(P, nrm)]+[tuple(p-q*th/2) for p, q in zip(P[::-1], nrm[::-1])]
        o = prism(out, W+.02, (0, y, 0), m, (0, 0, 90), bevel=.002, grain=1)
        F.append(o)
        # scroll roll along the top edge
        e = P[-1]
        lathe([(0, 0), (.040, 0), (.044, .004), (.044, W+.116), (.040, W+.12), (0, W+.12)], (-(W+.12)/2, y+e.x, h+.012), m, (0, 90, 0), seg=32)
        for x in (-1, 1):
            wide = [tuple(p+q*.05) for p, q in zip(P, nrm)]+[tuple(p-q*.05) for p, q in zip(P[::-1], nrm[::-1])]
            wide = [(a, b-(0 if .22 < b else .2-0*b)) if b < .22 else (a, b) for a, b in wide]
            F.append(prism(wide, .055, (x*(W/2+.03), y, 0), m, (0, 0, 90), bevel=.007, seg=3, grain=2))
            lathe([(.052, 0), (.052, .006), (.03, .012), (.012, .016), (0, .017)], (x*(W/2+.06), y+e.x, h+.012), m, (0, 90*x, 0), seg=32)
        for k in (.33, .66):
            i = round(k*n)
            q = P[i]-nrm[i]*s*th/2
            for sx in (1,):
                sweep([(-W/2, y+q.x, q.y), (W/2, y+q.x, q.y)] if s > 0 else [(W/2, y+q.x, q.y), (-W/2, y+q.x, q.y)], [(-.004, 0), (.008, .003), (.010, .010), (.008, .017), (-.004, .020)], m)
    for x in (-1, 1):
        F.append(board((.035, L+.02, .22), (x*(W/2+.03), 0, .31), m, .006))
    slats(W+.02, L, .32, PINE())
    made(W, L, .32, .27, COTTON(), COTTON(), LINEN('dusty-rose-linen', '#b48b84'), COTTON(), F, 2, euro=COTTON('cream-cotton', '#e3d9c3'), seed=8, side=.30,
         blanket=(FLEECE('cream-sherpa', '#e2d7c4'), -.55, .6, {'fringe': False, 'hem': .012}))


@model('daybed-spindle-white', 'White spindle daybed', 'single', 'daybed', 'spindle', 'painted')
def daybed():
    m = PAINT()
    W, L = 1.95, .92
    F = []
    for x in (-1, 1):
        for y in (-1, 1):
            F.append(board((.055, .055, .84), (x*(W/2+.03), y*(L/2+.0), .42), m, .004, grain=2))
            lathe(rounded([(.02, 0), (.027, .004), (.018, .010), (.024, .024), (.018, .04), (0, .046)], 3), (x*(W/2+.03), y*L/2, .84), m, seg=28)
        F.append(board((.032, L-.05, .06), (x*(W/2+.03), 0, .79), m, .004))
        F.append(board((.032, L-.05, .10), (x*(W/2+.03), 0, .33), m, .004))
        for i in range(8):
            turned(x*(W/2+.03), -L/2+.1+i*(L-.2)/7, .38, .38, .012, m, 'spindle', 18)
    for z, h in ((.79, .06), (.33, .10)):
        F.append(board((W, .032, h), (0, L/2, z), m, .004))
    F.append(board((W, .032, .10), (0, -L/2, .33), m, .004))
    for i in range(18):
        turned(-W/2+.09+i*(W-.18)/17, L/2, .38, .38, .012, m, 'spindle', 18)
    for i in range(12):
        board((.07, L-.03, .018), (-W/2+.1+i*(W-.2)/11, 0, .355), PINE(), .002)
    mt = fitted(W-.03, L-.06, .37, .18, CLOTH('ticking', '#ddd8cc', n=200, slub=.1, stripes=('#4c5a72', 12), style='twill'), 3)
    S = [mt]+F
    C = []
    pal = [LINEN('indigo-linen', '#3f4f6b'), COTTON(), LINEN('oat-linen', '#e6ded0'), LINEN('indigo-linen', '#3f4f6b')]
    for x, a, p in ((-.68, .55, pal[0]), (-.12, .52, pal[1]), (.38, .5, pal[2]), (.75, .45, pal[3])):
        C.append(pillow(a, a, (x, L/2-.17, .60+a*.5), (66, 0, RND.uniform(-7, 7)), p, S+C, 1))
    # blanket folded over one end
    def pose(u, v):
        return (v-.35+W*.28-.2, u-.05, .66+.02*noise.noise(Vector((u*5, v*5, 1)))), (0, 0, 1)
    t = sheet(1.15, .55, .02, WAFFLE('waffle-blue', '#8d9fb1'), pose, 0, 'throw')
    drape(t, S+C, 1.6, bend=.15, grow=.02, gap=.008)
    ease(t, .2*.02)
    thicken(t, .006)


@model('bunk-bed-pine', 'Pine bunk bed with ladder', 'bunk', 'single', 'kids', 'pine')
def bunk():
    m = PINE()
    W, L = .92, 1.92
    F = []
    for x in (-1, 1):
        for y in (-1, 1):
            F.append(board((.065, .065, 1.62), (x*(W/2+.04), y*(L/2+.04), .81), m, .008, grain=2))
        for z in (.30, 1.18):
            F.append(board((.03, L+.01, .12), (x*(W/2+.04), 0, z), m, .006))
    for y in (-1, 1):
        for z in (.30, .52, .68, 1.18, 1.38, 1.54):
            F.append(board((W+.01, .024, .09), (0, y*(L/2+.04), z), m, .006))
    # guard rails: full length on the left, part length beside the ladder
    F.append(board((.024, L+.01, .09), (-W/2-.04, 0, 1.50), m, .006))
    F.append(board((.024, L*.70, .09), (W/2+.04, L*.15, 1.50), m, .006))
    F.append(board((.03, .05, .40), (W/2+.04, -L*.20+.02, 1.36), m, .005, grain=2))
    with part('ladder', (W/2+.06, -L*.36, 1.24)):
        for s in (-1, 1):
            board((.028, .06, 1.50), (W/2+.155, -L*.36+s*.17, .735), m, .006, (0, -8, 0), grain=2)
        for k in range(5):
            z = .26+k*.24
            board((.07, .32, .022), (W/2+.155-(z-.735)*math.tan(math.radians(8)), -L*.36, z), m, .005, grain=1)
    for x in (-1, 1):
        for y in (-1, 1):
            for z in (.30, 1.18):
                lathe([(.0095, 0), (.0095, .002), (.006, .0035), (.0045, .0035), (.004, .001), (0, .001)], (x*(W/2+.0725), y*(L/2+.04), z), NICKEL(), (0, 90*x, 0), seg=16)
    for z, c, sd in ((.335, '#5f7d8c', 11), (1.215, '#b7643f', 12)):
        slats(W+.02, L, z, INSIDE(), n=11)
        n = 'slate' if z < 1 else 'terracotta'
        made(W-.02, L, z, .15, COTTON(), COTTON(), LINEN(f'{n}-linen', c), COTTON(), F, 1, seed=sd, side=.10 if z > 1 else .14, start=1.35, pr=1.6)


@model('storage-bed-grey', 'Painted single bed with drawers', 'single', 'storage', 'drawers', 'painted')
def storage_bed():
    m = PAINT('#8d9493', 'grey-painted-wood')
    W, L = .92, 1.92
    F = []
    F.append(board((W+.06, .035, .95), (0, L/2+.02, .475), m, .004, grain=0))
    front(0, L/2-.018, .70, W+.02, .42, 'shaker', m, .02)
    F.append(board((W+.10, .07, .03), (0, L/2+.015, .965), m, .006))
    F.append(board((W+.06, .03, .42), (0, -L/2-.015, .21), m, .004))
    front(0, -L/2-.050, .23, W+.02, .34, 'shaker', m, .02)
    F.append(board((.03, L, .42), (-W/2-.015, 0, .21), m, .004))
    F.append(board((.03, L, .07), (W/2+.015, 0, .385), m, .003))
    F.append(board((.03, L, .05), (W/2+.015, 0, .025), m, .003))
    for y in (-L/2+.02, 0, L/2-.02):
        F.append(board((.03, .04, .30), (W/2+.015, y, .20), m, .002, grain=2))
    # side drawers: built facing the front, then turned to face +X
    for i, y in enumerate((-L/4, L/4)):
        before = set(bpy.context.scene.objects)
        drawer(f'drawer-{i+1}', 0, 0, 0, L/2-.05, .285, .70, 'shaker', m, lambda x, yy, z: cup(x, yy, z+.0, NICKEL(), .1), stile=.05)
        R = Matrix.Translation((W/2+.032, y, .20)) @ Matrix.Rotation(math.pi/2, 4, 'Z')
        ORIGIN[f'drawer-{i+1}'] = R.translation.copy()
        bpy.context.view_layer.update()
        for o in set(bpy.context.scene.objects)-before:
            o.matrix_world = R @ o.matrix_world
    slats(W, L, .40, PINE(), n=11)
    made(W-.01, L-.02, .40, .20, COTTON(), COTTON(), CLOTH('gingham-green', '#e9e6de', n=180, size=.12, slub=.1, checks=('#3c6a52', 15)), COTTON(), F, 1, seed=13, side=.10, start=1.12, pr=1.6,
         extras=[(.05, .42, .42, LINEN('moss-linen', '#5e6b4f'))])


@model('cane-bed-ash', 'Ash bed with woven cane headboard', 'double', 'cane', 'rattan', 'scandinavian')
def cane_bed():
    m = ASH()
    W, L = 1.6, 2.0
    F = []
    y = L/2+.05
    for x in (-1, 1):
        F.append(lathe([(.017, 0), (.021, .005), (.026, .3), (.026, 1.06), (.022, 1.075), (0, 1.08)], (x*(W/2+.03), y, 0), m, seg=28))
        F.append(taper(x*(W/2+.02), -L/2-.02, .34, .34, .05, .032, m, round_=True))
        F.append(board((.03, L+.02, .11), (x*(W/2+.035), 0, .29), m, .01))
    F.append(board((W+.06, .03, .11), (0, -L/2-.025, .29), m, .01))
    for z, h in ((1.02, .05), (.50, .05), (.30, .08)):
        F.append(board((W+.02, .034, h), (0, y, z), m, .012))
    for x in (-W/6-.005, W/6+.005):
        F.append(board((.035, .03, .48), (x, y, .76), m, .008, grain=2))
    cane_ = use(sf.cane('cane'))
    for i in (-1, 0, 1):
        w = W/3-.02
        o = board((w, .003, .49), (i*W/3, y-.004, .76), cane_, 0, grain=0)
        sweep(rect(i*W/3, .76, w-.012, .462, y-.014), [(0, 0), (0, .003), (.003, .005), (.006, .003), (.006, 0)], m, closed=True, up=(0, -1, 0))
    slats(W+.03, L, .31, PINE())
    made(W, L, .31, .24, COTTON(), LINEN('white-linen', '#e9e5dc'), LINEN('white-linen', '#e9e5dc'), LINEN('sand-linen', '#c4ae91'), F, 4, seed=14, side=.28, foot=.15,
         extras=[(-.2, .5, .3, LINEN('ochre-linen', '#b07b35'))], mess=.05)


@model('crib-beech', 'Beech cot with mattress and blanket', 'cot', 'crib', 'nursery', 'baby')
def crib():
    m = BEECH()
    W, L = .72, 1.32
    F = []
    for x in (-1, 1):
        for y in (-1, 1):
            F.append(board((.042, .042, .92), (x*(W/2), y*(L/2), .46), m, .008, grain=2))
        for z, h in ((.88, .05), (.24, .06)):
            F.append(board((.026, L-.04, h), (x*W/2, 0, z), m, .008))
        for i in range(15):
            y = -L/2+.085+i*(L-.17)/14
            F.append(tube([(x*W/2, y, .26), (x*W/2, y, .87)], .0085, m, seg=12, smooth=False))
    for y in (-1, 1):
        for z, h in ((.88, .05), (.24, .06)):
            F.append(board((W-.04, .026, h), (0, y*L/2, z), m, .008))
        for i in range(7):
            x = -W/2+.10+i*(W-.2)/6
            tube([(x, y*L/2, .26), (x, y*L/2, .87)], .0085, m, seg=12, smooth=False)
    for i in range(10):
        board((W-.03, .06, .014), (0, -L/2+.1+i*(L-.2)/9, .30), m, .002)
    mt = fitted(W-.05, L-.06, .307, .11, COTTON('cream-cotton', '#e3d9c3'), 2)
    S = [mt]
    p = pillow(.40, .28, (0, L/2-.22, .50), (8, 0, 3), COTTON(), S, .6, step=.012)

    def pose(u, v):
        return (u, v-.60, .455+.02*noise.noise(Vector((u*6, v*6, 4)))), (0, 0, 1)
    b = sheet(.62, .80, .014, WAFFLE('mint-waffle', '#a9c0ae'), pose, .018, 'blanket', COTTON())
    drape(b, S+[p], 1.4, bend=.08, pressure=14, grow=.03, gap=.005, fill=lambda p, q: .012)


@model('floor-bed-tatami', 'Low walnut floor bed on a tatami base', 'double', 'japanese', 'low', 'futon')
def floor_bed():
    m = WALNUT()
    W, L = 1.5, 2.05
    F = [board((W+.36, L+.30, .045), (0, 0, .1325), m, .005, grain=1)]
    for x in (-1, 1):
        for y in (-1, 1):
            board((.10, .10, .11), (x*(W/2-.02), y*(L/2-.05), .055), m, .004, grain=2)
        board((.03, L-.2, .06), (x*(W/2-.1), 0, .08), m, .003)
    tat = use(sf.rush('tatami'))
    for x in (-1, 1):
        F.append(board((W/2+.02, L+.06, .03), (x*(W/4+.0125), 0, .170), tat, .006))
        for e in (-1, 1):
            board((.03, L+.062, .0315), (x*(W/4+.0125)+e*(W/4-.006), 0, .170), LINEN('tatami-edge', '#26302b'), .006)
    fu = cushion((W, L, .13), (0, 0, .25), COTTON('futon-cotton', '#ddd5c5'), r=.055, step=.03, crown=.014, lump=.012, tuft=(4, 5, .02), name='futon')
    S = [fu]+F
    P = pillows(2, W, L, .325, LINEN('white-linen', '#e9e5dc'), S, tilt=8)
    d = duvet(W, L, .33, LINEN('ink-linen', '#38414d'), LINEN('white-linen', '#e9e5dc'), S+P, side=.16, foot=0, start=1.25, fold=.42, seed=15, skew=1.2, mess=.05)
    cull(d, [fu])
