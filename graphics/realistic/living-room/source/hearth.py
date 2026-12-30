"""Fireplaces, stoves and standing pieces."""
from kit import *
from seating import oak, walnut


def embers(x0, x1, y0, y1, z, seed=1):
    g = np.random.default_rng(seed); n = 28; a = mat('ash', 'plaster', tint=(.34, .32, .30), tile=.8); X, Y = np.meshgrid(np.linspace(x0, x1, n), np.linspace(y0, y1, n), indexing='ij')
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(-1, 1, n), indexing='ij'); surf(np.stack([X, Y, z+.035*np.clip(1-u**4, 0, 1)*np.clip(1-v**4, 0, 1)+g.normal(0, .0025, X.shape)], 2), a, 'ash')
    ch = mat('charcoal', 'bark', tint=(.075, .07, .068), tile=.4); em = ember()
    for i in range(34):
        s = g.uniform(.012, .034); block((s*1.5, s, s*.8), em if i % 3 == 0 else ch, (g.uniform(x0, x1)*.75, (y0+y1)/2+(y1-y0)*g.uniform(-.32, .32), z+.036), tuple(g.uniform(0, 180, 3)), r=s*.2)


def fire_logs(y, z, w=.5, r=.052):
    log((0, y+.10, z+r), r, w, (0, 0, 3), 1); log((.02, y-.06, z+r*.95), r*.92, w*.92, (0, 0, -4), 2); log((-.03, y+.02, z+r*2.6), r*.86, w*.86, (0, 4, 14), 3); log((.05, y+.05, z+r*4.0), r*.7, w*.7, (0, -8, -22), 4)


def grate(y, z, w=.52, d=.28):
    i = mat('cast-iron', 'iron', tint=(.10, .10, .10))
    for k in range(7): x = (k/6-.5)*w*.92; sweep(smooth_path([(x, y-d/2-.02, z+.075), (x, y-d/2+.02, z+.012), (x, y, z), (x, y+d/2, z+.004)], 5), i, .008, 8)
    for q in (-d*.3, d*.3): block((w, .016, .016), i, (0, y+q, z-.012), r=.003); [block((.016, .016, .07), i, (s*w*.45, y+q, z-.05), r=.003) for s in (-1, 1)]


BR = ((.80, .76, .74), (.60, .52, .50), (1, 1, 1), (.72, .74, .80), (.90, .80, .72), (.46, .42, .44))
def brick(size, i, at, rot=(0, 0, 0), grain=0):
    """One fired brick: shared surface, own shade, worn corners and slightly bowed faces."""
    o = block(size, mat(f'brick-{i}', 'brick', tint=(.58, .33, .245), shade=BR[i]), at, rot, r=.0055, grain=grain, res=.11)
    g = np.random.default_rng(R.randrange(99999)); h = np.array(size)/2; q = o.v/h; k = g.normal(0, 1, (3, 3)); near = (np.abs(q) > .8).sum(1) >= 2
    o.v = o.v+np.sin(o.v@k*28+g.uniform(0, 6, 3))*.0008-q*near[:, None]*np.abs(g.normal(0, .0011, (len(q), 1))); o.nrm = None; o.angle = math.radians(60); return o


def bricks(x0, x1, z0, z1, y, d=.10, m=None, off=0, hole=None, mortar=True, tone=None):
    """Running bond laid brick by brick; hole=(x0, x1, z1) leaves the firebox open."""
    bw, bh, j = .215, .065, .010; row = 0; z = z0
    mo = mat('mortar', 'plaster', tint=(.62, .59, .54), tile=.7, nor=1.5)
    while z+bh <= z1+.012:
        x = x0-((bw+j)/2 if (row+off) % 2 else 0)
        while x < x1-.002:
            a, b = max(x, x0), min(x+bw, x1); seg = [(a, b)]
            if hole and z < hole[2]-.002: seg = [(a, min(b, hole[0]))] if a < hole[0]-.004 and b <= hole[1] else [(max(a, hole[1]), b)] if b > hole[1]+.004 and a >= hole[0] else [] if a >= hole[0] else [(a, hole[0]), (hole[1], b)]
            for p, q in seg:
                if q-p > .02: brick((q-p, d, bh), R.choice((0, 0, 1, 2, 2, 3, 4, 4, 5)), ((p+q)/2, y+R.uniform(-.0025, .0025), z+bh/2), (0, R.uniform(-.35, .35), R.uniform(-.3, .3)))
            x += bw+j
        z += bh+j; row += 1
    if mortar:
        for a, b, c, e in (((x0, x1, z0, z1),) if not hole else ((x0, hole[0], z0, z1), (hole[1], x1, z0, z1), (hole[0], hole[1], hole[2]+.002, z1))): block((b-a-.004, d-.012, e-c-.002), mo, ((a+b)/2, y+.002, (c+e)/2), r=0)
    return z


def firebox(w, h, d, y, z, m):
    """Inside of the opening, splayed towards the back."""
    a, b = w/2, w/2*.72; P = lambda x, yy, zz: (x, y+yy, z+zz); t = .012
    for q in ([P(-a, 0, 0), P(-b, d, 0), P(-b, d, h), P(-a, 0, h)], [P(-b, d, 0), P(b, d, 0), P(b, d, h), P(-b, d, h)], [P(b, d, 0), P(a, 0, 0), P(a, 0, h), P(b, d, h)], [P(-a, 0, 0), P(a, 0, 0), P(b, d, 0), P(-b, d, 0)], [P(-b, d, h), P(b, d, h), P(a, 0, h), P(-a, 0, h)]):
        s = math.dist(q[0], q[1]); mesh('firebox', q, [[3, 2, 1, 0]] if False else [[0, 1, 2, 3]], [(0, 0), (s, 0), (s, h), (0, h)], m)


@model('brick-fireplace', 'Brick fireplace with oak beam mantel', 'fireplace', 'hearth', 'brick', 'mantel', 'rustic')
def _():
    W, D, H = 1.56, .34, 1.20; o = (-.40, .40, .75); soot = mat('sooty-brick', 'brick', gain=.28); bk = mat('aged-oak', 'planks', tint=(.38, .26, .17))
    slate = mat('hearth-slate', 'stone', tint=(.25, .26, .27))
    for i in range(3): block((W/3+.05, .44+D, .05), slate, ((i-1)*(W/3+.053), -.18, .025), r=.005)
    z = bricks(-W/2, W/2, .05, H, -D/2+.05, hole=o)
    for s in (-1, 1): bricks_side = [brick((.10, D-.10, .065), (k*2+(s > 0)) % 5, (s*(W/2-.052), .05, .05+.0325+k*.075), grain=1) for k in range(int((H-.05)/.075))]; block((.09, D-.11, H-.06), mat('mortar'), (s*(W/2-.056), .05, .05+(H-.06)/2), r=0)
    # soldier course over the opening
    n = 11
    for i in range(n): brick((.8/n-.005, .108, .15), (0, 2, 1, 4, 0, 2, 4, 3, 2, 0, 4)[i], (-.40+.8/n*(i+.5), -D/2+.046, .752+.075), grain=2)
    firebox(.80, .75, D-.10, -D/2+.09, .052, soot); block((W-.012, .02, H-.052), mat('mortar'), (0, D/2+.002, .05+(H-.052)/2), r=.003); block((W-.10, D-.105, .02), mat('mortar'), (0, .055, H-.014), r=.003); block((.86, .02, .03), black(), (0, -D/2+.02, .748), r=.003)
    grate(0, .16, .50, .24); embers(-.24, .24, -.10, .12, .056); fire_logs(-.03, .172, .46, .042)
    G = []; L, hh, dd = 1.74, .15, .22     # hewn beam: a box with tool marks
    for x in np.linspace(-L/2, L/2, 60): e = 1-.02*(abs(x) > L/2-.02); G.append([(x, -D/2+.02+yy*e+.0035*math.sin(x*37+k)+.002*math.sin(x*91+k*2), H+.085+zz*e+.003*math.sin(x*29+k*1.7)) for k, (yy, zz) in enumerate([(p*dd/2*(1-.06*(abs(q) > .9)), q*hh/2) for p, q in ((-1, -.9), (-1, -.3), (-1, .3), (-1, .9), (-.9, 1), (-.3, 1), (.3, 1), (.9, 1), (1, .9), (1, 0), (1, -.9), (.9, -1), (0, -1), (-.9, -1))])])
    surf(G, bk, 'beam', closed_v=True, across=True)
    for e in (0, -1): f = list(range(14)); k = mesh('beam-end', G[e], [f if e else f[::-1]], [(p[1], p[2]) for p in (G[e] if e else G[e][::-1])], bk); (k.normal()[0]*(1 if e else -1) < 0) and k.flip()


@model('marble-mantel-fireplace', 'Marble mantel fireplace with cast insert', 'fireplace', 'mantel', 'marble', 'victorian', 'classic')
def _():
    m = marble(); i = mat('cast-iron', 'iron', tint=(.10, .10, .10)); W, H = 1.42, 1.12
    for s in (-1, 1):
        x = s*(W/2-.12); block((.23, .13, .13), m, (x, 0, .065+.03), r=.004); block((.20, .10, .72), m, (x, .01, .52), r=.004); block((.13, .014, .58), m, (x, -.045, .52), r=.005); block((.075, .012, .50), m, (x, -.054, .52), r=.005)
        block((.225, .125, .035), m, (x, 0, .895), r=.008); lathe([(0, 0), (.055, 0), (.055, .006), (.046, .012), (.036, .010), (.030, .016), (.014, .022), (0, .024)], m, (x, -.047, .975), (90, 0, 0), 36); block((.20, .11, .13), m, (x, .005, .977), r=.004)
    block((W-.44, .09, .20), m, (0, .015, .945), r=.004); [block((.30, .010, .105), m, (q*.285, -.033, .945), r=.0045) for q in (-1, 1)]; [block((.255, .010, .060), m, (q*.285, -.039, .945), r=.0045) for q in (-1, 1)]
    block((.235, .030, .150), m, (0, -.036, .945), r=.006); lathe([(0, 0), (.060, 0), (.060, .005), (.053, .010), (.046, .007), (.040, .007), (.030, .013), (.016, .018), (0, .019)], m, (0, -.050, .945), (90, 0, 0), 40)
    for a in range(12): t = a*math.pi/6; o_ = lathe([(0, -.4), (.55, -.3), (.8, 0), (.55, .3), (0, .4)], m, n=10); o_.angle = None; o_.scale = (.012, .010, .026); put(o_, (.030*math.sin(t), -.062, .945+.030*math.cos(t)), (0, math.degrees(t), 0))
    for q in (-1, 1): sweep([(q*.072, -.052, .885), (q*.072, -.052, 1.005)], m, .0045, 10); sweep([(q*.100, -.052, .885), (q*.100, -.052, 1.005)], m, .0045, 10)
    prof = [(-.0, 0), (.015, .004), (.022, .018), (.035, .026), (.055, .030)]
    for k, (d, z, h) in enumerate(((.155, 1.045, .018), (.19, 1.063, .018), (.27, 1.081, .034))): slab([(a, b-(d-.13)/2+.0) for a, b in rrect(W+.02+k*.05, d, .008, 3)], z, z+h, m, .006)
    # insert
    w = W-.46; o = .44
    sl = mat('slate-tile', color=(.14, .16, .17), rough=.25)
    for s in (-1, 1):
        block(((w-o)/2-.02, .02, .84), i, (s*(o/2+(w-o)/4+.0), .035, .45), r=.004)
        for k in range(5): block((.135, .012, .135), mat(f'glazed-tile', color=(.13, .26, .24), rough=.12), (s*(o/2+(w-o)/4), .022, .125+k*.141), r=.004)
        for q in (-1, 1): block((.012, .016, .74), i, (s*(o/2+(w-o)/4)+q*.080, .022, .42), r=.004, grain=2)
    A = np.linspace(0, math.pi, 25); out = [(-w/2, .85), (w/2, .85)]
    G = [[(-o/2*math.cos(a), .03, .50+.20*math.sin(a)), (-(w/2-.13)*math.cos(a)/max(abs(math.cos(a)), abs(math.sin(a)))*(1.0) if abs(math.cos(a)) > .72 else -(w/2-.13)*math.cos(a)/.72, .03, min(.85, .50+.35*math.sin(a)/max(.72, abs(math.sin(a))) if abs(math.cos(a)) > .72 else .85))] for a in A]; surf(G, i, 'arch-plate', flip=False); surf(G, i, 'arch-plate-back', flip=True)
    sweep([(-o/2, .022, .06)]+[(-o/2*math.cos(a), .022, .50+.20*math.sin(a)) for a in A]+[(o/2, .022, .06)], i, .013, 12); sweep([(-o/2-.025, .026, .06)]+[(-(o/2+.025)*math.cos(a), .026, .50+.225*math.sin(a)) for a in A]+[(o/2+.025, .026, .06)], i, .006, 10)
    firebox(o+.04, .74, .24, .045, .045, mat('soot', 'iron', tint=(.09, .085, .08))); block((W+.0, .44, .035), m, (0, -.14, .0175), r=.004); block((W-.02, .01, 1.03), dark(), (0, .30, .52), r=0); [block((.01, .24, 1.03), dark(), (s*(W/2-.02), .18, .52), r=0) for s in (-1, 1)]; block((W-.03, .25, .01), dark(), (0, .175, 1.035), r=0)
    for k in range(9): block((.010, .012, .10+.02*math.sin(k/8*math.pi)), i, (-.17+k*.0425, -.005, .17), r=.002, grain=2)
    block((.40, .018, .02), i, (0, -.005, .115), r=.004); block((.40, .016, .014), i, (0, -.005, .222), r=.004); embers(-.15, .15, .06, .20, .13, 3)


@model('wood-burning-stove', 'Wood-burning stove with glass door', 'stove', 'wood burner', 'fireplace', 'cast iron')
def _():
    i = mat('stove-paint', 'iron', tint=(.12, .12, .125)); W, D, H = .52, .38, .46; z0 = .16; g = mat('fire-glass', color=(.95, .93, .9), rough=.04, glass=True)
    for s in (-1, 1): block((.022, D, H), i, (s*(W/2-.011), 0, z0+H/2), r=.006)
    block((W, .02, H), i, (0, D/2-.01, z0+H/2), r=.006); block((W, D, .02), i, (0, 0, z0+.01), r=.006); block((W, D, .02), i, (0, 0, z0+H-.01), r=.006); slab(rrect(W+.05, D+.05, .03), z0+H, z0+H+.026, i, .007); slab(rrect(W+.03, D+.03, .03), z0-.016, z0, i, .005)
    for s in (-1, 1): block((.055, .02, H), i, (s*(W/2-.0275), -D/2+.01, z0+H/2), r=.004, grain=2)
    block((W-.10, .02, .05), i, (0, -D/2+.01, z0+H-.025), r=.004); block((W-.10, .02, .07), i, (0, -D/2+.01, z0+.035), r=.004)
    def d():
        w, h = .44, .345; y = -D/2-.012; z = z0+.255
        for s in (-1, 1): block((.05, .024, h), i, (s*(w/2-.025), y, z), r=.006, grain=2); block((w-.09, .024, .05), i, (0, y, z+s*(h/2-.025)), r=.006)
        block((w-.09, .005, h-.09), g, (0, y+.003, z), r=0); sweep([(s*q, y-.013, z+t) for s, q, t in ((-1, .172, -.125), (1, .172, -.125), (1, .172, .125), (-1, .172, .125))], i, .004, 8, closed=True)
        block((.016, .03, .03), i, (w/2-.022, y-.022, z), r=.004); sweep(smooth_path([(w/2-.022, y-.035, z+.0), (w/2-.022, y-.055, z-.02), (w/2-.022, y-.062, z-.10)], 6), steel(), .006, 12)
        lathe([(0, 0), (.010, 0), (.012, .02), (.011, .07), (.006, .078), (0, .079)], mat('ash-handle', 'ash'), (w/2-.022, y-.062, z-.165), n=20)
        for q in (-.11, .11): lathe([(0, 0), (.009, 0), (.009, .05), (0, .05)], i, (-w/2-.006, y, z+q-.025), n=16)
    join('door', new(d), (-.226, -D/2-.012, z0+.08))
    block((.12, .012, .014), steel(), (0, -D/2-.004, z0+.036), r=.004)
    for s in (-1, 1):
        for y in (-1, 1): sweep(smooth_path([(s*(W/2-.06), y*(D/2-.06), z0-.01), (s*(W/2-.03), y*(D/2-.035), z0-.05), (s*(W/2-.035), y*(D/2-.04), .06), (s*(W/2-.005), y*(D/2-.01), .008), (s*(W/2+.005), y*(D/2), .006)], 5), i, lambda t: .026-.013*t, 12)
    lathe([(0, 0), (.085, 0), (.085, .02), (.076, .024), (.075, .05), (.075, 1.10), (0, 1.10)], i, (0, .06, z0+H+.026), n=40); lathe([(.0755, 0), (.081, .002), (.081, .03), (.0755, .032)], i, (0, .06, z0+H+.60), n=40)
    fb = mat('firebrick', 'plaster', tint=(.50, .42, .33), tile=.8); block((W-.06, .02, H-.06), fb, (0, D/2-.035, z0+H/2), r=.002); [block((.02, D-.08, H-.06), fb, (s*(W/2-.035), 0, z0+H/2), r=.002) for s in (-1, 1)]
    embers(-.17, .17, -.12, .12, z0+.04, 5); fire_logs(-.02, z0+.075, .34, .036); slab(rrect(.90, .84, .02), -.012, 0, mat('hearth-slate', 'stone', tint=(.25, .26, .27)), .003)


@model('linear-gas-fireplace', 'Modern linear fireplace with timber wall', 'fireplace', 'modern', 'linear', 'gas', 'media wall')
def _():
    W, H, D = 1.90, 1.25, .30; c = mat('honed-stone', 'stone', tint=(.30, .30, .295), tile=2.2); w = walnut(); b = black(); x0, x1, z0, z1 = -.70, .70, .36, .72
    block((W, D, z0-.06), c, (0, 0, .06+(z0-.06)/2), r=.003); block((W-.06, D-.05, .06), dark(), (0, .02, .03), r=0); [block((W/2-x1, D, z1-z0-.003), c, (s*(W/2+x1)/2, 0, (z0+z1)/2), r=.003) for s in (-1, 1)]
    block((W-.03, D-.02, H-z1), dark(), (0, .01, (H+z1)/2), r=0); [block((.015, D-.004, H-z1-.003), w, (s*(W/2-.0075), .006, (H+z1)/2), r=.001, grain=2) for s in (-1, 1)]; n = 48
    for i in range(n): block((W/n*.62, .016, H-z1-.003), w, (-W/2+W/n*(i+.5), -D/2+.004, (H+z1)/2), r=.002, grain=2)
    block((W+.02, D+.02, .03), w, (0, 0, H+.0165), r=.003); iw = mat('burner-box', color=(.07, .07, .07), rough=.6, metal=.4)
    block((1.40, .012, z1-z0), iw, (0, D/2-.02, (z0+z1)/2), r=0); block((1.40, D-.03, .01), iw, (0, .0, z0+.008), r=0); block((1.40, D-.03, .01), iw, (0, 0, z1-.008), r=0)
    for s in (-1, 1): block((.012, D-.03, z1-z0), iw, (s*.698, 0, (z0+z1)/2), r=0); block((.014, .012, z1-z0), b, (s*.693, -D/2+.006, (z0+z1)/2), r=.002); block((1.40, .012, .014), b, (0, -D/2+.006, (z0+z1)/2+s*((z1-z0)/2-.007)), r=.002)
    block((1.25, .06, .02), b, (0, .02, z0+.022), r=.003); g = np.random.default_rng(8); P = [mat(f'pebble-{k}', 'plaster', tint=(.62, .60, .56), tile=.5, shade=q) for k, q in enumerate(((1, 1, 1), (.30, .30, .32), (.54, .47, .40)))]
    for k in range(330):
        s = g.uniform(.014, .030); o = lathe([(0, -.55*s), (.6*s, -.45*s), (s, 0), (.6*s, .45*s), (0, .55*s)], P[k % 3], n=9, name='pebble'); o.angle = None; o.scale = (1, g.uniform(.65, 1), g.uniform(.7, 1.1)); put(o, (g.uniform(-.66, .66), g.uniform(-.115, .115), z0+.024+g.uniform(0, .016)), tuple(g.uniform(-20, 20, 2))+(g.uniform(0, 180),))
    log((-.25, .02, z0+.075), .028, .42, (0, 3, 8), 11); log((.22, .04, z0+.072), .025, .38, (0, -4, -10), 12); log((.02, .0, z0+.115), .021, .34, (0, 6, 24), 13)
    pile(.62, 0, H+.0315, 2, 80); vase(mat('white-ceramic', color=(.87, .85, .81), rough=.32), -.66, 0, H+.0315, .95)


@model('fireside-log-basket', 'Iron log basket with split logs', 'fireplace', 'logs', 'basket', 'firewood')
def _():
    b = mat('cast-iron', 'iron', tint=(.10, .10, .10))
    for y in (-.17, .17): sweep(smooth_path([(-.27, y, .42), (-.265, y, .25), (-.20, y, .09), (0, y, .055), (.20, y, .09), (.265, y, .25), (.27, y, .42)], 7), b, .0075, 10); [sweep([(s*.17, y, .075), (s*.20, y*1.06, 0)], b, .0075, 10) for s in (-1, 1)]
    for x, z in ((-.27, .42), (-.262, .24), (-.20, .09), (-.10, .062), (0, .055), (.10, .062), (.20, .09), (.262, .24), (.27, .42)): sweep([(x, -.17, z), (x, .17, z)], b, .006, 10)
    sweep(smooth_path([(-.27, 0, .42), (-.24, 0, .56), (-.10, 0, .66), (.10, 0, .66), (.24, 0, .56), (.27, 0, .42)], 7), b, .0085, 12); k = 20
    for z, xs, r in ((.115, (-.135, -.02, .10), .050), (.205, (-.19, -.075, .045, .165), .052), (.30, (-.185, -.06, .065, .18), .052), (.39, (-.13, 0, .125), .050), (.475, (-.06, .055), .046)):
        for x in xs: k += 1; log((x, R.uniform(-.02, .02), z), r*R.uniform(.93, 1.07), R.uniform(.36, .43), (0, 0, 90+R.uniform(-3, 3)), k)


@model('fireplace-tool-set', 'Fireplace tool set on stand', 'fireplace', 'tools', 'poker', 'shovel', 'brush')
def _():
    b = mat('cast-iron', 'iron', tint=(.10, .10, .10)); g = mat('aged-brass', color=(.52, .42, .27), rough=.4, metal=1)
    lathe([(0, 0), (.115, 0), (.12, .006), (.115, .016), (.08, .024), (.03, .032), (.016, .05), (.010, .08), (.009, .60), (.014, .62), (.010, .64), (0, .64)], b, n=48); lathe([(0, 0), (.010, 0), (.02, .012), (.024, .03), (.016, .05), (.006, .06), (0, .062)], g, (0, 0, .64), n=28)
    H = [(0, 0), (.006, 0), (.011, .012), (.013, .05), (.011, .085), (.007, .095), (.013, .11), (.009, .124), (0, .126)]
    for k, nme in enumerate(('poker', 'shovel', 'brush', 'tongs')):
        a = math.radians(45+90*k); c, s = math.cos(a)*.075, math.sin(a)*.075; sweep(smooth_path([(0, 0, .565), (c*.6, s*.6, .558), (c, s, .55), (c*1.12, s*1.12, .565)], 5), b, .0045, 8)
        def go():
            lathe(H, g, (c, s, .57), n=20); sweep([(c, s, .12 if k else .06), (c, s, .575)], b, .0052, 10)
            if k == 0: sweep(smooth_path([(c, s, .065), (c, s, .045), (c+.004, s, .035)], 4), b, lambda t: .006*(1-.8*t), 8); sweep(smooth_path([(c, s, .10), (c+.02, s, .09), (c+.032, s, .11)], 5), b, lambda t: .0055*(1-.7*t), 8)
            if k == 1:
                G = np.array([[(c+u*(.045-.008*t), s+.012*(u*u)-.006, .165-.12*t) for u in np.linspace(-1, 1, 11)] for t in np.linspace(0, 1, 9)]); surf(G, b, 'blade'); surf(G+np.array((0, .002, 0)), b, 'blade-back', flip=True)
            if k == 2:
                lathe([(0, 0), (.020, 0), (.020, .03), (.008, .045), (0, .046)], g, (c, s, .115), n=24); bm = mat('bristle', color=(.20, .15, .10), rough=.95)
                for q in range(110): t = R.uniform(0, 6.28); r = .018*math.sqrt(R.random()); sweep([(c+r*math.cos(t), s+r*math.sin(t), .118), (c+r*1.5*math.cos(t), s+r*1.5*math.sin(t), .042+R.uniform(0, .006))], bm, .0011, 4, cap=False, name='bristle')
            if k == 3: [sweep(smooth_path([(c, s, .20), (c+q*.018, s, .16), (c+q*.016, s, .09), (c+q*.004, s, .05)], 5), b, .0045, 8) for q in (-1, 1)]
        join(nme, new(go), (c, s, .57))


@model('arched-floor-mirror', 'Arched floor mirror', 'mirror', 'floor mirror', 'arched', 'brass')
def _():
    b = brass(); W, H = .78, 1.80; r = W/2; A = np.linspace(0, math.pi, 41); P = [(-r, 0, 0), (-r, 0, .6)]+[(-r*math.cos(a), 0, H-r+r*math.sin(a)) for a in A]+[(r, 0, .6), (r, 0, 0)]
    def go():
        sweep(P, b, name='frame', closed=True, sec=[(-.010, -.016), (.010, -.016), (.012, -.013), (.012, .016), (-.012, .016), (-.012, -.013)])
        k = r-.008; Q = [(-k*math.cos(a), -.006, H-r+k*math.sin(a)) for a in A]+[(k, -.006, .010), (-k, -.006, .010)]; o = mesh('mirror-glass', Q, [list(range(len(Q)))], [(p[0], p[2]) for p in Q], mat('silvering', color=(.93, .94, .94), rough=.015, metal=1))
        if o.normal()[1] > 0: o.flip()
        q2 = [(x, .012, z) for x, _, z in Q]; o = mesh('backboard', q2, [list(range(len(q2)))], [(p[0], p[2]) for p in q2], mat('backing', 'oak', gain=.7)); o.normal()[1] < 0 and o.flip()
    j = join('mirror', new(go), (0, 0, 0)); j.rot = euler((math.radians(-7), 0, 0)); j.location = (0, 0, .012)
    sweep(smooth_path([(-.24, .150, 1.14), (-.24, .30, .50), (-.24, .40, .012), (.24, .40, .012), (.24, .30, .50), (.24, .150, 1.14)], 6), b, .007, 12)


@model('cane-folding-screen', 'Three-panel woven folding screen', 'room divider', 'screen', 'cane', 'woven')
def _():
    w = oak(); c = cane(); e = mat('cane-spline', 'straw', tint=(.72, .58, .38)); W, H = .46, 1.75; x, y = -.62, 0; sgn = 1
    for k in range(3):
        a = math.radians(22*sgn)
        def go():
            for s in (0, 1): block((.035, .024, H), w, (s*(W-.035)+.0175, 0, H/2), r=.004, grain=2)
            for z in (.12, .62, H-.0275): block((W-.07, .022, .05), w, (W/2, 0, z), r=.004)
            for z0, z1 in ((.145, .595), (.645, H-.0525)):
                nx, nz = 10, round((z1-z0)/.04); q = [(.035+(W-.07)*i/nx, 0, z0+(z1-z0)*j/nz) for j in range(nz+1) for i in range(nx+1)]; f = [[j*(nx+1)+i, j*(nx+1)+i+1, (j+1)*(nx+1)+i+1, (j+1)*(nx+1)+i] for j in range(nz) for i in range(nx)]; mesh('cane', q, f, [(q[v][0], q[v][2]) for c in f for v in c], c)
                for q, yy in ((z0, 0), (z1, 0)): sweep([(.036, -.003, q), (W-.036, -.003, q)], e, .0035, 6)
                for X in (.036, W-.036): sweep([(X, -.003, z0), (X, -.003, z1)], e, .0035, 6)
        o = join(f'panel-{k+1}', new(go), (0, 0, 0)); o.location = (x, y, 0); o.rot = euler((0, 0, a))
        x += (W+.004)*math.cos(a); y += (W+.004)*math.sin(a); sgn = -sgn
        if k < 2: [lathe([(0, 0), (.006, 0), (.006, .07), (0, .07)], brass(), (x-.002, y+(-.0 if sgn > 0 else .0), z), n=14) for z in (.25, 1.45)]


@model('longcase-clock', 'Longcase pendulum clock', 'clock', 'grandfather clock', 'pendulum', 'classic')
def _():
    w = mat('mahogany', 'mahogany', gain=1.15); b = brass(); D = .25
    block((.50, D+.03, .10), w, (0, 0, .05), r=.006); case(.45, D, .42, w, z=.10, t=.02); block((.41, .018, .38), w, (0, -D/2+.012, .31), r=.002, grain=2); block((.29, .012, .26), w, (0, -D/2+.002, .31), r=.006, grain=2)
    for k, q in enumerate((.48, .45, .42, .39)): block((q, D+.03-.018*k, .014), w, (0, -.0+k*.004, .527+k*.014), r=.005)
    case(.35, D-.05, .98, w, z=.58, t=.02, y=.012); f = -D/2+.028
    door('trunk-door', .305, .93, (0, f, 1.07), w, side=-1, style='glass', rail=.045, pull=lambda x, y, z: knob(b, (x+.13, y, z), .008, .014))
    def pen(): sweep([(0, .01, 1.52), (0, .01, .88)], b, .0035, 8); lathe([(0, 0), (.05, .001), (.068, .005), (.07, .009), (.066, .014), (0, .016)], b, (0, .016, .84), (90, 0, 0), 56); lathe([(0, 0), (.006, 0), (.006, .03), (0, .032)], b, (0, .008, .745), n=12)
    join('pendulum', new(pen), (0, .01, 1.52))
    for x in (-.075, .075): sweep([(x, .02, 1.55), (x, .02, 1.22)], b, .0012, 6); lathe([(0, 0), (.018, 0), (.022, .004), (.022, .15), (.018, .156), (0, .16)], b, (x, .02, 1.06), n=28)
    for k, q in enumerate((.37, .41, .45)): block((q, D-.02+.018*k, .014), w, (0, 0, 1.567+k*.014), r=.005)
    case(.43, D, .46, w, z=1.605, t=.02); fy = -D/2
    for s in (-1, 1): lathe([(0, 0), (.016, 0), (.016, .02), (.010, .03), (.012, .20), (.010, .36), (.016, .37), (.016, .39), (0, .39)], w, (s*.205, fy-.004, 1.64), n=24); lathe([(0, 0), (.010, 0), (.014, .02), (.018, .045), (.010, .065), (.003, .085), (0, .087)], b, (s*.195, -.07, 2.13), n=24)
    lathe([(0, 0), (.012, 0), (.018, .025), (.022, .05), (.012, .075), (.003, .10), (0, .102)], b, (0, -.07, 2.20), n=24)
    A = np.linspace(0, 1, 40); top = [(-.245, 2.065), (.245, 2.065), (.245, 2.10)]+[(.245-.49*t, 2.10+.10*math.exp(-((t-.5)/.22)**2)) for t in A[1:-1]]+[(-.245, 2.10)]; o = slab(top, 0, D+.02, w, .006, 'pediment', across=False); put(o, (0, D/2+.005, 0), (90, 0, 0))
    def face():
        n = 1024; from PIL import ImageDraw, ImageFont; im = Image.new('RGB', (n, n), (232, 224, 203)); d = ImageDraw.Draw(im); c = n/2; ink = (30, 27, 25)
        for r0, r1 in ((496, 500), (440, 443), (300, 302)): d.ellipse((c-r1, c-r1, c+r1, c+r1), outline=ink, width=r1-r0)
        for k in range(60): a = k*math.pi/30; r0 = 440 if k % 5 else 432; d.line([(c+r0*math.sin(a), c-r0*math.cos(a)), (c+470*math.sin(a), c-470*math.cos(a))], fill=ink, width=3 if k % 5 else 9)
        for k, t in enumerate(('XII', 'I', 'II', 'III', 'IIII', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI')):
            g = Image.new('L', (220, 130), 0); ImageDraw.Draw(g).text((110, 65), t, fill=255, font=ImageFont.load_default(92), anchor='mm', stroke_width=2); g = g.rotate(-30*k, expand=True, resample=Image.BICUBIC); a = k*math.pi/6; im.paste(ink, (round(c+370*math.sin(a)-g.width/2), round(c-370*math.cos(a)-g.height/2)), g)
        a = np.asarray(im, float)*(1+_n(n)[..., None]*.018); return Image.fromarray(np.clip(a, 0, 255).astype('uint8'))
    from kit import _noise; _n = lambda n: _noise(n, 2.4, 77); F = own('clock-face', 'clock-face', face, 1, .55); zc = 1.835; y = fy+.012; q = [(.150*math.cos(t), .150*math.sin(t)) for t in np.linspace(0, 2*math.pi, 64, endpoint=False)]
    block((.39, .008, .42), b, (0, fy+.018, zc), r=.001); mesh('face', [(a, y, zc+c) for a, c in q], [list(range(64))], [(a/.306+.5, c/.306+.5) for a, c in q], F); sweep([(a*1.02, y-.001, zc+c*1.02) for a, c in q], b, .006, 10, closed=True)
    for nme, L, ww, an in (('hour-hand', .080, .0075, 305), ('minute-hand', .118, .005, 60)):
        t = .004 if nme[0] == 'h' else .007; o = join(nme, new(lambda: mesh('h', [(x_, y-t, z_) for x_, z_ in ((-ww*.5, -.018), (ww*.5, -.018), (ww*.35, L*.45), (ww*1.1, L*.62), (0, L), (-ww*1.1, L*.62), (-ww*.35, L*.45))], [list(range(7))], [(0, 0)]*7, black())), None); o.location = (0, 0, zc); o.rot = euler((0, math.radians(an), 0))
    lathe([(0, 0), (.007, 0), (.005, .004), (0, .005)], b, (0, y-.007, zc), (90, 0, 0), 16)
    door('hood-door', .395, .425, (0, fy-.012, zc), w, side=-1, style='glass', rail=.030, t=.014)
