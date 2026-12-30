"""Bookcases, cabinets, media units and shelves."""
from kit import *
from seating import oak, walnut


def feet(m, W, D, h=.12, x=None):
    for a in (-1, 1):
        for b in (-1, 1): taper(m, a*(x or W/2-.10), b*(D/2-.07), h, .011, .018, 7)


@model('oak-bookcase', 'Oak bookcase filled with books', 'bookcase', 'bookshelf', 'shelf', 'books', 'oak')
def _():
    w = mat('oak', 'oak', gain=.92); W, D, H = .90, .30, 1.95
    case(W, D, H-.08, w, z=.07, t=.022); block((W-.044, .018, .068), w, (0, -D/2+.03, .036), r=.002); slab(rrect(W+.03, D+.02, .006, 3), H-.008, H+.016, w, .006)
    for s in (-1, 1): block((.022, D-.01, .07), w, (s*(W/2-.011), 0, .035), r=.001)
    Z = [.092, .47, .82, 1.16, 1.49]; x0, x1 = -W/2+.026, W/2-.026; f = -D/2+.045
    for z in Z[1:]: block((W-.046, D-.02, .022), w, (0, -.002, z-.011), r=.002)
    books(x0, x1, f, Z[0], .33, 1); books(x0, .12, f, Z[1], .30, 2); pile(.27, 0, Z[1], 4, 3); books(x0, x1-.14, f, Z[2], .28, 4)
    books(-.10, x1, f, Z[3], .28, 5); vase(mat('glazed-blue', color=(.19, .28, .33), rough=.2), -.28, 0, Z[3], .95); books(x0, .02, f, Z[4], .3, 6); vase(mat('raw-clay', 'plaster', tint=(.62, .44, .33), tile=1), .24, 0, Z[4], 1.05, 1)


@model('ladder-shelf', 'Leaning ladder shelf', 'shelf', 'ladder', 'bookshelf', 'metal', 'wood')
def _():
    b = black(); w = walnut(); H = 1.80; sl = lambda z: -.20+.34*z/H
    for s in (-1, 1): block((.022, .022, H/math.cos(math.atan(.34/H))), b, (s*.32, sl(H/2), H/2), (-math.degrees(math.atan(.34/H)), 0, 0), r=.002); block((.022, .022, H-.05), b, (s*.32, .17, (H-.05)/2), r=.002)
    for k, z in enumerate((.22, .60, .98, 1.36, 1.70)):
        y0 = sl(z)-.012; d = .18-y0; block((.615, d, .02), w, (0, y0+d/2, z), r=.003); [block((.018, d, .018), b, (s*.32, y0+d/2, z-.0), r=.001) for s in (-1, 1)]
    books(-.28, .10, -.10, .23, .27, 31); pile(-.10, .03, .61, 3, 32); vase(mat('white-ceramic', color=(.87, .85, .81), rough=.32), .18, .04, .61, .9); books(-.02, .29, .02, .99, .27, 33, d=.14); vase(mat('raw-clay', 'plaster', tint=(.62, .44, .33), tile=1), -.17, .07, .99, .85, 1); vase(mat('raw-clay'), .12, .1, 1.37, .7, 2); pile(-.14, .10, 1.37, 2, 34)


@model('slatted-sideboard', 'Slatted walnut sideboard', 'sideboard', 'credenza', 'cabinet', 'walnut', 'dining')
def _():
    w = walnut(); W, D, H = 1.70, .44, .60; z0 = .16
    case(W, D, H, w, z=z0, t=.022, r=.003)
    for x in (-.277, .277): block((.018, D-.05, H-.044), w, (x, .01, z0+H/2), r=.001, grain=2)
    block((.52, D-.06, .016), w, (0, .01, z0+.30), r=.001); hh = H-.048; dw = .5485
    for s in (-1, 1): door(f'door-{"left" if s < 0 else "right"}', dw, hh, (s*(W/2-.024-dw/2), -D/2+.004, z0+H/2), w, side=s, style='slat')
    for i in range(3): drawer(f'drawer-{i+1}', .545, hh/3-.003, D-.09, (0, -D/2+.004, z0+.024+hh/3*(i+.5)), w, lambda x, y, z: bar_pull(brass(), (x, y, z+.055), .16, r=.0045, out=.022))
    block((W-.2, .03, .03), w, (0, -D/2+.09, z0-.015), r=.003); block((W-.2, .03, .03), w, (0, D/2-.09, z0-.015), r=.003); feet(w, W, D, z0-.02)


@model('tv-media-console', 'Low media console', 'media unit', 'tv stand', 'cabinet', 'modern')
def _():
    o = oak(); p = mat('charcoal-lacquer', 'paint', tint=(.17, .18, .19), nor=.5); W, D, H = 1.80, .40, .40; z0 = .11
    case(W, D, H, o, z=z0, t=.024, r=.003)
    for x in (-.32, .32): block((.018, D-.04, H-.048), o, (x, 0, z0+H/2), r=.001, grain=2)
    block((.62, D-.04, .016), o, (0, 0, z0+H*.52), r=.001); hh = H-.052
    for s in (-1, 1): door(f'door-{"left" if s < 0 else "right"}', .540, hh, (s*.602, -D/2+.004, z0+H/2), p, side=s, pull=lambda x, y, z, s=s: bar_pull(brass(), (x-s*.235, y, z+.05), .13, True, .0045, .024))
    block((.40, .24, .055), black(), (0, -.02, z0+.053), r=.006); block((.02, .002, .004), mat('led', color=(.2, .5, .9), emit=(.2, .5, 1, 1.5)), (.16, -.1405, z0+.05), r=0); pile(-.12, 0, z0+H*.52+.008, 2, 40); books(.08, .29, -D/2+.06, z0+H*.52+.008, .15, 41, lean=False)
    for x in (-1, 1):
        for y in (-1, 1): block((.03, .03, z0), black(), (x*(W/2-.12), y*(D/2-.06), z0/2), r=.002)
        block((.03, D-.12, .02), black(), (x*(W/2-.12), 0, z0-.01), r=.002)


@model('glass-display-cabinet', 'Glass-door display cabinet', 'cabinet', 'vitrine', 'display', 'glass', 'dining')
def _():
    p = mat('ink-paint', 'paint', tint=(.15, .19, .22), nor=.6); b = brass(); W, D, H = .96, .38, 1.80; z0 = .10; oa = mat('oak-inner', 'oak')
    case(W, D, H, p, z=z0, t=.024, back=oa); slab(rrect(W+.04, D+.03, .006, 3), z0+H, z0+H+.026, p, .008); block((W+.01, D+.005, .06), p, (0, 0, z0-.028), r=.004)
    for z in (.62, 1.00, 1.38): block((W-.05, D-.05, .018), oa, (0, .005, z), r=.002)
    dw = (W-.054)/2
    for s in (-1, 1):
        n = 'left' if s < 0 else 'right'
        door(f'glass-door-{n}', dw, 1.262, (s*(dw/2+.0015), -D/2-.018, z0+H-.026-.631), p, side=s, style='glass', rail=.052, pull=lambda x, y, z, s=s: knob(b, (x-s*(dw/2-.026), y, z-.25), .011, .02))
        door(f'lower-door-{n}', dw, .480, (s*(dw/2+.0015), -D/2-.018, z0+.026+.24), p, side=s, style='frame', rail=.055, pull=lambda x, y, z, s=s: knob(b, (x-s*(dw/2-.027), y, z+.14), .011, .02))
        for y in (-1, 1): block((.06, .06, .045), p, (s*(W/2-.05), y*(D/2-.05), .0225), r=.004)
    c = mat('white-ceramic', color=(.87, .85, .81), rough=.25); plate = [(0, 0), (.05, 0), (.055, .003), (.085, .010), (.118, .017), (.118, .019), (.085, .013), (.05, .006), (0, .006)]
    for k in range(7): lathe(plate, c, (-.22, .0, .629+k*.0066), n=40)
    for k in range(4): lathe([(r*.62, z*2.6) for r, z in plate], c, (.03, 0, .629+k*.014), n=36)
    for x, y in ((.20, -.05), (.29, .03), (.36, -.06)): lathe([(0, 0), (.032, 0), (.032, .002), (.005, .006), (.004, .075), (.020, .09), (.036, .125), (.034, .175), (.033, .175), (.034, .125), (.018, .093), (0, .090)], glass(), (x, y, .629), n=28)
    vase(mat('glazed-blue', color=(.19, .28, .33), rough=.2), -.25, .01, 1.009, 1.05); pile(.18, .0, 1.009, 3, 50); vase(mat('raw-clay', 'plaster', tint=(.62, .44, .33), tile=1), -.22, 0, 1.389, 1.0, 1); lathe([(r*1.1, z*1.2) for r, z in plate], mat('glazed-blue'), (.2, .08, 1.52), (78, 0, 0), n=44); vase(c, .02, .02, 1.389, .7, 2)


@model('dining-hutch', 'Painted farmhouse hutch', 'hutch', 'dresser', 'cabinet', 'dining', 'farmhouse')
def _():
    p = mat('cream-paint', 'paint', tint=(.80, .77, .69), nor=.8); w = mat('pine-top', 'pine', gain=1.15); W, D = 1.28, .46; k_ = mat('aged-brass', color=(.52, .42, .27), rough=.4, metal=1)
    case(W, D, .78, p, z=.08, t=.024); block((W+.012, .024, .085), p, (0, -D/2+.008, .0425), r=.004); block((W-.02, .02, .085), p, (0, D/2-.02, .0425), r=.003); [block((.024, D, .085), p, (s*(W/2), 0, .0425), r=.003) for s in (-1, 1)]
    slab(rrect(W+.05, D+.04, .008, 3), .86, .892, w, .008); block((W-.05, D-.05, .018), p, (0, .005, .655), r=.001); [block((.02, D-.05, .19), p, (x, .005, .755), r=.001) for x in (-.206, .206)]
    for i in range(3): drawer(f'drawer-{i+1}', .404, .165, D-.10, ((i-1)*.4085, -D/2-.002, .752), p, lambda x, y, z: knob(k_, (x, y, z), .016, .026))
    dw = (W-.054)/3
    for i in range(3): door(f'door-{i+1}', dw, .535, ((i-1)*(dw+.002), -D/2-.002, .372), p, side=[-1, 1, 1][i], style='frame', rail=.06, pull=lambda x, y, z, i=i: knob(k_, (x+[1, -1, -1][i]*(dw/2-.03), y, z+.17), .014, .024))
    d2 = .26; y2 = D/2-d2/2; H2 = 1.05
    for s in (-1, 1): block((.024, d2, H2), p, (s*(W/2-.02), y2, .892+H2/2), r=.003, grain=2)
    n = 9
    for i in range(n): block(((W-.07)/n-.002, .010, H2-.03), p, ((i-(n-1)/2)*(W-.07)/n, D/2-.012, .892+H2/2), r=.002, grain=2)
    for z in (1.24, 1.58): block((W-.064, d2-.02, .02), p, (0, y2, z), r=.003); block((W-.064, .006, .012), p, (0, y2-d2/2+.03, z+.016), r=.002)
    slab(rrect(W+.06, d2+.05, .006, 3), .892+H2, .892+H2+.03, p, .009); block((W-.064, .018, .07), p, (0, y2-d2/2+.012, .892+H2-.035), r=.003)
    plate = [(0, 0), (.05, 0), (.055, .003), (.085, .010), (.118, .017), (.118, .019), (.085, .013), (.05, .006), (0, .006)]; c = mat('white-ceramic', color=(.87, .85, .81), rough=.25); g = mat('sage-glaze', color=(.47, .54, .47), rough=.25)
    for i in range(4): lathe(plate, [c, g][i % 2], (-.42+i*.27, y2+.055, 1.252+.117), (76, 0, 0), n=44)
    for i in range(3): lathe([(r*.95, z) for r, z in plate], [g, c][i % 2], (-.30+i*.27, y2+.055, 1.592+.112), (76, 0, 0), n=44)
    for i in range(5): lathe([(0, 0), (.026, 0), (.030, .004), (.041, .05), (.041, .085), (.038, .085), (.036, .05), (.02, .008), (0, .008)], c, (-.45+i*.115, y2-.06, 1.25), n=28); sweep(smooth_path([(-.45+i*.115+.039, y2-.06, 1.32), (-.45+i*.115+.064, y2-.06, 1.315), (-.45+i*.115+.062, y2-.06, 1.28), (-.45+i*.115+.034, y2-.06, 1.27)], 5), c, .0045, 8)
    vase(g, .36, y2-.02, .892, 1.1); 
    for k in range(5): lathe([(r*1.02, z) for r, z in plate], c, (-.34, y2-.06, .892+k*.0066), n=40)


@model('cube-shelf-unit', 'Cube shelf with baskets', 'shelf', 'cube', 'storage', 'basket')
def _():
    p = mat('white-laminate', 'paint', tint=(.84, .83, .81), nor=.25); W = 1.12; D = .38; t = .036; c = (W-4*t)/3
    for x in range(4): block((t, D, W), p, (-W/2+t/2+x*(c+t), 0, W/2), r=.0015, grain=2) if x in (0, 3) else [block((.018, D-.004, c+.022), p, (-W/2+t/2+x*(c+t), 0, t+c/2+z*(c+t)), r=.001, grain=2) for z in range(3)]
    for z in range(4): block((W-2*t, D-(0 if z in (0, 3) else .002), t if z in (0, 3) else .018), p, (0, 0, t/2+z*(c+t)), r=.0015)
    C = lambda i, j: (-W/2+t+c/2+i*(c+t), .0, (t if j == 0 else t/2+.009+j*(c+t))); s_ = mat('seagrass', 'straw', tint=(.60, .48, .32), tile=.2)
    for n, (i, j) in enumerate(((0, 0), (1, 0), (2, 0), (1, 2))):
        x, y, z = C(i, j)
        def go():
            rows = 15; w, d, h = c-.034, D-.05, c-.06
            for q in range(rows):
                k = 1-.05*(1-q/rows); path = [(x+a*k+0, y+b*k, z+.009+q*h/rows) for a, b in rrect(w, d, .04, 7)]; path = [(a+(.0022*math.sin(e*1.9+q*math.pi)), b+(.0022*math.cos(e*2.1+q*math.pi)), g) for e, (a, b, g) in enumerate(path)]; sweep(path, s_, .0105, 7, closed=True, name='coil')
            slab([(x+a*.93, y+b*.93) for a, b in rrect(w, d, .04, 5)], z+.002, z+.012, s_, .002)
            sweep(smooth_path([(x-.045, y-d/2-.004, z+h*.80), (x-.03, y-d/2-.02, z+h*.72), (x, y-d/2-.024, z+h*.69), (x+.03, y-d/2-.02, z+h*.72), (x+.045, y-d/2-.004, z+h*.80)], 6), mat('tan-leather', 'leather', tint=(.50, .32, .20)), .006, 10)
        join(f'basket-{n+1}', new(go), (x, y-D/2, z))
    x, y, z = C(0, 1); books(x-c/2+.012, x+c/2-.012, -D/2+.05, z, .27, 60); x, y, z = C(1, 1); vase(mat('white-ceramic', color=(.87, .85, .81), rough=.32), x, 0, z, 1.05); x, y, z = C(2, 1); books(x-c/2+.012, x+.05, -D/2+.05, z, .27, 61); x, y, z = C(0, 2); pile(x, -.03, z, 5, 62); x, y, z = C(2, 2); vase(mat('raw-clay', 'plaster', tint=(.62, .44, .33), tile=1), x-.06, 0, z, 1., 1); vase(mat('glazed-blue', color=(.19, .28, .33), rough=.2), x+.08, -.05, z, .6)


@model('floating-wall-shelves', 'Pair of floating wall shelves', 'shelf', 'wall', 'floating', 'books', 'decor')
def _():
    w = mat('aged-oak', 'planks', tint=(.47, .34, .23)); b = black()
    for z, dx in ((.02, .0), (.44, .10)):
        block((.95, .20, .038), w, (dx, 0, z+.019), r=.004)
        for s in (-1, 1): block((.03, .004, .15), b, (dx+s*.34, .098, z-.035+.0), r=.001); block((.03, .17, .004), b, (dx+s*.34, .015, z-.002), r=.001); sweep([(dx+s*.34, -.05, z-.004), (dx+s*.34, .096, z-.10)], b, .004, 8)
    books(-.42, -.08, -.075, .058, .25, 70, d=.15); vase(mat('white-ceramic', color=(.87, .85, .81), rough=.32), .06, 0, .058, .85); pile(.30, 0, .058, 2, 71, ); vase(mat('raw-clay', 'plaster', tint=(.62, .44, .33), tile=1), -.22, 0, .478, .9, 1); books(.16, .50, -.075, .478, .25, 72, d=.15); vase(mat('raw-clay'), .0, 0, .478, .62, 2)


@model('wine-bar-cabinet', 'Bar cabinet with wine rack', 'bar', 'cabinet', 'wine', 'rack', 'dining')
def _():
    w = mat('smoked-oak', 'ash', tint=(.29, .215, .155)); b = brass(); W, D, H = .90, .42, 1.12; z0 = .14
    case(W, D, H, w, z=z0, t=.022, r=.002); block((W-.044, D-.02, .018), w, (0, 0, z0+.56), r=.001); block((W-.044, D-.02, .018), w, (0, 0, z0+.86), r=.001); dw = (W-.048)/2
    for s in (-1, 1): door(f'door-{"left" if s < 0 else "right"}', dw, .525, (s*(dw/2+.001), -D/2+.004, z0+.286), w, side=s, style='slat', pull=lambda x, y, z, s=s: bar_pull(b, (x-s*(dw/2-.03), y, z+.05), .16, True, .0045, .024))
    c = .141; n = 6; dg = mat('dark-bottle', color=(.045, .07, .05), rough=.08); cap = [mat('capsule-red', color=(.35, .07, .08), rough=.35, metal=.3), mat('capsule-gold', color=(.62, .50, .28), rough=.35, metal=.7)]
    for i in range(n-1): block((.010, D-.04, .282), w, (-W/2+.022+(i+1)*(W-.044)/n, .005, z0+.71), r=.001, grain=2)
    block((W-.046, D-.04, .010), w, (0, .005, z0+.71), r=.001)
    for i in range(n):
        for j in range(2):
            if (i, j) in ((1, 1), (4, 0), (5, 1)): continue
            lathe([(0, 0), (.0365, 0), (.0375, .004), (.0375, .19), (.032, .215), (.0155, .245), (.014, .29), (.0155, .292), (.0155, .30), (0, .30)], dg, (-W/2+.022+(i+.5)*(W-.044)/n, .13, z0+.578+j*.146+.0375), (90, 0, 0), 28); lathe([(.0162, 0), (.0162, .045), (.014, .047), (0, .047)], cap[(i*3+j) % 2], (-W/2+.022+(i+.5)*(W-.044)/n, -.127, z0+.578+j*.146+.0375), (90, 0, 0), 20)
    for i in range(5): lathe([(0, 0), (.034, 0), (.037, .003), (.040, .085), (.038, .085), (.035, .008), (0, .008)], glass(), (-.33+i*.095, -.06+.05*(i % 2), z0+.870), n=28)
    for i, q in enumerate(((.10, .13, .08), (.36, .19, .08))): lathe([(0, 0), (.040, 0), (.042, .005), (.042, .11), (.036, .135), (.015, .155), (.014, .19), (.018, .192), (.018, .215), (0, .216)], mat(f'spirit-{i}', color=q, rough=.05), (.22+i*.12, .02, z0+.870), n=32)
    feet(b, W, D, z0)


@model('record-player-cabinet', 'Record cabinet with turntable', 'cabinet', 'records', 'turntable', 'music', 'mid-century')
def _():
    w = walnut(); W, D, H = 1.05, .42, .46; z0 = .20; b = black(); a = steel()
    case(W, D, H, w, z=z0, t=.02, r=.003); 
    for x in (-.18, .17): block((.016, D-.04, H-.04), w, (x, 0, z0+H/2), r=.001, grain=2)
    g = random.Random(4)
    for x0, x1, k in ((-.500, -.192, 0), (-.168, .158, 1)):
        x = x0
        while x < x1-(.03 if k else .004): t = g.uniform(.0033, .0048); block((t, .315, .315), (lambda q, C: mat(f'sleeve-{q}', color=C[q], rough=.6))(g.randrange(7), ((.62, .22, .16), (.84, .80, .70), (.16, .22, .30), (.10, .10, .11), (.80, .62, .28), (.32, .42, .36), (.55, .50, .46))), (x+t/2, -.02+g.uniform(-.006, .006), z0+.02+.158), (0, g.uniform(-.4, .4), 0), r=0); x += t+.0008
    door('door', .322, H-.044, (.3425, -D/2+.004, z0+H/2), w, side=1, style='slat', pull=lambda x, y, z: knob(brass(), (x-.135, y, z+.05), .012, .022))
    feet(w, W, D, z0); z = z0+H; X = -.16
    slab([(p+X, q) for p, q in rrect(.44, .35, .012, 4)], z+.018, z+.075, w, .003); [lathe([(0, 0), (.022, 0), (.022, .018), (0, .018)], b, (X+s*.18, q*.135, z), n=20) for s in (-1, 1) for q in (-1, 1)]
    slab([(p+X, q) for p, q in rrect(.435, .345, .011, 4)], z+.075, z+.078, b, .001)
    vin = [(0, 0), (.150, 0), (.1505, .001), (.150, .002)]+[(r, .002+(.0004 if i % 2 else 0)) for i, r in enumerate(np.linspace(.146, .058, 45))]+[(.051, .0018), (.050, .0022), (0, .0022)]
    def plat(): lathe([(0, 0), (.148, 0), (.150, .003), (.150, .018), (.147, .020), (0, .020)], a, (X-.045, 0, z+.080), n=72); lathe(vin, mat('vinyl', color=(.045, .045, .048), rough=.28), (X-.045, 0, z+.1005), n=80); lathe([(0, 0), (.050, 0), (.050, .0003), (0, .0003)], mat('record-label', color=(.66, .24, .16), rough=.6), (X-.045, 0, z+.1028), n=48); lathe([(0, 0), (.0035, 0), (.003, .012), (0, .014)], a, (X-.045, 0, z+.102), n=12)
    join('platter', new(plat), (X-.045, 0, z+.08))
    def arm(): lathe([(0, 0), (.026, 0), (.026, .014), (.012, .018), (.012, .040), (0, .042)], a, (X+.165, .11, z+.078), n=28); sweep(smooth_path([(X+.168, .165, z+.116), (X+.165, .11, z+.116), (X+.160, .0, z+.114), (X+.140, -.075, z+.112), (X+.118, -.105, z+.110)], 6), a, .0042, 10); sweep([(X+.170, .165, z+.116), (X+.1725, .195, z+.116)], b, .014, 20); block((.017, .036, .010), b, (X+.106, -.120, z+.108), (0, 0, -36), r=.002)
    join('tonearm', new(arm), (X+.165, .11, z+.078)); lathe([(0, 0), (.012, 0), (.012, .010), (0, .011)], a, (X+.18, -.14, z+.078), n=24); vase(mat('raw-clay', 'plaster', tint=(.62, .44, .33), tile=1), .34, .02, z, .9)
