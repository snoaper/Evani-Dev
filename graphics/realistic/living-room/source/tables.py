"""Dining, coffee, side and console tables."""
from kit import *
from seating import oak, walnut


def boards(n, L, W, t, z, m, x=0, y=0, gap=.0012, r=.003):
    w = W/n
    for i in range(n): block((L, w-gap, t), m, (x, y+(i-(n-1)/2)*w, z+R.uniform(-.0006, .0006)), r=r, seg=2)


@model('farmhouse-trestle-table', 'Farmhouse trestle dining table', 'dining', 'table', 'farmhouse', 'rustic', 'oak')
def _():
    w = mat('aged-oak', 'planks', tint=(.47, .34, .23)); L, W = 2.20, .96
    boards(5, L-.20, W, .045, .735, w, r=.005)
    for s in (-1, 1):
        block((.098, W+.006, .046), w, (s*(L/2-.049), 0, .735), r=.005, grain=1)
        for y in (-.3, 0, .3): lathe([(0, 0), (.007, 0), (.006, .002), (0, .0025)], mat('dark-peg', color=(.16, .10, .07), rough=.7), (s*(L/2-.049), y, .7575), n=12)
        x = s*.72; block((.11, .74, .075), w, (x, 0, .0375+.012), r=.008); block((.10, .66, .07), w, (x, 0, .677), r=.007)
        for y in (-1, 1): block((.10, .05, .012), w, (x, y*.33, .006), r=.002)
        block((.095, .15, .555), w, (x, 0, .365), r=.008)
        for y in (-1, 1): block((.055, .055, .46), w, (x, y*.165, .375), (y*24, 0, 0), r=.005)
        block((.04, .028, .13), w, (s*.80, 0, .29), r=.004)
    block((1.66, .04, .11), w, (0, 0, .29), r=.006)


@model('round-pedestal-table', 'Round pedestal dining table', 'dining', 'table', 'round', 'pedestal', 'walnut')
def _():
    w = walnut(); slab(circle(.60, 96), .722, .752, w, .010); lathe([(.50, 0), (.50, .05), (.47, .05), (.47, 0)], w, (0, 0, .672), n=64)
    lathe([(0, .10), (.085, .10), (.09, .11), (.085, .13), (.062, .16), (.05, .20), (.055, .25), (.078, .32), (.085, .38), (.072, .45), (.050, .50), (.046, .53), (.062, .55), (.066, .57), (.055, .585), (.07, .62), (.16, .66), (.18, .675), (0, .675)], w, n=48)
    for k in range(4):
        a = math.radians(45+90*k); c, s = math.cos(a), math.sin(a)
        sweep(smooth_path([(c*q, s*q, z) for q, z in ((.05, .19), (.13, .20), (.24, .145), (.34, .065), (.415, .035), (.45, .035))], 9), w, lambda t: 1 if t < .93 else max(.45, math.sqrt(max(0, 1-((t-.93)/.075)**2))), name='foot', sec=[(x*1.25, y*.85) for x, y in [(.030*math.copysign(abs(math.cos(t))**.6, math.cos(t)), .030*math.copysign(abs(math.sin(t))**.6, math.sin(t))) for t in np.linspace(0, 2*math.pi, 16, endpoint=False)]])
        lathe([(0, 0), (.02, 0), (.024, .004), (.024, .012), (0, .012)], brass(), (c*.425, s*.425, 0), n=20)


@model('oak-dining-table', 'Oak dining table with rounded legs', 'dining', 'table', 'oak', 'scandinavian')
def _():
    w = oak(); slab(rrect(1.90, .92, .05), .716, .744, w, .009)
    for x in (-1, 1):
        for y in (-1, 1): sweep([(x*.865, y*.375, 0), (x*.835, y*.355, .69), (x*.835, y*.355, .717)], w, lambda t: .017+.014*t, 24, name='leg')
        block((.022, .66, .07), w, (x*.835, 0, .680), r=.005)
    for y in (-1, 1): block((1.63, .022, .07), w, (0, y*.355, .680), r=.005)


@model('glass-dining-table', 'Glass dining table with crossed steel legs', 'dining', 'table', 'glass', 'modern')
def _():
    b = black(); slab(rrect(1.80, .90, .04), .738, .750, glass('tempered-glass'), .003)
    for s in (-1, 1):
        for q in (-1, 1): block((.05, .012, 1.0), b, (s*.55, q*.0075, .362), (0, q*43.5, 0) if False else (q*41, 0, 0), r=.002, grain=2)
        for y in (-1, 1): lathe([(0, 0), (.028, 0), (.028, .008), (0, .008)], steel(), (s*.55, y*.31, .730), n=28); block((.05, .10, .006), b, (s*.55, y*.32, .727), r=.001); block((.05, .10, .006), b, (s*.55, y*.32, .003), r=.001)
    block((1.12, .03, .03), b, (0, 0, .362), r=.003)


@model('marble-coffee-table', 'Round marble coffee table', 'coffee table', 'table', 'marble', 'brass')
def _():
    slab(circle(.425, 96), .370, .392, marble(), .005); b = brass(); n = 4
    for k in range(n):
        a = 2*math.pi*k/n; P = [(math.cos(a+t)*r, math.sin(a+t)*r, z) for t, r, z in ((-.5, .34, .008), (-.5, .34, .366), (.5, .34, .366), (.5, .34, .008))]
        for p, q in zip(P, P[1:]): sweep([p, q], b, .008, 12)
        for p in P: put(lathe([(0, 0), (.0082, 0), (.0082, .001), (0, .0012)], b, n=12), p)
    sweep([(.34*math.cos(t), .34*math.sin(t), .008) for t in np.linspace(0, 2*math.pi, 80, endpoint=False)], b, .008, 12, closed=True)
    pile(-.12, .06, .3925, 2, 4); vase(mat('stoneware', 'plaster', tint=(.44, .47, .44), tile=1.2), .14, -.09, .392, .62)


@model('walnut-drawer-coffee-table', 'Walnut coffee table with drawer', 'coffee table', 'table', 'walnut', 'mid-century', 'drawer')
def _():
    w = walnut(); W, D = 1.15, .58; b = brass()
    slab(rrect(W, D, .025), .402, .424, w, .006); block((W-.06, D-.04, .016), w, (0, 0, .272), r=.002)
    for s in (-1, 1): block((.018, D-.04, .114), w, (s*(W/2-.05), 0, .337), r=.002)
    block((W-.10, .016, .114), w, (0, D/2-.03, .337), r=.002); block((.018, D-.06, .114), w, (.10, 0, .337), r=.002)
    drawer('drawer', .592, .108, D-.14, (-.204, -D/2+.022, .337), w, lambda x, y, z: knob(b, (x, y, z), .012, .022))
    pile(.32, .02, .2805, 2, 9)
    for x in (-1, 1):
        for y in (-1, 1): taper(w, x*(W/2-.13), y*(D/2-.1), .265, .011, .019, 10)


@model('nesting-side-tables', 'Set of three nesting tables', 'side table', 'table', 'nesting', 'set')
def _():
    b = black(); w = oak()
    for k, (W, D, H) in enumerate(((.55, .40, .55), (.46, .36, .48), (.37, .32, .41))):
        def go():
            y0 = -k*.115; block((W, D, .02), w, (0, y0, H-.01), r=.004)
            for s in (-1, 1):
                x = s*(W/2-.012); P = [(x, y0-D/2+.012, H-.026), (x, y0-D/2+.012, .006), (x, y0+D/2-.012, .006), (x, y0+D/2-.012, H-.026)]
                for p, q in zip(P, P[1:]+P[:1]): e = [abs(j-i)+.012 for i, j in zip(p, q)]; block(e, b, [(i+j)/2 for i, j in zip(p, q)], r=.0015)
        join(f'table-{k+1}', new(go), (0, -k*.115, 0))


@model('live-edge-coffee-table', 'Live-edge slab coffee table', 'coffee table', 'table', 'live edge', 'rustic')
def _():
    w = mat('slab', 'burr', tint=(.45, .30, .19)); bk = mat('bark-edge', 'bark', tint=(.25, .18, .13), tile=.5); g = np.random.default_rng(6); ph = g.uniform(0, 6, 8); n = 90
    e = lambda x, k: .27+.030*math.sin(x*3.1+ph[k])+.016*math.sin(x*7.7+ph[k+1])+.007*math.sin(x*19+ph[k+2])+.003*math.sin(x*43+ph[k+3]); X = np.linspace(-.62, .62, n)
    o = [(x, -e(x, 0)) for x in X]+[(x, e(x, 4)) for x in X[::-1]]; slab(o, .372, .424, w, .004)
    for sg, k in ((-1, 0), (1, 4)):
        G = np.array([[(x, sg*(e(x, k)+.004+.011*math.sin(math.pi*t)+.003*math.sin(x*60+t*5)*math.sin(math.pi*t)), .374+.046*t) for t in np.linspace(0, 1, 7)] for x in X]); surf(G, bk, 'bark', flip=sg > 0, across=True)
    for s in (-1, 1):
        for a, b in (((s*.42, -.20, .008), (s*.34, -.13, .366)), ((s*.42, -.20, .008), (s*.46, -.13, .366)), ((s*.42, .20, .008), (s*.34, .13, .366)), ((s*.42, .20, .008), (s*.46, .13, .366))): sweep([a, b], black(), .006, 12)
        for y in (-1, 1): block((.16, .05, .005), black(), (s*.40, y*.13, .3695), r=.001)
    for x, y, a in ((.18, .06, 12), (.18, -.06, 12)): put(block((.07, .018, .0035), mat('inlay', 'maple', tint=(.50, .33, .20)), r=0), (x-.4, y, .4245), (0, 0, 90+a))


@model('entry-console-table', 'Console table with two drawers', 'console', 'table', 'hall', 'drawers')
def _():
    p = mat('painted-green', 'paint', tint=(.30, .36, .32), nor=.6); w = mat('oak-top', 'oak', gain=.85); W, D = 1.20, .36; b = mat('aged-brass', color=(.52, .42, .27), rough=.4, metal=1)
    slab(rrect(W, D, .008, 4), .782, .806, w, .006)
    for x in (-1, 1):
        for y in (-1, 1): block((.045, .045, .16), p, (x*(W/2-.045), y*(D/2-.04), .702), r=.003); lathe([(0, 0), (.013, 0), (.017, .01), (.012, .03), (.014, .06), (.021, .30), (.022, .46), (.015, .50), (.022, .52), (.022, .545), (.016, .56), (.022, .58), (.022, .624), (0, .624)], p, (x*(W/2-.045), y*(D/2-.04), 0), n=28)
        block((.018, D-.12, .13), p, (x*(W/2-.04), 0, .715), r=.002)
    block((W-.13, .018, .13), p, (0, D/2-.035, .715), r=.002); block((W-.13, .018, .016), p, (0, -D/2+.035, .658), r=.002); block((W-.13, .018, .012), p, (0, -D/2+.035, .775), r=.002); block((.03, .018, .11), p, (0, -D/2+.035, .715), r=.002)
    for s in (-1, 1): drawer(f'drawer-{"left" if s < 0 else "right"}', .511, .098, D-.12, (s*.274, -D/2+.024, .717), p, lambda x, y, z: knob(b, (x, y, z), .015, .026))
    block((W-.13, D-.09, .018), w, (0, 0, .17), r=.003)
    vase(mat('white-ceramic', color=(.87, .85, .81), rough=.32), -.38, .0, .806, 1.15); pile(.34, .02, .806, 3, 12); 


@model('round-side-table', 'Round side table with lower shelf', 'side table', 'table', 'end table', 'walnut')
def _():
    w = walnut(); b = brass(); slab(circle(.235, 72), .530, .548, w, .005); sweep([(.231*math.cos(t), .231*math.sin(t), .556) for t in np.linspace(0, 2*math.pi, 72, endpoint=False)], b, name='gallery', closed=True, sec=[(-.009, -.002), (.009, -.002), (.009, .002), (-.009, .002)])
    slab(circle(.18, 64), .185, .199, w, .004)
    for k in range(3):
        a = 2*math.pi*k/3+.5; c, s = math.cos(a), math.sin(a); sweep([(c*.225, s*.225, 0), (c*.186, s*.186, .19), (c*.205, s*.205, .53)] if False else [(c*.215, s*.215, 0), (c*.186, s*.186, .19), (c*.135, s*.135, .53)], b, .007, 14)


@model('c-shape-side-table', 'C-shaped sofa side table', 'side table', 'table', 'laptop', 'modern')
def _():
    b = black(); w = walnut(); slab(rrect(.48, .30, .02), .604, .624, w, .004); t = .022
    for y in (-1, 1): block((.44, t, t), b, (0, y*.12, .592), r=.002); block((t, t, .60), b, (.21, y*.12, .303), r=.002); block((.44, t, t), b, (0, y*.12, .011), r=.002)
    block((t, .22, t), b, (.21, 0, .011), r=.002); block((t, .22, t), b, (.21, 0, .592), r=.002)


@model('brass-bar-cart', 'Brass and glass bar cart', 'bar cart', 'trolley', 'glass', 'brass', 'drinks')
def _():
    b = brass(); W, D = .74, .42; rb = mat('tyre', color=(.08, .08, .08), rough=.85)
    for y in (-1, 1): sweep(smooth_path([(-W/2, y*D/2, .10), (-W/2, y*D/2, .66), (-W/2+.03, y*D/2, .755), (-W/2+.12, y*D/2, .79), (W/2-.12, y*D/2, .79), (W/2-.03, y*D/2, .755), (W/2, y*D/2, .66), (W/2, y*D/2, .10)], 7), b, .0095, 14)
    for z in (.20, .64):
        for y in (-1, 1): sweep([(-W/2, y*D/2, z), (W/2, y*D/2, z)], b, .0075, 12); sweep([(-W/2, y*D/2, z+.06), (W/2, y*D/2, z+.06)], b, .004, 10)
        for x in (-1, 1): sweep([(x*W/2, -D/2, z), (x*W/2, D/2, z)], b, .0075, 12); sweep([(x*W/2, -D/2, z+.06), (x*W/2, D/2, z+.06)], b, .004, 10)
        block((W-.02, D-.02, .006), glass('smoked-glass'), (0, 0, z+.0105), r=.001)
    sweep([(-W/2+.0, -D/2, .755), (-W/2, D/2, .755)], b, .0095, 14)
    for i, (x, y) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        def go(): put(lathe([(0, -.009), (.03, -.009), (.040, -.007), (.043, 0), (.040, .007), (.03, .009), (0, .009)], rb, n=32), (x*W/2, y*D/2, .043), (90, 0, 0)); [put(lathe([(0, 0), (.026, 0), (.024, .002), (0, .003)], b, n=24), (x*W/2, y*D/2+q*.0085, .043), (-90*q, 0, 0)) for q in (-1, 1)]
        join(f'wheel-{i+1}', new(go), (x*W/2, y*D/2, .043))
        for q in (-1, 1): block((.014, .003, .065), b, (x*W/2, y*D/2+q*.014, .070), r=.0008)
        lathe([(0, 0), (.017, 0), (.017, .008), (0, .008)], b, (x*W/2, y*D/2, .098), n=20)
    # a few things to serve with
    bt = [(0, 0), (.036, 0), (.038, .004), (.038, .17), (.034, .195), (.016, .225), (.0145, .285), (.0165, .287), (.0165, .297), (0, .297)]
    for x, y, c in ((-.22, .08, (.10, .20, .12)), (-.12, .11, (.33, .17, .07))): lathe(bt, mat(f'bottle-{x}', color=c, rough=.06), (x, y, .6535), n=32); lathe([(0, 0), (.0172, 0), (.0172, .05), (0, .051)], black(), (x, y, .6535+.25), n=20); lathe([(.0384, 0), (.0384, .08)], mat('label', color=(.86, .82, .72), rough=.8), (x, y, .6535+.05), n=32)
    for x, y in ((.12, .04), (.22, .08), (.18, -.06)): lathe([(0, 0), (.032, 0), (.036, .003), (.039, .085), (.037, .085), (.034, .008), (0, .008)], glass(), (x, y, .6535), n=32)
    pile(.05, 0, .2135, 2, 20)
