"""Batch 8: farmyard, Japanese garden and town, mythical creatures, planets and aliens, street food."""
from kit08 import *  # noqa: F401,F403

FM = 'farming-sim life-sim tycoon'


# ---- farm
@asset('nature', 'hay-bale-round', FM, 'straw field countryside')
def _():
    st = 'straw~2#ffffff'; R, H = .66, .6
    # wound straw drum: layered rolls bulge, stubble combs round the curve
    p = lathe([(0, -H+.03), (.2, -H+.02), (.45, -H), (.6, -H+.01), (.65, -H+.05), (.67, -H+.14), (.665, -.3), (.68, -.15), (.67, 0), (.68, .16), (.665, .3), (.67, H-.14), (.65, H-.05), (.6, H-.01), (.45, H), (.2, H-.02), (0, H-.03)], m='straw#ffffff', seg=56, axis='x', at_=(0, 0, .665)); q = p.V-[0, 0, .665]
    n = q*[0, 1, 1]; n /= np.maximum(np.linalg.norm(n, axis=1), 1e-6)[:, None]; side = np.abs(q[:, 0]) < H-.03; p.V += n*(.014*ripple(q, 13, 2, (2.5, 1, 1))*side)[:, None]; p.V[:, 0] += np.sign(q[:, 0])*(~side)*.014*np.sin(np.linalg.norm(q[:, 1:], axis=1)*62+np.arctan2(q[:, 2], q[:, 1])); p.V[:, 2] = np.maximum(p.V[:, 2], .006); shade(p, lin('#e2c27a')*np.clip(.92+.22*ripple(q, 9, 4), .6, 1.15)[:, None])
    g = np.random.default_rng(2); X, T = [], []
    def straws(P, D, Nn, l, w):
        for a, d, u in zip(P, D, Nn):
            d = d/np.linalg.norm(d); s = np.cross(u, d); L_ = l*g.uniform(.5, 1.3); lf = g.uniform(.05, .45); c = lin(('#f0d48c', '#d8b466', '#c09a4e', '#e8cc88')[g.integers(4)])*g.uniform(.75, 1.05); X.extend([a-s*w/2, a+s*w/2, a+d*L_+u*L_*lf]); T.extend([c*.7, c*.7, c*1.05])
    a = g.uniform(0, TAU, 1100); x = g.uniform(-H, H, 1100); n = np.stack([0*a, np.cos(a), np.sin(a)], 1); t = np.stack([g.normal(0, .5, 1100), -np.sin(a), np.cos(a)], 1); P = n*.668+np.stack([x, 0*x, 0*x+.665], 1); k = P[:, 2] > .02; straws(P[k], t[k], n[k], .1, .009)
    for s in sides():
        r = .64*np.sqrt(g.random(420)); a = g.uniform(0, TAU, 420); P = np.stack([0*r+s*(H-.004), r*np.cos(a), .665+r*np.sin(a)], 1); t = np.stack([0*a, -np.sin(a)+g.normal(0, .3, 420), np.cos(a)+g.normal(0, .3, 420)], 1); straws(P, t, np.tile([s, 0., 0.], (420, 1)), .09, .009)
        tube([(s*(H+.006), .64*k*math.cos(k*34), .665+.64*k*math.sin(k*34)) for k in np.linspace(.05, .99, 110)], .009, 'straw#c8a458', 4, 0)
    r = .74*np.sqrt(g.random(300))+.12; a = g.uniform(0, TAU, 300); b = g.uniform(0, TAU, 300); straws(np.stack([r*np.cos(a)*1.15, r*np.sin(a), 0*a+.004], 1), np.stack([np.cos(b), np.sin(b), 0*b], 1), np.tile([0., 0., 1.], (300, 1)), .16, .01)
    emit(np.array(X), np.arange(len(X)).reshape(-1, 3), 'leaf#ffffff', soft=5, tint=np.clip(np.array(T), 0, 1))
    for x in np.linspace(-.5, .5, 9):
        tube([(x+.006*math.sin(a*3+x*20), .681*math.cos(a), .665+.677*math.sin(a)) for a in np.arange(44)*TAU/44], .0042, 'cloth~.2#8a9a5a', 4, 0, True)


@asset('buildings', 'chicken-coop-red', FM, 'hen house farm')
def _():
    r, w, gr = 'wood~1.2#a5382a', 'wood~1.2#efe8dc', 'wood~1.2#8a7458'
    for x in sides():
        for y in sides():
            box(.09, .09, .56, (x*.7, y*.5, .0), gr); box(.2, .2, .06, (x*.7, y*.5, 0), 'stone#8a8278', b=.015)
    [beam((-.7, y*.5, .1), (.7, y*.5, .44), .05, .04, gr) for y in (1,)]; box(1.62, 1.2, .06, (0, 0, .5), gr)
    boards(1.5, 1.0, 11, .035, (0, -.54, .56), r, vert=True); boards(1.5, 1.0, 11, .035, (0, .54, .56), r, vert=True); [boards(1.08, 1.0, 8, .035, (s*.735, 0, .56), r, vert=True, rot=(0, 0, 90)) for s in sides()]; [extr([(-.54, 0), (.54, 0), (0, .5)], .035, (s*.735, 0, 1.56), r, 'yz') for s in sides()]
    [box(.02, .012, 1.0, (s*(.755), y, .56), 'wood~1.2#7a2a1e', b=0) for s in sides() for y in np.linspace(-.4, .4, 7)]; [box(.075, .075, 1.0, (x*.745, y*.545, .56), w, b=.008) for x in sides() for y in sides()]
    # shingled roof in staggered courses with ridge boards and barge boards
    for s in sides():
        M = frame((0, s*.0, 2.09), (0, s*.72, -.655), (0, s*.655, .72)); S.stack.append(S.stack[-1] @ M); box(.86, 1.76, .025, (.42, 0, -.03), gr, b=0)
        for j in range(8):
            y = -.88
            while y < .87:
                k = min(rand(.1, .17), .88-y); c = shade(box(.155, k-.006, .016, (.075+j*.108, y+k/2, -.006), 'wood~1.2#6a6a70', (0, 5, 0), b=.003), rand(.7, 1.12)); y += k
        S.stack.pop()
        [beam((x*.885, 0, 2.1), (x*.885, s*.64, 1.52), .035, .1, w, (0, 0, 1)) for x in sides()]
    [beam((-.9, s*.055, 2.085), (.9, s*.055, 2.085), .11, .022, gr, (0, s*.65, .75)) for s in sides()]
    # pop-hole with sliding hatch, ladder ramp, window with shutters and flower box
    box(.36, .05, .44, (-.36, -.545, .57), 'black', b=0); [box(.06, .035, .6, (-.36+s*.21, -.575, .56), w, b=.005) for s in sides()]; box(.5, .04, .07, (-.36, -.578, 1.15), w, b=.005); boards(.38, .22, 2, .02, (-.36, -.572, .93), 'wood~1.2#8a2e22', vert=True); cord([(-.36, -.58, 1.13), (-.36, -.6, 1.25), (-.1, -.6, 1.4)], .006); bolt((-.1, -.565, 1.4), .015, 'y')
    M = frame((-.36, -.6, .53), (0, -.95, -.5), (0, -.5, .95)); S.stack.append(S.stack[-1] @ M); boards(1.06, .34, 3, .025, (.53, 0, 0), gr, along='x'); [box(.028, .34, .026, (.1+i*.115, 0, .024), gr, b=.005) for i in range(9)]; S.stack.pop()
    window(.38, .36, (.34, -.56, .98)); [(boards(.15, .4, 3, .02, (.34+s*.31, -.575, .96), w, vert=True), box(.15, .012, .03, (.34+s*.31, -.59, 1.04), 'wood~1.2#8a2e22', b=.002), box(.15, .012, .03, (.34+s*.31, -.59, 1.26), 'wood~1.2#8a2e22', b=.002)) for s in sides()]
    box(.44, .12, .1, (.34, -.62, .82), gr, b=.006); [leaf(rand(.08, .13), .035, (rand(.15, .53), -.62, .91), 'leaf#4a8a3a', (rand(-30, 30), rand(-80, -30), rand(0, 360)), n=3) for _ in range(34)]; [petals(5, .028, .026, 20, 'leaf#e8485a' if i % 2 else 'leaf#f4d048') if False else ball(.02, (.16+i*.045, -.64+.03*(i % 2), .985+.02*(i % 3)), 'leaf#e8485a' if i % 2 else 'leaf#f0c838', s=(1, 1, .6), seg=9, rows=6) for i in range(9)]
    # nest boxes with a hinged lid, straw and eggs showing
    for i in range(2):
        with at(.95, -.24+i*.48, .62):
            [boards(.38, .36, 3, .022, (0, t*.215, 0), r, vert=True) for t in sides()]; boards(.408, .34, 3, .022, (.179, 0, 0), r, vert=True, rot=(0, 0, 90)); box(.35, .4, .02, (0, 0, .002), gr, b=0)
    beam((.75, 0, 1.06), (1.2, 0, .96), .98, .03, 'wood~1.2#6a6a70', (0, 0, 1)); [box(.05, .1, .012, (.8, y, 1.06), 'iron') for y in (-.3, .3)]
    def hen(x, y, a, c, peck):
        with at(x, y, 0, (0, 0, a)):
            h = (0, -.17, .1) if peck else (0, -.115, .335); n = (0, -.13, .2) if peck else (0, -.1, .27)
            P = [E((0, .02, .175), (.078, .115, .08), c), L([(0, -.05, .2), n, h], [.062, .04, .034], c, .04), L([(0, .1, .2), (0, .16, .26), (0, .19, .32)], [.05, .035, .015], c, .04)]+mir(E((.03, .02, .11), (.036, .045, .045), c, .03)); s_ = sculpt(P, .03, 52, 'leaf#ffffff'); hairs(s_, 260, .045, .03, lambda P: np.tile([0, 1, -.35], (len(P), 1)), .12, 'leaf#ffffff')
            for s in sides():
                [feather(.13-.012*i, .036, M=frame((s*(.07+.003*i), -.05+.02*i, .2-.013*i), (s*.12, 1, -.12), (s, 0, .25)), c=(c, '#fbf4e4' if c != '#f4ece0' else '#ffffff'), seed=i, n=3) for i in range(5)]; tube([(s*.032, .02, .09), (s*.032, -.005, .045), (s*.032, .012, .008)], [.0085, .006, .006], 'gloss#e8a030', 6, 3); [tube([(s*.032, .012, .008), (s*.032+q*.022, -.035 if q or 1 else .04, .005)], [.005, .002], 'gloss#e8a030', 5, 0) for q in (-1, 0, 1)]
            [feather(.15, .04, M=frame((q*.008, .13, .24), (q*.16, .75, .8), (q or .3, .3, 0)), c=(c, '#3a3a3a' if c == '#f4ece0' else c), seed=q, n=4) for q in (-2, -1, 0, 1, 2)]
            hx, hy, hz = h; d = -1 if peck else 0; tube([(0, hy-.028, hz-.004), (0, hy-.045, hz-.008+.0*d), (0, hy-.06, hz-.016)], [.0125, .009, .0015], 'gloss#e8a030', 9, 3); [ball(.0145-.001*abs(k-1.5), (0, hy-.018+.017*k, hz+.037+.004*(k == 1)), 'gloss#d02028', s=(.4, .8, 1.3), seg=9, rows=6) for k in range(4)]; [ball(.011, (s*.009, hy-.032, hz-.03), 'gloss#d02028', s=(.6, .7, 1.3), seg=8, rows=6) for s in sides()]; eyes(.026, hy-.018, hz+.006, .0062)
    hen(.42, -1.12, 30, '#f4ece0', False); hen(.86, -.86, -65, '#a8582a', True)
    lathe([(0, 0), (.15, 0), (.17, .04), (.165, .045), (.145, .012), (0, .012)], (.15, -1.35, 0), 'steel', 28); lathe([(.09, .02), (.09, .16), (.02, .22), (0, .225)], (.15, -1.35, 0), 'steel', 24); [ball(.006, (.15+rand(-.3, .7), -1.2+rand(-.25, .3), .005), 'food#e0b040', seg=6, rows=4) for _ in range(40)]


@asset('city', 'farm-fence-gate', FM+' open-world-adventure', 'wooden field countryside')
def _():
    w, d = 'driftwood', 'wood#a5845c'
    for i, x in enumerate((-2.9, -1.4, 1.4, 2.9)):
        k = .085 if i in (1, 2) else .065; h = 1.42 if i in (1, 2) else 1.25
        P = [np.array([(k*(1+.08*math.sin(a*3+z*4+i))*math.cos(a)*(1 if z < h-.06 else .75), k*(1+.08*math.cos(a*2+z*3))*math.sin(a)*(1 if z < h-.06 else .75), z+(.03*math.cos(a+i) if z > h-.05 else 0)) for a in np.arange(12)*TAU/12]) for z in (0, .3, .7, 1.05, h-.06, h)]; loft(P, w, (x, 0, 0), soft=45); lathe([(.0, .05), (k*1.3, .04), (k*2.4, 0), (0, 0)], (x, 0, 0), 'soil#5a4634', 14, flute=(5, .15))
    # split rails with waney edges, let into the posts and nailed
    for s in sides():
        for j, z in enumerate((.32, .66, 1.02)):
            q = [(s*(1.33+1.66*t), -.075+.006*math.sin(t*5+j), z+.014*math.sin(t*7+j*2+s)) for t in np.linspace(0, 1, 8)]
            loft([[(x, y+a, z_+b*(1+.12*math.sin(i*2.1+k*1.7+j))) for k, (a, b) in enumerate(((-.024, -.05), (.02, -.062), (.028, .0), (.018, .06), (-.022, .052), (-.03, 0)))] for i, (x, y, z_) in enumerate(q)], w, soft=40, grain='x'); [bolt((x, -.105, z+q_*.02), .011, 'y', 'iron', s=-1) for x in (s*1.4, s*2.9) for q_ in sides()]
    with node('gate', -1.3, 0, .16):
        for i, z in enumerate((.0, .2, .42, .66, .92)):
            boards(2.55, .105, 1, .028, (1.285, 0, z), d)
        [box(.105, .04, 1.1, (x, -.028, -.02), d, b=.006) for x in (.07, 2.5)]; box(.095, .035, 1.0, (1.29, -.028, .0), d, b=.006); beam((.14, .03, .05), (1.27, .03, .95), .095, .03, d, (0, -1, 0)); beam((2.44, .03, .05), (1.31, .03, .95), .095, .03, d, (0, -1, 0)); [bolt((x, -.05, z+.05), .012, 'y', 'iron', s=-1) for x in (.07, 1.29, 2.5) for z in (0, .2, .42, .66, .92)]
        for z in (.12, .92):
            extr([(-.05, -.025), (.42, -.014), (.45, 0), (.42, .014), (-.05, .025)], .008, (0, -.055, z), 'iron', b=.002); torus(.022, .008, (-.06, -.045, z), 'iron', seg=16, seg2=7); rod((-.06, -.045, z-.05), (-.06, -.045, z+.05), .011, 'iron'); [bolt((x, -.06, z), .009, 'y', s=-1) for x in (.08, .2, .34)]
        box(.3, .012, .035, (2.48, -.056, .72), 'iron', b=.003); ball(.02, (2.4, -.075, .737), 'iron', seg=12, rows=8); chain((2.52, -.05, .55), (2.74, -.08, .6), .05, .005, 'iron', sag=.12)
    # rusty sign, birds-nest weeds, stones, a scarf of barbed wire
    with at(2.15, -.12, .74, (0, -4, 0)):
        boards(.62, .24, 2, .02, m='wood#d8ccb0', nails=(-.27, .27)); sign('KEEP SHUT', .072, (0, -.012, .085), 'paint#7a2418', t=.002)
    for z in (1.17,):
        for s in sides():
            for q in sides():
                tube([(s*(1.4+1.5*t), .0+.004*q*math.cos(t*70), z-.05*math.sin(t*math.pi)+.004*q*math.sin(t*70)) for t in np.linspace(0, 1, 40)], .0025, 'rust', 4, 0)
            [tube([(s*(1.5+i*.15)+.012, -.014, z-.05*math.sin((.1+i*.15)/1.5*math.pi)-.012), (s*(1.5+i*.15), 0, z-.05*math.sin((.1+i*.15)/1.5*math.pi)), (s*(1.5+i*.15)-.012, .014, z-.05*math.sin((.1+i*.15)/1.5*math.pi)+.013)], .002, 'rust', 4, 0) for i in range(9)]
    for i, x in enumerate((-2.9, -2.4, -1.45, 1.45, 1.9, 2.6, 2.95)):
        tuft(22, .34, .022, .14, at_=(x, .04*(-1)**i, 0)); [flower(.3, lambda: None) if False else (rod((x+.06*k, -.06, 0), (x+.08*k, -.1, .26+.05*k), .003, 'leaf#5a8a3a'), petals_(x+.08*k, -.1, .265+.05*k)) for k in (-1, 1)] if i % 2 else None
    [rock(rand(.1, .2), rand(.08, .16), rand(.05, .1), (x, -.18, 0), 'stone', sub=2) for x in (-2.7, -1.25, 1.62, 2.75)]


def petals_(x, y, z, c='leaf#fbf8f0'):
    """A field daisy seen from the front and above."""
    with at(x, y, z, (38, 0, 0)):
        for i in range(9):
            leaf(.026, .011, (0, 0, 0), c, (0, -8, i*40), n=2, droop=.2, t=0)
        ball(.0085, (0, 0, .002), 'leaf#f0c030', s=(1, 1, .6), seg=9, rows=5)


@asset('buildings', 'silo-grain-metal', FM, 'farm storage tower')
def _():
    g, gr = 'steel#c2cacf', 'steel#9aa4aa'
    lathe([(0, 0), (1.82, 0), (1.85, .03), (1.85, .2), (1.82, .23), (0, .23)], m='concrete', seg=56)
    # rolled corrugation, sheet seams, bolt lines, stiffeners
    p = lathe([(1.49, 0)]+[(1.5+.022*math.cos(i*math.pi/2), .02+i*.0545) for i in range(97)]+[(1.49, 5.33)], (0, 0, .23), g, 48); h = p.V[:, 2]; shade(p, np.clip(.97-.12*np.clip(ripple(p.V, 1.2, 3, (3, 3, .25)), 0, 1)-.22*np.exp(-(h-.23)/.35), .6, 1)[:, None])
    for i in range(16):
        a = i*TAU/16
        with at(rot=(0, 0, math.degrees(a))):
            box(.035, .06, 5.3, (1.525, 0, .24), gr, b=.004); [bolt((1.545, 0, .68+k*.89), .017, 'x', 'steel') for k in range(6)]
    [torus(1.526, .011, (0, 0, .23+k*.89), gr, seg=48, seg2=5) for k in range(7)]
    lathe([(1.6, 0), (1.62, .02), (1.56, .08), (.46, 1.0), (.42, 1.02), (0, 1.02)], (0, 0, 5.52), g, 56); [beam((1.6*math.cos(a), 1.6*math.sin(a), 5.575), (.46*math.cos(a), .46*math.sin(a), 6.535), .05, .035, gr) for a in np.arange(20)*TAU/20]; lathe([(.4, 0), (.4, .16), (.5, .16), (.5, .2), (.12, .34), (.1, .42), (0, .43)], (0, 0, 6.5), g, 36); [box(.03, .11, .1, (.402*math.cos(a), .402*math.sin(a), 6.53), 'black', (0, 0, math.degrees(a)), b=0) for a in np.arange(10)*TAU/10]
    # access door with frame, wheel latch and warning plate
    box(.86, .16, 1.75, (0, -1.5, .27), gr, b=.012); box(.72, .06, 1.6, (0, -1.585, .34), 'paint#b8402a', b=.01); [box(.6, .02, .06, (0, -1.618, z), 'paint#a03522', b=.005) for z in (.55, 1.1, 1.62)]; torus(.1, .012, (.17, -1.66, 1.05), 'steel', axis='y', seg=28, seg2=8); [rod((.17-.1*math.cos(a), -1.66, 1.05-.1*math.sin(a)), (.17+.1*math.cos(a), -1.66, 1.05+.1*math.sin(a)), .008, 'steel') for a in (.4, 1.45, 2.5)]; rod((.17, -1.6, 1.05), (.17, -1.67, 1.05), .02, 'steel'); [cyl(.025, .12, (-.39, -1.6, z), 'steel', c=True, seg=14) for z in (.6, 1.6)]; box(.3, .008, .2, (-.12, -1.62, 1.3), 'paint#e8c030', b=.002); sign('DANGER', .055, (-.12, -1.626, 1.395), 'black', t=.003); [box(.2, .003, .012, (-.12, -1.625, 1.33+.024*i), 'black', b=0) for i in range(2)]
    # caged ladder and platform
    for s in sides():
        rod((1.72, s*.21, .23), (1.72, s*.21, 6.1), .024, gr); tube([(1.72, s*.21, 6.1), (1.66, s*.22, 6.3), (1.35, s*.22, 6.4)], .024, gr, 9, 4)
    [rod((1.72, -.21, .45+i*.29), (1.72, .21, .45+i*.29), .014, 'steel', seg=8) for i in range(20)]; [rod((1.5, s*.21, z), (1.72, s*.21, z), .014, gr) for s in sides() for z in (.6, 2.0, 3.4, 4.8)]
    C_ = lambda a, z: (1.76+.36*math.cos(a), .38*math.sin(a), z); [tube([C_(a, 2.3+i*.62) for a in np.linspace(-2.0, 2.0, 15)], .012, gr, 6, 0, flat=1.8) for i in range(7)]; [rod(C_(a, 2.3), C_(a, 6.02), .009, gr, seg=6) for a in (-1.5, -.75, 0, .75, 1.5)]
    # filling auger, hopper with grain, motor
    tube([(-1.95, -.25, .55), (-1.95, -.25, 6.5), (-1.8, -.22, 6.85), (-.35, -.05, 7.02), (-.05, 0, 6.95), (0, 0, 6.85)], .11, g, 18, 4); [torus(.118, .018, (-1.95, -.25, z), gr, seg=22, seg2=6) for z in (1.4, 2.7, 4.0, 5.3, 6.4)]; [beam((-1.5, -.2, z), (-1.88, -.24, z), .05, .03, gr) for z in (1.4, 2.7, 4.0, 5.3)]
    with at(-1.95, -.25, 0):
        hull([(x*.22, y*.22, .2) for x in sides() for y in sides()]+[(x*.42, y*.42, .68) for x in sides() for y in sides()], 'paint#b8402a', soft=10); [box(.06, .06, .3, (x*.3, y*.3, 0), gr) for x in sides() for y in sides()]; [box(.9, .04, .05, (0, s*.43, .67), gr, b=.008) for s in sides()]; [box(.04, .9, .05, (s*.43, 0, .67), gr, b=.008) for s in sides()]; blob(.39, (0, 0, .68), 'sand~.3#e0b860', (1, 1, .28), n=.08, sub=3); lathe([(0, 0), (.09, 0), (.095, .02), (.095, .22), (.08, .24), (0, .24)], (-.42, .0, .42), 'paint#3a5a7a', 22, (0, -90, 0), flute=(11, .05))
    [ball(.012, (-1.95+rand(-.7, .5), -.8+rand(-.3, .3), .008), 'food#e0b860', s=(1, .7, .6), seg=6, rows=4) for _ in range(40)]; [tuft(14, .28, .02, .14, at_=(1.95*math.cos(a), 1.95*math.sin(a), 0)) for a in (.7, 1.6, 2.4, 3.9, 5.2, 5.7)]


@asset('nature', 'crop-rows-cabbage', FM, 'vegetable field garden')
def _():
    V = np.array([(x, y, 0) for y in np.linspace(-1.15, 1.15, 48) for x in np.linspace(-.98, .98, 58)]); h = .1*np.cos(V[:, 0]*TAU/.62)**1+.1+.022*ripple(V, 9, 3)+.018*np.abs(ripple(V, 26, 5)); e = np.minimum((.98-np.abs(V[:, 0]))/.07, (1.15-np.abs(V[:, 1]))/.07).clip(0, 1); V[:, 2] = .012+h*e**.6
    F = [t for j in range(47) for i in range(57) for t in ((j*58+i, j*58+i+1, j*58+i+59), (j*58+i, j*58+i+59, j*58+i+58))]; o = [i for i in range(58)]+[j*58+57 for j in range(1, 48)]+[47*58+i for i in range(56, -1, -1)]+[j*58 for j in range(46, 0, -1)]; n = len(V); V = np.vstack([V, V[o]*[1, 1, 0]]); m = len(o); F += [t for k in range(m) for t in ((o[k], n+k, n+(k+1) % m), (o[k], n+(k+1) % m, o[(k+1) % m]))]
    emit(V, F, 'soil#ffffff', soft=70, tint=np.clip(lin('#6a4a34')*np.clip(.55+3.2*V[:, 2], .5, 1.15)[:, None], 0, 1))
    [blob(rand(.012, .035), (rand(-.9, .9), rand(-1.05, 1.05), rand(.03, .13)), 'soil#7a5840', n=.3, sub=1) for _ in range(46)]
    g = np.random.default_rng(5)
    def plate(L_, W, bend, wave, c0, c1, a, tilt, z0=.0, r0=.0):
        """One savoy leaf: pale ribs, crimped edge, cupped round the heart."""
        nu, nv = (8, 6); V, T = [], []
        for i in range(nu+1):
            u = i/nu; t = tilt+bend*u; w = W*math.sin(math.pi*(.1+.82*u))**.75
            for j in range(nv+1):
                v = 2*j/nv-1; rr = r0+L_*(math.sin(t)-math.sin(tilt))/bend if abs(bend) > .01 else r0+L_*u*math.cos(tilt); zz = z0+L_*(math.cos(tilt)-math.cos(t))/bend if abs(bend) > .01 else z0+L_*u*math.sin(tilt); ed = abs(v)**2.5*(.3+u); f = wave*ed*math.sin(j*2.2+u*13+a*3)
                V.append((rr+f*.5-w*.18*v*v*.6*0, w*v*.5, zz+f+w*.16*v*v)); rib = max(math.exp(-(v/.09)**2), .55*math.exp(-(((abs(v)-u*.9+.25) % .42-.21)/.05)**2)); T.append(lin(c0)+(lin(c1)-lin(c0))*np.clip(.15+.75*rib+.25*ed, 0, 1))
        V = np.array(V) @ rotm((0, 0, math.degrees(a))).T; F = [t for i in range(nu) for j in range(nv) for t in ((i*(nv+1)+j, (i+1)*(nv+1)+j, (i+1)*(nv+1)+j+1), (i*(nv+1)+j, (i+1)*(nv+1)+j+1, i*(nv+1)+j+1))]; emit(V, F, 'leaf#ffffff', soft=70, tint=np.clip(np.array(T), 0, 1))
    for r in range(3):
        for i in range(4):
            red = (r == 1); k = g.uniform(.85, 1.12)
            with at(-.62+r*.62+g.uniform(-.02, .02), -.84+i*.56+g.uniform(-.03, .03), .185, (0, 0, g.uniform(0, 360)), k):
                A = ('#6a3a6a', '#e0a8d0') if red else ('#8abc60', '#e4f0b8'); B_2 = ('#3f4a5a', '#b890b8') if red else ('#3f7a4a', '#b8d898'); ball(.09, (0, 0, .09), 'leaf'+('#7a4478' if red else '#a8d078'), s=(1, 1, .92), seg=16, rows=11)
                [plate(.17, .16, -1.75, .004, *A, q*2.4, 1.85, .02, .075) for q in range(5)]; [plate(.21, .22, -.75, .016, *B_2, q*2.4+1, 1.25, .0, .05) for q in range(6)]; [plate(.25, .25, -.6, .024, *B_2, q*TAU/7+.4, .72+.1*(q % 2), -.02, .04) for q in range(7)]
    with at(.31, -.98, .05, (0, 0, 20)):
        rod((0, 0, 0), (0, 0, .42), .012, 'wood#c8a878'); boards(.2, .13, 1, .012, (0, -.012, .28), 'wood#e0cca0'); ball(.026, (-.045, -.02, .345), 'leaf#7ab050', s=(1, .3, 1), seg=14, rows=9); sign('KALE', .03, (.03, -.019, .33), 'paint#3a5a2a', t=.0015)
    [ball(.011, (-.62+.05, -.84+.12, .36), 'gloss#d02820', s=(1, 1.2, .8), seg=12, rows=8) for _ in (0,)]


@asset('tools', 'milk-churn-pails', FM, 'dairy farm bucket cans')
def _():
    st, z_ = 'steel#c4ccd0', 'steel#a4aeb2'
    p = lathe([(0, 0), (.15, 0), (.165, .008), (.168, .02), (.165, .035), (.165, .37), (.169, .378), (.169, .39), (.163, .4), (.14, .455), (.11, .51), (.1, .535), (.1, .565), (.112, .59), (.128, .612), (.13, .622), (.12, .628), (0, .628)], m=st, seg=56); [torus(.1665, .005, (0, 0, z), st, seg=56, seg2=8) for z in (.075, .32)]
    for c in ((.05, .16, .012), (-.09, .27, .009)):
        k = np.exp(-((np.arctan2(p.V[:, 0], -p.V[:, 1])-c[0]*8)**2+((p.V[:, 2]-c[1])/.09)**2)/.12); p.V[:, :2] *= (1-c[2]*6*k)[:, None]
    lathe([(0, .0), (.137, 0), (.142, .006), (.142, .022), (.13, .034), (.06, .044), (.05, .052), (.052, .07), (.04, .078), (0, .079)], (0, 0, .622), z_, 44); tube([(-.055, 0, .69), (-.05, 0, .74), (0, 0, .755), (.05, 0, .74), (.055, 0, .69)], .009, z_, 10, 5); chain((.13, .02, .63), (.165, .05, .44), .028, .0035, 'steel', sag=.03)
    for s in sides():
        tube([(s*.158, 0, .4), (s*.215, 0, .41), (s*.228, 0, .46), (s*.205, 0, .53), (s*.12, 0, .545)], .0115, st, 12, 6); extr(rrect(.07, .05, .012, 3), .006, (s*.166, 0, .385), st, 'yz', b=.002); [bolt((s*.17, y, .385), .006, 'x', 'steel', s=s) for y in (-.022, .022)]
    with at(0, -.168, .22, (0, 0, 0)):
        extr(circ(.05, 36, ry=.035), .005, m='brass', b=.001); sign('DAIRY', .019, (0, -.003, -.0095), 'black', t=.0012); [box(.05, .0012, .0018, (0, -.003, z), 'black', b=0) for z in (-.017, .015)]
    # full pail with a swing handle, milk film and drips
    with at(.39, -.12, 0):
        lathe([(0, .008), (.098, .006), (.1, 0), (.104, 0), (.108, .012), (.142, .225), (.149, .228), (.15, .234), (.144, .238), (.138, .232), (.1, .012), (0, .012)], m=st, seg=52); [torus(r, .003, (0, 0, z), st, seg=52, seg2=6) for r, z in ((.1155, .055), (.137, .19))]; q = lathe([(.1335, .194), (.128, .19), (.05, .189), (0, .189)], m='gloss#fdfaf0', seg=48, sm=2); [ball(rand(.003, .007), (.11*math.cos(a)*.95, .11*math.sin(a)*.95, .19), 'gloss#fdfaf0', s=(1, 1, .6), seg=10, rows=6) for a in np.arange(12)*.9]
        for s in sides():
            extr(rrect(.03, .045, .01, 3), .005, (s*.143, 0, .215), st, 'yz', b=.0015); torus(.0095, .0025, (s*.15, 0, .225), 'steel', axis='x', seg=14, seg2=6)
        tube([(-.152, 0, .22), (-.142, -.06, .3), (-.07, -.115, .37), (.07, -.115, .37), (.142, -.06, .3), (.152, 0, .22)], .0036, 'steel', 8, 6); lathe([(.004, -.05), (.0115, -.045), (.013, 0), (.0115, .045), (.004, .05)], (0, -.121, .376), 'wood~.4#8a5a34', 18, axis='x'); [tube([(.151*math.cos(a), .151*math.sin(a), .23), (.146*math.cos(a), .146*math.sin(a), .23-l*.6), (.143*math.cos(a), .143*math.sin(a), .23-l)], [.004, .0035, .0055], 'gloss#fdfaf0', 8, 3) for a, l in ((-1.9, .05), (-1.7, .08), (-1.35, .035))]
    # three-legged milking stool, bottles and a cup
    with at(-.12, -.42, 0, (0, 0, 15)):
        lathe([(0, 0), (.115, 0), (.135, .008), (.138, .024), (.128, .034), (.06, .029), (0, .028)], (0, 0, .235), 'wood~.6#a87c4c', 44, sm=2)
        for a in (.5, 2.6, 4.7):
            tube([(.085*math.cos(a), .085*math.sin(a), .24), (.115*math.cos(a), .115*math.sin(a), .1), (.135*math.cos(a), .135*math.sin(a), 0)], [.0165, .019, .0135], 'wood~.6#8a6238', 14, 3); cyl(.013, .003, (.085*math.cos(a), .085*math.sin(a), .2655), 'wood~.6#6a4828', seg=14)
    for i, (x, y, h) in enumerate(((.22, -.36, .8), (.31, -.4, .45), (.25, -.46, .72))):
        with at(x, y, 0):
            P = [(0, .003), (.034, 0), (.038, .005), (.038, .11), (.034, .135), (.0195, .165), (.018, .19), (.022, .196), (.022, .204), (.0185, .206)]; lathe(P, m='glass#e8f2f4', seg=32); lathe([(0, .006), (.0345, .006), (.0355, .012), (.0355, .02+.1*h), (0, .02+.1*h)] if h < .75 else [(0, .006), (.0345, .006), (.0355, .012), (.0355, .11), (.032, .132), (.0215, .155), (0, .155)], m='gloss#fdfaf0', seg=28); lathe([(.0215, .195), (.0235, .197), (.0235, .207), (.02, .211), (0, .2115)], m='foil#d04038' if False else 'gloss#c83a34' if i % 2 == 0 else 'gloss#3a78b8', seg=26, flute=(13, .04))


@asset('tools', 'pitchfork-rake-set', FM+' survival-horror', 'garden farm tools')
def _():
    w = 'wood#8a6a48'
    boards(1.3, 1.25, 7, .03, (0, .13, 0), 'driftwood', vert=True); [boards(1.34, .1, 1, .035, (0, .095, z), w, nails=(-.55, .55)) for z in (.22, .98)]; box(1.36, .22, .035, (0, .06, 0), w, b=.008)
    [tube([(x, .08, 1.045), (x, .02, 1.05), (x, -.005, 1.075)], .009, 'iron', 9, 3) for x in (-.43, -.29, -.08, .08, .33, .47)]
    def hft(z0, z1, r=.0155):
        tube([(.004*math.sin(z*3), .003*math.cos(z*4), z) for z in np.linspace(z0, z1, 9)], [r*.95, r*1.06, r, r*1.03, r*.92], 'wood~.8#b48650', 16, 0); ball(r*.93, (.004*math.sin(z1*3), .003*math.cos(z1*4), z1), 'wood~.8#b48650', s=(1, 1, .7), seg=14, rows=8)
    with at(-.36, -.03, .035, (-3, -3, 0)):
        hft(.3, 1.52); lathe([(.0095, .22), (.0165, .27), (.0195, .4), (.0185, .42), (.014, .4205)], m='iron', seg=20); bolt((0, -.018, .385), .005, 'y', 'steel', s=-1)
        for i, x in enumerate((-.1, -.034, .034, .1)):
            tube([(0, 0, .27), (x*.5, -.004, .245 if i in (1, 2) else .252), (x, -.012, .19), (x*1.02, -.02, .1), (x*.96, -.008, .0)], [.009, .008, .0066, .0056, .0012], 'steel', 11, 6)
    with at(0, -.03, .035, (-3, 1, 0)):
        hft(.06, 1.56); lathe([(.012, .04), (.019, .06), (.019, .17), (.016, .175)], m='iron', seg=18); beam((-.23, 0, .035), (.23, 0, .035), .024, .024, 'iron'); [tube([(-.215+i*.0358, 0, .04), (-.215+i*.0358, -.028, .036), (-.215+i*.0358, -.062, .018), (-.215+i*.0358, -.07, .0)], [.0062, .006, .0045, .0012], 'steel', 8, 3) for i in range(13)]; [tube([(s*.17, 0, .045), (s*.12, -.004, .11), (0, 0, .16)], .006, 'iron', 8, 5) for s in sides()]
    with at(.4, -.04, .035, (-3, 3, 0)):
        hft(.3, 1.14, .0165); sheet(lambda u, v: ((u-.5)*.235*(1-.62*max(0, .28-v)/.28*abs(2*u-1)**.0) if v > .28 else (u-.5)*.235*(math.sqrt(max(0, 1-(1-v/.28)**2))*.93+.07), -.018*math.cos((u-.5)*math.pi)-.012*(1-v)**2, .3*v), 16, 16, 'steel', .0035); [tube([(s*.02, -.004, .3), (s*.075, -.006, .302), (s*.117, .0, .3)], .0055, 'steel', 8, 4) for s in sides()]; lathe([(.02, .26), (.021, .3), (.0195, .46), (.0168, .47)], m='steel', seg=20); [bolt((0, -.0195, z), .005, 'y', 'brass', s=-1) for z in (.35, .43)]
        tube([(0, 0, 1.13), (-.045, 0, 1.17), (-.062, 0, 1.25), (-.055, 0, 1.27), (.055, 0, 1.27), (.062, 0, 1.25), (.045, 0, 1.17), (0, 0, 1.13)], .0125, 'wood~.8#b48650', 12, 5)
    # hanging sickle, gloves, coil of twine
    with at(-.18, .04, .72, (0, 0, 0)):
        o = [(.13*math.cos(a), .13*math.sin(a)) for a in np.linspace(3.5, .55, 22)]; i_ = [(.012+.108*math.cos(a), -.004+.108*math.sin(a)) for a in np.linspace(.6, 3.5, 22)]; extr(np.vstack([o, i_])[::-1], .003, (.0, 0, .12), 'steel', b=.001); lathe([(.011, 0), (.014, .02), (.0135, .06), (.0165, .1), (.012, .115), (0, .117)], (-.121, 0, .08), 'wood~.8#7a4a28', 18, (180, -12, 0)); torus(.0125, .0025, (-.121, 0, .076), 'brass', seg=18, seg2=6)
    with at(.17, .025, .6):
        [cord([(.075*math.cos(a)*(1+.05*k), -.012*k+.006*math.sin(a*2), .095*math.sin(a)*(1+.04*k)) for a in np.arange(22)*TAU/22], .006, closed=True, sm=1, seg=6) for k in range(4)]; cord([(.02, -.05, .1), (0, -.052, .0), (.01, -.04, -.12)], .005, seg=6)
    for s in sides():
        with at(.62+s*.05, -.13, .0, (0, 0, s*18)):
            sculpt([B((0, 0, .02), (.09, .1, .032), .014, '#c89a5a'), L([(0, .05, .02), (0, .1, .024)], [.036, .045], '#a8763c', .02)]+[L([(x, -.04, .02), (x*1.3, -.1-.012*(abs(x) < .02), .016)], [.0145, .0125], '#c89a5a', .008) for x in (-.034, -.011, .012, .034)]+[L([(s*-.04, .02, .02), (s*-.075, -.03, .017)], [.016, .013], '#c89a5a', .01)], .012, 52, 'leather~.5#ffffff', relief=lambda V, N: .002*ripple(V, 45, 3))
    tuft(16, .3, .02, .15, at_=(-.72, .05, 0)); tuft(12, .24, .02, .1, at_=(.72, .1, 0))


@asset('nature', 'pig-trough-mud', FM, 'farm pen animal mud')
def _():
    V, F = [], []; n, m = 56, 18
    for j in range(m+1):
        for i in range(n):
            a = i*TAU/n; r = j/m*(1+.09*math.sin(a*3)+.04*math.sin(a*5+1)); V.append((1.35*r*math.cos(a), 1.02*r*math.sin(a), 0))
    F = [t for j in range(m) for i in range(n) for t in ((j*n+i, (j+1)*n+i, (j+1)*n+(i+1) % n), (j*n+i, (j+1)*n+(i+1) % n, j*n+(i+1) % n))]; V = np.array(V); r = np.repeat(np.arange(m+1)/m, n); z = .055*np.sin(np.clip((1-r)/.22, 0, 1)*math.pi/2)+.02*ripple(V, 6, 2)*(r < .97)+.012*np.abs(ripple(V, 17, 5))*(r < .97)-.03*np.exp(-((V[:, 0]+.75)**2+(V[:, 1]+.35)**2)/.07); V[:, 2] = np.maximum(z*(r < .999), 0); emit(V, F, 'gloss#ffffff', soft=70, tint=np.clip(lin('#5a3f2a')*np.clip(.65+7*V[:, 2], .5, 1.2)[:, None], 0, 1))
    extr(circ(.3, 30, -.75, -.35, ry=.22), .006, (0, 0, .036), 'liquid#6a4c34', 'xy', b=0)
    w = 'wood#8a6a48'
    [boards(1.15, .3, 2, .035, (0, .5+s*.17, .07), w, rot=(s*-22, 0, 0)) for s in sides()]
    for s in sides():
        extr([(-.13, 0), (.13, 0), (.24, .32), (-.24, .32)], .045, (s*.58, .5, .05), w, 'yz', b=.006); [bolt((s*.605, .5+y, z), .01, 'x', 'iron', s=s) for y, z in ((-.12, .15), (.12, .15), (-.18, .3), (.18, .3))]
    blob(.2, (0, .5, .22), 'food#c09858', (2.5, .82, .35), n=.12, sub=3)
    fruit([(0, 0), (.03, .01), (.045, .035), (.04, .06), (.015, .068), (0, .06)], 'gloss#c82a22', at_=(.12, .46, .26), stem=None); [tube([(x, y, .27), (x+.05, y-.02, .3), (x+.1, y, .285)], [.022, .017, .003], 'food#e07828', 11, 4) for x, y in ((-.36, .46), (-.3, .56))]; [leaf(.13, .09, (.3+.03*i, .5, .28), 'leaf#8ac050', (0, -30, i*70), n=4) for i in range(5)]; lathe([(0, 0), (.02, .004), (.027, .03), (.022, .1), (.008, .13), (0, .13)], (.26, .55, .29), 'food#f0d050', 16, (80, 0, 60), flute=(8, .05))
    # sow: barrel body, jowls, snout disc, floppy ears, curled tail, mud-splashed legs
    c, d = '#efa9a4', '#e58c8c'
    with at(-.12, -.38, .03, (0, 0, 68)):
        P = [L([(0, .32, .32), (0, .12, .315), (0, -.14, .315), (0, -.27, .34)], [.17, .2, .195, .15], c), E((0, -.36, .37), (.125, .13, .125), c, .06), C((0, -.42, .345), (0, -.54, .315), .08, .058, c, .04), E((0, -.555, .31), (.058, .02, .046), d, .01), E((0, -.4, .29), (.09, .09, .06), c, .05)]+mir(E((.09, .27, .28), (.095, .13, .14), c, .06), E((.085, -.2, .25), (.075, .09, .12), c, .05), E((.055, -.44, .405), (.03, .03, .022), c, .02), cut(E((.02, -.578, .312), (.011, .02, .015)), .004))+[cut(C((-.05, -.5, .268), (.05, -.5, .268), .006, .006), .008)]
        F_ = []
        for s in sides():
            for hind in (0, 1):
                y = .28 if hind else -.2; o = .05*(s if hind else -s); P.append(L([(s*.095, y, .24), (s*.1, y+(.03 if hind else -.01), .13), (s*.1, y+o, .05)], [.07, .042, .034], c, .04)); F_.append((s*.1, y+o))
        def pt(V, N, T):
            k = np.clip((.16-V[:, 2])/.1+.7*ripple(V, 9, 4), 0, 1)+np.clip(ripple(V, 7, 9)*2.2-1.1, 0, .9)*(V[:, 1] > -.35); return T+(lin('#6a4a34')-T)*np.clip(k, 0, .95)[:, None]
        s_ = sculpt(P, .04, 110, 'skin#ffffff', relief=lambda V, N: .0025*ripple(V, 14, 3)+.003*np.sin(V[:, 1]*95)*np.exp(-((V[:, 1]+.47)/.045)**2)*(V[:, 2] > .33), paint=pt); hairs((s_[0], s_[1], s_[2], s_[3]*1.4), 160, .035, .006, lambda P: np.tile([0, 1, .1], (len(P), 1)), .4, where=lambda P: (P[:, 2] > .42) & (P[:, 1] > -.35))
        [[ball(.021, (x+q*.016, y-.022, .02), 'gloss#4a3428', s=(.8, 1.5, .95), seg=10, rows=7) for q in sides()] for x, y in F_]; eyes(.068, -.452, .4, .0125)
        for s in sides():
            sheet(lambda u, v: (s*(.055+.03*math.sin(v*math.pi)*0+.055*(v-.5)*(1-u)**.6+.055*u), -.33-.14*u**1.2-.012*math.sin(v*math.pi), .475+.06*math.sin(u*2.6)-.07*u*u+.02*(v-.5)), 9, 6, 'skin'+d, .009)
        tube([(.022*math.cos(t)*min(1, t/3), .47+.007*t, .38+.022*math.sin(t)*min(1, t/3)+.002*t) for t in np.linspace(0, 11, 24)], [.014, .011, .005], 'skin'+c, 9, 0)
    # splashes, hoof prints, fence stub
    [blob(rand(.02, .045), (rand(-1.1, 1.1), rand(-.85, .1), .05), 'gloss#4a3424', (1.4, 1, .4), sub=1) for _ in range(20)]; [tuft(16, .26, .02, .13, at_=(1.38*math.cos(a), 1.04*math.sin(a), 0)) for a in (.3, 1.0, 1.9, 2.6, 3.6, 5.4)]; [rock(rand(.08, .15), rand(.08, .13), rand(.05, .08), (1.32*math.cos(a), 1.0*math.sin(a), .0), 'stone', sub=2) for a in (.6, 2.2, 4.3)]


@asset('buildings', 'beehive-wooden-box', FM, 'honey apiary bees')
def _():
    w = 'wood~.8#efe6d4'; gr = 'wood~.8#8a6a48'
    for x in sides():
        for y in sides():
            lathe([(.022, 0), (.03, .05), (.032, .25), (0, .25)], (x*.21, y*.21, 0), gr, 12)
    [box(.52, .05, .05, (0, s*.21, .2), gr, b=.006) for s in sides()]; box(.55, .66, .035, (0, -.045, .25), w, b=.005); beam((0, -.36, .265), (0, -.47, .19), .4, .018, w, (0, 0, 1))
    for i, (c, h) in enumerate((('#e8dfcc', .24), ('#8fb4c8', .24), ('#e4c46a', .17))):
        z = .285+(0, .246, .492)[i]; k = 'wood~.8'+c
        for r in range(4):
            with at(0, 0, z, (0, 0, r*90)):
                box(.478, .022, h, (.011, -.239, 0), k, b=.004); [box(.024, .003, h/9, (s*.24, -.2505, h/9*(j+.0)), 'wood~.8#8a6a48', b=0) for s in sides() for j in range(0, 9, 2)]
        for s in sides():
            box(.13, .008, .034, (0, s*.2485, z+h*.58), 'black', b=0); box(.17, .02, .02, (0, s*.258, z+h*.58+.034), k, b=.004)
        if i < 2:
            box(.505, .505, .006, (0, 0, z+h), 'wood~.8#a08860', b=0)
    lathe([(0, 0), (.021, 0), (.021, .004), (0, .004)], (0, -.252, .56), 'brass', 20, (90, 0, 0)); sign('7', .06, (.17, -.2505, .33), 'paint#3a4a5a', t=.0015)
    box(.32, .012, .022, (0, -.2505, .288), 'black', b=0); box(.36, .02, .018, (0, -.258, .31), gr, b=.003)
    box(.555, .555, .05, (0, 0, .945), 'steel#c0c8cc', b=.006); box(.565, .565, .012, (0, 0, .94), 'steel#aab4b8', b=.003); rock(.2, .15, .1, (.06, .05, .995), 'stone', sub=2)
    # a drawn frame leaning at the side: comb cells, honey, wax
    with at(.42, -.12, .0, (0, -14, 14)):
        box(.018, .46, .022, (0, 0, .235), gr, b=.003); box(.014, .4, .014, (0, 0, 0), gr, b=.002); [box(.016, .014, .235, (0, s*.2, 0), gr, b=.002) for s in sides()]; box(.012, .386, .22, (0, 0, .014), 'wax#d89a30', b=.002); X = []; r = .0095
        for s in sides():
            for j in range(13):
                for i in range(20 if s > 0 else 0):
                    y, z = -.182+i*.0189+(.00945 if j % 2 else 0), .026+j*.0164
                    if abs(y) < .184:
                        (lathe([(r*.98, .0), (r*.92, .005), (r*.72, .005), (r*.66, .001), (0, .0008)], (s*.006, y, z), 'wax#e8b040' if (i*7+j*3) % 11 else 'gem#f0a020', 6, (0, s*90, 0)))
        sheet(lambda u, v: (.016, -.05+.12*u, .0), 1, 1, 'gem#f0a020', .001) if False else None
    # smoker with bellows
    with at(-.42, -.2, 0, (0, 0, 25)):
        lathe([(0, 0), (.055, 0), (.055, .15), (.058, .152), (.058, .16), (.045, .185), (.024, .215), (0, .216)], m='steel', seg=28); tube([(0, -.01, .2), (0, -.05, .235), (0, -.085, .23)], [.026, .019, .012], 'steel', 16, 4); [box(.09, .012, .14, (0, .07+.045*k, .015), gr, (6*(k*2-1), 0, 0), b=.004) for k in (0, 1)]; [box(.082-.006*(k % 2), .009, .12, (0, .078+.009*k, .025), 'leather~.3#5a3420', b=.003) for k in range(4)]; [torus(.0565, .003, (0, 0, z), 'steel', seg=28, seg2=6) for z in (.02, .13)]
    def bee(x, y, z, a, t=0, k=1.):
        with at(x, y, z, (t, 0, a), k):
            q = lathe([(0, -.016), (.0045, -.0135), (.0075, -.007), (.0078, 0), (.0055, .0062), (0, .0075)], (0, .0, 0), 'fur~.2#ffffff', 14, axis='y'); shade(q, np.where((np.sin((q.V @ [0, 0, 0]+np.repeat(0, len(q.V)))) > 5)[:, None], 1, 1)) if False else None
            [lathe([(0, y0), (r0, y0), (r1, y1), (0, y1)], (0, 0, 0), c, 12, axis='y') for y0, r0, y1, r1, c in ((.0, .0081, .003, .0078, 'gloss#1a1410'), (.0055, .0072, .0085, .0058, 'gloss#1a1410'), (-.006, .0079, -.003, .0083, 'gloss#e8a820'), (.003, .008, .0055, .0074, 'gloss#e8a820'), (.0085, .0058, .0125, .0026, 'gloss#e8a820'))] if False else [torus(r_, .0016, (0, y_, 0), 'gloss#1a1410', axis='y', seg=12, seg2=5) for y_, r_ in ((-.0095, .0052), (-.005, .0072), (-.0005, .0072))]
            ball(.007, (0, .0085, .0005), 'fur~.2#d89a30', seg=12, rows=8); ball(.0048, (0, .0165, 0), 'gloss#1a1410', seg=10, rows=7); [leaf(.02, .0085, (s*.003, .007, .006), 'glass#f0f6f8', (0, -28, 90+s*-62), n=3, t=0) for s in sides()]; [leaf(.014, .006, (s*.003, .003, .006), 'glass#f0f6f8', (0, -24, 90+s*-98), n=2, t=0) for s in sides()]; [tube([(s*.0015, .019, .002), (s*.004, .026, .006)], .0005, 'black', 4, 0) for s in sides()]
    g = np.random.default_rng(8)
    [bee(g.uniform(-.55, .5), -.33-g.uniform(0, .35), g.uniform(.35, 1.15), g.uniform(0, 360), g.uniform(-25, 25), 1.3) for _ in range(11)]; [bee(x, -.33-.02*i, .29-.01*i, 40*i, 0, 1.2) for i, x in enumerate((-.12, -.03, .07, .13))]
    [tuft(16, .24, .018, .12, at_=(x, y, 0)) for x, y in ((-.34, .2), (.32, .24), (.02, .33), (-.36, -.02))]
    for x, y, h in ((-.36, .12, .3), (.36, .18, .36), (.28, .3, .28), (-.3, .28, .34)):
        rod((x, y, 0), (x*1.05, y-.02, h), .003, 'leaf#5a8a3a', seg=6); petals_(x*1.05, y-.02, h, 'leaf#a878d8' if x > 0 else 'leaf#fbf8f0')


@asset('vehicles', 'hay-wagon-trailer', FM, 'farm tractor cart straw')
def _():
    rd, wd = 'paint#b03c28', 'wood#a5845c'
    for y in (-1.35, 1.35):
        for s in sides():
            with at(s*.98, y, .4):
                lathe([(.24, -.085), (.33, -.1), (.385, -.085), (.4, -.05), (.4, .05), (.385, .085), (.33, .1), (.24, .085)], m='tyre', seg=48, axis='x'); [box(.2, .035, .018, (0, .398*math.cos(a), .398*math.sin(a)), 'tyre', (math.degrees(a)-90, 0, 14*(-1)**i), c=True, b=.004) for i, a in enumerate(np.arange(26)*TAU/26)]
                lathe([(0, .05), (.09, .05), (.12, .02), (.2, .015), (.235, .06), (.25, .085), (.245, .092), (.225, .07), (.225, -.085), (0, -.085)], m='paint#dca42c', seg=40, axis='x') if s > 0 else lathe([(0, -.05), (.09, -.05), (.12, -.02), (.2, -.015), (.235, -.06), (.25, -.085), (.245, -.092), (.225, -.07), (.225, .085), (0, .085)], m='paint#dca42c', seg=40, axis='x')
                cyl(.055, .06, (s*.07, 0, 0), 'iron', axis='x', seg=20, b=.01); [bolt((s*.052, .078*math.cos(a), .078*math.sin(a)), .013, 'x', 'steel', s=s) for a in np.arange(6)*TAU/6]
        rod((-.95, y, .4), (.95, y, .4), .045, 'iron', seg=14); box(1.1, .12, .1, (0, y, .44), rd, b=.01); [box(.1, .3, .05, (s*.55, y, .56), 'iron', b=.008) for s in sides()]
    [box(.11, 4.3, .15, (s*.55, 0, .6), rd, b=.012) for s in sides()]; [box(2.1, .08, .07, (0, y, .75), rd, b=.008) for y in np.linspace(-2.0, 2.0, 6)]; boards(2.14, 4.3, 12, .05, (0, 0, .82), wd, gap=.012, along='y')
    # drawbar with ring hitch, turntable, safety chain, reflectors
    for s in sides():
        beam((s*.4, -1.45, .42), (0, -2.75, .38), .07, .08, rd)
    beam((0, -2.6, .385), (0, -3.15, .37), .09, .08, rd); torus(.075, .024, (0, -3.25, .37), 'steel', seg=28, seg2=10); lathe([(.36, 0), (.4, .01), (.4, .06), (.36, .07)], (0, -1.35, .53), 'iron', 36); chain((.06, -2.7, .38), (.1, -3.15, .36), .06, .008, 'steel', sag=.12); [(box(.16, .02, .05, (s*.9, 2.16, .7), 'gloss#c8201a', b=.004), box(.16, .02, .05, (s*.9, -2.16, .7), 'gloss#f0a020', b=.004)) for s in sides()]; tube([(0, -2.65, .43), (0, -2.75, .25), (0, -2.75, .02)], .022, 'iron', 10, 3); box(.16, .16, .02, (0, -2.75, 0), 'iron', b=.004)
    # hay ladders at both ends
    for y in (-2.08, 2.08):
        k = 7 if y > 0 else -7
        with at(0, y, .84, (-k, 0, 0)):
            [box(.085, .07, 1.5, (x, 0, 0), wd, b=.008) for x in (-.95, 0, .95)]; [boards(2.08, .11, 1, .035, (0, -.05 if y < 0 else .05, z), wd, nails=(-.95, 0, .95)) for z in (.3, .75, 1.2)]
    # bales: compressed flakes, twine cutting in, loose straw on every face
    g = np.random.default_rng(4); X, T = [], []
    def bale(x, y, z, a):
        with at(x, y, z, (0, 0, a)):
            L_, W, H = 1.18, .92, .45; n = 13; rg = []
            for i in range(n):
                t = i/(n-1); yy = -L_/2+L_*t; pin = .022*(math.exp(-((abs(yy)-.3)/.03)**2)); e = .035*(t in (0, 1)); f = .012*math.sin(i*2.6+x*3); rg.append([(sx*(W/2-pin-e+f*.5), yy, sz) for sx, sz in ((-1, .02+e), (1, .02+e))][:0]+[(px*(W/2-pin-e+f), yy, H/2+pz*(H/2-pin*.7-e+f*.5)) for px, pz in ((-1, -.86), (-.9, -1), (0, -1), (.9, -1), (1, -.86), (1, 0), (1, .86), (.9, 1), (0, 1.02), (-.9, 1), (-1, .86), (-1, 0))])
            p = loft(rg, 'straw#ffffff', soft=50); shade(p, lin('#e4c680')*g.uniform(.85, 1.05)); [tube([(px*(W/2-.009), yy, H/2+pz*(H/2-.006)) for px, pz in ((-1, -.9), (-.92, -1), (.92, -1), (1, -.9), (1, .9), (.92, 1), (-.92, 1), (-1, .9))], .006, 'cloth~.2#c86a30', 5, 0, True) for yy in (-.3, .3)]
            for _ in range(62):
                f = g.integers(5); u, v = g.uniform(-.48, .48, 2); P, N = ((np.array((W*.5, u*L_, H/2+v*H)), (1, 0, 0)), (np.array((-W*.5, u*L_, H/2+v*H)), (-1, 0, 0)), (np.array((u*W, v*L_, H)), (0, 0, 1)), (np.array((u*W, L_*.5, H/2+v*H)), (0, 1, 0)), (np.array((u*W, -L_*.5, H/2+v*H)), (0, -1, 0)))[f]; N = np.array(N, float); d = g.normal(0, 1, 3); d -= N*(d @ N); d /= np.linalg.norm(d); s = np.cross(N, d); l = g.uniform(.05, .15); M = S.stack[-1]; q = np.array([P-N*.01-s*.005, P-N*.01+s*.005, P+d*l+N*l*g.uniform(.1, .5)]); X.extend((np.c_[q, np.ones(3)] @ M.T)[:, :3]); c = lin(('#f0d48c', '#d8b466', '#c8a458')[g.integers(3)]); T.extend([c*.75, c*.75, c*1.05])
    for k in range(3):
        for i in range(2):
            for j in range(3 if k < 2 else 2):
                bale((i-.5)*.98+g.uniform(-.02, .02), (j-(1 if k < 2 else .5))*1.23, .875+k*.455, g.uniform(-3, 3))
    for _ in range(170):
        P = np.array((g.uniform(-1, 1), g.uniform(-2, 2), .878)); a = g.uniform(0, TAU); d = np.array((math.cos(a), math.sin(a), .08)); s = np.array((-d[1], d[0], 0)); X.extend([P-s*.005, P+s*.005, P+d*g.uniform(.08, .2)]); c = lin('#e0c078'); T.extend([c*.8, c*.8, c])
    M = np.linalg.inv(S.stack[-1]); emit(np.array(X) if S.size is not None else X, np.arange(len(X)).reshape(-1, 3), 'leaf#ffffff', soft=5, tint=np.clip(np.array(T), 0, 1))
    with at(.55, -.05, 2.235, (0, 0, 30)):
        pass


# ---- Japan
JP = 'open-world-adventure life-sim character-action'


@asset('buildings', 'torii-gate-red', JP, 'japanese shrine shinto')
def _():
    r, bk = 'wood#b8321e', 'enamel#1c1a1c'
    boards(5.2, 1.8, 1, .1, (0, 0, -.08), 'stone#8f8a80') if False else [box(1.02+rand(-.02, .02), .86, .12, (-2.08+i*1.04, -.44+j*.88, -.08+rand(0, .008)), 'stone#928c82', b=.018) for i in range(5) for j in range(2)]
    for s in sides():
        c = lambda z: (s*(1.78-.052*z), 0, z)
        lathe([(0, 0), (.36, 0), (.38, .03), (.36, .1), (.3, .17), (.26, .19), (0, .19)], (s*1.78, 0, .03), 'stone#a09a8e', 28, sm=2); tube([c(z) for z in (.15, 1, 2, 3, 3.95)], [.215, .2, .192, .185, .18], r, 26, 2); lathe([(.21, 0), (.236, .01), (.232, .42), (.206, .44)], (s*1.768, 0, .2), bk, 28); [torus(.234, .012, (s*1.768, 0, z), 'brass', seg=28, seg2=6) for z in (.24, .61)]; lathe([(.18, 0), (.235, .03), (.24, .11), (.2, .13), (0, .13)], (s*1.575, 0, 3.84), bk, 28)
        # wedges through the tie beam, brass caps
        for q in sides():
            box(.07, .09, .3, (s*1.62+q*.225, 0, 3.02), r, (0, q*6, 0), b=.01)
        box(.05, .25, .34, (s*2.13, 0, 2.99), 'brass', b=.01)
    box(4.24, .2, .3, (0, 0, 3.01), r, b=.02); box(.3, .15, .66, (0, 0, 3.3), r, b=.015)
    f = lambda z, h, L_, d, m, c, x0=.0: loft([[(x, y, z+c*(abs(x)/2.7)**2.6+zz) for y, zz in ((-d*.46, 0), (d*.46, 0), (d*.5, h*.15), (d*.56, h), (-d*.56, h), (-d*.5, h*.15))] for x in np.linspace(-L_, L_, 23)], m, soft=20, grain='x')
    f(3.95, .24, 2.45, .36, r, .3); f(4.2, .13, 2.68, .46, r, .33); f(4.335, .1, 2.76, .58, 'tile#33383f', .34); [torus(.05, .0, (0, 0, 0)) if False else box(.04, .5, .3, (s*2.66, 0, 4.4+.27), 'brass', (0, s*-16, 0), b=.008) if False else None for s in sides()]
    # framed name plaque
    with at(0, -.12, 3.2, (6, 0, 0)):
        box(.52, .07, .78, m='gold', b=.018); box(.4, .03, .64, (0, -.035, .07), bk, b=.004)
        for P in ([(0, .6), (0, .42)], [(-.12, .54), (.12, .54)], [(-.1, .43), (.1, .43)], [(0, .54), (-.12, .44)], [(0, .54), (.12, .44)], [(-.11, .3), (.11, .3)], [(-.09, .36), (-.09, .16)], [(.09, .36), (.09, .16)], [(-.09, .23), (.09, .23)], [(-.12, .15), (.12, .15)]):
            tube([(x, -.056, z) for x, z in P], [.0125, .008], 'gold', 7, 2, flat=.5)
    # twisted shimenawa with tassels and folded paper
    q = spline([(-1.52, -.24, 2.94), (-.9, -.27, 2.66), (0, -.28, 2.52), (.9, -.27, 2.66), (1.52, -.24, 2.94)], 9); t = np.linspace(0, 1, len(q)); R_ = .045+.085*np.sin(math.pi*t)**.8
    for k in range(3):
        a = t*34+k*TAU/3; tube([p+[0, math.cos(x)*rr*.52, math.sin(x)*rr*.52] for p, x, rr in zip(q, a, R_)], list(R_*.62), 'rope', 9, 0)
    [tube([(s*1.52, -.24, 2.94), (s*1.56, -.1, 3.02), (s*1.6, .06, 2.96)], .03, 'rope', 8) for s in sides()]
    for x in (-.55, .55):
        z = 2.53+.12*(x/.55)**2*.6
        for k in range(16):
            a = k*TAU/16; tube([(x+.03*math.cos(a), -.28+.03*math.sin(a), z), (x+.065*math.cos(a), -.28+.06*math.sin(a), z-.16), (x+.085*math.cos(a), -.28+.08*math.sin(a), z-.38)], [.014, .013, .004], 'rope', 5, 0)
        lathe([(.03, 0), (.06, -.04), (.058, -.07), (.03, -.08)], (x, -.28, z), 'rope#a8843c', 16)
    for x in (-1.05, 0, 1.05):
        with at(x, -.36, 2.44+.17*abs(x), (rand(-6, 2), 0, rand(-8, 8))):
            for i in range(4):
                hull([(-.055+.05*i, .012*i, -.13*i), (.055+.05*i, .012*i, -.13*i), (.055+.05*i, .012*i+.002, -.13*i-.17), (-.055+.05*i, .012*i+.002, -.13*i-.17), (-.055+.05*i, .012*i+.004, -.13*i)], 'paper~.3#fbfaf4')
    [blob(rand(.05, .11), (s*(1.78+.3*math.cos(a)), .3*math.sin(a), .05), 'moss' if False else 'leaf#5a7a3a', (1.3, 1, .3), n=.3, sub=2) for s in sides() for a in (.4, 1.9, 3.4, 4.9)]


@asset('buildings', 'pagoda-five-storey', JP+' city-builder', 'japanese temple tower')
def _():
    r, w, rf = 'wood#9c2f1e', 'plaster#efe4d0', 'tile#3a4048'
    box(6.0, 6.0, .3, m='stone#8d877c', b=.04); box(5.3, 5.3, .3, (0, 0, .3), 'stone#a09a8e', b=.04); [box(1.4, .34, .15*(4-i), (0, -2.8-.3*i+.15, 0), 'stone#a09a8e', b=.02) for i in range(4)]
    [(box(.09, .09, .62, (x, y, .6), r, b=0), ball(.07, (x, y, 1.26), 'brass', seg=10, rows=7)) for x in (-2.5, -.9, .9, 2.5) for y in (-2.5, 2.5)]; [box(1.6, .06, .07, (s*1.7, y, z), r, b=0) for s in sides() for y in (-2.5, 2.5) for z in (.82, 1.1)]; [box(.09, .09, .62, (x, y, .6), r, b=0) for x in (-2.5, 2.5) for y in (-.85, .85)]; [box(.06, 5.0, .07, (s*2.5, 0, z), r, b=0) for s in sides() for z in (.82, 1.1)]
    z = .6
    for i in range(5):
        W = 3.4-.42*i; H = 1.5 if i == 0 else 1.02
        box(W-.14, W-.14, H, (0, 0, z), w, b=0)
        for k in range(4):
            with at(0, 0, z, (0, 0, k*90)):
                for j in range(4):
                    x = -W/2+.07+j*(W-.14)/3; cyl(.085, H, (x, -W/2+.07, 0), r, seg=10) if j else None
                for zz, h in ((.0, .12), (H*.62, .08), (H-.12, .14)):
                    box(W-.1, .07, h, (0, -W/2+.05, zz), r, b=0)
                # panelled doors in the middle bay, lattice windows beside them
                b = (W-.14)/3; box(b*.78, .04, H*.5, (0, -W/2+.05, .12), 'wood#5a2a1a', b=.004); [box(b*.3, .025, H*.4, (s*b*.18, -W/2+.03, .16), 'wood#8a3a24', b=0) for s in sides()]
                for s in sides():
                    box(b*.7, .03, H*.36, (s*b, -W/2+.055, .22), 'glow#e8b860*.35', b=0); [box(.022, .03, H*.36, (s*b+(q-2)*b*.15, -W/2+.045, .22), 'leaf#2f5a40', b=0) for q in range(5)]
                # stepped brackets under the eaves
                for j in range(4):
                    x = -W/2+.07+j*(W-.14)/3; [box(.2+.13*q, .16+.18*q, .055, (x, -W/2-.02-.06*q, H-.02+.065*q), r, b=0) for q in range(3)]
                box(W+.5, .06, .06, (0, -W/2-.24, H+.17), r, b=0)
                if i:
                    [box(.04, .04, .24, (-W/2-.12+(W+.24)*q/6, -W/2-.14, .02), r, b=0) for q in range(7)]; [box(W+.36, .04, .035, (0, -W/2-.14, zz), r, b=0) for zz in (.13, .25)]
        box(W+.42, W+.42, .05, (0, 0, z-.01), 'wood#6a3420', b=.008) if i else None
        n = 3.4-.42*(i+1); eaves(W, W, .62 if i < 4 else 1.15, .92, (0, 0, z+H+.18), rf, top=(n*.92, n*.92) if i < 4 else (.35, .35), lift=.3, ribs=11-i, trim='wood#7a3522', r=.042, nu=8)
        for x in sides():
            for y in sides():
                e = W/2+.92; rod((x*e, y*e, z+H+.46), (x*e, y*e, z+H+.3), .006, 'brass', seg=5); lathe([(0, .1), (.03, .09), (.045, .02), (.055, 0), (0, .01)], (x*e, y*e, z+H+.19), 'brass', 10)
        z += H+.62
    z += .7
    lathe([(.24, 0), (.24, .12), (.17, .16), (.19, .24), (.1, .34), (.045, .38), (.035, 2.3), (0, 2.32)], (0, 0, z), 'brass', 20); [torus(.2-.013*i, .026, (0, 0, z+.62+i*.17), 'gold', seg=22, seg2=6) for i in range(8)]; [extr(spline([(0, 0), (.1, .1), (.02, .2), (.06, .32), (0, .42)], 3, False), .012, (0, 0, z+1.95), 'gold', rot=(0, 0, a)) for a in (0, 90, 180, 270)]; ball(.07, (0, 0, z+2.4), 'gold', seg=14, rows=9)
    for s in sides():
        with at(s*2.0, -3.3, 0):
            box(.3, .3, .12, m='stone#a09a8e', b=.02); cyl(.07, .5, (0, 0, .12), 'stone#a09a8e', seg=10); box(.26, .26, .05, (0, 0, .6), 'stone#a09a8e', b=.01); box(.16, .16, .16, (0, 0, .65), 'glow#ffd890*1.1', b=0); [box(.035, .035, .16, (x*.08, y*.08, .65), 'stone#a09a8e', b=0) for x in sides() for y in sides()]; hip(.2, .2, .13, (0, 0, .81), 'stone#a09a8e', .1)


@asset('nature', 'zen-garden-raked', JP+' walking-sim', 'japanese sand stones')
def _():
    W, D = 1.5, 1.1
    R_ = [(-.62, .28, .3), (.55, -.3, .24), (.15, .42, .15)]
    nx, ny = 150, 60
    V = np.array([(x, y, 0) for y in np.linspace(-D+.06, D-.06, ny) for x in np.linspace(-W+.06, W-.06, nx)]); d = np.min([np.hypot((V[:, 0]-x), (V[:, 1]-y)*1.15)-r for x, y, r in R_], axis=0)
    # furrows run straight along x's depth, and ripple in rings round each stone
    k = d < .25; h = np.where(k, np.cos(d*TAU/.05), np.cos((V[:, 0]+.0*V[:, 1])*TAU/.08)); V[:, 2] = .085+.0085*h*np.clip(d/.02, 0, 1); F = [t for j in range(ny-1) for i in range(nx-1) for t in ((j*nx+i, j*nx+i+1, (j+1)*nx+i+1), (j*nx+i, (j+1)*nx+i+1, (j+1)*nx+i))]; emit(V, F, 'sand~.3#ffffff', soft=80, tint=np.clip(lin('#e4dcc8')*(.86+.16*h)[:, None], 0, 1))
    w = 'wood#5a4030'
    [box(2*W+.12, .1, .16, (0, s*D, 0), w, b=.012) for s in sides()]; [box(.1, 2*D-.1, .15, (s*W, 0, 0), w, b=.012) for s in sides()]; box(2*W, 2*D, .05, (0, 0, .0), w, b=0)
    for x, y, z, a, b, c in ((-.68, .28, .06, .34, .3, .62), (-.42, .16, .06, .24, .22, .3), (-.52, .46, .06, .2, .2, .22), (.55, -.3, .06, .4, .3, .26), (.7, -.2, .06, .18, .16, .16), (.15, .42, .06, .24, .2, .2)):
        rock(a, b, c, (x, y, z), 'stone#7a7872', (0, rand(-6, 6), rand(0, 90)), cuts=16, sub=3)
    for x, y, r in ((-.6, .28, .28), (.58, -.3, .25), (.15, .42, .16)):
        p = blob(r, (x, y, .085), 'leaf#4f7a34', (1.25, 1, .14), n=.16, sub=3); shade(p, np.clip(.85+.35*ripple(p.V, 40, 3), .5, 1.2)[:, None]); tuft(18, .035, .006, r*.85, at_=(x, y, .1))
    # bonsai pine on its own stand: twisted trunk, cloud pads of needles
    with at(1.0, .55, .085):
        rock(.36, .3, .12, (0, 0, 0), 'stone#6a6862', sub=2); q = spline([(0, 0, .06), (.06, 0, .16), (-.03, .03, .28), (.05, -.02, .4), (.0, .0, .52)], 6); tube(q, list(np.linspace(.045, .012, len(q))), 'bark', 12, 0); [tube([(0, 0, .06), (.07*math.cos(a), .06*math.sin(a), .07), (.13*math.cos(a), .1*math.sin(a), .045)], [.028, .018, .006], 'bark', 8) for a in (.3, 1.7, 3.1, 4.6)]
        Q = []
        for x, y, z, r in ((-.2, .02, .3, .13), (.2, -.03, .37, .13), (-.1, -.08, .45, .1), (.02, .02, .56, .14), (.12, .1, .3, .09)):
            tube([tuple(q[int(min(len(q)-1, z/.56*len(q)*.8))]), (x*.6, y*.6, z-.02), (x, y, z)], [.013, .009, .005], 'bark', 7); Q += [[(x, y, z), (x+r*math.cos(a)*e, y+r*math.sin(a)*e, z+.03*(1-e)+.01)] for a, e in zip(np.arange(20)*2.4, np.sqrt((np.arange(20)+.5)/20))]
        fir(Q, 13, .045, .0075, ('#1f4a2a', '#6a9a48'), tip=.9, splay=.9)
    # rake with its furrow comb, bamboo edging, stepping stones
    with at(.35, -.72, .098, (0, 0, 24)):
        tube([(-.75, 0, .05), (0, 0, .035), (.5, 0, .02)], .0125, 'wood~.6#c89a5c', 12, 2); box(.045, .34, .03, (.5, 0, .0), 'wood~.6#a87c44', b=.006); [box(.014, .016, .045, (.52, -.15+i*.05, -.018), 'wood~.6#a87c44', b=0) for i in range(7)]
    for i in range(4):
        rock(.24, .2, .06, (-1.12+.06*(i % 2), -.72+i*.3, .068), 'stone#9a968c', (0, 0, i*40), sub=2, cuts=10)
    for i in range(24):
        x = -W-.12-.03*(i % 2); y = -D+.06+i*.093; h = .34+.05*math.sin(i*2.3); lathe([(.02, 0), (.02, h*.45), (.0225, h*.46), (.02, h*.48), (.02, h), (.013, h), (0, h-.01)], (x, y, 0), 'wood~.6#a8a050', 9)
    [cord([(-W-.105, -D+.05, z), (-W-.1, 0, z), (-W-.105, D-.05, z)], .006, 'leather~.2#2a2018') for z in (.12, .26)]


@asset('city', 'stone-lantern-garden', JP, 'japanese toro light')
def _():
    s_ = 'stone#97948a'
    def hexa(P, z0=0., tw=0.):
        return loft([[(r*math.cos(a), r*math.sin(a), z0+z) for a in np.arange(6)*TAU/6+tw] for r, z in P], s_, soft=20)
    hexa(((.4, 0), (.42, .02), (.42, .1), (.38, .13)))
    for i in range(6):
        a = i*TAU/6; lathe([(0, 0), (.055, .0), (.1, .03), (.085, .055), (.03, .06), (0, .06)], (.27*math.cos(a), .27*math.sin(a), .125), s_, 14, (0, 0, 0))
    p = lathe([(0, 0), (.2, 0), (.205, .03), (.165, .055), (.142, .08), (.13, .28), (.146, .3), (.15, .33), (.146, .36), (.13, .38), (.142, .6), (.17, .64), (.2, .66), (0, .66)], (0, 0, .15), s_, 30, sm=1); [torus(.146, .012, (0, 0, z), s_, seg=30, seg2=7) for z in (.44, .52)]
    hexa(((.17, 0), (.3, .07), (.335, .09), (.335, .15), (.3, .17)), .8)
    for i in range(6):
        a = i*TAU/6+math.pi/6
        with at(0, 0, .83, (0, 0, math.degrees(a)+90)):
            extr(spline([(-.09, 0), (-.05, .012), (0, .04), (.05, .012), (.09, 0), (.0, -.03)], 3, True), .012, (0, -.292, .06), s_, b=.003)
    # light box with cut windows: round moon, square, and carved lattice, glowing within
    hexa(((.2, 0), (.2, .02)), .97)
    for i in range(6):
        a = i*TAU/6+math.pi/6
        with at(0, 0, .985, (0, 0, math.degrees(a)+90)):
            o = [(-.112, 0), (.112, 0), (.112, .25), (-.112, .25)]; hl = [rrect(.13, .16, .012, 3, 0, .125)] if i % 3 == 0 else ([circ(.062, 22, 0, .125)] if i % 3 == 1 else [[(.05*math.cos(t)+(.03 if False else 0), .125+.05*math.sin(t)) for t in np.linspace(.9, TAU-.9, 14)]+[(.022*math.cos(t)+.022, .125+.036*math.sin(t)) for t in np.linspace(TAU-1.2, 1.2, 10)]]); extr(o, .03, (0, -.182, 0), s_, holes=hl, b=.003)
            i % 3 == 0 and [box(.01, .02, .17, (x, -.18, .04), 'wood~.4#5a4030', b=0) for x in (-.035, 0, .035)]; i % 3 == 0 and [box(.14, .02, .01, (0, -.18, z), 'wood~.4#5a4030', b=0) for z in (.08, .125, .17)]
    cyl(.15, .2, (0, 0, 1.0), 'glow#ffcf80*.9', seg=18); flame(.1, .022, (0, 0, 1.03)); hexa(((.215, 0), (.24, .02), (.24, .05)), 1.235)
    # swept cap with curled warabi-te corners, jewel finial
    def cap(u, v):
        a = u*TAU; q = abs(((a/(TAU/6)) % 1)*2-1); rr = (.07+.45*v**.9)*(1-.09*(1-q**2)); return rr*math.cos(a), rr*math.sin(a), 1.47-.19*v**.6+.075*q**4*v**3
    sheet(cap, 72, 9, s_, .035)
    for i in range(6):
        a = i*TAU/6; d = np.array((math.cos(a), math.sin(a), 0)); tube([d*r+[0, 0, z] for r, z in ((.1, 1.44), (.27, 1.34), (.43, 1.315), (.5, 1.35), (.525, 1.4), (.495, 1.43), (.465, 1.41), (.478, 1.388))], [.018, .022, .027, .03, .026, .02, .016, .012], s_, 10, 4)
    lathe([(0, 0), (.09, 0), (.1, .02), (.07, .035), (.05, .05), (.085, .07), (.1, .1), (.09, .14), (.05, .18), (.012, .225), (0, .235)], (0, 0, 1.45), s_, 26, sm=2)
    # moss creeping on ledges, ferns and pebbles at the foot
    g = np.random.default_rng(3)
    for _ in range(26):
        a = g.uniform(1.2, 4.6); r, z = ((.36, .13), (.31, .97), (.42, 1.315), (.2, .185))[g.integers(4)]; blob(g.uniform(.02, .05), (r*math.cos(a), r*math.sin(a), z), 'leaf#5f8a3a', (1.4, 1.2, .3), n=.35, sub=1)
    [tuft(18, .2, .018, .1, at_=(.5*math.cos(a), .5*math.sin(a), 0)) for a in (.9, 2.6, 4.2)]; [rock(rand(.08, .17), rand(.07, .14), rand(.04, .09), (.52*math.cos(a), .52*math.sin(a), 0), 'stone#7f7c74', (0, 0, rand(0, 90)), sub=2) for a in (.2, 1.6, 2.1, 3.4, 5.0, 5.6)]


@asset('buildings', 'bridge-arched-red', JP, 'japanese garden pond')
def _():
    r, bk = 'wood#b0301e', 'enamel#1c1a1c'
    Z = lambda x: .28+.95*(1-(x/2.7)**2)
    for i in range(34):
        x = -2.64+i*.16; a = math.degrees(math.atan(1.9*x/2.7**2)); shade(box(.145, 1.62, .055, (x, 0, Z(x)-.03), 'wood#8a5a38', (0, a, 0), b=.008), rand(.75, 1.1))
    for s in sides():
        for o, h, d, m in ((-.17, .2, .13, r), (.0, .07, .16, bk)):
            loft([[(x, s*.86+y, Z(x)+o+zz) for y, zz in ((-d/2, -h/2), (d/2, -h/2), (d/2, h/2), (-d/2, h/2))] for x in np.linspace(-2.72, 2.72, 25)], m, soft=20, grain='x')
        for k, z in enumerate((.3, .52, .74)):
            tube([(x, s*.86, Z(x)+z) for x in np.linspace(-2.7, 2.7, 21)], (.03, .03, .05)[k], r, 10, 0)
        for x in np.linspace(-2.62, 2.62, 7):
            cyl(.066, .95, (x, s*.86, Z(x)-.12), r, seg=18); lathe([(.066, 0), (.078, .005), (.078, .05), (.05, .065), (.05, .08), (.075, .1), (.082, .14), (.06, .185), (.018, .225), (0, .235)], (x, s*.86, Z(x)+.82), 'brass', 20, sm=1); torus(.069, .009, (x, s*.86, Z(x)+.1), 'brass', seg=18, seg2=6)
        for x in (-1.3, 1.3):
            cyl(.1, Z(x)+.0, (x, s*.74, -.2), r, seg=16); cyl(.125, .3, (x, s*.74, -.2), 'stone#8d877c', seg=16)
    for x in (-1.3, 1.3):
        box(.15, 1.9, .17, (x, 0, Z(x)-.42), r, b=.012); box(.08, 1.5, .12, (x, 0, .32), r, b=.01); [beam((x, s*.7, .4), (x, -s*.7, .72), .05, .07, r, (1, 0, 0)) for s in sides()]
    # stone abutments, still pond with koi, lotus and reeds
    for s in sides():
        for i in range(9):
            rock(rand(.4, .62), rand(.4, .6), rand(.34, .5), (s*(2.85+rand(-.12, .25)), -1.1+i*.275, -.16), 'stone#8d877c', (0, 0, rand(0, 90)), sub=2)
        box(.7, 1.7, .22, (s*3.0, 0, .04), 'stone#a09a8e', b=.03)
    o = spline([(2.75*math.cos(a)*(1+.07*math.sin(a*3)), 1.75*math.sin(a)*(1+.08*math.cos(a*2)), 0) for a in np.arange(14)*TAU/14], 5, True)[:, :2]; extr(o, .03, (0, 0, -.2), 'soil#3a4034', 'xy', b=0); extr(o*.985, .07, (0, 0, -.17), 'liquid#3a7a80', 'xy', b=0)
    for x, y, a, c, e in ((-.5, -1.0, 30, '#f07a28', '#fbf4ec'), (.4, -1.25, -20, '#fbf4ec', '#d83a20'), (.1, -.75, 100, '#e8a020', '#f0d080'), (1.6, -1.0, 200, '#fbf4ec', '#e86a20')):
        with at(x, y, -.092, (0, 0, a)):
            sculpt([L([(-.02, .2, 0), (0, .08, 0), (0, -.06, 0), (0, -.17, 0)], [.008, .034, .045, .024], c)], .01, 26, 'gloss#ffffff', paint=lambda V, N, T: np.where((ripple(V, 16, int(a) % 7) > .12)[:, None], lin(e), T)); [leaf(.075, .045, (0, .19, 0), 'leaf'+c, (0, 0, 90+q*24), n=3, t=0) for q in sides()]; [leaf(.06, .035, (q*.035, -.06, 0), 'leaf'+c, (0, -8, 90-q*55+(0)), n=3, t=0) for q in sides()]
    for x, y, r_ in ((-1.8, -.95, .17), (-1.5, -1.2, .13), (-2.05, -.7, .12), (1.9, .95, .17), (.9, -1.4, .15), (-.9, 1.3, .16)):
        sheet(lambda u, v: (x+r_*v*math.cos(.25+u*5.8), y+r_*v*math.sin(.25+u*5.8), -.094+.016*v**3+.004*math.sin(u*30)*v), 22, 3, 'leaf#4f9a4a', .004)
    for x, y in ((-1.75, -.92), (1.92, .98)):
        with at(x, y, -.085):
            [petals(8, .12-.02*k, .055, 18+24*k, 'leaf#f0a0bc', .01, .01*k, 20*k, .1) for k in range(3)]; ball(.018, (0, 0, .035), 'leaf#f0d040', s=(1, 1, .6), seg=10, rows=6)
    [tuft(16, .7, .022, .1, at_=(x, y, -.15)) for x, y in ((-2.4, 1.1), (2.35, -1.15), (2.15, 1.3), (-2.3, -1.15))]


@asset('characters', 'samurai-armour-warrior', JP+' soulslike', 'japanese human katana')
def _():
    sk, ink, red, gd = '#d8a478', 'enamel#1a1a20', '#9c1c1c', 'gold'
    (wr, dr), (wl, dl) = figure(sk, '#2a2a38', '#2a2a38', arms=(((-.36, .0, 1.2), (-.13, -.33, 1.12)), ((.35, -.02, 1.17), (.07, -.35, 1.0))), legs=(((-.17, -.09, .52), (-.2, -.02, .1)), ((.17, .02, .52), (.23, .1, .1))), girth=1.08, fold=1.4, shoulders=1.05)
    c, ro = (0, -.02, 1.67), (2, 0, -4)
    head(c, .235, sk, '#2a1c14', '#15100e', ro, age=.6, ears=0, jaw=1.05)
    lace = 'cloth~.3'+red
    def bands(f, rows, nu, v_=lambda k: k, edge=True, m=ink):
        """Laced lamellar rows: a lacquered plate, then the silk cords that carry the next row."""
        for k in range(rows):
            a, b = v_(k/rows), v_((k+.62)/rows); sheet(lambda u, v: f(u, a+(b-a)*v, .006*(1-v)+.004*k*0), nu, 1, m, .006); e = v_((k+1.06)/rows); sheet(lambda u, v: f(u, b-.006+(e-b)*v, -.001), nu, 1, lace, 0)
            n = max(3, int(nu*.55)); [rod(f((i+.5)/n, a+(b-a)*.12, .009), f((i+.5)/n, a+(b-a)*.72, .0095), .0028, 'gloss'+red, seg=4) for i in range(n)]
        if edge:
            tube([f(u, 1.0, .0065) for u in np.linspace(0, 1, nu+1)], .0052, gd, 6, 0)
    # do: cuirass wrapped round the chest
    def do(u, v, o):
        a = math.radians(-172+344*u); z = 1.47-.4*v; r = np.interp(v, [0, .25, .6, 1], [.155, .195, .192, .175])+o; d = np.interp(v, [0, .25, .6, 1], [.118, .15, .152, .14])+o; return r*math.sin(a), .008-d*math.cos(a), z-(.05*max(0, math.cos(a*2)*-1) if v < .1 else 0)
    bands(do, 6, 30); [tube([(s*.105, -.105, 1.44), (s*.115, -.06, 1.53), (s*.11, .05, 1.53), (s*.1, .11, 1.42)], .021, ink, 9, 4, flat=.45) for s in sides()]
    tube([(.183*math.sin(a), .008-.148*math.cos(a), 1.055) for a in np.arange(34)*TAU/34], .024, 'cloth#d8c8a0', 9, 0, True, flat=.6); [torus(.025, .011, (s*.026, -.158, 1.055), 'cloth#d8c8a0', rot=(80, 0, s*20), seg=14, seg2=6) for s in sides()]; extr(circ(.03, 24), .006, (0, -.166, 1.31), gd, b=.001); [extr(circ(.01, 12, .017*math.cos(a), .017*math.sin(a)), .003, (0, -.171, 1.31), ink, b=0) for a in (.52, 2.6, 4.7)]
    # kusazuri tassets, sode shoulder boards, haidate
    for i in range(7):
        a0 = math.radians(-154+i*51.4)
        def tas(u, v, o, a0=a0, i=i):
            a = a0+(u-.5)*.8; r = .185+.075*v+o+.009*(i % 2); return r*math.sin(a), .008-(r-.03)*math.cos(a), 1.04-.27*v
        bands(tas, 4, 5)
    for s in sides():
        def sode(u, v, o, s=s):
            y = (u-.5)*.24; return s*(.232+.075*math.sin(v*1.5)+.012*v-.05*(2*u-1)**2+o), y*(1+.12*v)+.01, 1.53-.31*v
        bands(sode, 5, 7); box(.03, .25, .024, (s*.218, .01, 1.525), gd, (0, s*20, 0), b=.005); cord([(s*.2, -.05, 1.53), (s*.13, -.06, 1.545), (s*.09, -.02, 1.54)], .006, 'cloth~.2#e0c060', seg=6)
        # kote: mailed sleeves with splints
        E_, W_ = (np.array((-.36, .0, 1.2)), wr) if s < 0 else (np.array((.35, -.02, 1.17)), wl); d = (W_-E_)/np.linalg.norm(W_-E_); M = frame(E_+d*.03, d, (0, 0, 1)); S.stack.append(S.stack[-1] @ M); l = np.linalg.norm(W_-E_)-.04
        for k in range(7):
            a = k*TAU/7; box(l*.86, .024, .007, (l*.47, .046*math.cos(a), .046*math.sin(a)-.0035), ink, (math.degrees(a)-90, 0, 0), c=False, b=.002)
        [torus(.049, .0055, (x, 0, 0), 'cloth~.2'+red, axis='x', seg=20, seg2=6) for x in (.03, l*.5, l-.02)]; S.stack.pop(); extr(circ(.042, 20), .012, tuple(E_+np.array((s*.045, .02, -.01))), ink, 'yz', b=.004)
        # legs: haidate skirt plates, suneate shin guards, tabi sandals
        K, A = (np.array((-.17, -.09, .52)), np.array((-.2, -.02, .1))) if s < 0 else (np.array((.17, .02, .52)), np.array((.23, .1, .1)))
        def hai(u, v, o, s=s, K=K):
            a = (u-.5)*2.5; r = .101-.012*v+o; top = np.array((s*.1, -.02, .84)); p = top+(K+[0, 0, .02]-top)*v; return p[0]+r*math.sin(a), p[1]-r*math.cos(a), p[2]
        bands(hai, 4, 8)
        def sun(u, v, o=0., K=K, A=A):
            a = (u-.5)*4.2; r = .071-.012*v+.008*math.sin(v*3); p = K+(A-K)*(.02+.9*v); return p[0]+r*math.sin(a), p[1]-r*math.cos(a)*1.08, p[2]+.045*math.exp(-(a/.7)**2)*(1-v)
        sheet(sun, 14, 7, ink, .007); [tube([sun(u, v) for u in np.linspace(0, 1, 12)], .0055, gd if v in (0, 1) else 'cloth~.2'+red, 6, 0) for v in (0, .3, .72, 1)]; ball(.05, tuple(K+[0, -.045, .015]), ink, s=(1, .5, 1.1), seg=16, rows=10)
        with at(A[0], A[1], 0, (0, 0, s*14)):
            sculpt([E((0, .02, .05), (.041, .055, .045), '#e8e0cc'), L([(0, -.02, .055), (0, -.1, .038), (0, -.155, .03)], [.044, .04, .028], '#e8e0cc', .03), C((0, .0, .06), (0, .0, .15), .046, .05, '#e8e0cc', .02)], .02, 40, 'cloth#ffffff'); extr(spline([(-.045, .07), (.045, .07), (.05, -.08), (.035, -.18), (-.035, -.18), (-.05, -.08)], 4, True), .018, m='rope', plane='xy', b=.005); [cord([(q*.045, .03, .02), (q*.02, -.03, .095), (-q*.046, -.08, .035)], .0055, 'rope', seg=6) for q in sides()]
    # kabuto: ribbed bowl, laced neck guard, gilt crest; menpo half mask with moustache
    with at(*c, rot=ro):
        def bowl(u, v):
            a = u*TAU; e = v*math.pi/2; rib = 1+.018*abs(math.sin(a*12))**.4*math.cos(e); return .108*math.cos(e)**.85*math.sin(a)*rib, .004-.128*math.cos(e)**.85*math.cos(a)*rib, .045+.112*math.sin(e)
        sheet(bowl, 48, 6, ink, 0); lathe([(0, 0), (.02, 0), (.024, .006), (.014, .014), (.01, .02), (0, .02)], (0, .004, .154), gd, 20); torus(.115, .007, (0, .0, .046), gd, seg=44, seg2=7) if False else tube([(.111*math.sin(a), .004-.131*math.cos(a), .046) for a in np.arange(44)*TAU/44], .0062, gd, 7, 0, True)
        [ball(.0034, tuple(np.array(bowl(i/24, v))*[1.02, 1.02, 1]), gd, seg=6, rows=4) for i in range(0, 24) for v in (.18, .42)]
        sheet(lambda u, v: ((.112+.045*v)*math.sin((u-.5)*2.4), .004-(.132+.05*v)*math.cos((u-.5)*2.4), .046-.012*v-.012*math.cos((u-.5)*2.4)*v), 18, 3, ink, .005)
        bands(lambda u, v, o: ((.118+.075*v+o)*math.sin(math.radians(68+224*u)), .008-(.13+.055*v+o)*math.cos(math.radians(68+224*u)), .04-.125*v), 4, 20)
        for s in sides():
            sheet(lambda u, v: (s*(.112+.03*u+.0*v), -.075-.02*u+.01*v, .035+.06*v-.0*u), 4, 3, gd, .005)
            o = spline([(s*.012, 0), (s*.055, .035), (s*.085, .1), (s*.088, .19), (s*.072, .24), (s*.066, .17), (s*.052, .1), (s*.025, .045), (s*.004, .03)], 4, True); extr(o if s < 0 else o[::-1], .005, (0, -.142, .075), gd, b=.0015, rot=(-8, 0, 0))
        extr(circ(.022, 26), .006, (0, -.146, .094), gd, b=.0015); extr(circ(.013, 20), .005, (0, -.1505, .094), 'gloss'+red, b=.001)
        sculpt([L([(-.082, -.02, -.02), (-.066, -.075, -.035), (0, -.104, -.032), (.066, -.075, -.035), (.082, -.02, -.02)], [.013], red), L([(-.074, -.015, -.06), (-.05, -.068, -.078), (0, -.09, -.088), (.05, -.068, -.078), (.074, -.015, -.06)], [.016], red, .02), C((0, -.112, .004), (0, -.121, -.02), .011, .016, red, .01), cut(C((-.024, -.112, -.056), (.024, -.112, -.056), .0075, .0075), .004)], .02, 70, 'enamel#ffffff'); [tube([(s*.004, -.121, -.037), (s*.03, -.115, -.041), (s*.055, -.092, -.034), (s*.066, -.084, -.02)], [.0065, .0065, .004, .0008], 'hair#e8e4da', 7, 4) for s in sides()]; [box(.0052, .003, .006, (-.013+i*.0065, -.1125, -.0565), gd, b=0) for i in range(5)]
        [cord([(s*.108, -.03, .03), (s*.09, -.06, -.06), (s*.02, -.075, -.115)], .005, 'cloth~.2#e0c060', seg=6) for s in sides()]
    # katana in both hands, scabbards at the hip
    ax = wr-wl; ax = np.array((-.1, -.42, .9)); ax /= np.linalg.norm(ax); mid = (wr+wl)/2+np.array((.0, -.075, .0))
    for w, d, s in ((wr, dr, -1), (wl, dl, 1)):
        t = (mid+ax*(.075 if s < 0 else -.075)); D_ = t-w; D_ /= np.linalg.norm(D_); n = np.cross(ax, D_)*(1 if s > 0 else -1); n = np.cross(D_, ax); hand(w, D_, n if s > 0 else -n, 1.02, sk, side=s, grip=True, spread=2, m='skin#ffffff')
    M = frame(mid, ax, (0, 1, .2)); S.stack.append(S.stack[-1] @ M)
    lathe([(0, -.15), (.0145, -.15), (.0135, -.1), (.0125, 0), (.0145, .125), (0, .125)], m='cloth~.2#e4dcc4', seg=18, axis='x'); [tube([(-.14+i*.022, .0145*math.cos(a+k*math.pi), .0145*math.sin(a+k*math.pi)) if False else (-.145+i*.0215+.0107*t, .0152*math.cos(math.pi*t+k*math.pi+i*math.pi), .0152*math.sin(math.pi*t+k*math.pi+i*math.pi)) for t in np.linspace(0, 2, 9)], .0036, 'cloth~.2#1c1c26', 5, 0, flat=.6) for i in range(12) for k in range(2)]; lathe([(0, -.158), (.016, -.156), (.0165, -.14), (.0145, -.138)], m=gd, seg=18, axis='x'); extr(circ(.039, 30), .006, (.13, 0, 0), 'brass', 'yz', b=.002); lathe([(.012, .134), (.0145, .135), (.013, .16), (0, .16)], m=gd, seg=16, axis='x')
    Q = [(x, .000+.055*((x-.15)/.72)**2) for x in np.linspace(.15, .82, 9)]; loft([[(x, -.0, b+.0145), (x, .0036, b+.004), (x, .0, b-.0145), (x, -.0036, b+.004)] for x, b in Q]+[[(.875, 0, .064+.007), (.875, .002, .064), (.875, 0, .064-.006), (.875, -.002, .064)], [(.895, 0, .0715), (.895, .0002, .0712), (.895, 0, .071), (.895, -.0002, .0712)]], 'steel', soft=15); S.stack.pop()
    for k, (z, l) in enumerate(((1.06, .78), (1.02, .52))):
        q = spline([(.2-.02*k, -.17, z+.04), (.24, .1, z-.03), (.25, .17+l*.55, z-.16)], 7); tube(q, .019, 'enamel#7a1418' if k == 0 else ink, 14, 0, flat=.72); lathe([(.021, 0), (.0235, .004), (.0235, .03), (.02, .034)], tuple(q[0]), gd, 18, (90, 0, 0)); ball(.02, tuple(q[-1]), gd, seg=12, rows=8); cord([tuple(q[4]+[.0, 0, .02]), tuple(q[5]+[.03, 0, -.02]), tuple(q[7]+[.02, 0, -.08]), tuple(q[8]+[0, 0, .01])], .005, 'cloth~.2#e0c060', seg=6)


@asset('food', 'bento-onigiri-tea', JP+' cooking-and-time-management', 'japanese rice ball matcha')
def _():
    lq, rd = 'gloss#17151a', 'gloss#a81c20'
    [cyl(.0021, .42, (-.0, -.132+i*.0062, .0021), 'wood~.3#c8a868', axis='x', c=True, seg=6) for i in range(44)]; [cord([(x, -.136, .0045), (x, .138, .0045)], .0011, 'cloth~.1#8a6a3a', sm=0, seg=5) for x in (-.15, 0, .15)]
    # lacquer box: rounded wall, red lining, dividers, gold crane line
    with at(-.055, .02, .0044, (0, 0, 4)):
        o = rrect(.235, .165, .02, 6); extr(o, .006, m=lq, plane='xy', b=.002); extr(o, .046, (0, 0, .004), lq, 'xy', b=.0016, holes=[rrect(.225, .155, .016, 6)]); extr(rrect(.225, .155, .016, 6), .002, (0, 0, .009), rd, 'xy', b=0); box(.003, .153, .036, (.022, 0, .01), lq, b=.0008); box(.09, .003, .036, (.067, .012, .01), lq, b=.0008); tube([(x, y, .0425) for x, y in rrect(.2352, .1652, .02, 6)], .0009, 'gold', 5, 0, True); [tube([(-.085+.03*i+.012*t, -.0828, .022+.007*math.sin(t*3.1)) for t in np.linspace(0, 2.2, 9)], .0008, 'gold', 5, 0) for i in range(6)]
        # onigiri: soft triangles of rice, nori wraps, sesame, plum
        for i, (x, y, a, t) in enumerate(((-.052, .034, 8, 62), (-.05, -.034, -6, 62))):
            with at(x, y, .013, (0, 0, a)):
                with at(0, .012, .0, (-90+t, 0, 0)):
                    k = [np.array((.034*math.cos(q), 0, .032+.034*math.sin(q)*.95)) for q in (math.pi/2, math.pi/2+TAU/3, math.pi/2+2*TAU/3)]; P = [C(tuple(k[j]*.62+[0, 0, .012]), tuple(k[(j+1) % 3]*.62+[0, 0, .012]), .0165, .0165, '#f8f6ee', .012) for j in range(3)]+[E((0, 0, .03), (.026, .0175, .024), '#f8f6ee', .01)]; s_ = sculpt(P, .01, 34, 'gloss#ffffff'); grains(s_, 520, .0033, ('#fffdf4', '#f4f0e2', '#fbf8ec'), seed=i)
                    sheet(lambda u, v: ((u-.5)*.03, (.0178 if abs(v-.5) > .22 else 0)*(1 if v > .5 else -1)*1.05 if False else -.0192+.0*u, .003+.034*v), 3, 4, 'leaf#16241a', .0012); box(.03, .039, .0014, (0, 0, .0035), 'leaf#16241a', b=0); sheet(lambda u, v: ((u-.5)*.03, .0192, .003+.034*v), 3, 4, 'leaf#16241a', .0012); ball(.0072, (0, -.0165, .046), 'gloss#c02a3a', s=(1, .6, 1), seg=14, rows=9) if i == 0 else [ball(.0017, (rand(-.014, .014), -.0185, rand(.04, .054)), 'black', s=(1, .5, 1.5), seg=6, rows=4) for _ in range(14)]
        # rolled omelette slices, salmon, broccoli, octopus sausages, tomatoes, lettuce frill
        for i in range(3):
            with at(.044+i*.021, .05, .013, (0, -8, 0)):
                extr(rrect(.032, .026, .008, 4, 0, .015), .017, m='food#f4cc4c', plane='yz', b=.002); [tube([(q*.0088, .013*(1-t/14)*math.cos(t), .015+.0105*(1-t/14)*math.sin(t)) for t in np.linspace(0, 12, 26)], .0007, 'food#d89a28', 4, 0) for q in sides()]
        sheet(lambda u, v: (.028+.08*u, .017+.012*v+.004*math.sin(u*26)*v, .012+.03*v+.003*math.sin(u*31)), 26, 3, 'leaf#7ac050', .0008)
        with at(.048, -.03, .013, (0, 0, 12)):
            p = loft([[(x, y*(1-.1*abs(x)/.03), z) for y, z in ((-.024, 0), (.024, 0), (.026, .008), (.018, .016), (0, .019), (-.018, .016), (-.026, .008))] for x in np.linspace(-.022, .022, 6)], 'gloss#e8743c', soft=60); [tube([(-.0225+.045*t, -.024+.011*i+.004*math.sin(t*3), .0172-.05*abs(-.024+.011*i)**1.2+.0022) for t in np.linspace(0, 1, 6)], .0009, 'gloss#fbd8b8', 5, 0) for i in range(5)]; grains((p.V, np.asarray(p.F), np.tile([0, 0, 1.], (len(p.V), 1)), None), 30, .0014, '#f4e8c8', where=lambda P: P[:, 2] > .02) if False else None
        for x, y in ((.083, -.02), (.101, -.034), (.088, -.048)):
            tube([(x, y, .012), (x, y, .026)], .0055, 'food#a8c860', 9, 0); s_ = sculpt([E((x+.008*math.cos(a), y+.008*math.sin(a), .032), (.0075,)*3, '#3f8a34') for a in np.arange(5)*TAU/5]+[E((x, y, .037), (.0085,)*3, '#3f8a34')], .002, 22, 'food#ffffff'); grains(s_, 90, .0019, ('#4a9a3a', '#5aae44', '#2f7a2c'), 'food#ffffff', s=(1, 1, 1))
        for i, (x, y) in enumerate(((.036, -.066), (.056, -.068))):
            with at(x, y, .02, (0, 0, 40*i)):
                lathe([(0, .02), (.006, .0185), (.0085, .012), (.008, .003), (.0065, .0)], m='gloss#d85a3c', seg=18, sm=2); [tube([(.006*math.cos(a), .006*math.sin(a), .002), (.011*math.cos(a), .011*math.sin(a), -.002), (.0145*math.cos(a), .0145*math.sin(a), .002)], [.0026, .0024, .0014], 'gloss#d85a3c', 7) for a in np.arange(6)*TAU/6]; eyes(.0032, -.0078, .013, .0011)
        for x, y in ((.1, -.066), (.08, -.069)):
            ball(.0095, (x, y, .022), 'gloss#d0281e', seg=18, rows=12); [leaf(.007, .003, (x, y, .0312), 'leaf#4a9a3a', (0, 10, q*72), n=2, t=0) for q in range(5)]
    # chopsticks on a rest, whisked matcha bowl, whisk
    with at(-.02, -.112, .0044, (0, 0, 2)):
        for q in sides():
            tube([(-.11, q*.0045, .0125), (0, q*.0042, .0095), (.115, q*.003, .0065)], [.0036, .003, .0015], rd, 9, 0); [torus(.0036-.0002*k, .0009, (-.095+.008*k, q*.0045, .0122), 'gold', axis='x', seg=10, seg2=4) for k in range(3)]
        sculpt([L([(-.055, -.018, .004), (-.055, 0, .0025), (-.055, .018, .004)], [.0055, .004, .0055], '#e8e4d8')], .004, 20, 'ceramic#ffffff')
    with at(.145, .04, .0044):
        p = lathe([(0, .004), (.02, .004), (.022, 0), (.028, 0), (.029, .006), (.04, .014), (.05, .036), (.052, .06), (.0505, .062), (.048, .058), (.045, .034), (.035, .016), (0, .013)], m='ceramic#5a6a62', seg=52, sm=2); p.V += .0009*ripple(p.V, 70, 3)[:, None]*[1, 1, .6]; shade(p, (lin('#ffffff')+(lin('#c88a5a')-1)*np.clip((.03-(p.V[:, 2]-.0044)+.01*ripple(p.V, 60, 5))/.008, 0, 1)[:, None])); lathe([(0, .047), (.03, .047), (.0462, .0465), (.0468, .044), (0, .044)], m='gloss#8fb848', seg=44)
        [ball(rand(.0012, .003), (.043*math.sqrt(q)*math.cos(a), .043*math.sqrt(q)*math.sin(a), .047), 'gloss#b8d478', s=(1, 1, .5), seg=9, rows=5) for a, q in ((i*2.4, .25+.75*((i*.618) % 1)) for i in range(34))]
    with at(.165, -.07, .0044):
        lathe([(0, 0), (.0115, 0), (.012, .004), (.0115, .038), (0, .038)], (0, 0, .037), 'wood~.2#d8bc80', 22); cord([(.0118*math.cos(a), .0118*math.sin(a), .039) for a in np.arange(16)*TAU/16], .0014, 'cloth~.1#2a2a2a', closed=True, sm=0, seg=5); [tube([(r*.6*math.cos(a), r*.6*math.sin(a), .037), (r*1.55*math.cos(a), r*1.55*math.sin(a), .016), (r*1.35*math.cos(a), r*1.35*math.sin(a), .003), (r*.95*math.cos(a), r*.95*math.sin(a), .0008)], .00055, 'wood~.2#e4cc94', 3, 2) for r, n in ((.012, 30), (.007, 16)) for a in np.arange(n)*TAU/n]


@asset('home', 'kotatsu-table-tatami', JP, 'japanese room cushion')
def _():
    for i, (x, y, w, d) in enumerate(((-.96, 0, .94, 1.9), (0, -.48, .94, .94), (0, .48, .94, .94), (.96, 0, .94, 1.9))):
        box(w, d, .05, (x, y, 0), 'cloth~2#b8b478', b=.006); n = int(d/.032) if False else 0
        for s in sides():
            box(.045, d+.002, .0525, (x+s*(w/2-.022), y, -.0005), 'cloth~.6#2f4a38', b=.003); [extr(rrect(.012, .012, .003, 2), .001, (x+s*(w/2-.022), y-d/2+.05+j*.1, .052), 'gold', 'xy', b=0, rot=(0, 0, 45)) for j in range(int(d/.1))]
    # quilt: puffed squares, heavy folds, piped hem spreading on the mats
    def fu(u, v):
        a = u*TAU; q = lambda c, p: math.copysign(abs(c)**p, c); p = .28+.42*v; sx, sy = q(math.cos(a), p), q(math.sin(a), p); w = .43+.42*v**1.5; f = .02*math.sin(a*9+1)*v+.028*math.sin(a*5)*v; z = .375-.3*math.sin(min(1, v*1.18)*math.pi/2)**1.05; pf = .012*abs(math.sin(u*TAU*8))**.5*abs(math.sin(v*math.pi*4))**.5
        return (w+f+pf)*sx, (w*.94+f+pf)*sy, max(.075, z+.02*math.sin(a*7)*v*(1-v)*2)+pf*.6
    p = sheet(fu, 120, 22, 'cloth#ffffff', 0); a = np.arctan2(p.V[:, 1], p.V[:, 0]); k = np.linalg.norm(p.V[:, :2], axis=1); g = ((np.floor((p.V[:, 0]+3)/.105)+np.floor((p.V[:, 1]+3)/.105)) % 2)[:, None]; shade(p, np.clip((lin('#a8342c')*g+lin('#c8503c')*(1-g))*np.clip(.82+.25*ripple(p.V, 8, 3), .6, 1.1)[:, None], 0, 1)); tube([np.array(fu(i/120, 1))+[0, 0, .004] for i in range(120)], .017, 'cloth#e8d8b0', 8, 0, True); extr(rrect(.9, .85, .06, 5), .03, (0, 0, .35), 'cloth#b84034', 'xy', b=.01)
    extr(rrect(.96, .9, .05, 6), .032, (0, 0, .385), 'wood#8a5634', 'xy', b=.008, grain='x'); extr(rrect(.86, .8, .03, 5), .0012, (0, 0, .4168), 'wood#a87048', 'xy', b=0, grain='x')
    # zabuton cushions with tufted centres and tasselled corners
    for x, y, a, c in ((0, -1.02, 0, '#3a5a8a'), (-1.05, .05, 90, '#5a7a4a'), (1.05, -.1, 90, '#c89a3a'), (.02, 1.02, 0, '#7a4a7a')):
        with at(x, y, .052, (0, 0, a+rand(-6, 6))):
            f = lambda u, v: ((u-.5)*.52, (v-.5)*.5, .052*(max(0, math.sin(math.pi*u)*math.sin(math.pi*v)))**.3-.022*math.exp(-((u-.5)**2+(v-.5)**2)/.006)+.002); sheet(f, 20, 18, 'cloth'+c, 0); box(.5, .48, .012, m='cloth'+c, b=.004); [[tube([(sx*.25, sy*.24, .012), (sx*(.27+.012*q), sy*(.28-.012*q), .006), (sx*(.28+.02*q), sy*(.305-.02*q), .004)], .003, 'gloss#f0e8d0', 5, 2) for q in (-1, 0, 1)] for sx in sides() for sy in sides()]; ball(.011, (0, 0, .034), 'gloss#f0e8d0', s=(1, 1, .5), seg=10, rows=6)
    z = .418
    with at(.02, .05, z):
        lathe([(0, 0), (.05, 0), (.052, .006), (.1, .03), (.118, .056), (.114, .058), (.094, .034), (.045, .012), (0, .011)], m='wood~.5#9a6a3c', seg=44, sm=2)
        for x, y, zz in ((-.045, -.03, .045), (.04, -.04, .045), (.0, .045, .045), (.055, .035, .046), (-.055, .04, .047), (0, 0, .088)):
            p = lathe([(0, .008), (.012, .001), (.026, -.001), (.036, .012), (.0365, .026), (.026, .041), (.01, .045), (0, .042)], (x, y, zz-.015), 'gloss#f08a1c', 22, sm=2, flute=(9, .012)); lathe([(0, .002), (.0035, .002), (.004, 0), (0, 0)], (x, y, zz+.028), 'leaf#4a7a2a', 6); (x+y) > 0 and leaf(.035, .017, (x, y, zz+.03), 'leaf#4a8a34', (0, -15, x*2000), n=4, t=0)
    with at(-.27, .12, z, (0, 0, 30)):
        lathe([(0, 0), (.04, 0), (.05, .006), (.075, .035), (.078, .055), (.06, .08), (.036, .09), (.033, .088), (0, .088)], m='ceramic#4a6a6a', seg=40, sm=2, flute=(16, .008)); lathe([(0, 0), (.036, 0), (.03, .01), (.01, .016), (.007, .022), (.012, .03), (0, .036)], (0, 0, .088), 'ceramic#4a6a6a', 28, sm=1); tube([(.068, 0, .04), (.1, 0, .055), (.118, 0, .085)], [.016, .011, .008], 'ceramic#4a6a6a', 14, 5); tube([(-.02, .06, .075), (-.03, .05, .13), (0, 0, .165), (.03, -.05, .13), (.02, -.06, .075)], .0055, 'wood~.3#a87c44', 9, 6)
    for x, y in ((-.12, -.26), (.3, -.2), (.28, .22)):
        lathe([(0, .003), (.017, .003), (.019, 0), (.022, .0), (.024, .008), (.031, .05), (.032, .066), (.03, .066), (.029, .05), (.02, .01), (0, .009)], (x, y, z), 'ceramic#e4dccb', 30); cyl(.0285, .002, (x, y, z+.05), 'gloss#a8b850', seg=26); torus(.0318, .0009, (x, y, z+.063), 'ceramic#4a6a8a', seg=30, seg2=5)
    with at(.27, -.36, z, (0, 0, 18)):
        box(.13, .19, .006, m='paper~.3#f0ece0', b=.001); box(.132, .192, .001, (0, 0, .006), 'gloss#c84a5a', b=0); box(.08, .11, .0012, (0, .01, .0065), 'gloss#f0c040', b=0)
    rod((0, 0, 0), (0, 0, .2), .02, 'wood#5a3a24')


@asset('city', 'koi-streamer-kites', JP, 'japanese carp flag festival')
def _():
    lathe([(0, 0), (.26, 0), (.28, .03), (.27, .12), (.2, .16), (.1, .18), (0, .18)], m='stone#8d877c', seg=30); lathe([(.048, .15), (.046, 2.0), (.05, 2.01), (.05, 2.05), (.044, 2.06), (.04, 4.0), (.044, 4.01), (.044, 4.05), (.037, 4.06), (.032, 5.5), (0, 5.5)], m='wood#e4dccb', seg=20); [torus(r, .009, (0, 0, z), 'brass', seg=20, seg2=6) for r, z in ((.052, 2.03), (.046, 4.03), (.036, 5.44))]
    # arrow-wheel finial and pulley cord
    ball(.07, (0, 0, 5.57), 'gold', seg=20, rows=13)
    with node('wheel', 0, -.09, 5.57):
        torus(.24, .012, m='gold', axis='y', seg=40, seg2=7); cyl(.03, .05, m='gold', axis='y', c=True, seg=16); [(rod((0, 0, 0), (.29*math.cos(a), 0, .29*math.sin(a)), .008, 'gloss#b8281e', seg=7), [hull([(r*math.cos(a), 0, r*math.sin(a)), ((r+.09)*math.cos(a)-q*.04*math.sin(a), .002, (r+.09)*math.sin(a)+q*.04*math.cos(a)), ((r+.05)*math.cos(a), .004, (r+.05)*math.sin(a)), ((r+.09)*math.cos(a), -.004, (r+.09)*math.sin(a))], 'gloss#f4efe2') for q in sides() for r in (.17,)]) for a in np.arange(8)*TAU/8]
    cord([(.06, 0, .5), (.07, 0, 3.0), (.055, 0, 5.4)], .006, pitch=.05, seg=5); tube([(.05, 0, 1.0), (.1, 0, 1.03), (.1, 0, .93), (.05, 0, .9)], .008, 'brass', 7)
    def koi(z, L_, R_, c, c2, ph):
        """Flying carp windsock: ringed open mouth, painted scales, tail and fins rippling in the wind."""
        path = lambda t: np.array((.14+L_*t, .07*L_*math.sin(t*4.2+ph)*t, -.16*L_*t*t+.045*L_*math.sin(t*6+ph)*t)); rad = lambda t: R_*np.interp(t, [0, .06, .25, .5, .75, .88, 1], [.86, .97, 1.05, .95, .62, .42, .5])
        nu, nv = 52, 26; V, T, I_ = [], [], []; C1, C2, W_ = lin(c), lin(c2), lin('#f8f4ea')
        for i in range(nu+1):
            t = i/nu; p = path(t); d = path(t+.01)-path(t-.01); d /= np.linalg.norm(d); s = np.cross((0, 0, 1), d); s /= np.linalg.norm(s); w = np.cross(d, s); r = rad(t); flat = max(0, (t-.78)/.22)
            for j in range(nv):
                a = j*TAU/nv; I_.append(p); V.append(p+s*math.cos(a)*r*(.72-.62*flat)+w*math.sin(a)*r*(1.05+.9*flat)*(1+.03*math.sin(t*30+a*2)))
                if t < .17:
                    col = W_ if math.sin(a) < .35 and t > .03 else C2
                elif t > .8:
                    col = C1 if int(a*5+t*0) % 2 else C2
                else:
                    row = t*24; off = .5*(int(row) % 2); q = ((a/TAU*14+off) % 1)*2-1; fr = row % 1; edge = fr < .32+.5*q*q and fr > .02+.5*q*q; col = W_*.98 if edge else (C1 if fr > .3 else C2); col = col if math.sin(a) > -.62 else W_
                T.append(col)
        V = np.array(V); F = [t for i in range(nu) for j in range(nv) for t in ((i*nv+j, i*nv+(j+1) % nv, (i+1)*nv+(j+1) % nv), (i*nv+j, (i+1)*nv+(j+1) % nv, (i+1)*nv+j))]
        with at(0, 0, z):
            emit(V, F, 'cloth~.6#ffffff', soft=70, tint=np.clip(np.array(T), 0, 1)); emit((np.array(I_)+(V-np.array(I_))*.95)[:nv*28], [f[::-1] for f in F if max(f) < nv*28], 'cloth~.6#d8d0c0', soft=70)
            p0 = path(0); torus(1, .035, tuple(p0), 'cloth~.3#f4efe2', axis='x', seg=30, seg2=7) if False else tube([p0+[0, math.cos(a)*rad(0)*.74, math.sin(a)*rad(0)*1.07] for a in np.arange(28)*TAU/28], R_*.045, 'gloss#f4efe2', 7, 0, True); [cord([(.045, 0, .1), tuple(p0+[0, y*rad(0)*.72, zz*rad(0)*1.05])], .0045, sm=0, seg=5) for y, zz in ((1, 0), (-1, 0), (0, 1), (0, -1))]
            for s in sides():
                e = path(.085)+[0, s*rad(.085)*.655, rad(.085)*.32]; ball(R_*.27, tuple(e), 'gloss#fbf8f0', s=(1, .22, 1), seg=20, rows=9); ball(R_*.16, tuple(e+[0, s*R_*.045, 0]), 'gloss#17151a', s=(1, .22, 1), seg=16, rows=8); ball(R_*.055, tuple(e+[-R_*.05, s*R_*.075, R_*.05]), 'gloss#ffffff', s=(1, .3, 1), seg=8, rows=5); tube([path(.17)+[R_*.1*math.sin(q*2), s*rad(.17)*.74*math.cos(q), rad(.17)*1.06*math.sin(q)] for q in np.linspace(-.9, 1.2, 9)], R_*.03, 'gloss'+c2, 6, 0)
                pf = path(.26)+[0, s*rad(.26)*.68, -rad(.26)*.35]; sheet(lambda u, v: tuple(pf+np.array((L_*.17*u+.02*v, s*R_*(.75*u-.1*v)+.02*math.sin(u*7+ph), -R_*(.35*u+.5*v*(.4+u))+.02*math.sin(v*5+u*6)))), 9, 5, 'cloth~.6'+c2, .003)
            sheet(lambda u, v: tuple(path(.3+.28*u)+[0, .025*math.sin(u*9+v*3), rad(.3+.28*u)*1.04+R_*.55*v*math.sin(math.pi*(.12+.8*u))**.7]), 16, 3, 'cloth~.6'+c2, .003)
            for s in sides():
                sheet(lambda u, v: tuple(path(1+.17*u*(1-.5*(1-v)))+[0, .05*L_*math.sin(u*4+v*3+ph)*u*.6, s*(R_*.1+R_*(.85+.7*u)*v)*(1 if u or v else 1)]), 9, 5, 'cloth~.6'+c, .003)
    koi(4.95, 2.1, .26, '#2a2c36', '#6a7484', 0.); koi(4.1, 1.75, .215, '#c8281e', '#f08a3a', 1.3); koi(3.38, 1.35, .17, '#2060b0', '#6ab0e0', 2.5); koi(2.82, 1.0, .13, '#2f8a4a', '#a8d060', 3.6)
    # five-colour streamer on top
    for i, c in enumerate(('#2a6ab8', '#c8281e', '#e8b828', '#f4efe2', '#2f8a4a')):
        sheet(lambda u, v: (.05+1.35*u, .05*math.sin(u*7+i*.6)*(.2+u), 5.38-.026*i*2+.03-.12*u*u+.05*math.sin(u*8+i*.4)*u+.045*v), 24, 1, 'cloth~.6'+c, .003)


@asset('play', 'taiko-drum-festival', JP+' tap-rhythm rhythm-action', 'japanese music')
def _():
    w, rd, bk = 'wood#7a3a20', 'gloss#a81c1e', 'enamel#1a181a'
    with at(0, 0, 1.02, (12, 0, 0)):
        p = lathe([(.4, -.44), (.455, -.36), (.495, -.2), (.51, 0), (.495, .2), (.455, .36), (.4, .44)], m=w, seg=60, axis='y', sm=3, flute=(20, .006))
        for s in sides():
            q = lathe([(0, s*.452), (.2, s*.45), (.39, s*.446), (.408, s*.436), (.424, s*.405), (.436, s*.375), (.43, s*.372)], m='leather~.6#efe2c4', seg=60, axis='y'); r = np.linalg.norm((q.V-[0, 0, 1.02])*[1, 0, 1], axis=1); shade(q, np.clip(.98-.22*np.exp(-((r-.4)/.05)**2)+.06*ripple(q.V, 9, 3), .6, 1.05)[:, None])
            [[ball(.0125, (r*math.cos(a), s*y, r*math.sin(a)), 'gloss#17151a', seg=10, rows=6) for a in np.arange(n)*TAU/n+o] for r, y, n, o in ((.427, .405, 48, 0), (.44, .375, 48, .065))]
            tube([(.418*math.cos(a), s*.42, .418*math.sin(a)) for a in np.arange(48)*TAU/48], .006, 'rope', 5, 0, True) if False else None
            torus(.05, .009, (s*.512, 0, 0), 'iron', axis='y', seg=22, seg2=8); lathe([(0, .02), (.03, .016), (.045, .004), (.05, 0), (0, 0)], (s*.503, 0, .03), 'brass', 20, (0, s*90, 0), flute=(6, .1))
        # triple-comma crest brushed on the front head
        for k in range(3):
            a0 = k*TAU/3; o = [(.17*math.cos(a), .17*math.sin(a)) for a in np.linspace(a0, a0+2.0, 14)]+[(.055*math.cos(b)+.108*math.cos(a0-.1), .055*math.sin(b)+.108*math.sin(a0-.1)) for b in ()]
            C0 = np.array((.1*math.cos(a0), .1*math.sin(a0))); hd = [C0+.052*np.array((math.cos(b), math.sin(b))) for b in np.linspace(a0-2.9, a0+.1, 16)]; out = [np.array(((.152+.012*t)*math.cos(a0+.12+1.75*t), (.152+.012*t)*math.sin(a0+.12+1.75*t))) for t in np.linspace(0, 1, 14)]; inn = [np.array(((.152+.012*t-.064*(1-t)**.8)*math.cos(a0+.12+1.75*t), (.152+.012*t-.064*(1-t)**.8)*math.sin(a0+.12+1.75*t))) for t in np.linspace(.96, .05, 14)]; pl = np.array([(-x, z) for x, z in hd+out+inn]); ar = np.sum(pl[:, 0]*np.roll(pl[:, 1], -1)-np.roll(pl[:, 0], -1)*pl[:, 1]); extr(pl if ar > 0 else pl[::-1], .002, (0, -.4515, 0), 'cloth~.3#17151a', b=0)
        tube([(.215*math.cos(a), -.4505, .215*math.sin(a)) for a in np.arange(52)*TAU/52], .0045, 'cloth~.3#17151a', 5, 0, True, flat=2.5)
    # lacquered cradle: scrolled ends, cross braces, gilt fittings
    for y in (-.3, .3):
        o = spline([(-.66, 0), (-.5, .02), (-.46, .1), (-.2, .14), (.2, .14), (.46, .1), (.5, .02), (.66, 0), (.7, .08), (.6, .2), (.54, .4), (.6, .62), (.55, .7), (.46, .66), (.38, .52), (.2, .41), (0, .375), (-.2, .41), (-.38, .52), (-.46, .66), (-.55, .7), (-.6, .62), (-.54, .4), (-.6, .2), (-.7, .08)], 3, True); extr(o, .075, (0, y, .0), rd, b=.014)
        for s in sides():
            [tube([(s*(.56+.05*(1-t/10)*math.cos(t)), y+q*.04, .1+.05*(1-t/10)*math.sin(t)) for t in np.linspace(0, 9, 20)], .0055, 'gold', 6, 0) for q in sides()]; box(.09, .09, .05, (s*.56, y, .63), 'gold', b=.01)
    [box(.08, .66, .07, (x, 0, z), rd, b=.012) for x, z in ((-.45, .16), (.45, .16), (0, .2))]; [ball(.035, (x, s*.35, z+.035), 'gold', seg=14, rows=9) for x, z in ((-.45, .16), (.45, .16), (0, .2)) for s in sides()]
    # drumsticks on a stand, cloth, small shime drum, lanterns
    for i, (x, a) in enumerate(((.05, 24), (.1, -14))):
        with at(x-.02, -.72, .022+.0*i, (0, 0, a)):
            tube([(-.23, 0, 0), (0, 0, 0), (.23, 0, 0)], [.018, .02, .0175], 'wood~.6#d8b47c', 16, 2); [ball(q, (s*.23, 0, 0), 'wood~.6#d8b47c', s=(.5, 1, 1), seg=14, rows=8) for s, q in ((-1, .018), (1, .0175))]
    with at(-.92, -.25, 0):
        [tube([(.2*math.cos(a), .2*math.sin(a), 0), (.05*math.cos(a+1.6), .05*math.sin(a+1.6), .2), (.17*math.cos(a+3), .17*math.sin(a+3), .4)], .014, rd, 9, 3) for a in np.arange(3)*TAU/3]
        with at(0, 0, .5, (-24, 0, 0)):
            lathe([(.13, -.08), (.15, -.05), (.155, 0), (.15, .05), (.13, .08)], m=w, seg=36, sm=2); [lathe([(0, s*.088), (.17, s*.086), (.182, s*.08), (.185, s*.07), (.17, s*.066)], m='leather~.6#efe2c4', seg=36) for s in sides()]; [cord([(.18*math.cos(a), .18*math.sin(a), .078), (.18*math.cos(a+.2), .18*math.sin(a+.2), -.078)], .0055, 'cloth~.2#c8281e', sm=0, seg=5) for a in np.arange(16)*TAU/16]; [cord([(.18*math.cos(a), .18*math.sin(a), -.078), (.18*math.cos(a+.19), .18*math.sin(a+.19), .078)], .0055, 'cloth~.2#c8281e', sm=0, seg=5) for a in np.arange(16)*TAU/16+.2]; tube([(.186*math.cos(a), .186*math.sin(a), 0) for a in np.arange(28)*TAU/28], .009, 'cloth~.2#e0a828', 7, 0, True)
    for s in sides():
        rod((s*.98, .42, 0), (s*.98, .42, 1.95), .02, bk, seg=12); lathe([(0, 0), (.13, 0), (.13, .02), (.03, .05), (0, .05)], (s*.98, .42, 0), bk, 22); tube([(s*.98, .42, 1.9), (s*.98, .3, 1.98), (s*.98, .2, 1.96)], .012, bk, 8)
        with at(s*.98, .2, 1.45):
            lathe([(.07, 0)]+[(.07+.075*math.sin(math.pi*(i+.5)/20)**.7+(.006 if i % 2 else -.003), .02+i*.0205) for i in range(20)]+[(.07, .43)], m='glow#e8482c*.7', seg=32); [lathe([(0, 0), (.075, 0), (.078, .01), (.075, .03), (0, .03)], (0, 0, z), bk, 28) for z in (-.01, .42)]; rod((0, 0, .45), (0, 0, .52), .004, bk); [tube([(.012*math.cos(a), .012*math.sin(a), -.01), (.018*math.cos(a), .018*math.sin(a), -.12)], .0035, 'cloth~.2#e0a828', 4, 0) for a in np.arange(9)*TAU/9]


# ---- mythical creatures
MY = RPG+' turn-based-jrpg soulslike'


@asset('creatures', 'dragon-red-adult', MY, 'fantasy wyrm fire wings boss')
def _():
    c, b, dk = '#a3231a', '#e0b070', '#4a1210'
    sp = [(0, -1.62, 2.72), (0, -1.38, 2.62), (0, -1.12, 2.22), (0, -.72, 1.72), (0, -.2, 1.55), (0, .45, 1.42), (0, 1.0, 1.22), (.1, 1.55, .85), (.45, 2.2, .45), (1.05, 2.55, .24), (1.7, 2.35, .2), (2.05, 1.95, .28)]
    q = spline(sp, 7); t = np.linspace(0, 1, len(q)); rad = np.interp(t, np.linspace(0, 1, len(sp)), [.15, .17, .21, .32, .44, .44, .35, .23, .16, .11, .07, .035])
    P = [L(q, rad, c, sm=1), E((0, -.42, 1.42), (.36, .42, .42), c, .15), E((0, .35, 1.28), (.36, .5, .32), c, .15)]
    F_ = []
    for s in sides():
        o = .16*s
        P += [E((s*.32, .72, 1.12), (.2, .34, .36), c, .12), L([(s*.38, .7, 1.05), (s*.55, .38+o, .72), (s*.55, .5+o, .5)], [.24, .16, .11], c, .1), L([(s*.55, .5+o, .5), (s*.56, .82+o, .34), (s*.56, .62+o, .1)], [.11, .085, .085], c, .05), E((s*.57, .5+o, .075), (.12, .2, .075), c, .05), E((s*.34, -.45, 1.42), (.17, .24, .28), c, .12), L([(s*.38, -.42, 1.3), (s*.54, -.2-o, .86), (s*.52, -.42-o, .46), (s*.52, -.5-o, .12)], [.17, .115, .08, .08], c, .08), E((s*.53, -.64-o, .07), (.11, .19, .07), c, .05)]; F_ += [(s*.57, .32+o, .08), (s*.53, -.82-o, .075)]
    def bl(V, N, T):
        # pale belly armour under neck and trunk, darker back
        k = np.clip((-N[:, 2]*.9-.3*N[:, 1]*(V[:, 1] < -.5)-.25)/.3, 0, 1)*(np.abs(V[:, 0]) < .3)*(V[:, 2] > .55)*(V[:, 1] < 1.5); return (T+(lin(b)-T)*k[:, None])*np.clip(.95+.2*ripple(V, 3, 2)-.35*np.clip(N[:, 2]-.5, 0, 1), .5, 1.15)[:, None]
    ar = lambda V, N: .012*np.clip((-N[:, 2]*.9-.3*N[:, 1]*(V[:, 1] < -.5)-.25)/.3, 0, 1)*(np.abs(V[:, 0]) < .3)*np.abs(np.sin((V[:, 1]*.8-V[:, 2]*.75*(V[:, 1] < -.6))*20))**.4+.008*ripple(V, 5, 3)
    sculpt(P, .1, 150, 'scale~.8#ffffff', relief=ar, paint=bl, tol=.2)
    [claws(p, (0, -1, 0), 4, .2, .034, 62) for p in F_]
    # crest of blades from skull to tail, spade tip
    for i in range(3, len(q)-3):
        d = q[min(i+1, len(q)-1)]-q[i-1]; d /= np.linalg.norm(d); n = np.array((0, 0, 1.))-d*d[2]; n /= np.linalg.norm(n); h = .24*math.sin(math.pi*min(1, .2+.8*(1-t[i])))+.04; w = np.cross(d, n); p = q[i]+n*rad[i]*.86; hull([p-d*h*.42, p+d*h*.42, p+w*h*.1, p-w*h*.1, p+n*h*.55+d*h*.38, p+n*h+d*h*.8], 'bone#3a1a16', soft=30)
    e = q[-1]; d = q[-1]-q[-3]; d /= np.linalg.norm(d); extr(spline([(-.02, -.035), (.12, -.14), (.42, 0), (.12, .14), (-.02, .035)], 4, True), .035, tuple(e), 'scale~.8'+dk, 'xy', b=.012, rot=(0, 0, math.degrees(math.atan2(d[1], d[0]))))
    # head: open jaws, brow horns, teeth, tongue, ember throat
    with at(0, -1.62, 2.76, (8, 0, 14)):
        H = [E((0, .0, .02), (.17, .22, .15), c), L([(0, -.12, .03), (0, -.38, .0), (0, -.62, -.02)], [.145, .115, .085], c, .07), E((0, -.66, .02), (.085, .06, .055), c, .04)]+mir(L([(.1, .02, .12), (.11, -.14, .13), (.06, -.3, .09)], [.045, .05, .02], c, .03), E((.13, .06, -.04), (.06, .13, .08), c, .04), E((.045, -.68, .05), (.03, .035, .025), c, .02), cut(E((.05, -.715, .048), (.012, .022, .011)), .006), cut(E((.13, -.155, .065), (.045, .06, .036)), .015))+[cut(B((0, -.5, -.115), (.4, .75, .13), .03, None, .02), .02)]
        sculpt(H, .05, 100, 'scale~.35#ffffff', paint=lambda V, N, T: T*np.clip(1-.4*np.clip(N[:, 2], 0, 1)+.1*ripple(V, 12, 3), .5, 1.1)[:, None])
        with node('jaw', 0, .06, -.07, (-20, 0, 0)):
            sculpt([L([(.12, .04, -.02), (.105, -.22, -.055), (.05, -.6, -.04), (0, -.68, -.035), (-.05, -.6, -.04), (-.105, -.22, -.055), (-.12, .04, -.02)], [.05, .048, .038, .04, .038, .048, .05], c), E((0, -.25, -.075), (.1, .34, .03), b, .03)]+mir(L([(.12, .0, -.05), (.15, .12, -.1)], [.03, .008], c, .02)), .03, 72, 'scale~.35#ffffff'); [lathe([(0, 0), (.0145, 0), (.009, .035), (0, .062)], (s*np.interp(y, [-.62, -.2], [.045, .098]), y, -.02), 'bone', 8, (0, s*8, 0)) for s in sides() for y in np.linspace(-.62, -.16, 7)]
            tube([(0, .02, .0), (0, -.25, .0), (0, -.5, .03), (0, -.62, .09)], [.045, .042, .026, .006], 'gloss#c84050', 10, 5, flat=.45)
        [lathe([(0, 0), (.016*(1.5 if i in (0, 5) else 1), 0), (.01, .04), (0, .07*(1.6 if i in (0, 5) else 1))], (s*np.interp(y, [-.68, -.2], [.05, .108]), y, -.052), 'bone', 9, (180, 0, 0)) for s in sides() for i, y in enumerate(np.linspace(-.67, -.18, 9))]; ball(.075, (0, -.12, -.06), 'glow#ff7a20*1.6', s=(1, 1.4, .5), seg=14, rows=8)
        for s in sides():
            ball(.04, (s*.118, -.15, .066), 'glow#ffc020*.9', s=(.75, 1.1, 1), seg=20, rows=12); ball(.02, (s*.143, -.158, .068), 'black', s=(.45, .38, 1.5), seg=12, rows=8)
            for (x, y, z), (x1, y1, z1), (x2, y2, z2), r in (((.09, .1, .12), (.17, .34, .22), (.2, .66, .16), .048), ((.13, .12, .04), (.24, .28, .04), (.3, .46, -.02), .034), ((.13, .1, -.06), (.22, .2, -.12), (.26, .32, -.16), .024), ((.1, -.2, .125), (.13, -.12, .2), (.14, -.02, .24), .02)):
                w = spline([(s*x, y, z), (s*x1, y1, z1), (s*x2, y2, z2)], 7); tube(w, [r*(1-(i/len(w))**1.4)*(1+.07*math.sin(i*2.4))+.002 for i in range(len(w))], 'bone#2e211c', 12, 0)
            sheet(lambda u, v: (s*(.14+.17*u), .08+.22*u+.03*v, .02+.12*v-.16*u+.03*math.sin(v*14)*u), 6, 6, 'skin#8a2018', 0)
    for s in sides():
        batwing(s, (s*.3, -.25, 1.85), (s*1.02, .25, 2.75), (s*1.62, -.35, 3.5), ((s*3.2, .1, 3.1), (s*2.95, 1.0, 2.35), (s*2.2, 1.6, 1.9)), (s*.36, .75, 1.55), 'skin~3#ffffff', ('#8a1c16', '#e08040'), dk, .075, .3)


@asset('creatures', 'griffin-golden', MY, 'fantasy eagle lion wings')
def _():
    lion, wh, gd = '#c08a45', '#f2e8d4', ('#7a4a1e', '#d8a04a')
    P = [L([(0, .62, .92), (0, .3, .9), (0, -.1, .95), (0, -.4, 1.05)], [.2, .215, .235, .23], lion), E((0, .15, .8), (.17, .35, .13), '#dcb478', .07), L([(0, -.36, 1.12), (0, -.55, 1.35), (0, -.62, 1.55)], [.2, .145, .115], '#a8783c', .1), E((0, -.66, 1.62), (.105, .13, .11), wh, .05)]; F_ = []
    for s in sides():
        a, p, d = leg4(s, .13, .62, .9, .06, lion, None, True, swing=.1*s); P += [E((s*.12, .6, .86), (.11, .2, .2), lion, .07)]+a+[E((p[0], p[1]-.08, .05), (.06, .1, .048), lion, .04)]; F_.append((p[0], p[1]-.15, .045))
        y = -.4-.1*s; P += [L([(s*.15, -.36, .98), (s*.17, -.34, .72), (s*.17, y-.0, .42)], [.13, .09, .055], '#a8783c', .06), L([(s*.17, y, .42), (s*.17, y+.03, .2), (s*.17, y-.02, .06)], [.042, .034, .036], '#d8a030', .02)]
        for k, a_ in enumerate((-36, 0, 36, 180)):
            u = np.array((math.sin(math.radians(a_)), -math.cos(math.radians(a_)), 0)); o = np.array((s*.17, y-.02, .05)); P.append(L([tuple(o), tuple(o+u*.08+[0, 0, .012]), tuple(o+u*.15-[0, 0, .012])], [.032, .027, .022], '#d8a030', .012)); tube([o+u*.15+[0, 0, -.005], o+u*.2+[0, 0, .015], o+u*.245+[0, 0, -.035]], [.018, .013, .001], 'gloss#1f1a18', 9, 4)
    s_ = sculpt(P, .06, 132, 'fur#ffffff', relief=lambda V, N: .004*ripple(V, 12, 3), paint=lambda V, N, T: T*np.clip(.93+.14*ripple(V, 6, 5), .7, 1.1)[:, None])
    [claws(p, (0, -1, 0), 3, .07, .014, 50) for p in F_]
    # layered neck and breast plumage running into white head feathers
    fl = lambda P: np.stack([P[:, 0]*.8, .55+0*P[:, 0], -1.0+0*P[:, 0]], 1)
    hairs((s_[0], s_[1], s_[2], np.clip(s_[3]*1.25, 0, 1)), 620, .13, .062, fl, .1, 'leaf#ffffff', where=lambda P: (P[:, 1] < -.18) & (P[:, 2] > .78) & (P[:, 2] < 1.6), tips=1.5); hairs(s_, 300, .075, .03, lambda P: np.tile([0, 1, -.35], (len(P), 1)), .12, 'leaf#ffffff', where=lambda P: (P[:, 2] > 1.52) & (P[:, 1] > -.74), tips=1.1)
    # hooked beak, cere, amber eyes under a heavy brow, ear tufts
    for up_, r, m in ((1, (.062, .056, .04, .004), 'gloss#e0a028'), (-1, (.04, .034, .02, .004), 'gloss#c08020')):
        tube([(0, -.72, 1.62-.03*(up_ < 0)), (0, -.8, 1.625-.045*(up_ < 0)), (0, -.89, 1.59-.03*(up_ < 0)), (0, -.915 if up_ > 0 else -.87, 1.52 if up_ > 0 else 1.555)], list(r), m, 16, 5)
    eyes(.07, -.735, 1.655, .021, white='gloss#f0b020'); [tube([(s*.045, -.79, 1.675), (s*.08, -.75, 1.695), (s*.098, -.67, 1.69)], [.012, .02, .008], 'leaf#e8dcc4', 8, 4) for s in sides()]; [ball(.008, (s*.036, -.79, 1.645), 'black', s=(.5, 1.4, .7), seg=8, rows=5) for s in sides()]
    [[feather(.17-.03*k, .035, M=frame((s*(.05+.012*k), -.62+.03*k, 1.7), (s*.35, .8, .75-.2*k), (0, -1, .6)), c=('#a8783c', wh), seed=k+4*s, n=4) for k in range(3)] for s in sides()]
    for s in sides():
        q = spline([(s*.2, -.22, 1.2), (s*.45, -.08, 1.62), (s*.82, .02, 1.98), (s*1.2, .12, 2.12)], 5)
        wing_of(q, s, ((1.02, .17, (gd[0], '#e8c07a'), .0), (.66, .15, ('#8a5626', gd[1]), .022), (.4, .13, ('#a8702e', '#e8b860'), .042), (.22, .1, ('#b8803a', '#f0d090'), .058)), 13, 88, 14, back=.45, up=(0, -1, .1), bone='fur#a8783c', r=(.1, .035))
    tube([(0, .78, .95), (.05, 1.02, .85), (.1, 1.2, .95), (.06, 1.32, 1.2)], [.045, .035, .03, .026], 'fur'+lion, 11, 6); s2 = (np.array([(.06, 1.32, 1.2+.02*i) for i in range(4)]),); [tube([(.06, 1.32, 1.19), (.06+.05*math.cos(a), 1.33+.05*math.sin(a), 1.28), (.06+.03*math.cos(a), 1.35+.03*math.sin(a), 1.42+.03*math.sin(a*3))], [.02, .024, .002], 'hair#6a3f1c', 6, 3) for a in np.arange(9)*TAU/9]


@asset('creatures', 'phoenix-rising-fire', MY, 'fantasy bird flame rebirth')
def _():
    C_ = ('#a8180c', '#ff8a1e'); hot = 'glow#ffffff'
    P = [L([(0, .2, .98), (0, .05, 1.08), (0, -.08, 1.24), (0, -.1, 1.36)], [.07, .15, .145, .09], '#d8401a'), L([(0, -.1, 1.36), (0, -.04, 1.52), (0, -.1, 1.66)], [.085, .055, .055], '#f0701e', .05), E((0, -.13, 1.7), (.055, .07, .056), '#f8982a', .03)]+mir(L([(.06, .05, .98), (.075, .0, .86), (.07, .03, .76)], [.065, .045, .02], '#c83018', .04))
    s_ = sculpt(P, .04, 96, 'leaf#ffffff'); hairs(s_, 640, .1, .05, lambda P: np.stack([P[:, 0]*.6, .5+0*P[:, 0], -1+0*P[:, 0]], 1), .12, 'leaf#ffffff', tips=1.7, where=lambda P: P[:, 2] > .8)
    tube([(0, -.185, 1.705), (0, -.225, 1.7), (0, -.255, 1.675), (0, -.26, 1.645)], [.026, .021, .012, .001], 'gloss#f0c040', 13, 5); tube([(0, -.185, 1.685), (0, -.215, 1.672), (0, -.232, 1.66)], [.016, .011, .002], 'gloss#d89a28', 10, 3); eyes(.044, -.165, 1.718, .0105, white='glow#ffe060*1.2')
    [tube([(0, -.1+.02*k, 1.75), (.02*math.sin(k*2), -.02+.03*k, 1.86-.01*k), (.05*math.sin(k*2.1), .1+.045*k, 1.92-.035*k)], [.008, .006, .003], 'gold', 6, 5) for k in range(5)]; [feather(.09, .045, M=frame((.05*math.sin(k*2.1), .1+.045*k, 1.92-.035*k), (.2*math.sin(k*2.1), .9, .2), (0, 0, 1)), c=('#f0701e', '#ffd860'), m=hot, seed=k, n=4) for k in range(5)]
    for s in sides():
        q = spline([(s*.1, .0, 1.32), (s*.34, .06, 1.62), (s*.7, .04, 1.92), (s*1.05, -.02, 2.02)], 5)
        wing_of(q, s, ((1.0, .15, ('#8a100a', '#ff7a18'), .0), (.68, .13, ('#b8220e', '#ff9a28'), .02), (.42, .11, ('#d8401a', '#ffc040'), .036), (.24, .09, ('#f0701e', '#ffe070'), .05)), 14, 84, -12, back=.3, bone='leaf#d8401a', r=(.075, .02))
        # flame tongues licking off the wing tips
        for k in range(8):
            a = math.radians(70-k*11); p = np.array((s*(.45+.075*k), .02, 1.7+.04*k)); d = np.array((s*math.cos(a), .15, -math.sin(a))); e = p+d*(.62+.05*k); g = np.array((s*.4, .1, .85)); tube([e-d*.1, e+d*.06, e+d*.12+g*.12, e+d*.1+g*.3], [.012, .034, .018, .001], 'glow#ff8a20*1.1' if k % 2 else 'glow#ffc840*1.2', 7, 4, flat=.4)
        for i, y in ((0, 0),):
            f = np.array((s*.07, .03, .76)); tube([f, f+[0, .02, -.1], f+[0, -.01, -.2]], [.018, .014, .015], 'gloss#d8a030', 9, 4); [tube([f+[0, -.01, -.2], f+[.05*math.sin(a), -.01-.05*math.cos(a), -.205], f+[.09*math.sin(a), -.01-.09*math.cos(a), -.25]], [.012, .01, .001], 'gloss#d8a030', 7, 3) for a in (-.6, 0, .6, math.pi)]
    # five long tail plumes with ember eyes, sweeping into the fire
    for i in range(5):
        a = (i-2)*.34; q = spline([(0, .2, .98), (.2*math.sin(a), .5, .92), (.75*math.sin(a), .95, .62+.05*(i % 2)), (1.15*math.sin(a), 1.3, .42+.08*(i % 2)), (1.35*math.sin(a), 1.5, .62)], 7); tube(q, [.014, .009, .004], 'gold', 6, 0); n = len(q)
        for j in range(2, n):
            d = q[j]-q[j-1]; d /= np.linalg.norm(d); w = np.cross(d, (0, 0, 1)); w /= np.linalg.norm(w); u = np.cross(w, d); [feather((.16+.1*j/n), .05, M=frame(q[j-1]+d*.03*(s > 0), d*.85+w*s*.6+u*.08, u), c=('#c82a10', '#ffb030') if j < n*.7 else ('#f0701e', '#ffe070'), seed=i*30+j, n=4) for s in sides()]
        e = q[-1]; feather(.24, .15, M=frame(e-(q[-1]-q[-3])*.3, q[-1]-q[-3], (0, -.5, 1)), c=('#f0701e', '#ffd040'), m=hot, seed=i, n=6); ball(.036, tuple(e+(q[-1]-q[-3])*.55+[0, -.012, .012]), 'gem#30a0d8', s=(1, .5, 1), seg=14, rows=9)
    # charred nest with embers and rising flames
    g = np.random.default_rng(4)
    for i in range(70):
        a = g.uniform(0, TAU); r = g.uniform(.24, .44); z = .05+.2*(r-.24)/.2+g.uniform(-.03, .05); d = a+math.pi/2+g.normal(0, .35); l = g.uniform(.16, .3); p = np.array((r*math.cos(a), r*math.sin(a), max(.02, z))); v = np.array((math.cos(d), math.sin(d), g.normal(0, .18)))*l/2; tube([p-v, p+[0, 0, .015], p+v], [.011, .013, .006], 'bark~.3'+('#3a2a20', '#241a16', '#4a3626')[i % 3], 6, 2)
    lathe([(0, .07), (.2, .06), (.3, .02), (.32, 0), (0, 0)], m='soil#1c1614', seg=22); [blob(g.uniform(.02, .045), (.26*math.sqrt(k)*math.cos(i*2.4), .26*math.sqrt(k)*math.sin(i*2.4), .085), 'glow#ff5a18*1.6' if i % 3 else 'soil#2a201c', sub=1, n=.3) for i, k in enumerate(np.linspace(.02, 1, 24))]; [flame(g.uniform(.3, .6), .09, (.24*math.cos(a), .24*math.sin(a), .08)) for a in np.arange(7)*TAU/7]; [ball(g.uniform(.005, .012), (g.uniform(-.6, .6), g.uniform(-.3, .5), g.uniform(.5, 1.9)), 'glow#ffb040*2', seg=6, rows=4) for _ in range(34)]


@asset('creatures', 'centaur-archer', MY, 'fantasy horse human bow')
def _():
    sk, c, dk = '#c98f66', '#6a4028', '#2a1a14'
    P = [L([(0, .92, 1.0), (0, .6, .99), (0, .15, .97), (0, -.2, 1.02)], [.2, .235, .235, .215], c), E((0, .4, .84), (.17, .38, .12), c, .07), E((0, -.3, 1.08), (.17, .15, .2), c, .08)]; F_ = []
    for s in sides():
        P.append(E((s*.13, .88, .98), (.12, .2, .22), c, .07))
        for hind in (0, 1):
            a, p, d = leg4(s, .125, .88 if hind else -.2, .98 if hind else .96, .052, c, dk, hind, swing=(.09 if (s > 0) ^ hind else -.08), lift=.2 if s < 0 and not hind else 0); P += a; F_.append((p, d))
    s_ = sculpt(P, .06, 128, 'fur#ffffff', relief=lambda V, N: .003*ripple(V, 8, 3), paint=lambda V, N, T: T*np.clip(.95+.12*ripple(V, 5, 5), .75, 1.1)[:, None]); [hoof(p, d, .044, 'gloss#1d1714') for p, d in F_]
    hairs(s_, 130, .13, .03, lambda P: np.tile([0, .25, -1], (len(P), 1)), .1, 'hair#ffffff', where=lambda P: (P[:, 2] < .25)); [tube([(x*.3, 1.08, 1.05), (x, 1.24, .98), (x*1.6, 1.3+.03*math.sin(x*70), .7), (x*1.9, 1.24, .38+.08*math.sin(x*50))], [.024, .034, .026, .003], 'hair'+dk, 7, 5) for x in np.linspace(-.06, .06, 13)]
    # human half: drawn bow, bare chest, harness
    o = (0, -.36, 1.26); T_, hs = torso(o, (((-.47, -.42, 1.66), (-.16, -.62, 1.72)), ((.42, -.62, 1.66), (.52, -.92, 1.7))), 1.0, sk, bulk=1.12)
    sculpt([dict(q) for q in T_]+[E((0, -.33, 1.2), (.165, .125, .13), c, .06)], .03, 112, 'skin#ffffff', paint=lambda V, N, T: T*np.clip(.96+.08*ripple(V, 9, 3), .8, 1.05)[:, None])
    hc = (0, -.4, 1.945); head(hc, .235, sk, '#4a6a3a', '#2a1a10', (0, 0, 28), jaw=1.08); cap_hair(hc, .235, 'hair#3a2014', 'long', 54, .22, (0, 0, 28), puff=1.03)
    with at(*hc, rot=(0, 0, 28)):
        [tube([(.062*math.sin(a), .0-.08*math.cos(a), -.05), (.062*math.sin(a), -.012-.085*math.cos(a), -.095), (.05*math.sin(a), -.005-.08*math.cos(a), -.135-.02*math.cos(a))], [.009, .011, .001], 'hair#3a2014', 5, 2, flat=.6) for a in np.linspace(-1.25, 1.25, 17)]; tube([(.093*math.sin(a), .004-.115*math.cos(a), .052) for a in np.arange(24)*TAU/24], .0065, 'gold', 7, 0, True); [leaf(.06, .022, (.095*math.sin(a), .004-.117*math.cos(a), .052), 'gold', (0, -50, math.degrees(a)-90+30), t=.002, n=3) for a in np.linspace(-1.9, 1.9, 9)]
    tube([(-.17, -.33, 1.68), (-.08, -.47, 1.56), (.08, -.475, 1.4), (.17, -.38, 1.3), (.1, -.22, 1.3), (-.1, -.2, 1.5)], .021, 'leather~.5#4a2a18', 8, 5, True, flat=.28); torus(.03, .007, (.0, -.487, 1.48), 'brass', axis='y', seg=20, seg2=7)
    tube([(.19*math.sin(a), -.33-.155*math.cos(a), 1.27+.02*math.cos(a)) for a in np.arange(32)*TAU/32], .034, 'leather~.5#4a2a18', 9, 0, True, flat=.3); [extr(circ(.021, 16), .008, (.19*math.sin(a), -.33-.17*math.cos(a), 1.29), 'brass', b=.002, rot=(0, 0, math.degrees(a))) for a in (-1, -.5, 0, .5, 1)]
    for (w, d), s in zip(hs, (-1, 1)):
        S.stack.append(S.stack[-1] @ frame(w-d*.13, d, (0, 0, 1))); lathe([(.045, 0), (.05, .004), (.041, .11), (.036, .112)], m='leather~.5#5a3420', seg=22, axis='x'); [torus(.0475-.009*(x/.1), .0035, (x, 0, 0), 'brass', axis='x', seg=22, seg2=6) for x in (.012, .1)]; S.stack.pop()
    (wr, dr), (wl, dl) = hs; hand(wr, dr, (0, .35, .95), 1.05, sk, (55, 60, 30), -1); hand(wl, dl, (.95, -.3, .1), 1.05, sk, side=1, grip=True, spread=2)
    # recurve bow, string drawn to the cheek, nocked arrow, quiver on the flank
    g0 = wl+dl*.068-np.array((.95, -.3, .1))*.03; ad = g0-(wr+dr*.09); ad /= np.linalg.norm(ad); sd = np.cross(ad, (0, 0, 1)); sd /= np.linalg.norm(sd); nk = wr+dr*.095
    B0 = [g0+np.array((0, 0, z))-ad*y for z, y in ((-.62, .2), (-.6, .27), (-.42, .17), (-.2, .03), (-.08, .0), (.08, 0), (.2, .03), (.42, .17), (.6, .27), (.62, .2))]; tube(B0, [.008, .012, .017, .019, .017, .017, .019, .017, .012, .008], 'wood~.6#5a2c18', 11, 6, flat=.7); lathe([(.0205, -.07), (.023, -.06), (.022, .06), (.0205, .07)], tuple(g0), 'leather~.3#2a1a14', 16); [tube([B0[i]+[0, 0, .0], nk], .0018, 'cloth~.1#f0e8d0', 5, 0) for i in (1, -2)]
    tube([nk, g0+ad*.2], .0052, 'wood~.4#c8a060', 8, 0); tip = g0+ad*.2; S.stack.append(S.stack[-1] @ frame(tip, ad, (0, 0, 1))); hull([(0, .004, 0), (0, -.004, 0), (.012, .02, 0), (.012, -.02, 0), (.07, 0, 0), (.02, 0, .005), (.02, 0, -.005)], 'steel', soft=10); S.stack.pop(); [feather(.1, .03, M=frame(nk+ad*.03, ad*1+u*.12, np.cross(ad, u)), c=('#a82018', '#e8e0d0'), seed=i, n=4) for i, u in enumerate((np.array((0, 0, 1.)), sd*.87-np.array((0, 0, .5)), -sd*.87-np.array((0, 0, .5))))]
    with at(.12, -.13, 1.36, (-24, 14, 0)):
        lathe([(0, 0), (.045, 0), (.05, .02), (.06, .42), (.066, .43), (.066, .46), (.056, .46), (.05, .05)], m='leather~.5#5a3420', seg=24); [torus(r, .005, (0, 0, z), 'brass', seg=24, seg2=6) for r, z in ((.052, .04), (.0625, .4))]
        for i in range(6):
            x, y = .034*math.cos(i*TAU/6), .034*math.sin(i*TAU/6); rod((x*.6, y*.6, .1), (x, y, .62), .0045, 'wood~.4#c8a060', seg=6); [feather(.1, .026, M=frame((x, y, .53), (.12*math.cos(q), .12*math.sin(q), 1), (-math.sin(q), math.cos(q), 0)), c=('#a82018', '#e8e0d0'), seed=i, n=3) for q in (0, 2.1, 4.2)]


@asset('creatures', 'minotaur-axe', MY, 'fantasy bull labyrinth boss')
def _():
    sk, c, dk = '#9a6a4a', '#4a2c1c', '#241612'
    o = (0, .02, 1.12); T_, hs = torso(o, (((-.52, .0, 1.5), (-.4, -.36, 1.42)), ((.5, .04, 1.42), (.38, -.36, 1.2))), 1.22, sk, bulk=1.42)
    P = [dict(q) for q in T_]+[E((0, .08, 1.68), (.3, .16, .17), c, .08), E((0, .03, 1.1), (.23, .16, .13), c, .05)]; F_ = []
    for s in sides():
        y = -.12*s; hip, kn, hk, ft = (s*.15, .03, 1.06), (s*.21, -.14+y, .66), (s*.22, .16+y, .38), (s*.23, .02+y, .13); P += [L([hip, (s*.19, -.08+y*.6, .86), kn], [.16, .15, .105], c, .06), L([kn, (s*.22, .04+y, .52), hk], [.1, .095, .066], c, .04), L([hk, ft], [.062, .06], dk, .03)]; F_.append((np.array(ft), np.array((0, -.35, -1))))
    s_ = sculpt(P, .04, 132, 'skin~2#ffffff', relief=lambda V, N: .004*ripple(V, 11, 3)*(V[:, 2] < 1.15), paint=lambda V, N, T: T*np.clip(.95+.14*ripple(V, 7, 3), .7, 1.1)[:, None])
    [hoof(p, d, .07, 'gloss#1d1512', cloven=True) for p, d in F_]; dn = lambda P: np.stack([P[:, 0]*.2, .15+0*P[:, 0], -1+0*P[:, 0]], 1)
    hairs(s_, 760, .1, .042, dn, .16, where=lambda P: P[:, 2] < 1.16); hairs((s_[0], s_[1], s_[2], np.clip(s_[3]*1.0, 0, 1)), 420, .15, .05, dn, .22, where=lambda P: (P[:, 2] > 1.52) & (P[:, 1] > .05)); hairs(s_, 100, .1, .035, dn, .2, 'fur'+c, where=lambda P: (P[:, 2] < .2))
    # bull head: broad brow, wet muzzle, ring, forward horns with bands
    with at(0, -.2, 1.86, (12, 0, -10)):
        sculpt([E((0, .03, .04), (.14, .15, .13), c), L([(0, -.06, .02), (0, -.2, -.05), (0, -.29, -.09)], [.125, .095, .085], c, .06), E((0, -.32, -.095), (.085, .055, .062), '#6a4a42', .03), L([(0, -.02, -.1), (0, -.17, -.14), (0, -.27, -.155)], [.075, .055, .042], c, .04), C((0, .08, -.02), (0, .2, -.2), .14, .2, c, .06)]+mir(E((.085, -.07, .095), (.05, .045, .028), c, .02), cut(E((.04, -.367, -.085), (.017, .02, .013), rot=(0, 25, 0)), .006), cut(E((.1, -.115, .05), (.03, .035, .022)), .01), C((.12, .02, .11), (.2, .0, .13), .05, .045, dk, .02))+[cut(C((-.05, -.345, -.135), (.05, -.345, -.135), .007, .007), .006)], .04, 92, 'fur~.6#ffffff')
        eyes(.098, -.115, .055, .02, white='glow#e8a020*.6'); torus(.04, .0065, (0, -.375, -.135), 'gold', axis='y', seg=24, seg2=8)
        for s in sides():
            q = spline([(s*.18, .0, .125), (s*.31, -.02, .12), (s*.4, -.1, .2), (s*.4, -.18, .34)], 7); tube(q, [.05*(1-(i/len(q))**1.5)*(1+.05*math.sin(i*2.6))+.002 for i in range(len(q))], 'bone#cdb994', 15, 0); [torus(.047, .009, tuple(q[i]), 'brass', rot=(0, 85, 0), seg=18, seg2=7) for i in (3, 5)]; sheet(lambda u, v: (s*(.13+.17*u), .05-.03*math.sin(math.pi*v), .05-.05*u+(v-.5)*.1*math.sin(math.pi*(.15+.85*(1-u))**.8)), 7, 6, 'fur~.6'+c, .012); torus(.018, .004, (s*.26, .02, .0), 'gold', axis='y', seg=14, seg2=6)
        [tube([(x, .0-.02*abs(x)*5, .15), (x*1.1, -.07, .165-abs(x)*.2), (x*1.05+.01*math.sin(x*90), -.13, .09)], [.016, .017, .002], 'hair'+dk, 6, 3) for x in np.linspace(-.08, .08, 9)]
    # studded war belt, pteruges, harness, bracers
    tube([(.235*math.sin(a), .03-.185*math.cos(a), 1.16) for a in np.arange(36)*TAU/36], .05, 'leather~.6#3a2214', 9, 0, True, flat=.3); extr(circ(.075, 32), .02, (0, -.165, 1.16), 'brass', b=.005); extr(circ(.05, 26), .012, (0, -.18, 1.16), 'iron', b=.004)
    for i in range(13):
        a = -1.9+i*.3167; r = .245; sheet(lambda u, v: ((r+.05*v)*math.sin(a+(u-.5)*.27), .03-(.195+.05*v)*math.cos(a+(u-.5)*.27), 1.13-.3*v), 2, 3, 'leather~.6#5a3420', .012); [ball(.011, ((r+.012+.05*v)*math.sin(a), .03-(.207+.05*v)*math.cos(a), 1.13-.3*v), 'brass', seg=8, rows=5) for v in (.3, .6, .88)]
    [tube([(s*.25, .02, 1.72), (s*.16, -.2, 1.6), (0, -.235, 1.46)], .026, 'leather~.6#3a2214', 8, 5, flat=.26) for s in sides()]; tube([(0, -.235, 1.46), (0, -.2, 1.2)], .026, 'leather~.6#3a2214', 8, 2, flat=.26); extr(circ(.055, 28), .016, (0, -.25, 1.46), 'brass', b=.004)
    for (w, d), s in zip(hs, (-1, 1)):
        S.stack.append(S.stack[-1] @ frame(w-d*.2, d, (0, 0, 1))); lathe([(.082, 0), (.088, .006), (.068, .16), (.06, .165)], m='leather~.6#3a2214', seg=24, axis='x'); [torus(.0835-.0175*x/.15, .007, (x, 0, 0), 'iron', axis='x', seg=24, seg2=7) for x in (.015, .08, .15)]; S.stack.pop()
    # double-bitted great axe held across the body
    (wr, dr), (wl, dl) = hs; a_ = np.array((-.32, -.55, 1.45)); b_ = np.array((.3, -.55, 1.18)); ax = (a_-b_)/np.linalg.norm(a_-b_); mid = (a_+b_)/2
    for w, d, s in ((wr, dr, -1), (wl, dl, 1)):
        k = mid+ax*((w-mid) @ ax); D_ = k-w; D_ /= np.linalg.norm(D_); n = np.cross(D_, ax)*(1 if s > 0 else -1); hand(k-D_*.105, D_, np.array((0, 0, 1.)) if n[2] >= 0 or True else n, 1.5, sk, side=s, grip=True, spread=2)
    k = mid+np.array((0, 0, -.045)); S.stack.append(S.stack[-1] @ frame(k, ax, (0, -1, .1))); lathe([(0, -.72), (.03, -.71), (.034, -.68), (.021, -.66), (.021, .62), (0, .62)], m='wood~.6#4a2c1a', seg=16, axis='x'); [torus(.0225, .006, (x, 0, 0), 'leather~.6#2a1a12', axis='x', seg=14, seg2=6) for x in np.linspace(-.6, -.4, 9)]; ball(.034, (-.73, 0, 0), 'iron', seg=14, rows=9); lathe([(.024, .42), (.036, .43), (.036, .66), (.02, .68), (.0, .78)], m='iron', seg=18, axis='x')
    for s in sides():
        o_ = [(.46, 0), (.47, .06), (.4, .16), (.3, .25)]+[(.545+.25*math.cos(t)*1.0, .1+.24*math.sin(t)) for t in np.linspace(2.6, .5, 12)]+[(.7, .16), (.62, .06), (.63, 0)]; o_ = np.array([(x, s*y) for x, y in o_]); ar = np.sum(o_[:, 0]*np.roll(o_[:, 1], -1)-np.roll(o_[:, 0], -1)*o_[:, 1]); extr(o_ if ar > 0 else o_[::-1], .02, (0, 0, -.01), 'steel', 'xy', b=.009)
    S.stack.pop()


@asset('creatures', 'mermaid-on-rock', MY+' open-world-adventure', 'fantasy sea ocean')
def _():
    rock(1.1, .9, .6, m='stone#6a7078', cuts=20); [blob(.09, (.45*math.cos(a), .4*math.sin(a), .15), 'leaf#3f7a5a', (1.2, 1, .4), n=.2, sub=1) for a in (0, 1, 2.4, 3.6, 5)]
    sk, t = '#e8b490', '#2a9a8a'
    sdf([((0, .0, .72), (0, .02, .95), .115, .085, sk), ((0, .02, .95), (0, .02, 1.12), .09, .115, sk), ((0, .02, 1.2), (0, .01, 1.28), .06, .042, sk), ((0, 0, 1.38), None, (.078, .088, .1), 0, sk), ((-.12, .02, 1.16), (-.24, .12, .92), .042, .033, sk), ((-.24, .12, .92), (-.26, .1, .66), .032, .026, sk), ((.12, .02, 1.16), (.27, -.05, 1.0), .042, .033, sk), ((.27, -.05, 1.0), (.2, -.12, 1.22), .031, .025, sk)], .035, 70, 'skin#ffffff')
    q = spline([(0, .02, .74), (.0, -.2, .62), (.08, -.48, .5), (.14, -.62, .25), (.3, -.75, .08), (.5, -.8, .15)], 6)
    tube(q, list(np.interp(np.linspace(0, 1, len(q)), [0, .15, .4, .8, 1], [.12, .15, .125, .06, .035])), 'scale'+t, 16, 0); torus(.118, .016, (0, .01, .76), 'gloss#3ac0a8', rot=(20, 0, 0), seg=24, seg2=6)
    e = q[-1]
    [leaf(.38, .22, tuple(e), 'leaf#3ac0a8', (0, -28, a), droop=.3, n=7, t=.008) for a in (-38, 25)]
    eyes(.031, -.082, 1.395, .011, 'gem#2a8ab0', 'white'); ball(.013, (0, -.092, 1.365), 'skin'+sk); rod((-.018, -.083, 1.335), (.018, -.083, 1.335), .006, 'skin#d05a5a')
    h = 'fur#c83a20'
    ball(.093, (0, .022, 1.42), h, s=(.96, 1.0, 1.0), rot=(-24, 0, 0), lo=0); [tube([(s*.05, .05, 1.44), (s*.1, .08, 1.25), (s*(.1+.03*i), .1-.02*i, 1.05), (s*(.09+.04*i), .08-.05*i, .82)], [.04, .05, .042, .006], h, 9, 5) for s in sides() for i in range(2)]; tube([(0, .06, 1.42), (0, .13, 1.2), (0, .13, .85)], [.07, .075, .01], h, 10)
    [ball(.045, (s*.048, -.075, 1.1), 'gloss#b05ad0', s=(1, .75, 1), seg=14, rows=9) for s in sides()]; extr(star(5, .032, .014), .012, (.06, -.05, 1.485), 'gloss#f0c040')


@asset('creatures', 'kraken-tentacles-ship', MY+' naval-combat', 'sea monster boss octopus')
def _():
    extr(circ(3.2, 40), .1, (0, 0, -.1), 'liquid#2f6a88', 'xy', b=0); [torus(r, .04, (0, 0, 0), 'snow', seg=44, seg2=6) for r in (1.35,)]
    c = '#8a2a4a'
    sdf([((0, .1, .3), None, (.85, .8, .55), 0, c), ((0, .3, .8), None, (.72, .75, .85), 0, c)], .3, 50, 'skin#ffffff'); [ball(.16, (s*.5, -.42, .5), 'gem#f0c020', s=(.8, .6, 1), seg=18, rows=12) for s in sides()]; [ball(.075, (s*.54, -.52, .5), 'black', s=(1.2, .5, .5), seg=12, rows=8) for s in sides()]
    for i in range(8):
        a = i*TAU/8+.4
        d = np.array([math.cos(a), math.sin(a), 0]); n = np.array([-d[1], d[0], 0])*(1 if i % 2 else -1)
        h = rand(1.3, 2.4)
        q = np.array(spline([d*.6+[0, 0, .05], d*1.4+[0, 0, .25], d*2.0+n*.1+[0, 0, h*.55], d*1.9+n*.35+[0, 0, h], d*1.55+n*.55+[0, 0, h*1.1], d*1.4+n*.35+[0, 0, h*.92]], 6))
        r = np.linspace(.27, .03, len(q)); tube(q, list(r), 'skin'+c, 11, 0)
        T = np.gradient(q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
        for j in range(5, len(q)-3, 2):
            u = -d+T[j]*(d@T[j]); u /= np.linalg.norm(u); w = np.cross(T[j], u)
            [ball(r[j]*.27, tuple(q[j]+(u*.86+w*s*.45)*r[j]), 'skin#e8a0a8', s=(1, 1, 1), seg=7, rows=5) for s in sides()]


@asset('creatures', 'pegasus-white', MY+' open-world-adventure', 'fantasy winged horse')
def _():
    w = '#f4f2ee'
    P = [((0, .5, 1.15), (0, -.4, 1.15), .25, .27, w), ((0, -.5, 1.3), (0, -.85, 1.75), .2, .12, w), ((0, -.88, 1.8), (0, -1.0, 1.75), .125, .11, w), ((0, -1.0, 1.75), (0, -1.28, 1.52), .1, .07, w)]
    for s in sides():
        P += [((s*.15, .55, 1.05), (s*.17, .5, .62), .17, .085, w), ((s*.17, .5, .62), (s*.17, .64, .14), .065, .045, w), ((s*.15, -.42, 1.0), (s*.16, -.48 if s > 0 else -.75, .62 if s > 0 else .75), .125, .07, w), ((s*.16, -.48 if s > 0 else -.75, .62 if s > 0 else .75), (s*.16, -.46 if s > 0 else -.62, .14 if s > 0 else .38), .06, .043, w)]
        P += [((s*.17, .64, .12), (s*.17, .6, .035), .05, .062, '#c8b088'), ((s*.16, -.46 if s > 0 else -.6, .12 if s > 0 else .36), (s*.16, -.5 if s > 0 else -.6, .035 if s > 0 else .28), .05, .06, '#c8b088')]
    V = sdf(P, .055, 80, 'fur#ffffff'); eyes(flank(V, -1.02, 1.82), -1.02, 1.82, .02); [leaf(.13, .06, (s*.07, -.86, 1.88), 'leaf'+w, (0, -75, 90), t=.014) for s in sides()]; [ball(.012, (s*.045, -1.34, 1.52), 'skin#a89a98', seg=8, rows=5) for s in sides()]
    for i in range(9):
        t = i/8
        p = np.array([0, -.92+.5*t, 1.92-.42*t]); tube([tuple(p), tuple(p+[.05, .1, 0]), tuple(p+[.13, .16, -.2]), tuple(p+[.15, .13, -.36])], [.035, .045, .035, .004], 'fur#e4d8b8', 7, 4)
    [tube([(.02*i, .72, 1.25), (.03*i, .95, 1.2), (.05*i, 1.05, .8), (.06*i, 1.0, .42)], [.035, .055, .05, .005], 'fur#e4d8b8', 8) for i in (-1, 0, 1)]
    for s in sides():
        with node('wing_l' if s > 0 else 'wing_r', s*.2, -.2, 1.35):
            q = spline([(0, 0, 0), (s*.35, .1, .55), (s*.85, .25, .85), (s*1.35, .45, .9)], 5); tube(q, list(np.linspace(.08, .025, len(q))), 'fur'+w, 9, 0)
            for row, (L, W_, m) in enumerate(((1.05, .15, '#e8e8f0'), (.65, .13, '#f4f4f8'), (.36, .11, '#fcfcfc'))):
                for i in range(14):
                    t = i/13
                    leaf(L*(.55+.5*t), W_, tuple(np.array(q[int(round(t*(len(q)-1)))])+[0, -.027*row-.008, .031*row]), 'leaf'+m, (0, 70-62*t, 90-s*(8+70*t)), droop=.15, fold=.1, t=.004)


@asset('creatures', 'gargoyle-perched', MY+' stealth-action', 'stone gothic statue wings')
def _():
    m = 'stone#7a7c82'
    box(.8, .8, .18, m='stone#8a8a88', b=.03); box(.62, .62, .5, (0, 0, .18), 'stone#8a8a88', b=.03); box(.8, .8, .14, (0, 0, .68), 'stone#8a8a88', b=.03)
    c = '#ffffff'
    P = [((0, .12, 1.0), (0, -.06, 1.3), .17, .17, c), ((0, -.1, 1.38), (0, -.2, 1.48), .11, .1, c), ((0, -.22, 1.5), None, (.12, .13, .115), 0, c), ((0, -.32, 1.45), None, (.07, .07, .05), 0, c), ((0, .2, .9), (.25, .3, .86), .05, .03, c), ((.25, .3, .86), (.36, .05, .86), .03, .02, c)]
    for s in sides():
        P += [((s*.13, .1, .97), (s*.26, -.13, 1.1), .11, .075, c), ((s*.26, -.13, 1.1), (s*.2, -.02, .87), .065, .05, c), ((s*.2, -.02, .86), (s*.21, -.17, .85), .045, .05, c), ((s*.17, -.06, 1.3), (s*.25, -.2, 1.12), .07, .05, c), ((s*.25, -.2, 1.12), (s*.1, -.28, .88), .045, .04, c), ((s*.05, -.3, 1.56), (s*.09, -.28, 1.57), .03, .03, c)]
    sdf(P, .045, 58, m); [ball(.018, (s*.05, -.335, 1.525), 'glow#ff6a2a*1.5', seg=9, rows=6) for s in sides()]
    for s in sides():
        tube([(s*.06, -.18, 1.59), (s*.12, -.12, 1.7), (s*.1, -.2, 1.8)], [.035, .025, .004], m, 8); extr([(0, 0), (.16, .06), (.05, .07)][::1] if s > 0 else [(0, 0), (-.05, .07), (-.16, .06)], .02, (s*.1, -.17, 1.5), m); [rod((s*.035*k, -.375, 1.43), (s*.035*k, -.38, 1.47), .008, m, .001, 5) for k in (1,)]; [rod((s*.21+(i-1)*.035, -.2, .85), (s*.21+(i-1)*.045, -.27, .83), .014, m, .002, 6) for i in range(3)]
        w = np.array((s*.45, .3, 1.95)); B = np.array((s*.12, .12, 1.25)); T = [np.array(p)*[s, 1, 1] for p in ((.95, .45, 1.55), (.85, .4, 1.15), (.6, .35, .95), (.25, .25, .98))]
        tube([tuple(B), tuple((B+w)/2+[s*.05, .06, 0]), tuple(w)], [.045, .035, .028], m, 7); rod(tuple(w), tuple(w+[0, -.04, .1]), .018, m, .002, 6)
        [tube([tuple(w), tuple((w+p)/2+[s*.03, .05, .03]), tuple(p)], [.022, .018, .006], m, 6, 4) for p in T[:3]]
        for p, q in zip(T, T[1:]):
            L = q is T[3]
            sheet(lambda u, v, p=p, q=q, L=L: tuple(((w*(1-u)+B*u) if L else w)*(1-v)+(p*(1-u)+q*u)*v+np.array([s*.03, .05, .03])*4*v*(1-v)*(1-u*L)-((p+q)/2-w)*.16*4*u*(1-u)*v**3), 6, 6, m, .012)


@asset('creatures', 'yeti-snow-beast', MY+' survival-crafting', 'abominable snowman mountain')
def _():
    c, f = '#e8eef4', '#7a94b0'
    P = [((0, 0, .9), (0, -.05, 1.45), .4, .46, c), ((0, -.2, 1.95), None, (.25, .25, .27), 0, c), ((0, -.4, 1.9), None, (.19, .12, .2), 0, f)]
    for s in sides():
        P += [((s*.42, 0, 1.5), (s*.72, -.1, 1.0), .2, .16, c), ((s*.72, -.1, 1.0), (s*.68, -.32, .55), .15, .13, c), ((s*.68, -.34, .5), (s*.66, -.4, .4), .11, .1, f), ((s*.2, 0, .75), (s*.26, -.02, .3), .23, .18, c), ((s*.26, -.02, .14), (s*.28, -.22, .1), .14, .11, f)]
    sdf(P, .09, 78, 'fur#ffffff'); eyes(.08, -.525, 1.97, .025, 'gem#3ab0f0', 'white'); [rod((s*.13, -.5, 2.05), (s*.03, -.53, 2.01), .024, 'fur#e8eef4') for s in sides()]; ball(.045, (0, -.55, 1.9), 'skin#4a5a70', s=(1.3, .6, .8)); tube([(-.1, -.51, 1.8), (0, -.54, 1.78), (.1, -.51, 1.8)], .02, 'skin#3a4a5a', 7); [rod((s*.055, -.54, 1.785), (s*.055, -.555, 1.86), .017, 'bone#f8f4e8', .001, 7) for s in sides()]
    for s in sides():
        tube([(s*.17, -.18, 2.13), (s*.32, -.18, 2.22), (s*.36, -.25, 2.38)], [.05, .035, .004], 'bone#5a5a64', 9); [rod((s*.66+(i-1)*.06, -.43, .37), (s*.66+(i-1)*.07, -.48, .24), .022, 'bone#3a3f4a', .003, 7) for i in range(3)]; [rod((s*.28+(i-1)*.075, -.32, .08), (s*.28+(i-1)*.08, -.42, .03), .025, 'bone#3a3f4a', .003, 7) for i in range(3)]
    for i in range(110):
        a, z = i*2.4, .75+.95*(i/110)
        R = np.interp(z, [.7, .9, 1.45, 1.7], [.36, .41, .47, .36])
        d = np.array([math.cos(a), math.sin(a), 0])
        rod(tuple(d*R*.93+[0, -.03, z]), tuple(d*(R+.055)+[0, -.03, z-.16]), .035, 'fur#f4f8fc', .002, 5)


# ---- planets, aliens
SP = 'space-exploration space-trading-sim space-dogfighting'


@asset('scifi', 'planet-ringed-gas-giant', SP, 'saturn solar system')
def _():
    with at(0, 0, 1.0, (18, 14, 0)):
        B = ('#d8b888', '#c89a68', '#e8d0a0', '#b8845a', '#e0c090', '#c8a878', '#d8b888', '#a87850', '#e8d8b0', '#c89a68')
        for i in range(10):
            a, b = -90+18*i, -72+18*i
            ball(.62, m='gloss'+B[i], seg=48, rows=6, lo=a, hi=b)
        for r0, r1, c in ((.8, .95, '#c8b090'), (.97, 1.12, '#e8d8b8'), (1.16, 1.28, '#a89070'), (1.3, 1.34, '#d8c8a8')):
            lathe([(r0, -.004), (r1, -.004), (r1, .004), (r0, .004), (r0, -.004)], m='paint'+c, seg=72)


@asset('scifi', 'planet-earthlike-clouds', SP+' god-game grand-strategy', 'world ocean continents')
def _():
    R = .6
    n, m = 96, 48
    f = None
    V = []
    for j in range(m+1):
        e = -math.pi/2+math.pi*j/m
        for i in range(n):
            a = i*TAU/n
            V.append((math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e)))
    V = np.array(V)
    h = waves(V, 1.7, 11, 9)
    h = (h-np.quantile(h, .62))/np.ptp(h)
    q = lambda j, i: j*n+i % n
    P = V*(R*(1+.05*np.clip(h, 0, .3)))[:, None]
    F = {'ocean': [], 'land': [], 'hill': [], 'ice': []}
    for j in range(m):
        for i in range(n):
            k = [q(j, i), q(j, i+1), q(j+1, i+1), q(j+1, i)]
            t = [[k[0], k[1], k[2]], [k[0], k[2], k[3]]]
            if j == 0:
                t = [t[1]]
            if j == m-1:
                t = [t[0]]
            for w in t:
                g = h[w].mean()
                lat = abs(V[w][:, 2].mean())
                F['ice' if lat > .93 else 'ocean' if g < 0 else 'hill' if g > .16 else 'land'].append(w)
    for k, c in (('ocean', 'gloss#1f5a9a'), ('land', 'leaf#5a8f45'), ('hill', 'stone#a08a5a'), ('ice', 'snow')):
        if F[k]:
            w = np.array(F[k]); u, inv = np.unique(w, return_inverse=True)
            emit(P[u]+[0, 0, .7], inv.reshape(-1, 3).tolist(), c, soft=70)
    for k in range(16):
        a, e = k*2.4, rand(-.9, .9)
        d = np.array([math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e)])
        u = np.array([-math.sin(a), math.cos(a), 0])
        w = np.cross(d, u)
        L = rand(.12, .3)
        c = [(d+u*t*L+w*.05*math.sin(t*4+k)) for t in np.linspace(-1, 1, 7)]
        tube([tuple(p/np.linalg.norm(p)*R*1.045+[0, 0, .7]) for p in c], [.004, .03, .045, .04, .05, .03, .004], 'snow', 8, 3, flat=1)


@asset('scifi', 'moon-cratered', SP, 'planet lunar satellite')
def _():
    n, m = 110, 56
    V = np.array([(math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e)) for e in np.linspace(-math.pi/2, math.pi/2, m+1) for a in np.arange(n)*TAU/n])
    r = np.ones(len(V))
    for k in range(60):
        z = S.rng.uniform(-1, 1)
        a = S.rng.uniform(0, TAU)
        c = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
        s = S.rng.uniform(.06, .26) if k > 5 else S.rng.uniform(.25, .4)
        d = np.arccos(np.clip(V@c, -1, 1))/s
        r += s*.42*np.where(d < 1, (d*d-1)*.9+.25, .25*np.exp(-((d-1)/.28)**2))*(d < 2.2)
    F = [t for j in range(m) for i in range(n) for t in ([] if j == 0 else [[j*n+i, j*n+(i+1) % n, (j+1)*n+(i+1) % n]])+([] if j == m-1 else [[j*n+i, (j+1)*n+(i+1) % n, (j+1)*n+i]])]
    emit(V*r[:, None]*.6+[0, 0, .68], F, 'plaster#a8a6a0', soft=60)


@asset('scifi', 'sun-star-flaring', SP+' god-game', 'solar system star')
def _():
    ball(.55, (0, 0, .9), 'glow#ffb020*1.8', seg=44, rows=28)
    for i in range(26):
        z = 1-2*(i+.5)/26
        a = i*2.4
        d = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z]); u = np.cross(d, (0, .3, 1)); u /= np.linalg.norm(u)
        if i % 3:
            c = np.array([0, 0, .9])
            blob(rand(.07, .14), tuple(c+d*.52), 'glow'+pick('#ff7a10*1.6', '#ffe060*1.9'), n=.25, sub=2)
        else:
            c = np.array([0, 0, .9]); L = rand(.12, .28); w = rand(.12, .24)
            tube([tuple(c+(d-u*w)/np.linalg.norm(d-u*w)*.53), tuple(c+d*(.55+L)-u*w*.4), tuple(c+d*(.55+L)+u*w*.4), tuple(c+(d+u*w)/np.linalg.norm(d+u*w)*.53)], [.03, .02, .02, .03], 'glow#ff7a10*1.7', 8, 5)


@asset('characters', 'alien-grey-visitor', SP+' stealth-action', 'extraterrestrial creature')
def _():
    c = '#9aa8a0'
    P = [((0, 0, .62), (0, 0, .9), .09, .1, c), ((0, 0, .95), (0, 0, 1.05), .045, .035, c), ((0, .02, 1.27), None, (.17, .19, .16), 0, c), ((0, -.05, 1.13), None, (.08, .09, .08), 0, c)]
    for s in sides():
        P += [((s*.1, 0, .9), (s*.19, .02, .66), .036, .026, c), ((s*.19, .02, .66), (s*.21, -.12, .46), .025, .02, c), ((s*.05, 0, .58), (s*.075, -.02, .32), .055, .036, c), ((s*.075, -.02, .32), (s*.08, .02, .06), .034, .025, c), ((s*.08, .02, .04), (s*.09, -.08, .025), .03, .024, c)]
        P += [((s*.21, -.12, .46), (s*(.21+.03*(i-1)), -.17, .34), .012, .009, c) for i in range(3)]
    sdf(P, .035, 80, 'skin#ffffff'); [ball(.075, (s*.078, -.13, 1.235), 'gloss#0c0e12', s=(.72, .4, 1.05), rot=(0, s*-28, s*20), seg=20, rows=13) for s in sides()]; rod((-.025, -.142, 1.1), (.025, -.142, 1.1), .004, 'skin#5a6a60'); [ball(.005, (s*.012, -.148, 1.145), 'skin#5a6a60', seg=6, rows=4) for s in sides()]
    torus(.098, .014, (0, 0, .68), 'chrome', seg=26, seg2=6); cyl(.02, .015, (0, -.108, .68), 'glow#5affb0*1.6', axis='y')


@asset('creatures', 'alien-blob-three-eyed', SP+' monster-collector 3d-platformer', 'cute monster green')
def _():
    c = '#7ad04a'
    sdf([((0, 0, .3), None, (.36, .32, .3), 0, c), ((0, 0, .55), None, (.26, .24, .25), 0, c)]+[((s*.3, -.02, .42), (s*.48, -.1, .55), .06, .05, c) for s in sides()]+[((s*.18, -.05, .1), (s*.2, -.14, .05), .11, .08, c) for s in sides()], .1, 60, 'gloss#ffffff')
    for x, h in ((-.17, .98), (0, 1.12), (.17, .98)):
        tube([(x*.6, 0, .72), (x*.9, -.02, .86), (x, -.02, h-.06)], .024, 'gloss'+c, 9); ball(.085, (x, -.03, h), 'gloss#f8f8f0', seg=20, rows=13); ball(.045, (x, -.092, h+.005), 'gem#a03ad0', s=(1, .5, 1), seg=16, rows=10); ball(.025, (x, -.113, h+.007), 'black', s=(1, .4, 1), seg=12, rows=8)
    tube([(-.13, -.265, .5), (-.06, -.3, .44), (.06, -.3, .44), (.13, -.265, .5)], .022, 'gloss#3a1a3a', 9, 4); [extr([(-.02, 0), (.02, 0), (0, -.045)][::-1], .012, (s*.06, -.322, .462), 'white') for s in sides()]; [ball(.03+.01*(i % 3), (.33*math.cos(a), .3*math.sin(a), z), 'gloss#4a9a2a', s=(.8, .8, 1), seg=10, rows=7) for i, (a, z) in enumerate(((.6, .3), (1.4, .4), (2.3, .25), (2.9, .4), (1.9, .55), (0.2, .2)))]


@asset('scifi', 'astronaut-flag-moon', SP, 'lunar landing planted')
def _():
    def f(u, v):
        x, y = (u-.5)*3, (v-.5)*2.6
        z = .05*math.sin(x*2.1)*math.cos(y*1.7)+.03*math.sin(x*5+y*3)
        for cx, cy, r in ((-.8, .5, .45), (.9, -.6, .35), (.5, .8, .25)):
            d = math.hypot(x-cx, y-cy)/r
            z += .14*r*2*(((d*d-1)*.7+.3) if d < 1 else .3*math.exp(-((d-1)/.3)**2))
        k = max(abs(2*u-1), abs(2*v-1))
        return x, y, .15+z*(1-k**6)
    sheet(f, 60, 52, 'stone#a8a6a0', .15)
    rod((0, 0, .1), (0, 0, 1.75), .014, 'chrome'); rod((0, 0, 1.72), (.85, 0, 1.72), .01, 'chrome'); sheet(lambda u, v: (.02+.82*u, .03*math.sin(u*9)*(v), 1.71-.5*v), 20, 6, 'cloth#2a5ac0', .008); extr(star(5, .13, .055), .024, (.42, .0, 1.46), 'cloth#f4f4f0')
    for i in range(7):
        with at(-.5+.17*i, -.9+.13*i+.07*(i % 2), .16, (0, 0, 40)):
            extr(rrect(.13, .055, .026, 4), .012, m='stone#7a7872', plane='xy', b=.003)
    with at(-.75, -.45, .12, (0, 0, 30)):
        box(.4, .4, .3, (0, 0, .15), 'gold', b=.03); [rod((x*.18, y*.18, .2), (x*.3, y*.3, .0), .015, 'chrome') for x in sides() for y in sides()]; [box(.42, .3, .015, (s*.46, 0, .34), 'gloss#1a3a8a') for s in sides()]; lathe([(0, 0), (.06, .01), (.14, .06), (.135, .065), (.05, .018), (0, .01)], (0, 0, .52), 'white', 22, (-20, 0, 0)); rod((0, 0, .44), (0, 0, .56), .012, 'chrome')


@asset('scifi', 'alien-hive-egg-chamber', SP+' survival-horror real-time-tactics', 'nest organic creature')
def _():
    lathe([(0, 0), (1.7, 0), (1.5, .14), (.8, .2), (0, .14)], m='skin#3a2a3a', seg=30, flute=(11, .08))
    for i in range(9):
        a = i*TAU/9
        d = np.array([math.cos(a), math.sin(a), 0]); tube([d*1.45+[0, 0, .05], d*1.6+[0, 0, .8], d*1.15+[0, 0, 1.65], d*.45+[0, 0, 2.0]], [.17, .12, .09, .04], 'skin#4a3444', 9, 5); [torus(.13-.012*k, .02, tuple(d*(1.58-.07*k*k*.4)+[0, 0, .3+.3*k]), 'skin#5a4050', seg=12, seg2=5) for k in range(3)]
    blob(.32, (0, 0, 2.0), 'skin#4a3444', (1.3, 1.3, .6), n=.15, sub=3)
    for i in range(6):
        a, r = i*2.4, .28+.13*i
        x, y, h = r*math.cos(a), r*math.sin(a), rand(.45, .65)
        with at(x, y, .13, (rand(-6, 6), rand(-6, 6), 0)):
            lathe([(0, 0), (h*.24, .02), (h*.4, h*.4), (h*.3, h*.8), (h*.1, h), (0, h*.97)], m='skin#a8a060', seg=22, sm=2, flute=(8, .04)); ball(h*.27, (0, 0, h*.45), 'glow#c8ff5a*.8', s=(1.42, 1.42, 1.1), seg=16, rows=9, lo=-20, hi=20); [leaf(h*.35, h*.2, (0, 0, h*.93), 'skin#8a6a50', (0, -35, k*90+20), droop=.5, t=.012) for k in range(4)]
    for i in range(12):
        a = i*2.4
        tube([(1.2*math.cos(a)*.9, 1.2*math.sin(a)*.9, 1.55), (1.2*math.cos(a)*.88, 1.2*math.sin(a)*.88, 1.3+.1*(i % 3))], [.022, .004], 'gloss#8a9a6a', 6, 0)


@asset('vehicles', 'space-mining-pod', SP+' colony-sim', 'spaceship small craft arms')
def _():
    y_ = 'paint#e0a020'
    sdf([((0, .1, .9), None, (.62, .7, .58), 0, '#ffffff')], .05, 34, y_); ball(.5, (0, -.32, .95), 'gloss#1a2c3a', s=(1, .75, .85), seg=30, rows=18); torus(.49, .05, (0, -.33, .95), 'gunmetal', rot=(90, 0, 0), seg=36, seg2=8); [cyl(.09, .08, (s*.42, -.52, 1.3), 'glow#fff8e0*1.6', axis='y') for s in sides()]
    for s in sides():
        cyl(.2, .8, (s*.68, .25, .7), 'gunmetal', axis='y', seg=24, b=.03); lathe([(.12, 0), (.2, .16), (.18, .16), (.08, 0)], (s*.68, .64, .7), 'steel', 22, (-90, 0, 0)); cyl(.12, .03, (s*.68, .68, .7), 'glow#5ab8ff*1.8', axis='y'); box(.06, .5, .2, (s*.88, .25, .6), y_)
        with node('arm_l' if s > 0 else 'arm_r', s*.45, -.4, .5):
            rod((0, 0, 0), (s*.15, -.4, -.12), .05, 'steel'); ball(.07, (s*.15, -.4, -.12), 'gunmetal'); rod((s*.15, -.4, -.12), (s*.02, -.8, -.05), .04, 'steel')
            if s > 0:
                lathe([(.08, 0), (.09, .04), (0, .3)], (s*.02, -.8, -.05), 'darksteel', 14, (90, 0, 0), flute=(5, .2))
            else:
                [tube([(s*.02, -.8, -.05), (s*.02+q*.09, -.9, -.05), (s*.02+q*.03, -1.02, -.05)], [.025, .025, .008], 'darksteel', 7) for q in sides()]
        tube([(s*.4, -.3, .3), (s*.45, -.35, .1), (s*.45, .5, .1), (s*.4, .45, .3)], .035, 'steel', 8, 3)
    rod((0, .3, 1.45), (.05, .4, 1.9), .012, 'steel'); ball(.03, (.05, .4, 1.92), 'glow#ff4030*1.6'); [box(.3, .04, .04, (0, .72, .8+i*.1), 'black') for i in range(4)]


@asset('scifi', 'wormhole-gate-ring', SP, 'warp jump portal stargate station')
def _():
    n = 12
    for i in range(n):
        a = i*TAU/n
        with at(1.5*math.cos(a), 0, 1.75+1.5*math.sin(a), (0, -math.degrees(a), 0)):
            box(.34, .5, .74, m='gunmetal', c=True, b=.05); box(.2, .56, .3, (.04, 0, 0), 'paint#c8d0d8', c=True, b=.03); box(.06, .3, .5, (-.17, 0, 0), 'glow#5ac8ff*1.7', c=True, b=.01)
            if i % 3 == 0:
                extr([(-.2, -.2), (.2, -.12), (.2, .12), (-.2, .2)], .4, (.3, 0, 0), 'paint#e0802a', b=.03); ball(.05, (.52, 0, 0), 'glow#ff5a2a*1.6', seg=10, rows=7)
    lathe([(1.3, 0), (.9, .06), (.5, .22), (.2, .55), (.04, .95)], (0, -.0, 1.75), 'glow#3a7af0*.9', 44, (-90, 0, 0), sm=2) ; [tube([(np.interp(t, [0, 1], [1.28, .12])*math.cos(t*5+k*1.26), .05+.85*t**3-.03, 1.75+np.interp(t, [0, 1], [1.28, .12])*math.sin(t*5+k*1.26)) for t in np.linspace(0, 1, 22)], list(np.linspace(.045, .012, 22)), 'glow#c8f0ff*1.8', 6, 0) for k in range(5)]
    box(1.8, 1.1, .2, m='gunmetal', b=.04); [beam((s*.7, 0, .1), (s*1.05, 0, .75), .4, .2, 'gunmetal', (0, 1, 0)) for s in sides()]


# ---- street food and market
MK = 'cooking-and-time-management tycoon life-sim'


@asset('city', 'food-truck-taco', MK+' open-world-crime-sandbox', 'street vendor van')
def _():
    c, w = 'paint#f0a028', 'white'
    box(2.1, 4.2, 2.2, (0, .5, .5), c, b=.08); box(2.12, 4.22, .5, (0, .5, .9), w); extr([(-1.6, .5), (-2.75, .5), (-2.8, 1.05), (-2.5, 1.25), (-2.05, 2.15), (-1.6, 2.2)][::-1], 1.95, m=c, plane='yz', b=.05); box(1.75, .05, .75, (0, -2.31, 1.32), 'gloss#22384a', (-26, 0, 0)); box(1.7, .08, .3, (0, -2.81, .72), 'gunmetal'); [cyl(.12, .06, (s*.75, -2.8, .98), 'glow#fff4d0*1.3', axis='y') for s in sides()]; box(2.0, .15, .2, (0, -2.82, .42), 'chrome')
    for y in (-1.9, 1.7):
        for s in sides():
            wheel(.4, .24, (s*.93, y, .4), rim='chrome', spokes=0, side=s)
    [box(.03, .7, .55, (s*.98, -2.0, 1.35), 'gloss#22384a') for s in sides()]
    X = -1.06
    box(.03, 2.3, 1.0, (X, .6, 1.4), 'black', b=0); box(.45, 2.4, .06, (X-.2, .6, 1.35), 'chrome'); [rod((X, .6+s*1.1, 1.1), (X-.38, .6+s*1.1, 1.34), .015, 'chrome') for s in sides()]; beam((X, .6, 2.42), (X-.85, .6, 2.75), 2.4, .05, c, (0, 0, 1)); [rod((X, .6+s*1.12, 1.9), (X-.8, .6+s*1.12, 2.7), .015, 'chrome') for s in sides()]
    with at(X-.03, .6, 1.02, (0, 0, -90)):
        text('TACOS', .28, m='paint#c8302a', t=.02)
    [cyl(.03, .14, (X-.25, .0+i*.09, 1.41), 'gloss'+q) for i, q in enumerate(('#c8302a', '#f0d040', '#4a9a3a'))]; box(.25, .5, .02, (X-.2, 1.0, 1.41), 'oak'); [extr(circ(.07, 14)[:8], .035, (X-.2, .85+i*.11, 1.45), 'food#e8b850', 'xz', b=.004, rot=(0, 0, 0)) for i in range(4)]
    with at(0, .9, 2.7):
        extr(np.vstack([[(-.55, 0), (.55, 0)], [(.55*math.cos(t), .5*math.sin(t)) for t in np.linspace(.1, math.pi-.1, 14)]]), .22, m='food#e8b850', b=.03); [blob(.1, (.42*math.cos(t), 0, .42*math.sin(t)+.07), 'gloss'+q, sub=2) for t, q in ((.3, '#4a9a3a'), (.8, '#c8302a'), (1.3, '#6a3a20'), (1.8, '#4a9a3a'), (2.3, '#c8302a'), (2.85, '#6a3a20'))]
    box(.7, .7, .2, (0, 1.9, 2.7), 'steel')


@asset('city', 'noodle-stall-lantern', MK, 'ramen asian street food cart')
def _():
    w = 'wood#7a4a2a'
    box(2.0, .8, .9, (0, 0, .12), w, b=.01); [box(.36, .02, .75, (-.8+i*.4, -.41, .2), 'wood#8a5a34', b=.008) for i in range(5)]; box(2.2, 1.1, .06, (0, -.1, 1.02), 'oak'); [box(.08, .08, 1.35, (x*.95, y*.35, 1.05), w) for x in sides() for y in sides()]
    gable(2.4, 1.3, .4, (0, 0, 2.4), 'paint#a8321f', None, .15, .06)
    for i in range(5):
        sheet(lambda u, v: (-.96+i*.39+.36*u, -.7+.03*math.sin(u*5+i)*v, 2.38-.42*v), 6, 4, 'cloth'+('#a8321f' if i % 2 == 0 else '#f0e8d8'), .01)
    for s in sides():
        rod((s*1.15, -.72, 2.42), (s*1.15, -.72, 2.3), .006, 'rope'); lathe([(0, -.42), (.08, -.42), (.08, -.39), (.15, -.32), (.17, -.2), (.15, -.09), (.08, -.02), (.08, 0), (0, 0)], (s*1.15, -.72, 2.3), 'glow#ff5a30*.9', 24, flute=None); [torus(.165-.035*abs(k), .005, (s*1.15, -.72, 2.1+k*.07), 'blackiron', seg=22, seg2=4) for k in (-1, 0, 1)]
    cyl(.2, .3, (-.55, .1, 1.08), 'steel', seg=26); cyl(.185, .01, (-.55, .1, 1.36), 'liquid#c88a3a'); cyl(.16, .24, (-.08, .12, 1.08), 'steel', seg=26)
    for i, x in enumerate((.35, .72)):
        with at(x, -.35, 1.08):
            lathe([(0, 0), (.05, 0), (.13, .08), (.125, .08), (.045, .008), (0, .008)], m='ceramic#a8321f', seg=26); cyl(.115, .004, (0, 0, .066), 'liquid#d8a050'); [torus(.03+.015*k, .006, (.03*math.cos(k*2), .03*math.sin(k*2), .073), 'food#f0d890', seg=18, seg2=5) for k in range(4)]; cyl(.03, .012, (.05, .04, .073), 'food#f8f0e0'); cyl(.013, .014, (.05, .04, .073), 'gloss#f0a020'); [rod((-.02+q*.015, -.05, .09), (.1+q*.01, .14, .13), .004, 'gloss#5a2a1a', seg=6) for q in range(2)]
    [(cyl(.16, .04, (x, -1.0, .55), 'cloth#a8321f', b=.015), legs_(x, -1.0)) for x in (-.6, .1, .75)]
    [cyl(.2, .06, (x, .0, .0), 'blackiron') for x in (-.85, .85)]


def legs_(x, y):
    for a in (.8, 2.4, 3.9, 5.5):
        rod((x+.1*math.cos(a), y+.1*math.sin(a), .55), (x+.16*math.cos(a), y+.16*math.sin(a), 0), .014, 'wood#5a3420')


@asset('city', 'fish-market-stall', MK+' fishing', 'seafood ice vendor')
def _():
    box(2.2, 1.0, .75, m='paint#3f7a98', b=.01); beam((0, -.6, .74), (0, .5, 1.1), 2.2, .06, 'steel'); beam((0, -.55, .8), (0, .46, 1.13), 2.1, .08, 'snow'); [box(.06, .06, 2.3, (s*1.08, y, 0), 'white') for s in sides() for y in (-.55, .55)]
    for i in range(8):
        sheet(lambda u, v: (-1.2+.3*i+.3*u, -.95+1.6*v, 2.15+.3*v), 1, 4, 'cloth'+('#3f7a98' if i % 2 == 0 else '#f4f4f0'), .015); extr(np.vstack([[(0, 0), (.3, 0)][::1], [(.15+.15*math.cos(t), -.12*math.sin(t)) for t in np.linspace(.1, math.pi-.1, 6)]])[::-1], .012, (-1.2+.3*i, -.95, 2.15), 'cloth'+('#3f7a98' if i % 2 == 0 else '#f4f4f0'), b=0)
    for i in range(9):
        r, k = divmod(i, 5)
        with at(-.85+k*.42+.1*r, -.3+r*.42, .95+r*.135, (18, 0, 90)):
            c = ('#a8b8c8', '#e88a6a', '#7a9ab0')[i % 3]
            with at():
                loft([[(x*w, y, z*h+.02) for x, z in circ(1, 12)] for y, w, h in ((-.17, .008, .012), (-.12, .035, .035), (-.04, .05, .045), (.06, .035, .03), (.13, .012, .012))], 'gloss'+c, sm=2); extr([(.12, -.005), (.2, -.06), (.17, 0), (.2, .06), (.12, .005)], .008, (0, 0, .02), 'gloss'+c, 'xy', b=0, rot=(0, 0, 90)); ball(.008, (.03, -.12, .035), 'black', seg=7, rows=5)
    for x in (.55, .8):
        with at(x, .2, 1.1, (18, 0, 0)):
            ball(.06, m='gloss#d8402a', s=(1.3, .9, .5)); [tube([(s*.06, y, 0), (s*.12, y*1.3, .03), (s*.15, y*1.6, -.01)], .009, 'gloss#d8402a', 6, 3) for s in sides() for y in (-.03, 0, .03)]; [ball(.025, (s*.07, -.08, .01), 'gloss#d8402a', s=(.8, 1.4, .7), seg=9, rows=6) for s in sides()]
    box(.5, .02, .22, (-.7, -.62, .45), 'black'); text('FISH', .13, (-.7, -.635, .49), 'white', t=.006); [box(.45, .35, .25, (1.45, -.2, z), 'plastic#3f8fd0', b=.015) for z in (0, .26)]; box(.4, .3, .04, (1.45, -.2, .49), 'snow')


@asset('city', 'spice-market-baskets', MK+' open-world-rpg', 'bazaar colourful sacks')
def _():
    C = ('#c8402a', '#e8a020', '#c86a1a', '#7a8a3a', '#8a3a1a', '#f0d050')
    sheet(lambda u, v: ((u-.5)*2.0, (v-.5)*1.5, .008+.004*math.sin(u*20)), 20, 2, 'cloth#7a2a3a', .01); [box(2.02, .05, .02, (0, s*.7, .002), 'cloth#e0b050', b=0) for s in sides()]
    for i, c in enumerate(C):
        x, y = -.65+(i % 3)*.65, -.32+(i//3)*.62
        lathe([(0, 0), (.2, 0), (.27, .15), (.28, .28), (.3, .31), (.27, .33), (.25, .28), (0, .26)], (x, y, .012), 'canvas#c8b088', 26, sm=2, flute=(9, .025)); lathe([(0, .26), (.02, .25), (.15, .1), (.245, 0), (0, 0)], (x, y, .285), 'sand'+c, 26, sm=1)
        with at(x+.12, y-.1, .42, (0, 30, i*50)):
            lathe([(0, 0), (.025, .004), (.035, .02), (.032, .02), (0, .008)], m='brass', seg=14); rod((.03, 0, .015), (.13, 0, .03), .005, 'brass')
        box(.12, .008, .08, (x, y-.292, .1), 'paper#f0e4c8', (0, 0, 0), b=0)


@asset('city', 'pretzel-crepe-kiosk', MK, 'snack stand round')
def _():
    extr(circ(1.1, 8, start=math.radians(22.5)), .95, m='paint#e88aa0', plane='xy', b=.01)
    for i in ring(8, 0, 0):
        box(.03, .62, .7, (1.02, 0, .13), 'white', b=.006)
    extr(circ(1.25, 8, start=math.radians(22.5)), .06, (0, 0, .95), 'oak', 'xy', b=.012); [rod((1.0*math.cos(a), 1.0*math.sin(a), 1.0), (1.0*math.cos(a), 1.0*math.sin(a), 2.2), .035, 'white') for a in np.radians(np.arange(8)*45+22.5)]
    for i in range(16):
        a0, a1 = math.radians(i*22.5), math.radians(i*22.5+22.5)
        V = np.array([(1.45*math.cos(a0), 1.45*math.sin(a0), 2.15), (1.45*math.cos(a1), 1.45*math.sin(a1), 2.15), (0, 0, 2.85)]); hull(np.vstack([V, V*[1, 1, 1]-[0, 0, .04]]), 'cloth'+('#e84a6a' if i % 2 else '#f8f4ec'))
    ball(.1, (0, 0, 2.88), 'gold'); torus(.34, .06, (0, -.0, 3.25), 'food#a8602a', axis='y', seg=26, seg2=9); tube([(-.2, -.02, 3.0), (.05, -.06, 3.2), (.24, -.02, 3.45)], .055, 'food#a8602a', 9); tube([(.2, -.02, 3.0), (-.05, -.06, 3.2), (-.24, -.02, 3.45)], .055, 'food#a8602a', 9)
    cyl(.2, .06, (-.5, -.9, 1.01), 'black', seg=26); cyl(.18, .012, (-.5, -.9, 1.07), 'food#f0d090', seg=26); rod((.35, -.95, 1.01), (.35, -.95, 1.5), .012, 'chrome'); [torus(.06, .016, (.35, -1.0+.05*0, 1.12+i*.1), 'food#a8602a', rot=(75, 0, 15*i), seg=16, seg2=7) for i in range(4)]; [cyl(.03, .15, (.75+.08*i, -.65+.07*i, 1.01), 'gloss'+c) for i, c in enumerate(('#6a3a20', '#e84a6a'))]
    text('CREPES', .16, (0, -1.045, .4), 'paint#c8304a', t=.02)


@asset('city', 'ice-cream-van-pastel', MK+' open-world-crime-sandbox', 'vehicle vendor summer')
def _():
    p, w = 'paint#f8b8cc', 'paint#fbf6ec'
    box(1.9, 2.9, 1.75, (0, .55, .4), w, b=.12); box(1.92, 2.92, .5, (0, .55, .45), p, b=.1); extr(spline([(-.8, .45), (-2.0, .45), (-2.05, .9), (-1.75, 1.1), (-1.25, 1.95), (-.8, 2.05)][::-1], 3, True), 1.8, m=p, plane='yz', b=.08); box(1.55, .04, .72, (0, -1.6, 1.13), 'gloss#22384a', (-29, 0, 0)); [cyl(.13, .05, (s*.65, -2.05, .78), 'glow#fff4d0*1.3', axis='y') for s in sides()]; box(1.8, .14, .16, (0, -2.05, .4), 'chrome', b=.04)
    for y in (-1.35, 1.3):
        for s in sides():
            wheel(.33, .2, (s*.85, y, .33), rim='chrome', spokes=0, side=s)
    [box(.03, .5, .5, (s*.91, -1.1, 1.15), 'gloss#22384a') for s in sides()]
    X = -.96
    box(.03, 1.6, .75, (X, .6, 1.2), 'black', b=0); box(.3, 1.7, .05, (X-.12, .6, 1.15), 'chrome'); [sheet(lambda u, v: (X-.5*u, -.25+.17*i+.17*v, 2.02-.22*u), 3, 1, 'cloth'+('#f08aa8' if i % 2 == 0 else '#fbf6ec'), .012) for i in range(10)]
    with at(X-.0, .6, .72, (0, 0, -90)):
        text('ICE CREAM', .17, m='paint#e84a7a', t=.02)
    with at(0, .3, 2.12):
        lathe([(.0, 0), (.06, 0), (.24, .62), (.26, .64), (0, .64)], m='food#d8a050', seg=24, flute=(12, .02)); blob(.26, (0, 0, .75), 'gloss#f8b0c8', n=.06, sub=3); blob(.2, (0, 0, 1.02), 'gloss#fbf4e0', n=.06, sub=3); ball(.07, (0, 0, 1.24), 'gloss#d8202a'); cyl(.2, .06, m='chrome')
    [ball(.05, (X-.01, -.3+i*.4, .52), 'gloss'+c, s=(.3, 1, 1), seg=12, rows=8) for i, c in enumerate(('#8ad0f0', '#f0d050', '#a8e0a0', '#f08aa8'))]


@asset('food', 'kebab-skewers-grill', MK, 'barbecue bbq charcoal meat')
def _():
    m = 'blackiron'
    box(.8, .4, .02, (0, 0, .6), m); [box(.8, .02, .18, (0, s*.2, .6), m) for s in sides()]; [box(.02, .4, .18, (s*.4, 0, .6), m) for s in sides()]; [rod((x*.36, y*.17, .6), (x*.42, y*.22, 0), .014, m) for x in sides() for y in sides()]; box(.7, .3, .02, (0, 0, .22), 'steel')
    for i in range(46):
        a = i*2.4; k = math.sqrt(i/46)
        rock(.07, .06, .05, (.36*k*math.cos(a), .16*k*math.sin(a), .62), 'black' if i % 3 else 'glow#ff5a1a*1.4', sub=1)
    for i in range(5):
        with at(-.3+i*.15, 0, .8):
            rod((0, -.36, 0), (0, .28, 0), .004, 'chrome'); [((blob(.03, (0, -.15+k*.05, 0), 'food#8a4a24', (1, .75, .9), n=.15, sub=2)) if k % 2 == 0 else box(.05, .014, .05, (0, -.15+k*.05, 0), 'gloss'+('#d8302a', '#4a9a3a', '#f0b828')[(i+k//2) % 3], c=True, b=.005)) for k in range(7)]
    cyl(.03, .14, (.28, .02, .24), 'gloss#c8302a'); lathe([(0, 0), (.05, 0), (.08, .05), (.075, .05), (0, .01)], (-.2, 0, .24), 'steel', 20); None


@asset('food', 'corn-roasted-cob-stand', MK, 'elote grilled street snack')
def _():
    box(.4, .2, .02, m='oak'); [box(.02, .2, .1, (s*.19, 0, .02), 'oak') for s in sides()]; box(.4, .2, .015, (0, 0, .115), 'oak')
    for i in range(3):
        with at(-.12+i*.12, 0, .13):
            rod((0, 0, -.03), (0, 0, .06), .006, 'pine'); lathe([(0, .045), (.018, .05), (.024, .08), (.023, .16), (.014, .21), (0, .22)], m='food#f0c030', seg=18)
            for j in range(13):
                z = .058+j*.0117
                r = np.interp(z, [.05, .08, .16, .21], [.018, .0235, .0225, .013])
                [ball(.0052, (r*math.cos(a+j*.2), r*math.sin(a+j*.2), z), 'gloss'+('#f4c838' if (int(a*7)+j*3+i) % 5 else '#8a4a1a'), s=(1, 1, .95), seg=6, rows=4) for a in np.arange(13)*TAU/13]
            if i == 1:
                [blob(.012, (.017*math.cos(q*2.4), .017*math.sin(q*2.4), .19-.012*q), 'gloss#fbf6ea', (1, 1, .8), sub=1) for q in range(5)]
            [leaf(.1, .035, (0, 0, .045), 'leaf#a8c060', (0, -20-10*(k % 2), k*72), droop=.7, t=.001) for k in range(5)]


@asset('food', 'churros-chocolate-dip', MK, 'spanish fried dessert')
def _():
    lathe([(0, 0), (.035, 0), (.05, .14), (.048, .14), (.033, .004), (0, .004)], m='paper#c8302a', seg=26)
    for i in range(7):
        a = i*2.4; r = .024*math.sqrt(i/7)
        p, q = np.array((r*.6*math.cos(a), r*.6*math.sin(a), .03)), np.array((r*2.2*math.cos(a), r*2.2*math.sin(a), .2+.02*(i % 3)))
        d = q-p; n = np.cross(d, (0, 1, .2)); n /= np.linalg.norm(n); m = np.cross(d/np.linalg.norm(d), n)
        loft([[tuple(p+d*t+(n*math.cos(b)+m*math.sin(b))*(.0095 if k % 2 else .0066)*(1 if 0 < t < 1 else .7)) for k, b in enumerate(np.arange(12)*TAU/12)] for t in (0, .03, .5, .97, 1)], 'food#c8803a', soft=20)
        [box(.0018, .0018, .0018, tuple(p+d*rand(.6, .98)+(n*math.cos(b)+m*math.sin(b))*.0095), 'white', b=0) for b in np.linspace(0, 6, 9)]
    with at(.11, -.02, 0):
        cup(.034, .04, .003, (0, 0, 0), 'ceramic#f4f0e8'); cyl(.0305, .004, (0, 0, .031), 'gloss#3a1a0c', seg=26)
        rod((.01, 0, .02), (-.03, .03, .12), .009, 'food#c8803a')


@asset('food', 'cotton-candy-pink', MK+' party-minigames', 'candyfloss fair sweet')
def _():
    for k, (x, c) in enumerate(((0, '#f8b0d0'), (.24, '#a8d0f8'))):
        lathe([(0, 0), (.005, 0), (.02, .19), (0, .19)], (x, 0, 0), 'paper#f4f0e4', 18); blob(.095, (x, 0, .27), 'snow'+c, (1, 1, 1.2), n=.16, freq=3, sub=4); [blob(.045, (x+.07*math.cos(i*2.1), .07*math.sin(i*2.1), .21+.035*(i % 4)), 'snow'+c, n=.2, freq=3, sub=2) for i in range(7)]
        tube([(x+(.1+.0*t)*math.cos(t*3)*math.sin(.5+t*.42), .1*math.sin(t*3)*math.sin(.5+t*.42), .27-.12*math.cos(.5+t*.42)) for t in np.linspace(0, 5, 40)], .006, 'snow'+c, 6, 0)
