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
    box(.36, .05, .44, (-.36, -.545, .57), 'black', b=0); [box(.06, .035, .6, (-.36+s*.21, -.575, .56), w, b=.005) for s in sides()]; box(.5, .04, .07, (-.36, -.578, 1.15), w, b=.005); boards(.38, .22, 2, .02, (-.36, -.572, .93), 'wood~1.2#8a2e22'); cord([(-.36, -.58, 1.13), (-.36, -.6, 1.25), (-.1, -.6, 1.4)], .006); bolt((-.1, -.565, 1.4), .015, 'y')
    M = frame((-.36, -.6, .53), (0, -.95, -.5), (0, -.5, .95)); S.stack.append(S.stack[-1] @ M); boards(1.06, .34, 3, .025, (.53, 0, 0), gr, along='x'); [box(.028, .34, .026, (.1+i*.115, 0, .024), gr, b=.005) for i in range(9)]; S.stack.pop()
    window(.38, .36, (.34, -.56, .98)); [(boards(.15, .4, 3, .02, (.34+s*.31, -.575, .96), w, vert=True), box(.15, .012, .03, (.34+s*.31, -.59, 1.04), 'wood~1.2#8a2e22', b=.002), box(.15, .012, .03, (.34+s*.31, -.59, 1.26), 'wood~1.2#8a2e22', b=.002)) for s in sides()]
    box(.44, .12, .1, (.34, -.62, .82), gr, b=.006); [leaf(rand(.08, .13), .035, (rand(.15, .53), -.62, .91), 'leaf#4a8a3a', (rand(-30, 30), rand(-80, -30), rand(0, 360)), n=3) for _ in range(34)]; [petals(5, .028, .026, 20, 'leaf#e8485a' if i % 2 else 'leaf#f4d048') if False else ball(.02, (.16+i*.045, -.64+.03*(i % 2), .985+.02*(i % 3)), 'leaf#e8485a' if i % 2 else 'leaf#f0c838', s=(1, 1, .6), seg=9, rows=6) for i in range(9)]
    # nest boxes with a hinged lid, straw and eggs showing
    for i in range(2):
        with at(.95, -.24+i*.48, .62):
            boards(.36, .34, 3, .025, (0, -.21, 0), r); boards(.36, .34, 3, .025, (0, .21, 0), r); boards(.42, .34, 3, .025, (.18, 0, 0), r, rot=(0, 0, 90)); box(.36, .42, .025, (0, 0, 0), gr)
    beam((.75, 0, 1.12), (1.2, 0, .99), .98, .03, 'wood~1.2#6a6a70', (0, 0, 1)); [box(.05, .1, .012, (.8, y, 1.11), 'iron') for y in (-.3, .3)]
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
    p = lathe([(1.49, 0)]+[(1.5+.022*math.cos(i*math.pi/2), .02+i*.0545) for i in range(97)]+[(1.49, 5.33)], (0, 0, .23), g, 64); h = p.V[:, 2]; shade(p, np.clip(.97-.12*np.clip(ripple(p.V, 1.2, 3, (3, 3, .25)), 0, 1)-.22*np.exp(-(h-.23)/.35), .6, 1)[:, None])
    for i in range(16):
        a = i*TAU/16
        with at(rot=(0, 0, math.degrees(a))):
            box(.035, .06, 5.3, (1.525, 0, .24), gr, b=.004); [bolt((1.545, 0, .45+k*.44), .014, 'x', 'steel') for k in range(12)]
    [torus(1.526, .011, (0, 0, .23+k*.89), gr, seg=64, seg2=6) for k in range(7)]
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
        hft(.3, 1.52); lathe([(.0095, .22), (.0165, .27), (.0195, .4), (.0175, .42), (.0155, .42)], m='iron', seg=20); bolt((0, -.018, .385), .005, 'y', 'steel', s=-1)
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
                box(.5, .022, h, (0, -.239, 0), k, b=.004); [box(.024, .003, h/9, (s*.24, -.2505, h/9*(j+.0)), 'wood~.8#8a6a48', b=0) for s in sides() for j in range(0, 9, 2)]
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
    [box(.11, 4.3, .15, (s*.55, 0, .6), rd, b=.012) for s in sides()]; [box(2.1, .08, .07, (0, y, .75), rd, b=.008) for y in np.linspace(-2.0, 2.0, 6)]; boards(4.3, 2.14, 12, .05, (0, 0, .82), wd, gap=.012, along='y')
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
            p = loft(rg, 'straw#ffffff', soft=50); shade(p, lin('#e4c680')*g.uniform(.85, 1.05)); [tube([(px*(W/2-.017), yy, H/2+pz*(H/2-.012)) for px, pz in ((-1, -.9), (-.92, -1), (.92, -1), (1, -.9), (1, .9), (.92, 1), (-.92, 1), (-1, .9))], .006, 'cloth~.2#c86a30', 5, 0, True) for yy in (-.3, .3)]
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
    r = 'paint#c8351f'
    for s in sides():
        rod((s*1.75, 0, 0), (s*1.55, 0, 3.9), .2, r, .17, 20); cyl(.27, .3, (s*1.75, 0, 0), 'black'); cyl(.22, .12, (s*1.555, 0, 3.8), 'black')
    box(4.0, .2, .3, (0, 0, 3.0), r); box(.3, .16, .62, (0, 0, 3.3), r)
    f = lambda z, h, L, d, m, c: loft([[(x, y, z+c*(abs(x)/2.6)**2.5+zz) for y, zz in ((-d/2, 0), (d/2, 0), (d*.55, h), (-d*.55, h))] for x in np.linspace(-L, L, 13)], m, soft=20)
    f(3.92, .25, 2.4, .36, r, .3); f(4.16, .16, 2.65, .52, 'black', .33); box(.5, .08, .6, (0, -.12, 3.25), 'black'); box(.4, .04, .5, (0, -.16, 3.3), 'gold')
    tube([(-1.5, -.24, 2.85), (-.8, -.26, 2.6), (0, -.26, 2.52), (.8, -.26, 2.6), (1.5, -.24, 2.85)], [.05, .08, .1, .08, .05], 'rope', 10); [extr([(-.06, 0), (.06, 0), (.06, -.14), (.0, -.14), (.0, -.28), (.12, -.28), (.12, -.44), (.02, -.44), (.02, -.3), (-.06, -.3)][::-1], .01, (x, -.3, 2.55+.12*abs(x)), 'white', b=0) for x in (-.8, 0, .8)]
    box(5.0, 1.6, .1, (0, 0, -.08), 'stone')


@asset('buildings', 'pagoda-five-storey', JP+' city-builder', 'japanese temple tower')
def _():
    r, w = 'paint#a8321f', 'plaster#efe6d4'
    box(5.4, 5.4, .5, m='stone', b=.05); [box(1.4, .4, .17*(i+1), (0, -3.1+i*.0+.3*i-.3, 0), 'stone') for i in range(3)]
    z = .5
    for k in range(5):
        W = 3.4-.42*k
        h = 1.25-.08*k
        box(W, W, h, (0, 0, z), w); [box(.18, .18, h, (x*W/2, y*W/2, z), r) for x in sides() for y in sides()]
        for q in range(4):
            with at(rot=(0, 0, q*90)):
                [box(.13, .1, h, (s*W*.18, -W/2, z), r, b=0) for s in sides()]; box(W, .12, .14, (0, -W/2, z+h-.16), r, b=0); box(W*.3, .08, h*.72, (0, -W/2, z), 'walnut'); [window(W*.17, h*.42, (s*W*.33, -W/2, z+h*.28), frame=r, bars=(0, 0), sill=False) for s in sides() if q % 2 == 0]
                if k:
                    rail([(-W*.6, -W*.6, z), (W*.6, -W*.6, z)], .025, 4, .32, r)
        z += h
        R = W/2+1.0
        rings = []
        for a, t in ((R, 0), (R*.98, .08), (R*.72, .22), (W/2*.8, .55)):
            ring_ = []
            for q in range(4):
                for u in np.linspace(-1, 1, 7)[:-1]:
                    p = np.array((u, -1.)); c, s = math.cos(q*math.pi/2), math.sin(q*math.pi/2)
                    up = .28*abs(u)**3*(a/R)**3
                    ring_.append(((p[0]*c-p[1]*s)*a, (p[0]*s+p[1]*c)*a, z-.12+t+up))
            rings.append(ring_)
        loft(rings, 'slate', soft=30)
        z += .3
    cyl(.08, 2.0, (0, 0, z), 'bronze'); [torus(.24-.018*i, .03, (0, 0, z+.4+i*.17), 'bronze', seg=20, seg2=6) for i in range(8)]; ball(.12, (0, 0, z+2.05), 'gold')


@asset('nature', 'zen-garden-raked', JP+' walking-sim', 'japanese sand stones')
def _():
    box(2.4, 1.7, .06, m='walnut'); [box(2.5, .08, .14, (0, s*.85, 0), 'walnut') for s in sides()]; [box(.08, 1.7, .14, (s*1.21, 0, 0), 'walnut') for s in sides()]
    C = [(-.5, .15, .3), (.62, -.2, .22)]
    def f(u, v):
        x, y = (u-.5)*2.32, (v-.5)*1.6
        z = None
        for cx, cy, r in C:
            d = math.hypot(x-cx, y-cy)
            if d < r+.26:
                z = .1+.012*math.cos((d-r)*72)
        return x, y, z if z is not None else .1+.012*math.cos(y*72)
    sheet(f, 58, 80, 'sand#e4dcc8', 0)
    for x, y, r, s in ((-.5, .15, .24, 1), (.62, -.2, .17, 1), (-.3, .28, .12, .6)):
        rock(r*1.9, r*1.6, r*2.2*s, (x, y, .08), 'stone#6a6e6a'); [blob(.06, (x+r*.8*math.cos(a), y+r*.7*math.sin(a), .11), 'leaf#5a8a3a', (1.4, 1.2, .5), n=.2, sub=1) for a in (0, 1.3, 2.2, 3.9, 5)]
    with at(.95, .55, .12, (0, 0, 60)):
        rod((0, 0, .02), (-.7, 0, .03), .012, 'pine'); box(.04, .24, .025, (.0, 0, .0), 'pine'); [rod((.0, -.1+i*.04, .02), (.03, -.1+i*.04, -.015), .006, 'pine', seg=5) for i in range(6)]


@asset('city', 'stone-lantern-garden', JP, 'japanese toro light')
def _():
    m = 'stone#8a8c84'
    extr(circ(.36, 6), .16, m=m, plane='xy', b=.03); lathe([(.24, 0), (.2, .06), (.12, .14), (.11, .7), (.14, .78), (.12, .82)], (0, 0, .16), m, 20); lathe([(.12, 0), (.34, .12), (.34, .2), (0, .2)], (0, 0, .94), m, 6, soft=20)
    for i in ring(6, .22, 30):
        box(.07, .09, .3, (0, 0, 1.13), m, (0, 0, 0))
    cyl(.14, .24, (0, 0, 1.14), 'glow#ffd080*1.3', seg=6); loft([[(r*(1+.0)*math.cos(a), r*math.sin(a), z+(.07 if (i % 2 == 0) else 0)*(r/.5)**3) for i, a in enumerate(np.arange(12)*TAU/12)] for r, z in ((.5, 1.42), (.51, 1.48), (.3, 1.6), (.1, 1.72))], m, soft=25); lathe([(0, 0), (.1, 0), (.12, .06), (.09, .12), (.0, .26)], (0, 0, 1.7), m, 16); [blob(.09, (.33*math.cos(a), .33*math.sin(a), .03), 'leaf#5a8a3a', (1.3, 1.1, .5), n=.2, sub=2) for a in (0, .9, 2.3, 4.0, 5.1)]; blob(.1, (.25, .1, 1.58), 'leaf#5a8a3a', (1.5, 1.2, .3), n=.2, sub=2)


@asset('buildings', 'bridge-arched-red', JP, 'japanese garden pond')
def _():
    r = 'paint#c8351f'
    z = lambda y: 1.0*math.cos(y/2.6*math.pi/2)
    Y = np.linspace(-2.6, 2.6, 25)
    for a, b in zip(Y, Y[1:]):
        beam((0, a, z(a)+.03), (0, b, z(b)+.03), 1.5, .07, 'wood#8a5a3a')
    for s in sides():
        [beam((s*.7, a, z(a)-.12), (s*.7, b, z(b)-.12), .12, .2, r) for a, b in zip(Y[::2], Y[2::2])]
        for y in Y[::4]:
            cyl(.065, .85, (s*.72, y, z(y)), r); lathe([(.08, 0), (.08, .06), (.05, .1), (.07, .15), (0, .24)], (s*.72, y, z(y)+.83), 'gold', 14)
        for h in (.45, .75):
            [rod((s*.72, a, z(a)+h), (s*.72, b, z(b)+h), .035, r, seg=8) for a, b in zip(Y[::2], Y[2::2])]
    extr(np.c_[circ(1, 36)*[2.4, 1.7]], .05, (0, 0, -.06), 'liquid#3f8a98', 'xy', b=0); [box(1.9, .9, .12, (0, s*2.9, -.08), 'stone') for s in sides()]


@asset('characters', 'samurai-armour-warrior', JP+' soulslike', 'japanese human katana')
def _():
    r, k = 'gloss#8a1f24', 'gloss#22242a'
    c, h, l = person(1.76, top='#2a2c34', low='#2a2c34', shoe='#3a2a20', hair=None, sleeve='#3a3c46', belt='cloth#d8b050', arms=(((-.19, -.02, .62), (-.13, -.2, .6)), ((.2, .0, .62), (.17, -.12, .5))))
    for i in range(5):
        lathe([(.172-.004*i, 0), (.182-.004*i, .0), (.176-.004*i, .075), (.166, .07)], (0, .0, 1.04+i*.064), r if i % 2 else k, 26)
    for s in sides():
        for i in range(4):
            box(.13, .19, .055, (s*(.23+.012*i), 0, 1.36-i*.052), r if i % 2 else k, (0, s*(24+4*i), 0), b=.01); box(.15, .03, .06, (s*.085, -.165-.006*i, .92-i*.058), r if i % 2 else k, (-8, 0, s*-14), b=.01)
        for i in range(4):
            box(.03, .15, .06, (s*(.185+.007*i), 0, .92-i*.058), r if i % 2 else k, (0, s*-8, 0), b=.01)
        lathe([(.062, 0), (.058, .26)], (s*.115, .0, .16), k, 14); box(.05, .02, .2, (s*.115, -.062, .18), r, b=.006)
    with at(*(c+[0, 0, .055])):
        lathe([(0, .13), (.06, .118), (.108, .06), (.122, 0), (.112, 0)], m=k, seg=28, flute=(12, .03)); [lathe([(.125+.022*i, -.0-.035*i), (.15+.022*i, -.04-.035*i), (.146+.022*i, -.045-.035*i), (.12+.022*i, -.005-.035*i)], m=r if i % 2 else k, seg=28) for i in range(3)]; ball(.02, (0, 0, .135), 'gold')
        [tube([(s*.02, -.12, .04), (s*.08, -.14, .12), (s*.11, -.13, .24)], [.018, .016, .003], 'gold', 8, flat=.4) for s in sides()]; cyl(.02, .01, (0, -.125, .05), 'gold', axis='y')
    sheet(lambda u, v: (.1*math.sin((u-.5)*2.6), c[1]-.108*math.cos((u-.5)*2.6)-.012, c[2]-.02-.075*v), 14, 4, 'gloss#8a1f24', .01); [rod((x, c[1]-.125, c[2]-.055), (x, c[1]-.127, c[2]-.07), .004, 'white', seg=5) for x in (-.03, -.015, 0, .015, .03)]
    with at(*h, rot=(-62, 0, 8)):
        cyl(.013, .24, (0, 0, -.1), 'cloth#22242a'); cyl(.04, .008, (0, 0, .14), 'gold', seg=22); loft([[(x*.004, y*w-.09*(z-.15)**2, z) for x, y in ((0, -1), (1, .4), (0, 1), (-1, .4))] for z, w in ((.148, .015), (.5, .015), (.86, .013), (.93, .001))], 'steel', soft=20)
    rod((.2, .35, .82), (.17, -.12, 1.02), .017, 'gloss#22242a')


@asset('food', 'bento-onigiri-tea', JP+' cooking-and-time-management', 'japanese rice ball matcha')
def _():
    box(.34, .24, .016, m='gloss#22201e', b=.004); [box(.342, .012, .02, (0, s*.115, .008), 'gloss#8a1f24', b=.003) for s in sides()]
    extr(rrect(.18, .13, .02, 4), .012, (-.06, 0, .016), 'ceramic#4a6a7a', 'xy', b=.004)
    for i in range(3):
        with at(-.115+i*.052, .0, .028, (0, 0, 78)):
            extr(spline([(-.036, .008), (0, 0), (.036, .008), (.022, .042), (0, .066), (-.022, .042)], 4, True), .034, m='food#f8f6ee', b=.01); box(.03, .0355, .034, (0, 0, -.001), 'gloss#1f2a20', b=.002)
    for i in range(3):
        cyl(.012, .012, (.005+.0*i, .03-.028*i, .028), 'gloss#f0d040', seg=16)
    with at(.11, .03, .016):
        lathe([(0, 0), (.022, 0), (.024, .004), (.036, .03), (.037, .05), (.034, .05), (.033, .03), (0, .012)], m='ceramic#5a6a4a', seg=28); cyl(.0335, .003, (0, 0, .04), 'liquid#8ab04a', seg=26)
    [rod((.05+i*.012, -.1, .023), (.16+i*.0, -.06+i*.008, .022), .003, 'gloss#8a1f24', .002, 7) for i in range(2)]; leaf(.05, .03, (.13, -.09, .017), 'leaf#d8602a', (0, -6, 30), t=.0008)


@asset('home', 'kotatsu-table-tatami', JP, 'japanese room cushion')
def _():
    for i in range(2):
        for j in range(2):
            with at((i-.5)*1.2, (j-.5)*1.2, 0):
                box(1.176, 1.18, .05, m='straw#b8b878', b=.004); [box(.05, 1.184, .053, (s*.5665, 0, 0), 'cloth#3a5a3a', b=0) for s in sides()]
    sheet(lambda u, v: ((.45+.3*v)*np.sign(math.cos(u*TAU))*abs(math.cos(u*TAU))**.35, (.45+.3*v)*np.sign(math.sin(u*TAU))*abs(math.sin(u*TAU))**.35, .4-.34*v**.7+.015*math.sin(u*TAU*9)*v), 72, 8, 'cloth#a83a3a', .03); box(.92, .92, .035, (0, 0, .4), 'walnut', b=.01)
    for a in range(4):
        with at(rot=(0, 0, a*90)):
            box(.5, .5, .09, (0, -.98, .05), 'cloth#3a5a8a', b=.04)
    lathe([(0, 0), (.08, 0), (.14, .06), (.135, .06), (.075, .008), (0, .008)], (0, .08, .435), 'oak', 26); [ball(.036, (.06*math.cos(i*1.4)*(i < 4), .08+.06*math.sin(i*1.4)*(i < 4), .475+.035*(i > 3)), 'gloss#f08a1a', s=(1, 1, .85), seg=12, rows=8) for i in range(5)]
    [(cup(.03, .05, .003, (x, y, .435), 'ceramic#6a8a8a'), cyl(.026, .003, (x, y, .47), 'liquid#8ab04a')) for x, y in ((.27, -.2), (-.27, -.15))]


@asset('city', 'koi-streamer-kites', JP, 'japanese carp flag festival')
def _():
    cyl(.05, 4.2, m='white'); ball(.1, (0, 0, 4.25), 'gold'); cyl(.2, .1, m='stone')
    for k, (z, L, c, d) in enumerate(((3.7, 1.9, '#2a2c34', '#e8e4dc'), (3.0, 1.6, '#c8302a', '#f4e4dc'), (2.4, 1.3, '#2f6fb8', '#e4ecf4'))):
        n = 14
        R = []
        for i in range(12):
            t = i/11
            w = L*(.13*(1-.55*t))*(1+.1*math.sin(t*9))
            cy, cz = .12*math.sin(t*7+k)*t*L*.5, z-.12*t*L*.6+.05*math.sin(t*6+k)
            R.append([(.1+L*t, cy+w*math.cos(a)*.8, cz+w*math.sin(a)) for a in np.arange(n)*TAU/n])
        loft(R, 'cloth'+c, caps=False, soft=60); loft([[(p[0], cy_+(p[1]-cy_)*.96, cz_+(p[2]-cz_)*.96) for p in r] for r in R[::-1] for cy_, cz_ in (np.mean(np.array(r)[:, 1:], 0),)], 'cloth'+d, caps=False, soft=60)
        e = np.array(R[-1]).mean(0); [extr([(0, -.03), (L*.2, s*L*.16-.03), (L*.14, 0), (0, .04)][::s], .015, tuple(e), 'cloth'+c, b=0) for s in sides()]
        c0 = np.array(R[1]).mean(0)
        for s in sides():
            w = L*.13
            ball(.05*L, (c0[0]+.02, c0[1]+s*w*.72, c0[2]+w*.35), 'white', s=(1, .3, 1), seg=14, rows=9); ball(.027*L, (c0[0]+.02, c0[1]+s*w*.83, c0[2]+w*.35), 'black', s=(1, .3, 1), seg=12, rows=8)
        torus(L*.13, .01, (.1, .0, z), 'gold', axis='x', seg=22, seg2=5); rod((0, 0, z), (.1, 0, z+L*.13), .006, 'rope'); rod((0, 0, z), (.1, 0, z-L*.13), .006, 'rope')


@asset('play', 'taiko-drum-festival', JP+' tap-rhythm rhythm-action', 'japanese music')
def _():
    for s in sides():
        beam((s*.35, -.35, 0), (s*.35, .35, .5), .07, .09, 'gloss#8a1f24', (1, 0, 0)); beam((s*.35, .35, 0), (s*.35, -.35, .5), .07, .09, 'gloss#8a1f24', (1, 0, 0))
    [rod((-.35, y, .12), (.35, y, .12), .03, 'gloss#8a1f24') for y in (-.27, .27)]
    with at(0, 0, .82):
        lathe([(.38, -.42), (.44, -.3), (.47, 0), (.44, .3), (.38, .42)], m='wood#7a3a20', rot=(90, 0, 0), seg=36, sm=2)
        for s in sides():
            cyl(.385, .02, (0, s*.42, 0), 'paper#f0e4c8', axis='y', seg=36); [ball(.014, (.4*math.cos(a), s*.375, .4*math.sin(a)), 'blackiron', seg=8, rows=5) for a in np.arange(26)*TAU/26]; torus(.05, .012, (s*.485, 0, .06), 'iron', axis='x', seg=18, seg2=6)
        for i in range(3):
            q = i*TAU/3
            extr(circ(.075, 18), .006, (.09*math.cos(q), -.431, .09*math.sin(q)), 'gloss#8a1f24')
    [rod((.1+i*.06, -.6, .02), (.0+i*.06, -.2, .02), .017, 'pine') for i in range(2)]


# ---- mythical creatures
MY = RPG+' turn-based-jrpg soulslike'


@asset('creatures', 'dragon-red-adult', MY, 'fantasy wyrm fire wings boss')
def _():
    c, b = '#a8281e', '#d8a868'
    P = [((0, .5, 1.15), (0, -.5, 1.3), .42, .4, c), ((0, .4, .95), (0, -.5, 1.05), .34, .34, b), ((0, -.6, 1.45), (0, -1.1, 2.05), .27, .18, c), ((0, -1.1, 2.05), (0, -1.35, 2.5), .18, .16, c), ((0, -1.4, 2.6), (0, -1.6, 2.58), .17, .14, c), ((0, -1.6, 2.58), (0, -2.05, 2.48), .13, .08, c), ((0, -1.55, 2.4), (0, -1.95, 2.33), .08, .05, b),
         ((0, .8, 1.1), (0, 1.7, .6), .3, .17, c), ((0, 1.7, .6), (.5, 2.7, .3), .17, .07, c), ((.5, 2.7, .3), (1.1, 3.0, .5), .07, .02, c)]
    for s in sides():
        P += [((s*.3, .5, 1.0), (s*.5, .25, .6), .24, .15, c), ((s*.5, .25, .6), (s*.52, .55, .22), .13, .09, c), ((s*.52, .55, .2), (s*.54, .3, .08), .1, .08, c), ((s*.3, -.5, 1.1), (s*.42, -.4, .6), .17, .11, c), ((s*.42, -.4, .6), (s*.42, -.6, .15), .1, .07, c), ((s*.42, -.6, .1), (s*.44, -.78, .06), .08, .06, c), ((s*.09, -1.5, 2.74), (s*.1, -1.62, 2.7), .05, .04, c)]
    sdf(P, .09, 84, 'scale#ffffff'); eyes(.125, -1.62, 2.66, .032, 'glow#ffd030*1.4')
    for s in sides():
        tube([(s*.09, -1.42, 2.74), (s*.2, -1.2, 2.95), (s*.22, -.95, 3.2)], [.055, .04, .006], 'bone#4a3a30', 9); teeth_ = [rod((s*(.1-.025*i/6), -1.68-.06*i, 2.42), (s*(.1-.025*i/6), -1.69-.06*i, 2.35), .014, 'bone#f4eed8', .001, 5) for i in range(7)]
        for x, y in ((.54, .3), (.44, -.78)):
            [rod((s*x+(i-1)*.055, y-.05, .06), (s*x+(i-1)*.075, y-.17, .015), .025, 'bone#3a3028', .003, 7) for i in range(3)]
        with node('wing_l' if s > 0 else 'wing_r', s*.3, -.25, 1.55):
            e, w = np.array((s*.8, .1, .95)), np.array((s*1.4, -.15, 1.35))
            T = [np.array(p)*[s, 1, 1] for p in ((3.3, .3, 1.55), (3.0, 1.0, .7), (2.3, 1.5, .2), (1.35, 1.6, -.1), (.1, 1.0, -.25))]
            tube([(0, 0, 0), tuple(e*.6+[0, .1, 0]), tuple(e), tuple(w)], [.12, .09, .07, .06], 'scale'+c, 9, 4); rod(tuple(w), tuple(w+[0, -.2, .15]), .03, 'bone#3a3028', .003, 7)
            for p in T[:4]:
                tube([tuple(w), tuple((w+p)/2+[0, 0, .16]), tuple(p)], [.045, .035, .01], 'scale'+c, 7, 5)
            for p, q in zip(T, T[1:]):
                f = lambda u, v, p=p, q=q: tuple((w*(1-v)+(p*(1-u)+q*u)*v)+np.array([0, 0, .16*4*v*(1-v)])-(p*(1-u)+q*u-w)*(.16*4*u*(1-u)*v**3)) if q is not T[4] else tuple(((w*(1-u)+np.array([0, .1, 0])*u)*(1-v)+(p*(1-u)+q*u)*v)+np.array([0, 0, .16*4*v*(1-v)*(1-u)])-(p-w)*(.1*4*u*(1-u)*v**3))
                sheet(f, 8, 8, 'skin#d87038', .012)
    for i in range(30):
        t = i/29
        y = -1.3+3.4*t
        z = np.interp(y, [-1.35, -1.1, -.6, -.45, .5, .8, 1.7, 2.1], [2.62, 2.2, 1.72, 1.69, 1.56, 1.38, .76, .6])
        rod((max(0, y-1.7)*.5, y, z-.03), (max(0, y-1.7)*.5, y+.09, z+.15-.05*t), .045, 'bone#4a3a30', .003, 6)
    extr([(-.16, 0), (0, -.1), (.16, 0), (0, .32)], .04, (1.15, 3.03, .52), 'bone#4a3a30', rot=(0, 60, 30))


@asset('creatures', 'griffin-golden', MY, 'fantasy eagle lion wings')
def _():
    c, w = '#c8924a', '#f0e4cc'
    P = [((0, .5, .95), (0, -.35, 1.0), .24, .29, c), ((0, -.35, 1.1), (0, -.62, 1.5), .26, .19, w), ((0, -.65, 1.6), (0, -.75, 1.62), .17, .15, w), ((0, .62, 1.0), (.1, 1.0, .75), .07, .045, c), ((.1, 1.0, .75), (.2, 1.3, .95), .045, .035, c)]
    for s in sides():
        P += [((s*.15, .5, .88), (s*.2, .38, .5), .17, .085, c), ((s*.2, .38, .5), (s*.19, .56, .22), .075, .055, c), ((s*.19, .56, .2), (s*.19, .42, .06), .058, .055, c), ((s*.16, -.4, .9), (s*.18, -.42, .45), .11, .065, w), ((s*.18, -.42, .45), (s*.18, -.45, .1), .045, .035, '#e0a030')]
    V = sdf(P, .06, 74, 'fur#ffffff'); tube([(0, -.86, 1.64), (0, -1.0, 1.62), (0, -1.05, 1.5)], [.075, .055, .005], 'gloss#e8a020', 10); eyes(flank(V, -.83, 1.68), -.83, 1.68, .025, 'gem#f0a020'); blob(.09, (.21, 1.33, .98), 'fur#6a4020', (1, 1, 1.4), n=.2, sub=2)
    for s in sides():
        leaf(.16, .07, (s*.09, -.6, 1.72), 'leaf'+w, (0, -65, 90), t=.012); [tube([(s*.18, -.45, .1), (s*(.18+.05*(i-1)), -.56, .06), (s*(.18+.07*(i-1)), -.64, .01)], [.03, .022, .003], 'gloss#e0a030', 7) for i in range(3)]
        for i in range(26):
            a, z = i*2.4, 1.02+.5*i/26
            R = np.interp(z, [1.0, 1.3, 1.52], [.29, .25, .19])
            d = np.array([math.cos(a), math.sin(a)])
            leaf(.15, .07, (d[0]*R*.9, -.36-.55*(z-1.05)+d[1]*R*.9, z+.06), 'leaf'+w, (0, 66, math.degrees(a)), droop=.1, t=0) if s > 0 else None
        with node('wing_l' if s > 0 else 'wing_r', s*.2, -.15, 1.2):
            q = spline([(0, 0, 0), (s*.35, .05, .5), (s*.8, .15, .75), (s*1.15, .3, .7)], 5)
            tube(q, list(np.linspace(.085, .03, len(q))), 'fur'+c, 9, 0)
            for row, (L, W_, m) in enumerate(((.95, .15, '#8a5a2a'), (.6, .13, c), (.35, .11, w))):
                for i in range(13):
                    t = i/12
                    p = np.array(q[int(round(t*(len(q)-1)))])
                    leaf(L*(.55+.5*t), W_, tuple(p+[0, -.02*row-.01, .023*row]), 'leaf'+m, (0, 72-66*t, 90-s*(8+72*t)), droop=.15, fold=.1, t=.004)


@asset('creatures', 'phoenix-rising-fire', MY, 'fantasy bird flame rebirth')
def _():
    c = '#e8581a'
    sdf([((0, .1, 1.1), (0, -.1, 1.35), .13, .15, c), ((0, -.12, 1.45), (0, -.2, 1.68), .09, .07, '#f0801a'), ((0, -.22, 1.74), None, (.075, .09, .075), 0, '#f8b030')], .05, 50, 'fur#ffffff'); tube([(0, -.29, 1.75), (0, -.37, 1.74), (0, -.4, 1.69)], [.03, .022, .002], 'gold', 8); eyes(.055, -.265, 1.77, .013)
    [leaf(.22-.02*abs(i), .03, (0, -.2, 1.8), 'glow#ffc030*1.1', (0, -80+abs(i)*4, 90+i*24), t=.004) for i in range(-3, 4)]
    for s in sides():
        with node('wing_l' if s > 0 else 'wing_r', s*.1, -.02, 1.36):
            q = spline([(0, 0, 0), (s*.3, .02, .35), (s*.7, .08, .5), (s*1.05, .1, .85)], 5); tube(q, list(np.linspace(.055, .015, len(q))), 'fur'+c, 8, 0)
            for row, (L, W_, m) in enumerate(((.85, .12, 'gloss#c8281a'), (.55, .1, 'gloss#f0801a'), (.3, .08, 'glow#ffc030*.9'))):
                for i in range(12):
                    t = i/11
                    leaf(L*(.6+.45*t), W_, tuple(np.array(q[int(round(t*(len(q)-1)))])+[0, -.012*row-.006, 0]), m, (0, 80-95*t, 90-s*(5+78*t)), droop=.2, fold=.1, t=.004)
        [tube([(s*.05, .08, 1.02), (s*.06, .02, .88), (s*.05, -.02, .8)], [.03, .015, .014], 'gold', 7)]
    for i in range(7):
        a = (i-3)*.16
        L = 1.2-.09*abs(i-3)
        tube([(0, .15, 1.08), (.7*a, .32, .8), (2.0*a, .36, .5), (3.2*a, .3, 1.12-L*.9)], [.02, .05, .06, .004], ('gloss#c8281a', 'gloss#f0801a', 'glow#ffc030*1')[i % 3], 7, 5, flat=.25)
        ball(.035, (2.0*a, .325, .5), 'gem#ffd040', s=(.8, .4, 1.4), seg=10, rows=7)
    for i in range(11):
        a = i*2.4
        r = .35*math.sqrt(i/11)
        flame(rand(.25, .5), rand(.07, .11), (r*math.cos(a), r*math.sin(a), .02), n=3)
    lathe([(0, 0), (.5, 0), (.35, .06), (0, .09)], m='soil#2a2422', seg=20)


@asset('creatures', 'centaur-archer', MY, 'fantasy horse human bow')
def _():
    c, sk = '#7a4a2a', '#d8a078'
    P = [((0, .75, 1.0), (0, -.15, 1.0), .25, .25, c), ((0, -.25, 1.05), (0, -.32, 1.4), .22, .16, c), ((0, -.32, 1.42), (0, -.32, 1.72), .15, .2, sk), ((0, -.31, 1.85), (0, -.32, 1.95), .1, .06, sk), ((0, -.33, 2.08), None, (.1, .115, .125), 0, sk)]
    for s in sides():
        P += [((s*.14, .75, .95), (s*.17, .68, .5), .16, .075, c), ((s*.17, .68, .5), (s*.17, .8, .12), .06, .045, c), ((s*.14, -.2, .9), (s*.15, -.25, .5), .12, .065, c), ((s*.15, -.25, .5), (s*.15, -.22, .12), .055, .042, c)]
        P += [((s*.15, .8 if y else -.22, .1), (s*.15, .76 if y else -.27, .03), .05, .06, '#2a1c14') for y in (0, 1)]
    P += [((-.21, -.33, 1.78), (-.42, -.5, 1.72), .068, .052, sk), ((-.42, -.5, 1.72), (-.3, -.62, 1.76), .05, .038, sk), ((.21, -.35, 1.78), (.36, -.65, 1.78), .068, .052, sk), ((.36, -.65, 1.78), (.4, -.95, 1.78), .05, .038, sk)]
    sdf(P, .05, 84, 'skin#ffffff'); eyes(.04, -.437, 2.1, .014, 'black', 'white'); rod((-.03, -.445, 2.02), (.03, -.445, 2.02), .006, 'skin#8a3f36'); ball(.02, (0, -.45, 2.065), 'skin'+sk)
    ball(.118, (0, -.305, 2.13), 'fur#3a2214', s=(.98, 1.02, .95), rot=(-22, 0, 0), lo=0); tube([(0, -.22, 2.1), (0, -.14, 1.9), (0, -.1, 1.65)], [.1, .08, .02], 'fur#3a2214', 10); tube([(0, .97, 1.08), (0, 1.15, 1.0), (0, 1.2, .7), (0, 1.17, .4)], [.04, .08, .09, .01], 'fur#3a2214', 10); [ball(.03, (s*.1, -.32, 2.07), 'skin'+sk, s=(.4, .8, 1.3), seg=9, rows=6) for s in sides()]
    beam((-.17, -.42, 1.45), (.17, -.5, 1.8), .05, .012, 'leather#5a3420', (0, -1, 0)); torus(.17, .02, (0, -.31, 1.42), 'leather#5a3420', seg=26, seg2=7)
    with at(.4, -.99, 1.79):
        tube([(0, .28, .62), (0, .1, .42), (0, -.04, .15), (0, 0, 0), (0, -.04, -.15), (0, .1, -.42), (0, .28, -.62)], [.008, .014, .017, .02, .017, .014, .008], 'walnut', 9, 4)
    H = (-.29, -.63, 1.77)
    [rod((.4, -.71, 1.79+s*.62), H, .003, 'white', seg=5) for s in sides()]; d = np.array((.4, -.99, 1.8))-np.array(H); rod(H, tuple(np.array(H)+d*1.12), .006, 'pine'); rod(tuple(np.array(H)+d*1.12), tuple(np.array(H)+d*1.22), .016, 'steel', .001, 8)
    rod((-.1, -.05, 1.35), (.12, -.1, 1.8), .055, 'leather#5a3420'); [rod((.1+.02*math.cos(i*1.3), -.1+.02*math.sin(i*1.3), 1.78), (.15+.02*math.cos(i*1.3), -.11+.02*math.sin(i*1.3), 1.93), .006, 'pine') for i in range(5)]


@asset('creatures', 'minotaur-axe', MY, 'fantasy bull labyrinth boss')
def _():
    c = '#5a3a28'
    P = [((0, .0, 1.0), (0, -.02, 1.5), .23, .33, c), ((0, -.02, 1.62), (0, -.1, 1.8), .24, .17, c), ((0, -.14, 1.92), (0, -.24, 1.9), .17, .15, c), ((0, -.25, 1.86), (0, -.45, 1.76), .13, .1, '#7a5a44'), ((0, 0, .92), None, (.24, .19, .15), 0, '#4a2a1a')]
    A = {-1: ((-.6, -.05, 1.25), (-.52, -.42, 1.2)), 1: ((.6, -.05, 1.25), (.55, -.4, 1.08))}
    for s in sides():
        e, h = A[s]
        P += [((s*.33, 0, 1.62), e, .16, .11, c), (e, h, .105, .075, c), (h, (h[0], h[1]-.05, h[2]), .075, .07, '#7a5a44'), ((s*.14, 0, .9), (s*.22, -.12, .55), .16, .11, c), ((s*.22, -.12, .55), (s*.22, .1, .25), .1, .07, c), ((s*.22, .1, .24), (s*.23, -.0, .08), .07, .08, '#2a1c14')]
    V = sdf(P, .06, 80, 'fur#ffffff'); eyes(.09, front(V, .09, 1.96), 1.96, .026, 'glow#ff5a20*1.4'); torus(.045, .01, (0, -.545, 1.7), 'gold', axis='y', seg=20, seg2=6); [ball(.018, (s*.04, front(V, .04, 1.77), 1.77), 'black', seg=8, rows=5) for s in sides()]
    for s in sides():
        tube([(s*.13, -.13, 2.02), (s*.32, -.12, 2.08), (s*.42, -.2, 2.24), (s*.36, -.28, 2.38)], [.06, .05, .035, .004], 'bone#d8c8a0', 11); leaf(.18, .1, (s*.15, -.1, 1.95), 'fur'+c, (0, 15, 0 if s > 0 else 180), t=.02); torus(.085, .018, tuple(np.array(A[s][1])+[s*0, .08, .012]), 'gold', rot=(80, 0, 0), seg=20, seg2=6)
    lathe([(.24, 0), (.27, -.38), (.26, -.38), (.22, 0)], (0, 0, 1.0), 'cloth#8a2a22', 26, flute=(9, .05)); torus(.24, .03, (0, 0, 1.0), 'leather#3a2418', seg=28, seg2=7); box(.1, .03, .1, (0, -.25, .95), 'gold', b=.012); beam((-.28, -.25, 1.2), (.22, -.3, 1.6), .07, .015, 'leather#3a2418', (0, -1, 0))
    with at(-.52, -.46, 1.2, (0, 12, 0)):
        rod((0, 0, -.75), (0, 0, .75), .028, 'walnut'); [extr(np.array(spline([(0, .04), (.12, .07), (.33, .25), (.38, 0), (.33, -.25), (.12, -.07), (0, -.04)], 4, True))[::s]*[s, 1], .035, (0, 0, .5), 'steel', b=.014) for s in sides()]; rod((0, 0, .73), (0, 0, .92), .03, 'steel', .002, 8); [torus(.033, .008, (0, 0, z), 'brass', seg=16, seg2=5) for z in (-.7, .3, .68)]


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
