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
    g = np.random.default_rng(2); X, T = [], []; fur(.14, lambda P: np.stack([g.normal(0, .35, len(P)), -(P[:, 2]-.665), P[:, 1]], 1), n=1900, w=.45, lift=.1, vary=.25)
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
    r, w, gr = 'wood~.5#a5382a', 'wood~.5#efe8dc', 'wood~1.2#8a7458'
    for x in sides():
        for y in sides():
            box(.09, .09, .56, (x*.7, y*.5, .0), gr); box(.2, .2, .06, (x*.7, y*.5, 0), 'stone#8a8278', b=.015)
    [beam((-.7, y*.5, .1), (.7, y*.5, .44), .05, .04, gr) for y in (1,)]; box(1.62, 1.2, .06, (0, 0, .5), gr)
    boards(1.5, 1.0, 11, .035, (0, -.54, .56), r, vert=True); boards(1.5, 1.0, 11, .035, (0, .54, .56), r, vert=True); [boards(1.08, 1.0, 8, .035, (s*.735, 0, .56), r, vert=True, rot=(0, 0, 90)) for s in sides()]; [extr([(-.54, 0), (.54, 0), (0, .5)], .035, (s*.735, 0, 1.56), r, 'yz') for s in sides()]
    [box(.02, .012, 1.0, (s*(.755), y, .56), 'wood~.5#7a2a1e', b=0) for s in sides() for y in np.linspace(-.4, .4, 7)]; [box(.075, .075, 1.0, (x*.745, y*.545, .56), w, b=.008) for x in sides() for y in sides()]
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
    box(.36, .05, .44, (-.36, -.545, .57), 'black', b=0); [box(.06, .035, .6, (-.36+s*.21, -.575, .56), w, b=.005) for s in sides()]; box(.5, .04, .07, (-.36, -.578, 1.15), w, b=.005); boards(.38, .22, 2, .02, (-.36, -.572, .93), 'wood~.5#8a2e22', vert=True); cord([(-.36, -.58, 1.13), (-.36, -.6, 1.25), (-.1, -.6, 1.4)], .006); bolt((-.1, -.565, 1.4), .015, 'y')
    M = frame((-.36, -.6, .53), (0, -.95, -.5), (0, -.5, .95)); S.stack.append(S.stack[-1] @ M); boards(1.06, .34, 3, .025, (.53, 0, 0), gr, along='x'); [box(.028, .34, .026, (.1+i*.115, 0, .024), gr, b=.005) for i in range(9)]; S.stack.pop()
    window(.38, .36, (.34, -.56, .98)); [(boards(.15, .4, 3, .02, (.34+s*.31, -.575, .96), w, vert=True), box(.15, .012, .03, (.34+s*.31, -.59, 1.04), 'wood~.5#8a2e22', b=.002), box(.15, .012, .03, (.34+s*.31, -.59, 1.26), 'wood~.5#8a2e22', b=.002)) for s in sides()]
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
        hft(.3, 1.52); lathe([(.0095, .22), (.019, .27), (.0215, .4), (.021, .42), (.014, .4205)], m='iron', seg=20); bolt((0, -.021, .385), .005, 'y', 'steel', s=-1)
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
    with at(.12, -.3, .03, (0, 0, -48), s=1.12):
        P = [L([(0, .32, .32), (0, .12, .315), (0, -.14, .315), (0, -.27, .34)], [.17, .2, .195, .15], c), E((0, -.36, .37), (.125, .13, .125), c, .06), C((0, -.42, .345), (0, -.54, .315), .08, .058, c, .04), E((0, -.555, .31), (.058, .02, .046), d, .01), E((0, -.4, .29), (.09, .09, .06), c, .05)]+mir(E((.09, .27, .28), (.095, .13, .14), c, .06), E((.085, -.2, .25), (.075, .09, .12), c, .05), E((.055, -.44, .405), (.03, .03, .022), c, .02), cut(E((.02, -.578, .312), (.011, .02, .015)), .004))+[cut(C((-.05, -.5, .268), (.05, -.5, .268), .006, .006), .008)]
        F_ = []
        for s in sides():
            for hind in (0, 1):
                y = .28 if hind else -.2; o = .05*(s if hind else -s); P.append(L([(s*.095, y, .24), (s*.1, y+(.03 if hind else -.01), .13), (s*.1, y+o, .05)], [.07, .042, .034], c, .04)); F_.append((s*.1, y+o))
        def pt(V, N, T):
            k = np.clip((.16-V[:, 2])/.1+.7*ripple(V, 9, 4), 0, 1)+np.clip(ripple(V, 7, 9)*2.2-1.1, 0, .9)*(V[:, 1] > -.35); return T+(lin('#6a4a34')-T)*np.clip(k, 0, .95)[:, None]
        s_ = sculpt(P, .04, 110, 'skin#ffffff', relief=lambda V, N: .0025*ripple(V, 14, 3)+.003*np.sin(V[:, 1]*95)*np.exp(-((V[:, 1]+.47)/.045)**2)*(V[:, 2] > .33), paint=pt); hairs((s_[0], s_[1], s_[2], s_[3]*1.4), 800, .018, .008, lambda P: np.tile([0, 1, .1], (len(P), 1)), .4, where=lambda P: (P[:, 2] > .2) & (P[:, 1] > -.3))
        [[ball(.021, (x+q*.016, y-.022, .02), 'gloss#4a3428', s=(.8, 1.5, .95), seg=10, rows=7) for q in sides()] for x, y in F_]; eyes(.068, -.452, .4, .0125)
        for s in sides():
            sheet(lambda u, v: (s*(.055+.03*math.sin(v*math.pi)*0+.055*(v-.5)*(1-u)**.6+.055*u), -.33-.14*u**1.2-.012*math.sin(v*math.pi), .475+.06*math.sin(u*2.6)-.07*u*u+.02*(v-.5)), 9, 6, 'skin'+d, .009)
        tube([(.022*math.cos(t)*min(1, t/3), .47+.007*t, .38+.022*math.sin(t)*min(1, t/3)+.002*t) for t in np.linspace(0, 11, 24)], [.014, .011, .005], 'skin'+c, 9, 0)
    # splashes, hoof prints, fence stub
    [blob(rand(.02, .045), (rand(-1.1, 1.1), rand(-.85, .1), .05), 'gloss#4a3424', (1.4, 1, .4), sub=1) for _ in range(20)]; [tuft(16, .26, .02, .13, at_=(1.38*math.cos(a), 1.04*math.sin(a), 0)) for a in (.3, 1.0, 1.9, 2.6, 3.6, 5.4)]; [rock(rand(.08, .15), rand(.08, .13), rand(.05, .08), (1.32*math.cos(a), 1.0*math.sin(a), .0), 'stone', sub=2) for a in (.6, 2.2, 4.3)]


@asset('buildings', 'beehive-wooden-box', FM, 'honey apiary bees')
def _():
    w = 'gloss~.6#efe6d4'; gr = 'wood~.8#8a6a48'
    for x in sides():
        for y in sides():
            lathe([(.022, 0), (.03, .05), (.032, .25), (0, .25)], (x*.21, y*.21, 0), gr, 12)
    [box(.52, .05, .05, (0, s*.21, .2), gr, b=.006) for s in sides()]; box(.55, .66, .035, (0, -.045, .25), w, b=.005); beam((0, -.36, .265), (0, -.47, .19), .4, .018, w, (0, 0, 1))
    for i, (c, h) in enumerate((('#e8dfcc', .24), ('#8fb4c8', .24), ('#e4c46a', .17))):
        z = .285+(0, .246, .492)[i]; k = 'gloss~.6'+c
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
            p = loft(rg, 'straw#ffffff', soft=50); shade(p, lin('#e4c680')*g.uniform(.85, 1.05)); fur(.13, lambda P: g.normal(0, 1, P.shape), n=120, w=.5, lift=.1, vary=.22, parts=[p]); [tube([(px*(W/2-.009), yy, H/2+pz*(H/2-.006)) for px, pz in ((-1, -.9), (-.92, -1), (.92, -1), (1, -.9), (1, .9), (.92, 1), (-.92, 1), (-1, .9))], .006, 'cloth~.2#c86a30', 5, 0, True) for yy in (-.3, .3)]
            for _ in range(24):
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
    r, bk = 'gloss#c03a22', 'enamel#1c1a1c'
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
                    box(b*.7, .03, H*.36, (s*b, -W/2+.055, .22), 'glow#e8b860*.35', b=0); [box(.022, .03, H*.36, (s*b+(q-1.5)*b*.19, -W/2+.045, .22), 'leaf#2f5a40', b=0) for q in range(4)]
                # stepped brackets under the eaves
                for j in range(4):
                    x = -W/2+.07+j*(W-.14)/3; [box(.2+.13*q, .16+.18*q, .055, (x, -W/2-.02-.06*q, H-.02+.065*q), r, b=0) for q in range(2)]
                box(W+.5, .06, .06, (0, -W/2-.24, H+.17), r, b=0)
                if i:
                    [box(.04, .04, .24, (-W/2-.12+(W+.24)*q/4, -W/2-.14, .02), r, b=0) for q in range(5)]; [box(W+.36, .04, .035, (0, -W/2-.14, zz), r, b=0) for zz in (.13, .25)]
        box(W+.42, W+.42, .05, (0, 0, z-.01), 'wood#6a3420', b=.008) if i else None
        n = 3.4-.42*(i+1); eaves(W, W, .62 if i < 4 else 1.15, .92, (0, 0, z+H+.18), rf, top=(n*.92, n*.92) if i < 4 else (.35, .35), lift=.3, ribs=9-i, trim='wood#7a3522', r=.042, nu=8)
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
        p = blob(r, (x, y, .085), 'leaf#4f7a34', (1.25, 1, .14), n=.16, sub=3); shade(p, np.clip(.85+.35*ripple(p.V, 40, 3), .5, 1.2)[:, None]); fur(.035, lambda P: S.rng.normal(0, 1, P.shape), n=170, w=.95, lift=.45, vary=.25, where=lambda P: P[:, 2] > .08)
    # bonsai pine on its own stand: twisted trunk, cloud pads of needles
    with at(1.0, .55, .085):
        rock(.36, .3, .12, (0, 0, 0), 'stone#6a6862', sub=2); q = spline([(0, 0, .06), (.06, 0, .16), (-.03, .03, .28), (.05, -.02, .4), (.0, .0, .52)], 6); tube(q, list(np.linspace(.045, .012, len(q))), 'bark', 12, 0); [tube([(0, 0, .06), (.07*math.cos(a), .06*math.sin(a), .07), (.13*math.cos(a), .1*math.sin(a), .045)], [.028, .018, .006], 'bark', 8) for a in (.3, 1.7, 3.1, 4.6)]
        Q = []
        for x, y, z, r in ((-.2, .02, .3, .13), (.2, -.03, .37, .13), (-.1, -.08, .45, .1), (.02, .02, .56, .14), (.12, .1, .3, .09)):
            tube([tuple(q[int(min(len(q)-1, z/.56*len(q)*.8))]), (x*.6, y*.6, z-.02), (x, y, z)], [.013, .009, .005], 'bark', 7); Q += [[(x, y, z), (x+r*math.cos(a)*e, y+r*math.sin(a)*e, z+.03*(1-e)+.01)] for a, e in zip(np.arange(20)*2.4, np.sqrt((np.arange(20)+.5)/20))]
        bough([[a, b+(b-a)*.12+[0, 0, .012]] for a, b in ((np.array(q_[0]), np.array(q_[1])) for q_ in Q)], .085, ('#2a5a34', '#7fb05a'), cross=True, centre=(0, 0, .2))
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
        a = g.uniform(1.2, 4.6); r, z = ((.36, .13), (.31, .97), (.42, 1.315), (.2, .185))[g.integers(4)]; moss(g.uniform(.05, .09), (r*math.cos(a), r*math.sin(a), z-.02), (1.4, 1.1, .3))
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
    sk = sculpt(P, .1, 130, 'scale~.8#ffffff', relief=ar, paint=bl, tol=.3)
    axis_ = q
    def back(P):   # combed towards the tail tip, and down the legs
        j = np.argmin(((P[:, None]-axis_[None])**2).sum(2), 1); d = axis_[np.minimum(j+1, len(axis_)-1)]-axis_[np.maximum(j-1, 0)]; d /= np.linalg.norm(d, axis=1)[:, None]; leg = (P[:, 2] < 1.0) & (P[:, 1] < 1.35) & (np.abs(P[:, 0]) > .2); return np.where(leg[:, None], [0, .25, -1], d)
    scales(sk, 2600, lambda P: np.clip(.06+.06*np.clip((P[:, 2]-.3)/1.2, 0, 1)-.02*(np.abs(P[:, 1]) > 1.2), .04, .12), back, lift=.1, where=lambda P: (P[:, 2] > .2) & ~((np.abs(P[:, 0]) < .24) & ((P[:, 2] < 1.15) & (P[:, 1] < .9) & (P[:, 1] > -.9) | (P[:, 1] < -.55) & (P[:, 2] < 1.6-1.05*(P[:, 1]+.72)))))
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
    [tube([(0, -.1+.02*k, 1.75), (.02*math.sin(k*2), -.02+.03*k, 1.86-.01*k), (.05*math.sin(k*2.1), .1+.045*k, 1.92-.035*k)], [.008, .006, .003], 'gold', 6, 5) for k in range(5)]; [feather(.09, .045, M=frame((.05*math.sin(k*2.1), .1+.045*k, 1.92-.035*k), (.2*math.sin(k*2.1), .9, .2), (0, 0, 1)), c=('#e8601a', '#ffd040'), seed=k, n=4) for k in range(5)]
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
        e = q[-1]; feather(.24, .15, M=frame(e-(q[-1]-q[-3])*.3, q[-1]-q[-3], (0, -.5, 1)), c=('#e8601a', '#ffd040'), seed=i, n=6); ball(.036, tuple(e+(q[-1]-q[-3])*.55+[0, -.012, .012]), 'gem#30a0d8', s=(1, .5, 1), seg=14, rows=9)
    # charred nest with embers and rising flames
    g = np.random.default_rng(4)
    for i in range(70):
        a = g.uniform(0, TAU); r = g.uniform(.24, .44); z = .05+.2*(r-.24)/.2+g.uniform(-.03, .05); d = a+math.pi/2+g.normal(0, .35); l = g.uniform(.16, .3); p = np.array((r*math.cos(a), r*math.sin(a), max(.02, z))); v = np.array((math.cos(d), math.sin(d), g.normal(0, .18)))*l/2; tube([p-v, p+[0, 0, .015], p+v], [.011, .013, .006], 'bark~.3'+('#3a2a20', '#241a16', '#4a3626')[i % 3], 6, 2)
    lathe([(0, .07), (.2, .06), (.3, .02), (.32, 0), (0, 0)], m='soil#1c1614', seg=22); [blob(g.uniform(.02, .045), (.26*math.sqrt(k)*math.cos(i*2.4), .26*math.sqrt(k)*math.sin(i*2.4), .085), 'glow#ff5a18*1.6' if i % 3 else 'soil#2a201c', sub=1, n=.3) for i, k in enumerate(np.linspace(.02, 1, 24))]; [flame(g.uniform(.3, .6), .09, (.24*math.cos(a), .24*math.sin(a), .08)) for a in np.arange(7)*TAU/7]; [ball(g.uniform(.005, .012), (g.uniform(-.6, .6), g.uniform(-.3, .5), g.uniform(.5, 1.9)), 'glow#ffb040*2', seg=6, rows=4) for _ in range(34)]


@asset('creatures', 'centaur-archer', MY, 'fantasy horse human bow')
def _():
    sk, c, dk = '#c98f66', '#6a4028', '#2a1a14'
    P = [L([(0, .92, 1.0), (0, .6, .99), (0, .15, .97), (0, -.2, 1.02)], [.2, .235, .235, .215], c), E((0, .4, .84), (.17, .38, .12), c, .07), E((0, -.3, 1.08), (.17, .15, .2), c, .08), C((0, -.24, 1.05), (0, -.355, 1.25), .2, .158, c, .08)]; F_ = []
    for s in sides():
        P.append(E((s*.13, .88, .98), (.12, .2, .22), c, .07))
        for hind in (0, 1):
            a, p, d = leg4(s, .125, .88 if hind else -.2, .98 if hind else .96, .052, c, dk, hind, swing=(.09 if (s > 0) ^ hind else -.08), lift=.2 if s < 0 and not hind else 0); P += a; F_.append((p, d))
    s_ = sculpt(P, .06, 128, 'fur#ffffff', relief=lambda V, N: .003*ripple(V, 8, 3), paint=lambda V, N, T: T*np.clip(.95+.12*ripple(V, 5, 5), .75, 1.1)[:, None])
    fur(lambda P: np.where(P[:, 2] < .4, .02, .042), lambda P: np.stack([0*P[:, 0], .75+0*P[:, 0], -.75+0*P[:, 0]], 1), n=2000, w=.8, lift=.14, vary=.07, where=lambda P: P[:, 2] > .2)
    [hoof(p, d, .044, 'gloss#1d1714') for p, d in F_]
    hairs(s_, 130, .13, .03, lambda P: np.tile([0, .25, -1], (len(P), 1)), .1, 'hair#ffffff', where=lambda P: (P[:, 2] < .25)); [tube([(x*.3, 1.08, 1.05), (x, 1.24, .98), (x*1.6, 1.3+.03*math.sin(x*70), .7), (x*1.9, 1.24, .38+.08*math.sin(x*50))], [.024, .034, .026, .003], 'hair'+dk, 7, 5) for x in np.linspace(-.06, .06, 13)]
    # human half: drawn bow, bare chest, harness
    o = (0, -.36, 1.26); T_, hs = torso(o, (((-.47, -.42, 1.66), (-.16, -.62, 1.72)), ((.42, -.62, 1.66), (.52, -.92, 1.7))), 1.0, sk, bulk=1.12)
    sculpt([dict(q) for q in T_], .03, 112, 'skin#ffffff', paint=lambda V, N, T: T*np.clip(.96+.08*ripple(V, 9, 3), .8, 1.05)[:, None])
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
    dn = lambda P: np.stack([P[:, 0]*.2, .15+0*P[:, 0], -1+0*P[:, 0]], 1)
    [hoof(p, d, .07, 'gloss#1d1512', cloven=True) for p, d in F_]
    hairs(s_, 1700, .1, .03, dn, .16, where=lambda P: P[:, 2] < 1.13); hairs((s_[0], s_[1], s_[2], np.clip(s_[3]*1.0, 0, 1)), 460, .13, .028, dn, .16, where=lambda P: (P[:, 2] > 1.52) & (P[:, 1] > .05)); hairs(s_, 100, .1, .035, dn, .2, 'fur'+c, where=lambda P: (P[:, 2] < .2))
    # bull head: broad brow, wet muzzle, ring, forward horns with bands
    with at(0, -.2, 1.86, (12, 0, -10)):
        sculpt([E((0, .03, .04), (.14, .15, .13), c), L([(0, -.06, .02), (0, -.2, -.05), (0, -.29, -.09)], [.125, .095, .085], c, .06), E((0, -.32, -.095), (.085, .055, .062), '#6a4a42', .03), L([(0, -.02, -.1), (0, -.17, -.14), (0, -.27, -.155)], [.075, .055, .042], c, .04), C((0, .08, -.02), (0, .2, -.2), .14, .2, c, .06)]+mir(E((.085, -.07, .095), (.05, .045, .028), c, .02), cut(E((.04, -.367, -.085), (.017, .02, .013), rot=(0, 25, 0)), .006), cut(E((.1, -.115, .05), (.03, .035, .022)), .01), C((.12, .02, .11), (.2, .0, .13), .05, .045, dk, .02))+[cut(C((-.05, -.345, -.135), (.05, -.345, -.135), .007, .007), .006)], .04, 92, 'fur~.6#ffffff')
        eyes(.103, -.11, .052, .0165); torus(.04, .0065, (0, -.375, -.135), 'gold', axis='y', seg=24, seg2=8)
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
    sk, t1, t2, hr = '#f0c3a0', '#157a7a', '#5ad0b0', 'hair#b8381c'
    rock(1.3, 1.0, .62, (0, .1, -.06), 'stone#6a6e70', cuts=16, sub=3); rock(.7, .6, .42, (.72, .28, -.06), 'stone#5f6467', cuts=12, sub=3); rock(.6, .5, .3, (-.68, -.12, -.06), 'stone#666a6c', cuts=12, sub=3); rock(.44, .4, .26, (.35, -.5, -.06), 'stone#5f6467', cuts=12, sub=3)
    # surf ring, foam, shells, starfish, weed
    o = spline([(1.15*math.cos(a)*(1+.09*math.sin(a*3)), .92*math.sin(a)*(1+.08*math.cos(a*4)), 0) for a in np.arange(14)*TAU/14], 5, True)[:, :2]; n_ = len(o)
    def sea(u, v):   # rolling water with a rounded lip
        i = (u*n_) % n_; a = o[int(i)]; b = o[(int(i)+1) % n_]; x, y = a+(b-a)*(i-int(i)); k = min(1, v/.86); w = float(waves(np.array([[x*k*1.4, y*k*1.4, .3]]), 3.2, 4)[0]); return x*k*(1+.02*math.sin(max(0, v-.86)*22)), y*k*(1+.02*math.sin(max(0, v-.86)*22)), -.012+.035*w*min(1, (1-k)*6+.25) if v <= .86 else -.012+.00875*w-.055*((v-.86)/.14)**1.5
    p = sheet(sea, 96, 28, 'gloss#ffffff', 0); rr = np.hypot(p.V[:, 0]/1.15, p.V[:, 1]/.92); fo = np.clip(1-np.abs(fbm(np.c_[p.V[:, :2]*1.6, 0*rr], 3, 8, 3))*7, 0, 1)*np.clip(1.25-rr*.6, 0, 1); cs = lin('#0f5f70')+(lin('#38b0b4')-lin('#0f5f70'))*np.clip(.55+9*(p.V[:, 2:]+.012), 0, 1); shade(p, np.clip(cs+(lin('#f4fcfc')-cs)*fo[:, None]**1.5, 0, 1))
    pel = np.array((0, .02, .69)); ar = (((-.31, .12, .88), (-.3, .22, .56)), ((.3, -.05, .96), (.16, -.21, 1.04)))
    T_, hs = torso(tuple(pel), ar, .9, sk, fem=1, bulk=.9)
    sp = [(0, .02, .7), (.02, -.14, .66), (.06, -.4, .6), (.14, -.58, .36), (.3, -.66, .13), (.52, -.62, .08), (.7, -.52, .2), (.8, -.46, .34)]; q = spline(sp, 6); u = np.linspace(0, 1, len(q)); rad = np.interp(u, [0, .15, .35, .6, .8, 1], [.142, .165, .132, .085, .055, .034])
    s_ = sculpt([dict(a) for a in T_], .03, 118, 'skin#ffffff', paint=lambda V, N, T: T*np.clip(.97+.05*ripple(V, 9, 3), .85, 1.04)[:, None])
    def tl(V, N, T):
        k = np.clip((V[:, 2]-.05)/.7, 0, 1); return (lin(t2)+(lin(t1)-lin(t2))*k[:, None])*np.clip(1+.25*ripple(V, 5, 3)+.25*np.clip(-N[:, 2], 0, 1), .6, 1.35)[:, None]
    tk = sculpt([L(q, rad, t1, sm=1), E((0, .06, .72), (.145, .11, .09), t1, .05)], .05, 100, 'scale~.22#ffffff', paint=tl, tol=.3); tq = q
    def dn_(P):
        j = np.argmin(((P[:, None]-tq[None])**2).sum(2), 1); return tq[np.minimum(j+1, len(tq)-1)]-tq[np.maximum(j-1, 0)]
    scales(tk, 1500, lambda P: np.clip(.022+.03*(np.interp(np.argmin(((P[:, None]-tq[None])**2).sum(2), 1), range(len(tq)), rad)/.14), .02, .055), dn_, 'gloss#ffffff', lift=.09, tip=1.0)
    # veined tail flukes, hip fins and a pearl girdle
    e = q[-1]; d = q[-1]-q[-3]; d /= np.linalg.norm(d)
    for s in sides():
        w = np.cross(d, (0, -.35, 1)); w /= np.linalg.norm(w); n = np.cross(w, d)
        def fl(a, v, s=s):
            th = (-.12+1.15*v)*s; r = .06+a*(.44+.05*math.sin(v*22))*(.62+.5*math.sin(min(1, .25+v)*math.pi*.75)); return tuple(e-d*.03+(d*math.cos(th)+w*math.sin(th))*r+n*(.09*a*a+.018*math.sin(v*20)*a))
        p = sheet(fl, 9, 20, 'leaf#ffffff', .004); r = np.linalg.norm(p.V-e, axis=1)/.5; shade(p, np.clip(lin(t1)+(lin('#a8f0d8')-lin(t1))*np.clip(r, 0, 1)[:, None]**1.3, 0, 1)); [tube([fl(a, v) for a in (0, .3, .65, .97)], [.0095, .007, .0035], 'scale~.22'+t2, 5, 2) for v in np.linspace(.05, .97, 8)]
        sheet(lambda a, v: (s*(.135+.13*a), -.06-.2*v+.05*a, .68-.05*v-.11*a+.02*math.sin(v*18)*a), 5, 10, 'leaf#48c0a8', .003)
    [ball(.0135, (.148*math.sin(a), .035-.118*math.cos(a), .765+.016*math.cos(a*3)), 'gloss#f8f2ea', seg=10, rows=7) for a in np.arange(26)*TAU/26]
    for s in sides():
        with at(s*.058, -.128, .982, (68, 0, s*10)):
            p = sheet(lambda a, v: ((.012+.058*v)*math.sin((a-.5)*2.7), (.012+.058*v)*math.cos((a-.5)*2.7)-.03, .026*math.sin(v*math.pi*.8)+.0028*math.cos((a-.5)*46)*v), 34, 5, 'gloss#e8a0b8', .004)
    cord([(.09*math.sin(a)*(1+.0*a), .02-.075*math.cos(a), 1.1+.02*math.cos(a)) for a in np.arange(20)*TAU/20], .0035, 'cloth~.1#e8d8a8', closed=True, sm=1, seg=5); ball(.012, (0, -.063, 1.115), 'gem#40c0e0', s=(1, .6, 1.2), seg=12, rows=8)
    c, ro = (0, -.005, 1.295), (3, 4, 16); head(c, .212, sk, '#1f8a7a', '#8a2c14', ro, fem=1, lip='#c8485a', neck=.042); cap_hair(c, .212, hr, 'long', 60, .36, ro, puff=1.07)
    # hair falling in waves over the back and one shoulder
    g = np.random.default_rng(5); MH = []
    for i in range(64):
        a = g.uniform(-1.9, 1.9); b = np.array((.085*math.sin(a), .03+.085*abs(math.cos(a)), 1.32)); f = i % 5 == 0; m_ = b+np.array((.07*math.sin(a), .06, -.24)); t = b+np.array((.11*math.sin(a)+.02*g.normal(), .1+.03*g.normal(), -.5-.12*g.random())); ph = g.uniform(0, 6); Q = [b, (b+m_)/2+[.018*math.sin(ph), .02, 0], m_+[.022*math.cos(ph), .015, 0], (m_+t)/2+[.024*math.sin(ph+2), .012, 0], t]; MH.append(Q)
    hair(MH, .05, ('#8a2412', '#e2683c'), (0, .02, 1.1), vary=.25)
    with at(*c, rot=ro):
        extr(star(5, .036, .016), .012, (-.075, -.075, .05), 'gloss#f08a4a', b=.005, rot=(0, 0, -45)); [ball(.0095, (.085*math.sin(a), -.09*math.cos(a), .075), 'gloss#f8f2ea', seg=9, rows=6) for a in np.linspace(-.55, 1.3, 9)]
    (wr, dr), (wl, dl) = hs; hand(wr, (-.1, .15, -1), (-.2, -.98, -.1) if False else (0, 1, .15), .86, sk, (8, 10, 8), -1); hand(wl, dl, (.5, -.45, .75), .86, sk, (26, 34, 20), 1)
    # conch raised in her left hand
    with at(.07, -.275, 1.075, (0, 40, 30), .8):
        tube([(.07*(1-t/22)**1.1*math.cos(t), .07*(1-t/22)**1.1*math.sin(t), .0052*t) for t in np.linspace(0, 21, 70)], [.056, .046, .03, .017, .004], 'gloss#f0d0b0', 11, 0); sheet(lambda a, v: (.05+.07*v+.02*math.sin(a*3), .03-.13*a, -.03+.06*math.sin(v*2.6)-.02*a), 8, 6, 'gloss#f0a0a0', .006)
    for x, y, z, a in ((-.32, -.32, .46, 20), (.5, -.1, .44, 60)):
        extr(spline(star(5, .085, .034), 3, True), .022, (x, y, z), 'gloss#e8743a', 'xy', b=.01, rot=(rand(8, 20), rand(-12, 12), a))
    [tube([(x, y, .0), (x+.03, y-.05, .12), (x-.02, y-.07, .24), (x+.03, y-.06, .34)], [.018, .02, .014, .002], 'leaf#3a7a4a', 6, 5, flat=.25) for x, y in ((-.95, .1), (-.9, .2), (-.82, .34), (.98, -.12), (1.02, .02), (.3, .72), (.2, .76))]; [lathe([(.03, 0), (.022, .025), (.01, .035), (.008, .028), (0, .026)], (x, y, z), 'stone#c8c0b0', 9, (rand(-20, 20), rand(-20, 20), 0), flute=(5, .1)) for x, y, z in ((-.5, -.2, .32), (-.56, -.26, .28), (-.44, -.3, .33), (.62, .1, .4), (.7, .04, .37), (.34, -.5, .2), (-.75, -.12, .24))]


@asset('creatures', 'kraken-tentacles-ship', MY+' naval-combat', 'sea monster boss octopus')
def _():
    c, p_, w = '#6a2a4a', '#e8b0a0', 'wood#6a4428'
    # heaving sea with foam where hull and arms break it
    nx = 84; X, Y = np.meshgrid(np.linspace(-1, 1, nx), np.linspace(-1, 1, nx)); r = np.sqrt(X**2+Y**2); k = r <= 1.0
    G = lambda P: .1*ripple(P, 1.3, 3)+.05*ripple(P, 3.4, 7)
    A = [(1.55, .15), (-1.5, .35), (1.05, -1.35), (-1.0, -1.45), (.95, 1.5), (-.9, 1.55), (1.75, -.75), (-1.8, -.6)]
    th = np.linspace(0, TAU, 73)[:-1]; V = [(0, 0, 0)]+[(3.0*q*math.cos(a), 3.0*q*math.sin(a), 0) for q in np.linspace(.05, 1, 22) for a in th]; F = [(0, 1+j, 1+(j+1) % 72) for j in range(72)]+[t for i in range(21) for j in range(72) for t in ((1+i*72+j, 1+(i+1)*72+j, 1+(i+1)*72+(j+1) % 72), (1+i*72+j, 1+(i+1)*72+(j+1) % 72, 1+i*72+(j+1) % 72))]; V = np.array(V); d = np.min([np.hypot(V[:, 0]-x, V[:, 1]-y) for x, y in A], axis=0); d2 = np.minimum(d-.2, np.hypot(V[:, 0]/.62, V[:, 1]/1.85)*.6-.6); V[:, 2] = G(V)+.05*np.exp(-(d2/.12)**2); fo = np.clip(np.exp(-(d2/.13)**2)*(1+.8*ripple(V, 9, 2))+np.clip((V[:, 2]-.11)*7, 0, .8), 0, 1); emit(V, F, 'gloss#ffffff', soft=75, tint=np.clip(lin('#12586e')*(1+2.2*V[:, 2:3])*(1-fo[:, None])+lin('#eef6f6')*fo[:, None], 0, 1)); m = 1+21*72; n = len(V); E_ = V[m:]; emit(np.vstack([E_, E_*[1, 1, 0]-[0, 0, .3]]), [t for j in range(72) for t in ((j, 72+j, 72+(j+1) % 72), (j, 72+(j+1) % 72, (j+1) % 72))], 'gloss#124e62', soft=60)
    # galleon heeling in the grip: strakes, gun ports, stern castle, rig
    with at(0, 0, .12, (4, 11, 3)):
        W = lambda y: .44*np.interp(y, [-1.6, -1.35, -.9, -.2, .6, 1.2, 1.45], [.03, .38, .8, 1, 1, .86, .72]); S_ = lambda y: .4+.16*(y/1.5)**2*(1.6 if y > 0 else 1.1)+.0
        ys = np.linspace(-1.6, 1.45, 16); hb = [[(x*W(y)*(math.sin(min(1, .12+v*1.05)*math.pi/2)**.55), y-(.12*(1-v) if y < -1 else 0)*-1, -.32+(S_(y)+.32)*v) for x, v in [(-1, q) for q in (1, .8, .6, .4, .2, .05, 0)]+[(1, q) for q in (0, .05, .2, .4, .6, .8, 1)]] for y in ys]; loft(hb, w, soft=40, grain='y')
        for s in sides():
            for v in (.42, .62, .8, 1.0):
                tube([(s*(W(y)*(math.sin(min(1, .12+v*1.05)*math.pi/2)**.55)+.006), y+(.12*(1-v) if y < -1 else 0), -.32+(S_(y)+.32)*v) for y in ys], .02 if v == 1 else .013, 'wood#3a2416' if v != .8 else 'gold', 5, 0)
            for y in np.linspace(-.85, .85, 6):
                x = s*(W(y)*.985); z = -.32+(S_(y)+.32)*.7; box(.02, .13, .12, (x, y, z-.05), 'black', b=0); box(.015, .14, .1, (x+s*.05, y, z+.07), 'wood#8a2a20', (0, s*-62, 0), b=0); lathe([(0, 0), (.03, 0), (.026, .11), (.032, .115), (.018, .12), (0, .1)], (x-s*.02, y, z), 'iron', 12, (0, s*90, 0))
        boards(.78, 2.2, 9, .02, (0, .05, .36), 'wood#9a6c42', along='y')
        box(.62, .62, .3, (0, 1.12, .52), w, b=.02); [box(.05, .02, .13, (x, 1.44, .6), 'glow#ffc860*1.3', b=0) for x in np.linspace(-.2, .2, 5)]; box(.68, .68, .03, (0, 1.12, .82), 'wood#3a2416', b=.006); [rod((x*.31, y, .84), (x*.31, y, .95), .01, 'gold', seg=6) for x in sides() for y in np.linspace(.82, 1.42, 6)]; [tube([(s*.31, .8, .95), (s*.31, 1.44, .95)], .013, 'wood#3a2416', 6, 0) for s in sides()]; lamp(.2, (0, 1.47, .9))
        tube([(0, -1.45, .55), (0, -2.05, .85)], [.035, .015], 'wood#4a2c1a', 9, 0)
        for y, h, t in ((-.75, 1.75, 0), (.1, 2.15, 1), (.85, 1.4, 0)):
            tube([(0, y, .2), (0, y, h)] if not t else [(0, y, .2), (0, y, 1.45)], [.045, .025], 'wood#4a2c1a', 12, 0); K = ((.42, .52),) if t else ((.36, .62), (.76, .42))
            for f, wd in K:
                z = .3+(h-.3)*f+.35*(1-f); tube([(-wd, y-.04, z+.36), (wd, y-.04, z+.36)], .016, 'wood#4a2c1a', 8, 0); sheet(lambda a, v: ((a-.5)*2*wd*(1+.1*v), y-.06-.17*math.sin(math.pi*v)*(1-.55*(2*a-1)**2), z+.35-.42*v+.03*(1-(2*a-1)**2)*(v > .9)), 12, 7, 'canvas#e4d8bc', .006); [tube([((a-.5)*2*wd*1.005, y-.072, z+.35), ((a-.5)*2*wd*1.02, y-.072-.0*a, z+.33)], .006, 'rope', 4, 0) for a in np.linspace(.05, .95, 7)]
            [tube([(s*W(y)*.98, y+q*.12, .45), (0, y, h*.92 if not t else 1.42)], .0055, 'rope', 5, 0) for s in sides() for q in (-1, 0, 1)]; not t and lathe([(.07, 0), (.1, .08), (.105, .09), (.09, .09), (.06, .01), (0, .01)], (0, y, h*.86), 'wood#6a4428', 14)
        # snapped mainmast hangs by its rigging
        [tube([(0, .1, 1.45), (.02*math.cos(a), .1+.02*math.sin(a), 1.53+.05*math.sin(a*3))], [.02, .001], 'wood#c8a070', 5, 0) for a in np.arange(7)*TAU/7]; tube([(.04, .12, 1.42), (.75, .3, .95)], [.03, .018], 'wood#4a2c1a', 10, 0); sheet(lambda a, v: (.25+.42*a+.1*v, .22+.1*a+.05*math.sin(a*7+v*3), 1.22-.28*a-.42*v*(1-.3*a)+.04*math.sin(a*9)), 9, 7, 'canvas#d8caa8', .005)
        sheet(lambda a, v: (.0+.03*math.sin(a*8), -.75+.34*a, 1.76-.0*a-.16*v*(1-.35*a)), 9, 2, 'cloth#a8241c', .005)
    # tentacles: tapering arms with two rows of cupped suckers, wrapped over the hull
    def arm(P, r, ns, up, seed):
        q = spline(P, 6); n = len(q); t = np.linspace(0, 1, n); R_ = r*(1-t)**.75*.94+r*.06; T = np.gradient(q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; u = np.array(up, float)-T[0]*(np.array(up, float) @ T[0]); u /= np.linalg.norm(u); U = []
        for d in T:
            u = u-d*(u @ d); u = u/np.linalg.norm(u); U.append(u)
        U = np.array(U); W_ = np.cross(T, U); a = np.arange(16)*TAU/16; V, Cc = [], []
        for i in range(n):
            for x in a:
                und = max(0, math.cos(x)); rr = R_[i]*(1-.2*und**4)*(1+.035*math.sin(i*1.9+seed)); V.append(q[i]+(U[i]*math.cos(x)+W_[i]*math.sin(x))*rr); Cc.append(lin(c)*(.72+.5*(1-und)*(.6+.4*math.sin(i*1.3+x*3+seed)))*(1-und**.7)+lin(p_)*und**.7)
        F = [z for i in range(n-1) for j in range(16) for z in ((i*16+j, i*16+(j+1) % 16, (i+1)*16+(j+1) % 16), (i*16+j, (i+1)*16+(j+1) % 16, (i+1)*16+j))]; V = np.vstack([V, q[-1:]+T[-1:]*r*.1]); Cc.append(lin(c)); F += [((n-1)*16+j, (n-1)*16+(j+1) % 16, n*16) for j in range(16)]; emit(np.array(V), F, 'gloss#ffffff', soft=80, tint=np.clip(np.array(Cc), 0, 1))
        l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]; z = l[-1]*.03
        while z < l[-1]*.97:
            i = min(n-2, np.searchsorted(l, z)-1 if z > 0 else 0); f = (z-l[i])/(l[i+1]-l[i]+1e-9); R0 = R_[i]*(1-f)+R_[i+1]*f; e = q[i]*(1-f)+q[i+1]*f; sr = R0*.36
            for s in sides():
                N_ = U[i]*.86+W_[i]*s*.5; N_ /= np.linalg.norm(N_); S.stack.append(S.stack[-1] @ frame(e+N_*R0*.84, N_, T[i])); lathe([(sr*.8, 0), (sr*.95, sr*.45), (sr*.5, sr*.4), (0, sr*.12)], m='gloss#f0c8b8', seg=8, axis='x'); S.stack.pop()
            z += max(R0*.9, .045)
    arm([(1.55, .15, -.3), (1.5, .1, .7), (1.0, -.05, 1.15), (.2, -.1, 1.0), (-.45, -.15, .78), (-.68, -.2, .35), (-.5, -.28, .02)], .23, 0, (-1, 0, 0), 1); arm([(-1.5, .35, -.3), (-1.65, .4, .9), (-1.15, .45, 1.6), (-.3, .5, 1.25), (.35, .55, .85), (.62, .6, .45), (.6, .7, .1)], .21, 0, (1, 0, 0), 2)
    arm([(1.05, -1.35, -.3), (1.35, -1.45, .8), (1.1, -1.4, 1.75), (.55, -1.3, 2.2), (.3, -1.15, 1.95), (.5, -1.1, 1.7), (.68, -1.2, 1.85)], .2, 0, (-1, 0, .2), 3); arm([(-1.0, -1.45, -.3), (-1.25, -1.35, .55), (-.9, -1.15, 1.0), (-.25, -1.0, .95), (.3, -.95, .72), (.48, -.95, .4)], .18, 0, (1, 0, 0), 4)
    arm([(.95, 1.5, -.3), (1.35, 1.55, .9), (1.45, 1.4, 1.9), (1.0, 1.25, 2.5), (.55, 1.25, 2.35), (.6, 1.3, 2.05), (.85, 1.32, 2.12)], .2, 0, (-1, 0, .1), 5); arm([(-.9, 1.55, -.3), (-1.3, 1.6, .5), (-1.55, 1.5, 1.2), (-1.35, 1.4, 1.75), (-1.0, 1.4, 1.65), (-1.02, 1.42, 1.38)], .17, 0, (1, 0, 0), 6)
    arm([(1.75, -.75, -.3), (2.0, -.8, .4), (2.3, -.95, .85), (2.2, -1.15, 1.2), (1.9, -1.15, 1.1), (1.95, -1.05, .88)], .15, 0, (-1, -.2, 0), 7); arm([(-1.8, -.6, -.3), (-2.05, -.7, .45), (-2.3, -.85, 1.05), (-2.0, -1.0, 1.45), (-1.7, -.98, 1.2), (-1.85, -.92, .98)], .16, 0, (1, -.2, 0), 8)
    # the beast's brow and burning eyes rise beside the hull
    sculpt([E((-1.95, .75, .12), (.55, .62, .5), c), E((-2.1, 1.05, .3), (.45, .5, .52), c, .2), C((-1.6, .42, .32), (-1.72, .95, .42), .12, .14, c, .1)]+[cut(E((-1.5, y, .24), (.12, .13, .11)), .03) for y in (.4, .92)], .12, 76, 'gloss#ffffff', relief=lambda V, N: .012*ripple(V, 7, 3), paint=lambda V, N, T: T*np.clip(1+.4*ripple(V, 4, 5), .5, 1.5)[:, None], clip=((-9, -9, -.3), (9, 9, 9)))
    for y in (.4, .92):
        ball(.13, (-1.57, y, .24), 'glow#ffc030*.95', seg=22, rows=14); ball(.07, (-1.455, y, .24), 'black', s=(.35, .32, 1.3), rot=(0, 0, 0), seg=14, rows=9)
    [ball(rand(.015, .04), (x+rand(-.3, .3), y+rand(-.3, .3), rand(.2, .5)), 'snow', seg=6, rows=4) for x, y in A for _ in range(4)]


@asset('creatures', 'pegasus-white', MY+' open-world-adventure', 'fantasy winged horse')
def _():
    c, g_, mn = '#f2efe9', '#b8b0ac', 'hair#ddd6e6'
    P = [L([(0, .6, 1.2), (0, .28, 1.17), (0, -.12, 1.17), (0, -.42, 1.24)], [.2, .225, .235, .215], c), E((0, .1, 1.05), (.17, .34, .13), c, .07), L([(0, -.38, 1.34), (0, -.58, 1.62), (0, -.74, 1.86)], [.2, .14, .1], c, .1), E((0, -.8, 1.92), (.082, .11, .1), c, .05), L([(0, -.84, 1.9), (0, -1.0, 1.76), (0, -1.1, 1.66)], [.08, .058, .05], c, .04), E((0, -1.125, 1.635), (.05, .045, .046), g_, .025), E((0, -.8, 1.85), (.07, .085, .08), c, .04)]+mir(E((.055, -.88, 1.93), (.024, .04, .02), c, .015), E((.13, .57, 1.17), (.11, .19, .2), c, .07), E((.11, -.36, 1.16), (.1, .14, .18), c, .06), cut(E((.024, -1.158, 1.655), (.011, .017, .013)), .005))+[cut(C((-.04, -1.15, 1.612), (.04, -1.15, 1.612), .005, .005), .005)]; F_ = []
    for s in sides():
        for hind in (0, 1):
            a, p, d = leg4(s, .12, .57 if hind else -.36, 1.16 if hind else 1.12, .05, c, g_, hind, swing=(.12 if (s > 0) ^ hind else -.06), lift=.34 if s < 0 and not hind else 0); P += a; F_.append((p, d))
    s_ = sculpt(P, .055, 138, 'skin~4#ffffff', relief=lambda V, N: .003*ripple(V, 8, 3), paint=lambda V, N, T: T*np.clip(.97+.05*ripple(V, 5, 5)-.12*np.clip(-N[:, 2], 0, 1), .75, 1.02)[:, None]); [hoof(p, d, .043, 'gold') for p, d in F_]; hairs(s_, 110, .12, .026, lambda P: np.tile([0, .25, -1], (len(P), 1)), .1, 'hair#ffffff', where=lambda P: P[:, 2] < .26)
    eyes(.069, -.905, 1.915, .017); [sheet(lambda u, v: (s*(.04+.012*math.sin(v*math.pi)+.012*u), -.74-.012*math.sin(math.pi*v)*0+(v-.5)*.055*math.sin(math.pi*(.2+.8*(1-u)))**.8, 1.99+.14*u), 7, 5, 'skin~4'+c, .008) for s in sides()]
    # flowing mane, forelock and tail in wavy locks
    MN = []; g = np.random.default_rng(6); nk = spline([(0, -.72, 2.0), (0, -.6, 1.87), (0, -.46, 1.66), (0, -.3, 1.46)], 10)
    for i in range(64):
        t = i/63; b = nk[int(t*(len(nk)-1))]; s = 1 if i % 3 else -1; l = .3+.16*math.sin(t*math.pi)+.05*g.random(); ph = g.uniform(0, 6); Q = [b, b+[s*.07, .05, .02], b+[s*(.13+.02*math.sin(ph)), .13, -l*.38], b+[s*(.14+.03*math.sin(ph+2)), .2+.03*math.cos(ph), -l*.75], b+[s*.15, .29, -l]]; MN.append(Q)
    [tube([(x*.5, -.76, 2.02), (x, -.87, 2.0), (x*1.2, -.95, 1.9+.02*math.sin(x*200))], [.012, .015, .001], mn, 6, 4, flat=.5) for x in np.linspace(-.035, .035, 6)]
    TL = []
    for i in range(44):
        a = i*2.4; r = .035*math.sqrt(i/44); ph = g.uniform(0, 6); x, z = r*math.cos(a), r*math.sin(a); TL.append([(x, .76, 1.28+z), (x*2.2, .95, 1.27+z*1.5), (x*3.5+.02*math.sin(ph), 1.1, 1.02+z), (x*4+.04*math.sin(ph+1), 1.2+.03*math.cos(ph), .7+z), (x*3.5+.05*math.sin(ph+2), 1.34, .42+.12*g.random())])
    hair(MN, .075, ('#d6cce4', '#ffffff'), (0, -.5, 1.6)); hair(TL, .085, ('#d6cce4', '#ffffff'), (0, 1.1, .9))
    for s in sides():
        q = spline([(s*.17, -.24, 1.36), (s*.42, -.12, 1.8), (s*.8, .0, 2.2), (s*1.25, .1, 2.36)], 5)
        wing_of(q, s, ((1.12, .18, ('#e6e2ee', '#ffffff'), .0), (.74, .155, ('#f0ecf4', '#ffffff'), .022), (.45, .135, ('#faf8fc', '#ffffff'), .042), (.25, .1, ('#ffffff', '#ffffff'), .058)), 13, 86, 10, back=.45, up=(0, -1, .1), bone='skin~4'+c, r=(.095, .032))
    # golden bridle and breast collar with a star jewel
    for P_, r in (([(.055*math.sin(a), -1.035-.03*math.cos(a), 1.725+.056*math.cos(a)) for a in np.arange(20)*TAU/20], .0085), ([(.085*math.sin(a), -.8+.015*math.cos(a), 1.92+.103*math.cos(a)) for a in np.arange(22)*TAU/22], .0085), ([(.228*math.sin(a), -.44-.13*math.cos(a)*(math.cos(a) > 0)+.05, 1.25+.05*(1-math.cos(a))) for a in np.arange(30)*TAU/30], .015)):
        tube(P_, r, 'gold', 7, 0, True, flat=.6)
    [tube([(s*.06, -1.03, 1.74), (s*.083, -.83, 1.87)], .0075, 'gold', 7, 0) for s in sides()]; extr(star(6, .05, .025), .014, (0, -.65, 1.21), 'gold', b=.004); ball(.02, (0, -.662, 1.21), 'gem#60a8f0', s=(1, .6, 1), seg=14, rows=9)


@asset('creatures', 'gargoyle-perched', MY+' stealth-action', 'stone gothic statue wings')
def _():
    st = '#8f8c84'; m = 'stone~.5#ffffff'
    # gothic plinth: moulded courses, pointed arches, crockets
    for r, z, h, b in ((.5, 0, .1, .02), (.45, .1, .07, .02), (.38, .17, .4, .008), (.44, .57, .06, .015), (.49, .63, .09, .02)):
        box(r*2, r*2, h, (0, 0, z), 'stone~.5#87847c', b=b)
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            for x in (-.19, .19):
                ar = [(.12*t-.0, .17+.15*math.sin(math.acos(max(-1, min(1, t*.5+.5))))) for t in (1,)]; o = [(-.13, 0), (.13, 0), (.13, .14), (.1, .22), (.05, .285), (0, .32), (-.05, .285), (-.1, .22), (-.13, .14)]; extr(o, .02, (x, -.385, .207), 'stone~.5#5a5852', b=0); tube([(x+a, -.392, .2+b) for a, b in o[2:]+[(-.13, 0)]] if False else [(x-.13, -.395, .205), (x-.13, -.395, .34), (x-.1, -.395, .42), (x, -.395, .525), (x+.1, -.395, .42), (x+.13, -.395, .34), (x+.13, -.395, .205)], .014, 'stone~.5#9a978e', 7, 0); extr(circ(.032, 14, x, .44), .02, (0, -.395, 0), 'stone~.5#9a978e', b=.004)
            [ball(.026, (x, -.5, .675), 'stone~.5#9a978e', seg=9, rows=6) for x in np.linspace(-.4, .4, 7)]
    # crouched beast, hands gripping the ledge
    z0 = .72; o = (0, .12, z0+.22)
    P, hs = torso(o, (((-.38, -.1, z0+.36), (-.24, -.38, z0+.13)), ((.38, -.1, z0+.36), (.24, -.38, z0+.13))), .84, st, bulk=1.25)
    P = [dict(q) for q in P]
    # lean the trunk forward over the ledge
    for s in sides():
        P += [L([(s*.12, .16, z0+.2), (s*.29, -.12, z0+.4), (s*.33, -.2, z0+.42)], [.12, .1, .082], st, .05), L([(s*.33, -.2, z0+.42), (s*.3, .06, z0+.2), (s*.29, .1, z0+.1)], [.078, .068, .05], st, .03), L([(s*.29, .12, z0+.08), (s*.3, -.08, z0+.045), (s*.31, -.2, z0+.035)], [.05, .055, .045], st, .03)]
        for x in (-.05, 0, .05):
            P += [L([(s*.31+x, -.2, z0+.04), (s*.31+x*1.5, -.29, z0+.05), (s*.31+x*1.7, -.35, z0+.02)], [.028, .025, .02], st, .015), L([(s*.24+x*.8, -.38, z0+.1), (s*.24+x*1.1, -.45, z0+.085), (s*.24+x*1.2, -.49, z0+.0)], [.026, .023, .018], st, .015)]; tube([(s*.31+x*1.7, -.35, z0+.025), (s*.31+x*1.8, -.4, z0+.04), (s*.31+x*1.8, -.435, z0+.0)], [.018, .013, .001], 'stone~.5#6a675f', 8, 3); tube([(s*.24+x*1.2, -.49, z0+.01), (s*.24+x*1.2, -.505, z0-.04), (s*.24+x*1.2, -.49, z0-.09)], [.017, .012, .001], 'stone~.5#6a675f', 8, 3)
    P += [L([(0, .24, z0+.16), (.14, .4, z0+.1), (.36, .38, z0+.07), (.46, .14, z0+.06), (.47, -.12, z0+.05)], [.07, .05, .038, .03, .018], st, .05)]
    wea = lambda V, N, T: T*np.clip(.9+.16*ripple(V, 7, 3)-.28*np.clip(-N[:, 2], 0, 1)+.12*np.clip(N[:, 2], 0, 1), .45, 1.12)[:, None]*np.where((ripple(V, 5, 8) > .45)[:, None] & (N[:, 2:] > .2), lin('#a8b890')/lin('#8f8c84')*.9, 1); chip = lambda V, N: .003*ripple(V, 22, 4)-.006*np.clip(ripple(V, 9, 9)-.55, 0, 1)
    sculpt(P, .035, 128, m, relief=chip, paint=wea); extr(spline([(-.0, -.05), (.1, 0), (0, .05), (.02, 0)], 2, True), .025, (.47, -.16, z0+.03), 'stone~.5#7a776f', 'xy', rot=(0, 0, -90), b=.006)
    # snarling head: brow, snub muzzle, fangs, ram horns, bat ears
    with at(0, -.1, z0+.83, (16, 0, -12)):
        sculpt([E((0, .02, .03), (.115, .13, .115), st), L([(0, -.06, -.01), (0, -.16, -.025)], [.085, .066], st, .04), L([(-.09, -.0, -.06), (-.05, -.13, -.1), (0, -.165, -.1), (.05, -.13, -.1), (.09, 0, -.06)], [.032, .03, .03, .03, .032], st, .02), C((0, .06, -.04), (0, .12, -.17), .1, .12, st, .05), E((0, -.215, .005), (.034, .028, .024), st, .015)]+mir(L([(.018, -.155, .055), (.06, -.13, .085), (.105, -.06, .095)], [.024, .032, .022], st, .015), E((.075, -.085, -.02), (.04, .045, .035), st, .02), cut(E((.05, -.128, .04), (.03, .035, .021), rot=(0, -18, 0)), .006), cut(E((.014, -.243, .002), (.008, .012, .008)), .003))+[cut(B((0, -.19, -.065), (.1, .12, .028), .01), .008)], .025, 86, m, relief=lambda V, N: .0022*ripple(V, 30, 4)+.0035*np.sin(V[:, 1]*170)*np.exp(-((V[:, 1]+.14)/.03)**2)*(V[:, 2] > .0)*(np.abs(V[:, 0]) < .05), paint=wea)
        [ball(.017, (s*.05, -.108, .042), 'glow#ff7a28*1.1', seg=14, rows=9) for s in sides()]; [lathe([(.0085, 0), (.006, .02), (0, .04)], (s*x, -.2+abs(x)*.5, -.055 if up else -.088), 'stone~.5#b8b4a8', 8, (180 if up else 0, 0, 0)) for s in sides() for x, up in ((.032, 1), (.045, 0), (.014, 1))]
        for s in sides():
            q = spline([(s*.07, .0, .11), (s*.13, .05, .2), (s*.2, .14, .19), (s*.22, .16, .09), (s*.19, .09, .04), (s*.18, .03, .07)], 6); tube(q, [.036*(1-(i/len(q))**1.6)*(1+.08*math.sin(i*2.1))+.002 for i in range(len(q))], 'stone~.5#7a776f', 12, 0); sheet(lambda u, v: (s*(.1+.15*u), .02-.03*math.sin(math.pi*v)+.03*u, .03+.1*u+(v-.5)*.1*math.sin(math.pi*(.18+.82*(1-u)))), 7, 6, 'stone~.5#8f8c84', .01)
    for s in sides():
        batwing(s, (s*.12, .2, z0+.58), (s*.34, .4, z0+.95), (s*.5, .3, z0+1.32), ((s*.95, .42, z0+.92), (s*.8, .5, z0+.5), (s*.52, .52, z0+.24)), (s*.12, .3, z0+.3), 'stone~.5#ffffff', ('#7a776e', '#98958c'), '#8a877e', .034, .12, bm='stone~.5#ffffff', bow=.1, n=7)
    [blob(rand(.02, .05), (x, y, z), 'leaf#6a8a48', (1.4, 1.2, .3), n=.35, sub=1) for x, y, z in ((-.4, -.3, .72), (.42, .3, .72), (-.35, .42, .72), (.44, -.05, .715), (-.44, .1, .57+.06), (-.2, .44, .72))]


@asset('creatures', 'yeti-snow-beast', MY+' survival-crafting', 'abominable snowman mountain')
def _():
    f, sk = '#f6f9fc', '#7c93ac'
    o = (0, .06, 1.02); T_, hs = torso(o, (((-.66, .02, 1.12), (-.62, -.34, .74)), ((.62, -.1, 1.62), (.6, -.42, 2.02))), 1.32, f, bulk=1.5, belly=.8)
    P = [dict(q) for q in T_]+[E((0, .14, 1.62), (.36, .22, .26), f, .1), E((0, .06, 1.02), (.3, .23, .2), f, .1)]
    for s, y in ((-1, -.12), (1, .1)):
        P += [L([(s*.18, .05, .95), (s*.27, y-.06, .56), (s*.27, y+.02, .16)], [.2, .165, .12], f, .08), E((s*.28, y-.08, .08), (.12, .21, .08), sk, .05)]+[E((s*.28+x, y-.27+abs(x-.0)*.3, .055), (.034, .05, .042), sk, .015) for x in (-.085, -.03, .03, .085)]; [tube([(s*.28+x, y-.3+abs(x)*.3, .065), (s*.28+x, y-.35+abs(x)*.3, .06), (s*.28+x, y-.38+abs(x)*.3, .015)], [.02, .015, .001], 'bone#3a3a42', 8, 3) for x in (-.085, -.03, .03, .085)]
    P += [E((0, -.18, 1.46), (.17, .05, .13), sk, .03)] if False else []
    s_ = sculpt(P, .06, 118, 'skin~4#ffffff', relief=lambda V, N: .008*ripple(V, 9, 3)*(V[:, 2] > .2), paint=lambda V, N, T: T*np.clip(.9+.14*ripple(V, 4, 5)-.2*np.clip(-N[:, 2], 0, 1), .6, 1.05)[:, None])
    def dn(P):
        # fur hangs from the shoulders and parts along the raised arm
        d = np.stack([P[:, 0]*.35, -.1*np.sign(.1-P[:, 1]), -1+0*P[:, 0]], 1); return d
    hairs((s_[0], s_[1], s_[2], np.clip(s_[3]*1.3, 0, 1)), 1700, .2, .05, dn, .13, 'leaf#ffffff', where=lambda P: P[:, 2] > .2, tips=1.12, root=.86); hairs((s_[0], s_[1], s_[2], np.clip(s_[3]*1.15, 0, 1)), 700, .13, .03, dn, .2, 'leaf#ffffff', root=.85, where=lambda P: P[:, 2] > .14, seed=9)
    for (w, d), s, n in zip(hs, (-1, 1), ((-.95, .1, .2), (.4, .85, .1))):
        hand(w, d, n, 1.75, sk, (22, 30, 26), s, claw=('bone#3a3a42', 1.35))
    # head: heavy brow, flat nose, roaring mouth with tusks, curled horns, ruff
    with at(0, -.17, 2.0, (6, 0, -8)):
        def fc(V, N, T):
            return T
        h_ = sculpt([E((0, .06, .05), (.185, .18, .2), f), E((0, -.07, -.0), (.135, .11, .155), sk, .03), L([(-.12, -.1, .075), (0, -.165, .065), (.12, -.1, .075)], [.038, .045, .038], sk, .03), E((0, -.175, -.01), (.05, .045, .04), sk, .025), L([(-.1, -.07, -.115), (0, -.15, -.15), (.1, -.07, -.115)], [.055, .06, .055], sk, .03)]+mir(cut(E((.062, -.165, .025), (.034, .04, .024)), .01), cut(E((.02, -.215, -.02), (.013, .015, .011)), .004), E((.035, -.19, -.022), (.022, .02, .018), sk, .01))+[cut(E((0, -.2, -.095), (.075, .11, .042)), .012)], .03, 88, 'skin~3#ffffff', relief=lambda V, N: .003*ripple(V, 26, 3)*(V[:, 1] < -.03))
        eyes(.062, -.142, .026, .021, white='glow#60d0ff*1.1'); ball(.06, (0, -.12, -.095), 'gloss#6a2030', s=(1.1, 1, .6), seg=16, rows=9); tube([(0, -.09, -.12), (0, -.17, -.118), (0, -.215, -.128)], [.03, .032, .012], 'gloss#c86070', 10, 3, flat=.4)
        [lathe([(0, 0), (r, 0), (r*.72, l*.6), (0, l)], (s*x, -.195+x*.55, z), 'bone', 10, (a, 0, 0)) for s in sides() for x, r, l, z, a in ((.052, .014, .07, -.125, 12), (.02, .009, .028, -.128, 8), (.045, .012, .042, -.058, 170), (.016, .009, .024, -.055, 175), (.066, .009, .026, -.066, 170))]
        for s in sides():
            q = spline([(s*.13, .05, .17), (s*.26, .08, .27), (s*.36, .03, .23), (s*.36, -.08, .15), (s*.3, -.14, .19)], 6); tube(q, [.052*(1-(i/len(q))**1.5)*(1+.09*math.sin(i*2.0))+.002 for i in range(len(q))], 'bone#5a5450', 13, 0)
        hairs((h_[0], h_[1], h_[2], np.tile(lin('#f0f4f8'), (len(h_[0]), 1))), 340, .17, .042, lambda P: np.stack([P[:, 0]*2.6, .9+0*P[:, 0], -.9+0*P[:, 0]], 1), .16, 'leaf#ffffff', root=.86, where=lambda P: (P[:, 1] > .0) | (P[:, 2] > .13), tips=1.05); [tube([(.12*math.sin(a), -.05-.1*math.cos(a), -.17+.05*abs(math.sin(a))), (.13*math.sin(a), -.065-.1*math.cos(a), -.25+.04*abs(math.sin(a))), (.11*math.sin(a), -.05-.09*math.cos(a), -.34+.07*abs(math.sin(a)))], [.022, .024, .001], 'leaf'+f, 6, 3, flat=.5) for a in np.linspace(-1.5, 1.5, 17)]
    # snowball boulder held aloft, trampled snow, a broken signpost of ice shards
    c = hs[1][0]+hs[1][1]*.3+np.array((0, -.06, .16)); p = blob(.24, tuple(c), 'snow', n=.12, freq=3, sub=3)
    o_ = spline([(1.0*math.cos(a)*(1+.1*math.sin(a*3)), .85*math.sin(a)*(1+.08*math.cos(a*5)), 0) for a in np.arange(13)*TAU/13], 4, True)[:, :2]; extr(o_, .05, (0, 0, -.035), 'snow', 'xy', b=.02); [blob(rand(.05, .14), (.9*math.cos(a), .75*math.sin(a), .01), 'snow', (1.3, 1, .6), n=.2, sub=2) for a in np.arange(11)*TAU/11]; [crystal(rand(.04, .08), rand(.2, .5), (.78*math.cos(a), .66*math.sin(a), 0), 'gem#a8dcf4', (rand(-22, 22), rand(-22, 22), 0)) for a in (.7, .95, 2.3, 2.5, 2.75, 5.3)]


# ---- planets, aliens
SP = 'space-exploration space-trading-sim space-dogfighting'


@asset('scifi', 'planet-ringed-gas-giant', SP, 'saturn solar system')
def _():
    with at(0, 0, 1.0, (18, 14, 0)):
        # cloud belts sheared by the winds, with a storm oval and its wake
        V, F = geo(32 if S.size else 12); la = V[:, 2]; lo = np.arctan2(V[:, 1], V[:, 0]); d = np.hypot(((lo+1.9+math.pi) % TAU-math.pi)*np.sqrt(1-la*la)/.27, (la+.34)/.12); sw = np.exp(-d*d); wk = np.exp(-((la+.34)/.1)**2)*np.clip(((lo+1.9) % TAU)*1.1, 0, 1)*np.exp(-((lo+1.9) % TAU)*.8)
        e = la+.022*fbm(V*[1, 1, 3.5], 3, 4)+.03*wk*np.sin(lo*16+la*30)+.012*fbm(V*[1, 1, 5], 9, 8, 2)+.05*sw*np.sign(la+.34)
        c = ramp(e, (-1, '#7a6a5c'), (-.86, '#a08a70'), (-.7, '#d8c09a'), (-.6, '#b88a5c'), (-.5, '#ecd8b2'), (-.42, '#c08850'), (-.28, '#a86a3c'), (-.2, '#f0dfc0'), (-.05, '#f6ead0'), (.06, '#e0bc88'), (.13, '#b07040'), (.24, '#c89058'), (.3, '#f0dcb4'), (.42, '#d8b482'), (.5, '#a87a50'), (.58, '#dcc294'), (.72, '#c0a07a'), (.85, '#968470'), (1, '#6f665e'))
        c *= (1+.1*fbm(V*[1, 1, 7], 7, 3)+.05*np.sin(la*95))[:, None]; s2 = np.clip(sw*1.8-.35, 0, 1)[:, None]; c = c*(1-s2)+lin('#c8553a')*(1+.25*np.sin(d*11))[:, None]*s2; emit(V*[.62, .62, .578], F, 'leaf#ffffff', soft=80, tint=np.clip(c, 0, 1))
        # rings: hundreds of ringlets, a dark division, and a scatter of ice boulders
        g = np.random.default_rng(3); n = 88
        for a, b, k, q in ((.76, .885, 8, .55), (.893, 1.105, 15, 1), (1.145, 1.29, 10, .82), (1.325, 1.35, 3, .7)):
            r = np.linspace(a, b, k); br = q*(.68+.32*np.sin(r*160+g.uniform(0, 6))*g.uniform(.5, 1, k)); t = np.arange(n)*TAU/n
            P = np.array([(x*math.cos(u), x*math.sin(u), z) for z in (.0022, -.0022) for x in r for u in t]); N_ = k*n; ix = lambda i, j: i*n+j % n
            T = [w for i in range(k-1) for j in range(n) for w in ((ix(i, j), ix(i+1, j), ix(i+1, j+1)), (ix(i, j), ix(i+1, j+1), ix(i, j+1)))]; T += [(N_+x, N_+z, N_+y) for x, y, z in T]; T += [w for j in range(n) for w in ((ix(k-1, j), N_+ix(k-1, j), N_+ix(k-1, j+1)), (ix(k-1, j), N_+ix(k-1, j+1), ix(k-1, j+1)), (ix(0, j), N_+ix(0, j+1), N_+ix(0, j)), (ix(0, j), ix(0, j+1), N_+ix(0, j+1)))]
            col = np.tile(np.repeat(ramp(br, (.2, '#5a4c40'), (.55, '#a8906e'), (.8, '#dcc8a4'), (1, '#f6ecd8')), n, 0), (2, 1)); emit(P, T, 'leaf#ffffff', soft=50, tint=col)
        for i in range(70):
            u, r = g.uniform(0, TAU), g.choice([.889, 1.125, 1.31, 1.37])+g.normal(0, .009); rock(*(g.uniform(.008, .022, 3)), (r*math.cos(u), r*math.sin(u), g.normal(0, .006)), 'leaf#d8c8ac', cuts=5, sub=1)
        for r, u, z, c, f in ((.052, 2.2, .1, '#b8b0a4', 3), (.034, -.5, -.05, '#c8946a', 5), (.026, 4.0, .16, '#9ab0c0', 4)):
            V, F = geo(8); emit(V*(r*(1+.05*fbm(V, 4, f)))[:, None]+[1.47*math.cos(u), 1.47*math.sin(u), z], F, 'plaster#ffffff', soft=70, tint=np.clip(lin(c)*(1+.45*fbm(V, 3, f+2))[:, None], 0, 1))


@asset('scifi', 'planet-earthlike-clouds', SP+' god-game grand-strategy', 'world ocean continents')
def _():
    R = .6; c0 = np.array([0, 0, .7]); land = lambda d: fbm(d+.12*np.stack([waves(d, 4, 31), waves(d, 4, 32), waves(d, 4, 33)], 1), 1.15, 11, 6)-.2-.5*np.clip(np.abs(d[:, 2])-.9, 0, 1)+1.1*np.clip(-d[:, 2]-.9, 0, 1)*6
    V, F = geo(34 if S.size else 12); V, Fl, Fs = isocut(V, F, land(V)); V /= np.linalg.norm(V, axis=1)[:, None]; k = land(V); la = np.abs(V[:, 2]); mt = np.clip(1-np.abs(fbm(V, 2.6, 5, 3))*4.2, 0, 1)*np.clip(k*4, 0, 1)
    la = la+.07*fbm(V, 2.5, 51, 3); wet = 1.5*fbm(V, 2.2, 21)-1.3*np.exp(-((la-.42)/.13)**2)+1.1*np.exp(-(la/.2)**2)
    col = ramp(wet, (-1.1, '#d8b070'), (-.55, '#c89a5a'), (-.2, '#9a9a50'), (.1, '#5a8a3e'), (.6, '#2f6a34')); col += (ramp(mt, (0, '#6a5a42'), (.7, '#8a7862'), (1, '#e8ecee'))-col)*np.clip(mt*1.7-.35, 0, 1)[:, None]
    ice = np.clip((la-.86+.07*fbm(V, 4, 9))/.04, 0, 1)[:, None]; tun = np.clip((la-.74+.05*fbm(V, 5, 3))/.1, 0, 1)[:, None]; col += (lin('#8a8c72')-col)*tun*.8; col += (lin('#f2f7fa')-col)*ice; col *= (1-.25*np.exp(-np.clip(k, 0, 9)/.02))[:, None]*(1+.16*fbm(V, 11, 2))[:, None]
    emit(V*(R*(1+.012*np.clip(k*12, 0, 1)+.045*mt*(1+.4*waves(V, 18, 4))+.012*ice[:, 0]))[:, None]+c0, Fl, 'plaster#ffffff', soft=80, tint=np.clip(col, 0, 1))
    sea = ramp(-k, (0, '#4ac0c0'), (.035, '#2a90b8'), (.12, '#1a5c98'), (.5, '#0c2f66')); sea += (lin('#e4f0f6')-sea)*np.clip((la-.93+.03*fbm(V, 6, 4))/.02, 0, 1)[:, None]; emit(V*R+c0, Fs, 'gloss#ffffff', soft=80, tint=np.clip(sea, 0, 1))
    # weather: frontal bands, broken cumulus and three cyclones, thick in the middle and feathered at the rim
    def cl(d):
        w = d.copy(); eye = np.zeros(len(d))
        for a, e, r, s in ((-1.25, .42, .36, 1), (-2.3, -.5, .33, -1), (1.2, .5, .34, 1), (2.6, -.4, .3, -1)):
            q = np.array((math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e))); x = np.cross((0, 0, 1), q); x /= np.linalg.norm(x); y = np.cross(q, x); u, v = d @ x, d @ y; h = np.hypot(u, v)/r+(d @ q < 0)*9; th = np.arctan2(v, u); eye += np.exp(-(h*1.15)**2)*(1.25*np.cos(2*(th*s+3.6*np.log(h+.1)))+.35)-1.6*np.exp(-(h*8)**2)
        return .55*fbm(w*[1, 1, 2.6]+.2*np.stack([waves(d, 3, 41), waves(d, 3, 42), 0*la_(d)], 1), 2.3, 17, 5)+.35*np.cos(d[:, 2]*10.5)*.6-.22+eye*.75
    la_ = lambda d: d[:, 2]
    V, F = geo(38 if S.size else 12); V, Fc, _n = isocut(V, F, cl(V)); V /= np.linalg.norm(V, axis=1)[:, None]; k = np.clip(cl(V), 0, 1); u, inv = np.unique(np.asarray(Fc), return_inverse=True); emit(V[u]*(R*(1.026+.017*np.sqrt(k[u])*(1+.35*fbm(V[u], 12, 6))))[:, None]+c0, inv.reshape(-1, 3), 'leaf#ffffff', soft=80, tint=np.clip(ramp(k[u], (0, '#c4d6e4'), (.18, '#eef4f8'), (.5, '#ffffff')), 0, 1))


@asset('scifi', 'moon-cratered', SP, 'planet lunar satellite')
def _():
    g = np.random.default_rng(12); V, F = geo(44 if S.size else 12); r = 1+.012*fbm(V, 2, 3); ma = np.clip((fbm(V, 1.05, 27, 3)-.12)*4, 0, 1); col = lin('#b4b0a8')*(1+.14*fbm(V, 5, 7))[:, None]; col += (lin('#55565a')-col)*(ma*.95)[:, None]; r -= .012*ma
    K = [(s, ) for s in list(g.uniform(.26, .36, 4))+list(g.uniform(.12, .24, 16))+list(g.uniform(.05, .11, 110))]
    for i, (s, ) in enumerate(K):
        z, a = g.uniform(-1, 1), g.uniform(0, TAU); c = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z]); d = np.arccos(np.clip(V @ c, -1, 1))/s; d = d*(1+.05*waves(V, 9/s**.5, i, 3)); w = d < 2.6; fl = -.62 if s > .12 else -1
        x = np.where(d < 1, np.maximum(d**2.4*1.3-1.02, fl)+.02, .28*np.exp(-((d-1)/.3)**2)); r += s*.33*x*w; r += s*.33*.42*np.exp(-(d/.16)**2)*(s > .15)
        rim = np.exp(-((d-1)/.13)**2); col *= (1+.3*rim-.45*(d < .85)*np.clip(1-d, 0, 1)*w)[:, None]
        if i in (5, 9, 14, 30, 48, 70):   # young craters throw bright rays
            x_ = np.cross(c, (.3, .2, .9)); x_ /= np.linalg.norm(x_); th = np.arctan2(V @ np.cross(c, x_), V @ x_); ray = np.clip(np.cos(th*9+2*np.sin(th*4))*.7+.35*np.sin(th*17+i), 0, 1)*np.exp(-d/3.2)*(d > .9)+.7*np.exp(-(d/1.1)**4); col += (lin('#f0ede6')-col)*np.clip(ray*.75, 0, .8)[:, None]
    emit(V*r[:, None]*.6+[0, 0, .68], F, 'plaster~.3#ffffff', soft=60, tint=np.clip(col, 0, 1))


@asset('scifi', 'sun-star-flaring', SP+' god-game', 'solar system star')
def _():
    c0 = np.array([0, 0, .9]); R = .55; V, F = geo(26 if S.size else 10); h = fbm(V+.16*np.stack([waves(V, 5, 1), waves(V, 5, 2), waves(V, 5, 3)], 1), 3.2, 14, 4)+.25*waves(V, 14, 8)
    sp = np.zeros(len(V)); g = np.random.default_rng(8)
    for a, e, s in ((-1.9, .3, .15), (-1.62, .24, .1), (-1.2, -.35, .13), (-2.6, -.2, .1), (.8, .3, .16), (2.0, -.3, .13)):
        q = np.array((math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e))); sp = np.maximum(sp, 1.6*np.exp(-(np.arccos(np.clip(V @ q, -1, 1))/s)**2*(1+.5*waves(V, 11, 5))))
    h = h-sp*2.2; lev = ((-1.7, '#4a0e04*.5'), (-1.15, '#c02c04*.9'), (-.32, '#ff5a08*1.1'), (.12, '#ff8a14*1.25'), (.52, '#ffb52c*1.35'), (9, '#ffe48a*1.6'))
    # the boiling surface is cut along its own temperature lines, coolest first
    P, T, H = V, F, h
    for lo, c in lev:
        if lo < 9:
            P2, up, dn = cut4(P, T, H, lo)
            H2 = P2[:, 3]; Q = P2[:, :3]
        else:
            Q, H2, up, dn = P, H, None, T
        if len(dn):
            u, inv = np.unique(np.asarray(dn), return_inverse=True); n = Q[u]/np.linalg.norm(Q[u], axis=1)[:, None]; emit(n*(R*(1+.018*np.clip(H2[u], -2, 1.5)))[:, None]+c0, inv.reshape(-1, 3), 'glow'+c, soft=80)
        if up is None or not len(up):
            break
        P, H, T = Q, H2, np.asarray(up)
    # prominences: braided magnetic loops rooted by the spots, then the ragged corona
    for a, e, L, w, t in ((-2.75, .75, .34, .3, .3), (-.35, .35, .3, .26, -.5), (2.7, -.1, .22, .2, .9), (-.9, -.8, .26, .24, .2), (.9, .8, .3, .28, -.2), (3.3, -.75, .2, .2, 0)):
        d = np.array((math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e))); u = np.cross(d, (0, .3, 1)); u /= np.linalg.norm(u); v = np.cross(d, u); u = u*math.cos(t)+v*math.sin(t); v = np.cross(d, u)
        for k in range(6):
            f = g.uniform(.62, 1.08); o = g.normal(0, .028, 3); q = [c0+d*(R*math.cos(math.asin(min(.9, w*f/R)))-.02+L*f*math.sin(math.pi*x)**.7*(1+.06*math.sin(x*13+k)))+u*w*f*math.cos(math.pi*x)*1.02+v*(.05*math.sin(x*7+k)+o[0]*4*math.sin(math.pi*x))+o for x in np.linspace(0, 1, 11)]; tube(q, [.02]+[.011+.007*math.sin(x*2.3+k)*(x % 3 > 0) for x in range(9)]+[.02], 'glow'+('#ff4a08*1.2', '#ff8018*1.4', '#ffb840*1.6')[k % 3], 6, 2)
    for i in range(56):
        z = 1-2*(i+.5)/56; a = i*2.39996; ph = math.degrees(math.acos(z)); q = np.array((math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z)); s = rand(.1, .2)*(1.5 if i % 7 == 0 else 1)
        with at(*(c0+q*R*.965), rot=(0, ph, math.degrees(a))):
            flame(s, s*.42, n=3)


@asset('characters', 'alien-grey-visitor', SP+' stealth-action', 'extraterrestrial creature')
def _():
    c, su, dk = '#a4b0a8', '#8f98a6', '#5c6a66'
    A = {-1: ((-.215, .015, .7), (-.255, -.17, .83)), 1: ((.195, .03, .67), (.215, -.05, .455))}
    P = [E((0, .012, .895), (.112, .078, .12), su), E((0, .0, .745), (.082, .064, .1), su, .05), E((0, .008, .63), (.098, .074, .07), su, .04), C((-.1, .012, .955), (.1, .012, .955), .036, .036, su, .04), C((0, .012, .97), (0, .0, 1.09), .038, .03, c, .025)]
    for s in sides():
        e, w = A[s]; P += [L([(s*.11, .012, .955), e, w], [.036, .026, .021], su, .025, sm=3), L([(s*.052, .01, .62), (s*.075, -.028, .35), (s*.08, .02, .09)], [.054, .036, .027], su, .02, sm=3)]
    fo = folds(2, 26, .0035, 4); s_ = sculpt(P, .03, 104, 'skin~3#ffffff', relief=lambda V, N: np.where(V[:, 2] < .985, fo(V, N)*.7+.0022*(np.abs(np.sin(V[:, 2]*58)) > .94)*(V[:, 2] < .6), 0), paint=lambda V, N, T: T*np.clip(1+.2*ripple(V, 9, 3)-.2*np.clip(-N[:, 2], 0, 1), .6, 1.2)[:, None]*np.where(((np.abs(N[:, 0]) > .93) & (V[:, 2] < .6))[:, None], .55, 1))
    # raised piping that follows the body, glowing along the flanks
    for s in sides():
        seam(s_, [(s*.03, -.09, .93), (s*.075, -.07, .87), (s*.07, -.07, .79), (s*.05, -.07, .72)], .0022, 'gloss#3a4450'); seam(s_, [(s*.12, 0, z) for z in np.linspace(.88, .73, 9)], .0026, 'glow#5affc0*.9'); seam(s_, [(s*(.112-.04*t), .0+.02*math.sin(t*3), .6-.44*t) for t in np.linspace(0, 1, 16)], .0022, 'glow#5affc0*.7')
        [seam(s_, [(s*(.068+.055*math.sin(a)), -.01-.055*math.cos(a), z) for a in np.linspace(-1.2, 1.2, 9)], .0028, 'gloss#3a4450') for z in (.41, .385, .36)]
        seam(s_, [(s*(.1+.05*math.sin(a)*0+.02*t), -.045*math.cos(t*3), .985-.05*t) for t in np.linspace(0, 1, 8) for a in (0,)], .0022, 'gloss#3a4450')
    # seams, collar, belt with a pulsing core, chest emblem, cuffs, boots
    torus(.044, .011, (0, .008, 1.0), 'chrome', seg=32, seg2=8); tube([(.094*math.sin(a), .004-.072*math.cos(a), .692+.006*math.cos(a)) for a in np.arange(36)*TAU/36], .0125, 'gunmetal', 8, 0, True, flat=.5); [box(.02, .012, .026, (.092*math.sin(a), .004-.073*math.cos(a), .692), 'steel', (0, 0, math.degrees(a)), b=.002, c=True) for a in (-1.1, -.7, .7, 1.1, 2.2, 3.14, 4.1)]
    lathe([(0, 0), (.026, 0), (.026, .006), (.02, .012), (.017, .012), (.016, .007), (0, .007)], (0, -.066, .698), 'chrome', 28, (90, 0, 0)); ball(.0145, (0, -.074, .698), 'glow#5affc0*1.5', s=(1, .5, 1), seg=16, rows=9)
    [tube([(s*.004+s*.02*t, -.064-.013*math.sin(t*2.4), .94-.045*t) for t in (0, .4, .8, 1.3)], .0022, 'glow#5affc0*1.3', 5, 2) for s in sides()]
    for s in sides():
        lathe([(.03, 0), (.034, .004), (.034, .02), (.029, .026)], (s*.08, .02, .118), 'gunmetal', 20); P = [L([(s*.08, .025, .13), (s*.08, .03, .05), (s*.085, -.02, .035), (s*.09, -.095, .026)], [.03, .034, .034, .026], '#3a424c', .02)]; sculpt(P+[cut(B((0, 0, -.05), (1, 1, .05)), .004)], .02, 40, 'rubber#ffffff'); extr(spline([(-.036, -.12), (.036, -.12), (.04, -.04), (.032, .05), (0, .066), (-.032, .05), (-.04, -.04)], 3, True), .012, (s*.086, 0, 0), 'rubber#20262c', 'xy', b=.003, rot=(0, 0, 0))
        e, w = (np.array(q) for q in A[s]); d = (w-e)/np.linalg.norm(w-e); S.stack.append(S.stack[-1] @ frame(w-d*.02, d, (0, 1, .1))); lathe([(.021, 0), (.027, .003), (.027, .022), (.021, .026)], m='gunmetal', seg=18, axis='x'); S.stack.pop()
    # long three-fingered hands: one open in greeting, one holding a scanner
    def paw(w, d, n, L_, curl, s, sp=.38):
        w, d, n = (np.asarray(q, float) for q in (w, d, n)); d /= np.linalg.norm(d); n -= d*(n @ d); n /= np.linalg.norm(n); x = np.cross(d, n)*s; P = [L([w-d*.01, w+d*.045], [.019, .024], c)]
        for a, l, k in ((-sp, .95, 0), (0, 1.08, 1), (sp, .95, 2), (-1.15, .62, 3)):
            u = d*math.cos(a)+x*math.sin(a); q = [w+d*.035+x*math.sin(a)*.03]
            for i in range(3):
                t = math.radians(curl*(i+.4)); q.append(q[-1]+(u*math.cos(t)-n*math.sin(t))*L_*l*(.42, .33, .27)[i])
            P.append(L(q, [.0105, .009, .0085, .0095], c, .01, sm=3))
        sculpt(P, .01, 54, 'skin~.8#ffffff', paint=lambda V, N, T: T*np.clip(1-.35*np.clip((V-w) @ d*7-.5, 0, 1)+.12*ripple(V, 30, 2), .5, 1.1)[:, None]); return q
    paw(A[-1][1], (-.1, -.12, 1), (.1, 1, .1), .125, 9, 1); paw(A[1][1], (.02, -.5, -.85), (1, .1, 0), .12, 38, -1)
    with at(.196, -.115, .375, (32, 0, 4)):
        lathe([(0, 0), (.011, 0), (.0125, .01), (.0125, .11), (.017, .118), (.017, .136), (.012, .144), (0, .144)], (0, 0, -.06), 'chrome', 24, sm=0); [torus(.0135, .0018, (0, 0, z), 'black', seg=20, seg2=6) for z in (-.03, -.02, -.01, 0)]; ball(.0125, (0, 0, .088), 'glow#5affc0*1.6', seg=16, rows=10); ball(.012, (0, 0, -.062), 'glow#5affc0*1.6', seg=14, rows=8)
    # great domed head with veins, faint cheekbones and wet black eyes
    with at(0, -.004, 1.2, (4, 0, -6)):
        ey = lambda s: E((s*.068, -.108, .012), (.052, .034, .03), rot=(0, s*-30, s*26))
        sculpt([E((0, .035, .095), (.142, .162, .13), c), E((0, -.03, .02), (.112, .112, .11), c, .06), L([(0, -.045, -.06), (0, -.082, -.1)], [.06, .026], c, .055), E((0, -.128, -.03), (.011, .012, .022), c, .02)]+mir(E((.07, -.075, -.03), (.03, .04, .024), c, .04), cut(ey(1), .012), cut(E((.0065, -.139, -.043), (.0034, .006, .005)), .003))+[cut(L([(-.022, -.112, -.079), (0, -.122, -.081), (.022, -.112, -.079)], [.0025, .0032, .0025]), .004)], .03, 104, 'skin~.8#ffffff', relief=lambda V, N: -.0022*np.clip(1-np.abs(ripple(V, 13, 6))*7, 0, 1)*(V[:, 2] > .07)+.0012*np.sin(V[:, 2]*230)*np.exp(-((V[:, 2]-.085)/.02)**2)*(V[:, 1] < -.06), paint=lambda V, N, T: T*(1+.1*ripple(V, 8, 2)-.28*np.clip(1-np.abs(ripple(V, 13, 6))*6, 0, 1)*(V[:, 2] > .05)-.3*np.exp(-np.minimum(np.linalg.norm((V-[.068, -.12, .012])/[.06, .05, .04], axis=1), np.linalg.norm((V-[-.068, -.12, .012])/[.06, .05, .04], axis=1))**4))[:, None])
        for s in sides():
            ball(.05, (s*.0675, -.104, .012), 'gloss#07080c', s=(1.04, .7, .6), rot=(0, s*-30, s*26), seg=32, rows=20)


@asset('creatures', 'alien-blob-three-eyed', SP+' monster-collector 3d-platformer', 'cute monster green')
def _():
    c, d_, b = '#7ed648', '#3f9a2a', '#d4f59a'
    P = [E((0, 0, .27), (.36, .32, .27), c), E((0, 0, .52), (.265, .24, .26), c, .12), E((0, -.1, .27), (.25, .25, .2), b, .06)]
    for s in sides():
        P += [L([(s*.24, -.02, .46), (s*.4, -.06, .44), (s*.47, -.13, .56 if s > 0 else .36)], [.07, .05, .052], c, .06), E((s*.18, -.17, .06), (.12, .15, .07), c, .06)]+[E((s*.18+x, -.29+abs(x)*.35, .045), (.04, .05, .04), c, .025) for x in (-.07, 0, .07)]
        h = np.array((s*.47, -.13, .56 if s > 0 else .36)); P += [L([h, h+np.array(q)*1.0], [.034, .031], c, .02) for q in ((s*.03, -.02, .085 if s > 0 else -.08), (s*.085, -.02, .03 if s > 0 else -.035), (-s*.05, -.03, .07 if s > 0 else -.06))]
    for x, h in ((-.17, .97), (0, 1.12), (.17, .97)):
        P.append(L([(x*.6, 0, .68), (x*.85, .01, .82), (x, -.0, h-.05)], [.05, .03, .036], c, .05))
    P += [L([(0, .24, .22), (0, .4, .14), (.05, .52, .16), (.08, .58, .26)], [.13, .085, .05, .025], c, .08)]
    # an open, laughing mouth is carved in
    mo = [cut(E((0, -.3, .435), (.125, .15, .07)), .02), cut(B((0, -.3, .52), (.2, .2, .05)), .0)]; mo = [cut(E((0, -.285, .43), (.13, .12, .075)), .022)]
    spot = [(.6, .33), (1.35, .42), (2.3, .3), (2.95, .45), (1.95, .55), (.15, .52), (3.6, .28), (-.35, .3), (2.6, .62), (1.0, .62), (1.7, .24)]; sp = np.array([(.34*math.cos(a), .31*math.sin(a), z) for a, z in spot]); sr = np.array([.05, .038, .055, .035, .045, .03, .04, .035, .03, .034, .036])
    def pt(V, N, T):
        T = T*np.clip(1.0-.35*np.clip(-N[:, 2], 0, 1)+.12*np.clip(V[:, 2]-.3, 0, 1)+.08*ripple(V, 5, 3), .5, 1.2)[:, None]
        for q, r in zip(sp, sr):
            n = q-[0, 0, .3]; k = np.clip(1.6-np.linalg.norm(V-q*[1, 1, 1], axis=1)/r*.9, 0, 1); T = T+(lin(d_)-T)*k[:, None]
        m = (np.linalg.norm((V-[0, -.285, .43])/[.132, .122, .077], axis=1) < 1)[:, None]; return np.where(m, lin('#6a1430'), T)
    rl = lambda V, N: sum(.009*np.exp(-(np.linalg.norm(V-q, axis=1)/r)**4) for q, r in zip(sp, sr))+.002*ripple(V, 12, 5)
    sculpt(P+mo, .08, 112, 'gloss#ffffff', relief=rl, paint=pt)
    sculpt([E((0, -.24, .385), (.085, .075, .032), '#ff7a90'), cut(C((0, -.36, .418), (0, -.2, .418), .006), .01)], .02, 34, 'gloss#ffffff'); [lathe([(0, 0), (.0165, 0), (.013, .022), (0, .045)], (s*x, y, z), 'gloss#fffbf0', 12, (r, 0, 0), sm=2) for s in sides() for x, y, z, r in ((.045, -.292, .497, 180), (.085, -.272, .478, 180), (.06, -.297, .366, 0))]
    # eyes with lids, layered iris and highlights
    for x, h, t in ((-.17, .97, 14), (0, 1.12, 0), (.17, .97, -14)):
        with at(x, -.01, h, (0, 0, -t*.8)):
            ball(.086, m='gloss#fbfaf2', seg=30, rows=20); ball(.092, (0, 0, 0), 'gloss'+c, seg=30, rows=10, lo=38, hi=90, rot=(-22, 0, 0)); torus(.091*math.cos(math.radians(38)), .0065, tuple(rotm((-22, 0, 0)) @ np.array((0, 0, .091*math.sin(math.radians(38))))), 'gloss'+d_, rot=(-22, 0, 0), seg=30, seg2=7)
            for r, y, m in ((.05, .073, 'gloss#5a1a8a'), (.0445, .0765, 'gem#b04ae8'), (.026, .0865, 'black')):
                ball(r, (0, -y, -.004), m, s=(1, .32, 1), seg=26, rows=10)
            [box(.0016, .002, .015, (.035*math.sin(a), -.0905, -.004+.035*math.cos(a)), 'gloss#e8a0ff', (0, math.degrees(a), 0), b=0, c=True) for a in np.arange(18)*TAU/18]; ball(.012, (.017, -.092, .02), 'glow#ffffff*1.2', s=(1, .4, 1), seg=12, rows=7); ball(.006, (-.015, -.092, -.018), 'glow#ffffff*1.0', s=(1, .4, 1), seg=9, rows=6)
    # slime puddle, drips and bubbles
    o = spline([(.5*math.cos(a)*(1+.16*math.sin(a*3+1)), .46*math.sin(a)*(1+.13*math.cos(a*4)), 0) for a in np.arange(14)*TAU/14], 4, True)[:, :2]; extr(o, .022, (0, .03, 0), 'gloss#5cc02e', 'xy', b=.01)
    for i in range(16):
        a = i*2.4; r = rand(.42, .62); ball(rand(.012, .034), (r*math.cos(a), r*math.sin(a)+.03, .012), 'gloss#7ed648', s=(1.2, 1.2, .7), seg=14, rows=9)
    [lathe([(0, 0), (.016, .008), (.013, .03), (.004, .06), (0, .075)], p, 'gloss#8ee058', 12, sm=2) for p in ((.44, -.15, .405), (-.5, -.15, .165), (-.53, -.16, .19))]


@asset('scifi', 'astronaut-flag-moon', SP, 'lunar landing planted')
def _():
    CR = ((-.85, .55, .42), (1.05, -.55, .3), (.65, .85, .26), (-1.1, -.75, .2), (.1, -1.02, .13), (-.2, .95, .12), (1.2, .35, .11), (-.45, -.95, .08))
    def H(x, y):
        z = .05*math.sin(x*2.1)*math.cos(y*1.7)+.03*math.sin(x*5+y*3)+.008*math.sin(x*17+y*9)*math.sin(y*21-x*5)
        for cx, cy, r in CR:
            d = math.hypot(x-cx, y-cy)/r; z += .3*r*(((d*d-1)*.75+.3) if d < 1 else .3*math.exp(-((d-1)/.3)**2))
        return z
    def G(x, y):
        k = min(1, math.hypot(x/1.5, y/1.3)); return .15+H(x, y)*(1-k**7)
    # regolith disc, pressed by boot prints
    PR = [(-.12+.21*i, -.62-.05*i+.12*(i % 2), 58) for i in range(5)]+[(-.34-.17*i, -.42+.02*i+.12*(i % 2), 100) for i in range(5)]
    n, m = 104, 46; V = [(0, 0, G(0, 0))]
    for i in range(1, m+1):
        for a in np.arange(n)*TAU/n:
            w = i/m*(1+.035*math.sin(a*3+1)+.025*math.sin(a*7)); x, y = 1.5*w*math.cos(a), 1.3*w*math.sin(a); z = G(x, y)
            for px, py, t in PR:
                c, s = math.cos(math.radians(t)), math.sin(math.radians(t)); u, v = (x-px)*c+(y-py)*s, -(x-px)*s+(y-py)*c; z -= .022*math.exp(-((u/.12)**4+(v/.052)**4))-.012*math.exp(-(((u/.15)**2+(v/.08)**2-1)*3)**2)
            V.append((x, y, z))
    F = [(0, 1+j, 1+(j+1) % n) for j in range(n)]+[t for i in range(m-1) for j in range(n) for t in ((1+i*n+j, 1+(i+1)*n+j, 1+(i+1)*n+(j+1) % n), (1+i*n+j, 1+(i+1)*n+(j+1) % n, 1+i*n+(j+1) % n))]; V = np.array(V); emit(V, F, 'plaster#ffffff', soft=70, tint=np.clip(lin('#aaa79f')*(1+1.6*(V[:, 2:]-.15)+.1*ripple(V, 7, 4)[:, None]), 0, 1)); E_ = V[-n:]; q = len(E_); emit(np.vstack([E_, E_*[.97, .97, 0]]), [t for j in range(q) for t in ((j, q+j, q+(j+1) % q), (j, q+(j+1) % q, (j+1) % q))]+[(q, q+j+1, q+j) for j in range(1, q-1)], 'stone#77746e', soft=40)
    for i in range(34):
        a, r = i*2.4, math.sqrt((i+3)/38); x, y = 1.38*r*math.cos(a), 1.2*r*math.sin(a); s = rand(.02, .055)*(2 if i % 11 == 0 else 1); rock(s*1.3, s, s*.8, (x, y, G(x, y)), 'plaster#8f8c85', (0, 0, rand(0, 360)), sub=2 if s > .06 else 1, cuts=8)
    # flag on its telescopic pole with a stiffened top edge
    fx, fy = .275, -.125; z = G(fx, fy)
    with at(fx, fy, z):
        rod((0, 0, -.05), (0, 0, .95), .017, 'chrome', seg=16); rod((0, 0, .9), (0, 0, 1.75), .012, 'chrome', seg=14); torus(.018, .005, (0, 0, .95), 'gold', seg=18, seg2=7); ball(.02, (0, 0, 1.76), 'gold', seg=16, rows=10); rod((0, 0, 1.7), (.86, 0, 1.7), .008, 'chrome'); lathe([(.06, -.02), (.05, .012), (.02, .035), (.017, .035)], (0, 0, 0), 'plaster#8f8c85', 18)
        fl = lambda u, v, o=0: (.014+.83*u, .02*math.sin(u*13+v*2)*(.35+v)+.012*math.sin(v*9+u*4)*u+o, 1.7-.52*v-.012*abs(math.sin(u*13))*(1-v)); sheet(lambda u, v: fl(u, v), 30, 14, 'cloth#2450b0', .005)
        for o in (-.0055, .0055):
            for R0, R1, ca, sw in ((0, .16, '#f4f4f0', 0), ):
                pts = [(0, 0)]+[tuple(p) for p in star(5, .15, .06)]; V, F = [], []
                S_ = 6
                for k in range(10):
                    a, b = np.array(pts[1+k]), np.array(pts[1+(k+1) % 10]); t0 = len(V)
                    for i in range(S_+1):
                        for j in range(S_+1-i):
                            p = a*i/S_+b*j/S_; V.append(fl(.5+p[0]/.83, .5-p[1]/.52, o))
                    ix = lambda i, j: t0+sum(S_+1-w for w in range(i))+j
                    F += [t for i in range(S_) for j in range(S_-i) for t in ([(ix(i, j), ix(i+1, j), ix(i, j+1))]+([(ix(i+1, j), ix(i+1, j+1), ix(i, j+1))] if i+j < S_-1 else []))]
                emit(V, F if o < 0 else [t[::-1] for t in F], 'cloth'+ca, soft=70)
            for v0 in (.06, .9):
                V = [fl(u, v, o) for u in np.linspace(.01, .99, 31) for v in (v0, v0+.035)]; F = [t for i in range(30) for t in ((2*i, 2*i+1, 2*i+3), (2*i, 2*i+3, 2*i+2))]; emit(V, F if o < 0 else [t[::-1] for t in F], 'cloth#f0c040', soft=70)
    # the astronaut: bulky pleated suit, hard torso with controls, life-support pack, mirrored visor
    ax, ay = -.22, -.12
    with at(ax, ay, G(ax, ay)-.01, (0, 0, 14)):
        w = '#eceae4'; hR, hL = np.array((.42, -.02, 1.3)), np.array((-.33, -.3, 1.7)); P = [E((0, .0, 1.3), (.24, .17, .23), w), E((0, 0, 1.04), (.21, .165, .16), w, .06), E((0, .01, .9), (.215, .175, .13), w, .05)]
        P += [L([(.21, .01, 1.42), (.38, .06, 1.24), hR], [.105, .088, .07], w, .04, sm=3), L([(-.21, .01, 1.42), (-.5, -.04, 1.42), hL+[.0, .03, -.05]], [.105, .088, .07], w, .04, sm=3)]
        for s, yk, ya in ((-1, -.09, -.02), (1, -.05, .1)):
            P.append(L([(s*.11, .01, .86), (s*.135, yk, .5), (s*.14, ya, .2)], [.125, .105, .092], w, .03, sm=3))
        J = [np.array(q) for q in ((.38, .06, 1.24), (-.5, -.04, 1.42), (-.135, -.09, .5), (.135, -.05, .5))]
        def rl(V, N):
            k = np.zeros(len(V))
            for q in J:
                k = np.maximum(k, np.exp(-(np.linalg.norm(V-q, axis=1)/.12)**2))
            return folds(2, 13, .011, 6)(V, N)*(.5+.6*k)+.007*np.abs(np.sin(V[:, 2]*62))*k+folds(0, 25, .005, 3)(V, N)
        sculpt(P, .04, 100, 'cloth#ffffff', relief=rl, tol=.17, paint=lambda V, N, T: T*np.clip(1-.3*np.clip(.7-V[:, 2], 0, 1)+.05*ripple(V, 6, 2), .6, 1.05)[:, None])
        for s, ya in ((-1, -.02), (1, .1)):
            lathe([(.098, 0), (.106, .008), (.106, .035), (.098, .042)], (s*.14, ya, .2), 'steel', 26); sculpt([L([(s*.14, ya+.02, .22), (s*.14, ya+.01, .09), (s*.145, ya-.12, .075)], [.095, .098, .08], '#dcd9d0'), cut(B((s*.14, ya, -.05), (.4, .5, .05)), .01)], .04, 40, 'cloth#ffffff', relief=lambda V, N: .004*np.sin(V[:, 1]*70)); [box(.17, .022, .02, (s*.143, ya+.07-.042*i, .012), 'rubber#4a5058', b=.004, c=True) for i in range(7)]
            q, d = (hR, hR-J[0]) if s > 0 else (hL+[0, .03, -.05], hL-J[1]); d = d/np.linalg.norm(d); S.stack.append(S.stack[-1] @ frame(q, d, (0, 0, 1) if s > 0 else (0, 1, 0))); lathe([(.07, -.01), (.08, 0), (.08, .03), (.066, .04)], m='paint#c8342a' if s < 0 else 'paint#2a62c0', seg=26, axis='x'); lathe([(.062, .04), (.066, .06), (.055, .1)], m='cloth#dcd9d0', seg=22, axis='x', flute=(9, .04)); S.stack.pop()
        d = (hR-J[0]); d /= np.linalg.norm(d); hand(tuple(hR+d*.075), tuple(d), (.5, .2, .85), 1.4, '#c4c2ba', (30, 38, 30), 1, m='rubber#ffffff', nails=False); d = hL-J[1]; d /= np.linalg.norm(d); hand(tuple(hL+[0, .03, -.05]+d*.07), (.75, .05, .5), (-.25, -.85, .55), 1.4, '#c4c2ba', (4, 6, 4), -1, m='rubber#ffffff', nails=False)
        # helmet
        with at(0, -.01, 1.64, (6, 0, 0)):
            sculpt([E((0, .01, .02), (.172, .178, .18), '#f0efea'), cut(E((0, -.13, .015), (.145, .12, .118)), .012)], .03, 74, 'gloss#ffffff'); p = ball(.16, (0, -.012, .015), 'gold#f0a830', s=(.97, .97, .9), seg=40, rows=26); tube([(.142*math.sin(a), -.103-.02*math.cos(a)**2+.02*abs(math.sin(a))**3*1.6, .015+.118*math.cos(a)) for a in np.arange(44)*TAU/44], .0095, 'gunmetal', 8, 0, True); torus(.135, .02, (0, .01, -.135), 'steel', seg=40, seg2=9); torus(.15, .012, (0, .01, -.158), 'paint#c8342a', seg=40, seg2=7)
            for s in sides():
                cyl(.04, .03, (s*.168, .02, .03), 'gunmetal', rot=(0, s*90, 0), seg=22, b=.006); box(.05, .07, .045, (s*.13, -.06, .15), 'white', b=.008, c=True); cyl(.017, .012, (s*.13, -.107, .15), 'glow#fff4d8*1.5', axis='y', seg=16)
        # backpack, chest pack, hoses, straps, patches
        box(.4, .2, .62, (0, .255, .98), 'white', b=.03); box(.3, .03, .2, (0, .367, 1.3), 'steel', b=.006); [box(.22, .012, .012, (0, .386, 1.33+.03*i), 'black', b=0) for i in range(5)]; box(.36, .16, .12, (0, .25, 1.6), 'white', b=.02); [bolt((x*.17, .357, z), .009, 'y', s=1) for x in sides() for z in (1.02, 1.24)]; rod((.15, .25, 1.7), (.17, .27, 2.0), .005, 'steel'); ball(.012, (.17, .27, 2.0), 'glow#ff3a2a*1.5', seg=12, rows=8); box(.12, .012, .08, (-.08, .36, 1.12), 'paint#2a62c0', b=.003)
        box(.24, .09, .17, (0, -.195, 1.24), 'plastic#b8bcc0', b=.012); [cyl(.016, .016, (x, -.242, 1.36), c, axis='y', seg=16, b=.003) for x, c in ((-.085, 'paint#c8342a'), (-.04, 'paint#e8b830'))]; box(.085, .006, .05, (.055, -.242, 1.335), 'screen#3affb0', b=0); [box(.018, .014, .03, (-.09+.036*i, -.246, 1.265), ('steel', 'paint#c8342a')[i % 3 == 0], b=.002) for i in range(6)]
        for s in sides():
            tube([(s*.1, -.21, 1.3), (s*.2, -.26, 1.2), (s*.27, -.1, 1.12), (s*.2, .17, 1.1)], .019, 'rubber#8a9098', 9, 6); [box(.045, .014, .3, (s*.12, -.178, 1.36), 'cloth#6a6e74', (-14, 0, 0), b=0, c=True)]
        tube([(.222*math.sin(a), .0-.182*math.cos(a), .96) for a in np.arange(36)*TAU/36], .022, 'cloth#6a6e74', 7, 0, True, flat=.4); box(.09, .09, .12, (.235, -.02, .84), 'cloth#c8c6be', b=.012)
        with at(-.33, -.1, 1.55, (0, -45, -60)): pass
    # instrument package: gold-foil seismometer, solar wings, dish
    ex, ey_ = -.82, -.42
    with at(ex, ey_, G(ex, ey_)+.03, (0, 0, 30)):
        p = box(.34, .34, .24, (0, 0, .13), 'gold', b=.02); [rod((x*.15, y*.15, .16), (x*.24, y*.24, .0), .012, 'chrome') for x in sides() for y in sides()]; [cyl(.045, .014, (x*.24, y*.24, -.012), 'steel', seg=18, b=.003) for x in sides() for y in sides()]; [tube([(-.17, -.172, z), (0, -.176, z+rand(-.01, .01)), (.17, -.172, z)], .003, 'gold', 5, 2) for z in (.18, .23, .3)]
        for s in sides():
            with at(s*.2, 0, .32, (0, s*-16, 0)):
                box(.38, .3, .014, (s*.2, 0, 0), 'steel', b=.003); [box(.084, .13, .004, (s*(.06+.093*i), y*.069, .0135), 'gloss#16347e', b=0) for i in range(4) for y in sides()]
        rod((0, 0, .36), (0, 0, .5), .012, 'chrome'); lathe([(0, 0), (.06, .01), (.14, .06), (.137, .066), (.05, .018), (0, .012)], (0, 0, .5), 'white', 34, (-28, 0, 12), sm=2); [rod(tuple(np.array((0, 0, .5))+rotm((-28, 0, 12)) @ np.array((.13*math.cos(a), .13*math.sin(a), .06))), tuple(np.array((0, 0, .5))+rotm((-28, 0, 12)) @ np.array((0, 0, .16))), .003, 'steel', seg=5) for a in (0, 2.1, 4.2)]; ball(.014, tuple(np.array((0, 0, .5))+rotm((-28, 0, 12)) @ np.array((0, 0, .16))), 'gold', seg=12, rows=8); box(.12, .008, .08, (0, -.176, .2), 'black', b=0); [ball(.008, (-.035+.035*i, -.183, .24), 'glow'+c, seg=8, rows=6) for i, c in enumerate(('#50ff90*1.4', '#ffc040*1.4', '#ff4030*1.4'))]


@asset('scifi', 'alien-hive-egg-chamber', SP+' survival-horror real-time-tactics', 'nest organic creature')
def _():
    g = np.random.default_rng(4); dk, md, lt = '#2a2230', '#4e3a4a', '#8a6a6c'
    # resin floor: ridged tendons run out from the brood, pooled slime between them
    n, m = 80, 28; hf = lambda r, a: .13+.05*math.cos(r*2.2)+.035*abs(math.sin(a*9+1.6*math.sin(r*5)))**.6*(.4+r)+.018*math.sin(r*24+3*math.sin(a*5))+.02*math.sin(a*23+r*9)*r; V = [(0, 0, .17)]
    for i in range(1, m+1):
        for a in np.arange(n)*TAU/n:
            r = i/m; R = 1.72*(1+.05*math.sin(a*5+1)+.03*math.sin(a*11)); k = 1-r**9; V.append((R*r*math.cos(a), R*r*math.sin(a), max(.0, hf(r*1.7, a)*k)))
    F = [(0, 1+j, 1+(j+1) % n) for j in range(n)]+[t for i in range(m-1) for j in range(n) for t in ((1+i*n+j, 1+(i+1)*n+j, 1+(i+1)*n+(j+1) % n), (1+i*n+j, 1+(i+1)*n+(j+1) % n, 1+i*n+(j+1) % n))]; V = np.array(V); emit(V, F, 'gloss#ffffff', soft=70, tint=np.clip(ramp(V[:, 2]+.02*ripple(V, 6, 3), (.0, '#17121c'), (.1, dk), (.16, md), (.21, lt)), 0, 1)); extr([(p[0]*1.0, p[1]*1.0) for p in V[-n:]], .012, (0, 0, -.012), 'gloss#17121c', 'xy', b=0)
    # vault: segmented ribs climb from flared roots and knot into the crown
    top = np.array((0, .12, 2.12))
    for i in range(9):
        a = math.radians(-58+i*37); d = np.array([math.cos(a), math.sin(a), 0]); w = np.array([-math.sin(a), math.cos(a), 0]); j = g.normal(0, .05); q = spline([d*1.62+w*j+[0, 0, -.02], d*1.5+[0, 0, .3], d*(1.52)+w*j+[0, 0, .85], d*1.28+[0, 0, 1.42], d*.78+[0, 0, 1.9], d*.2+top*[1, 1, 1]], 9)
        t = np.linspace(0, 1, len(q)); R = np.interp(t, [0, .07, .2, .6, 1], [.24, .15, .1, .085, .1])*(1+.2*np.abs(np.sin(t*44))**.7); p = tube(q, list(R), 'gloss#ffffff', 9, 0); shade(p, np.clip(ramp(np.clip(ripple(p.V, 5, 2)*.5+.5, 0, 1), (0, '#241c2a'), (.6, md), (1, '#7a5a60')), 0, 1))
        for s in (-1, 1):   # sinews web each rib to its neighbour
            tube([d*1.5+w*s*.06+[0, 0, .1], d*1.55+w*s*.13+[0, 0, .55], d*1.4+w*s*.1+[0, 0, 1.2], d*.9+w*s*.04+[0, 0, 1.8]], [.035, .022, .02, .03], 'gloss#5a4452', 6, 3)
        if 2 <= i <= 5:
            a2 = a+math.radians(37); e = np.array([math.cos(a2), math.sin(a2), 0]); mf_ = lambda u, v: tuple((d*(1-u)+e*u)*np.interp(v, [0, .35, .7, 1], [1.5, 1.5, 1.2, .55])*(1+.035*math.sin(u*math.pi))+np.array([0, 0, np.interp(v, [0, .35, .7, 1], [.05, .8, 1.45, 1.98])-.16*math.sin(u*math.pi)*(1-v)])+(d+e)*.02*math.sin(v*21+u*9))
            p = sheet(lambda u, v: mf_(u, v*.98), 10, 20, 'gloss#ffffff', .012); shade(p, np.clip(ramp(np.clip(np.abs(ripple(p.V, 4.2, 8))*2.2, 0, 1), (0, '#9a5a58'), (.35, '#6a4450'), (1, '#33263a')), 0, 1))
            for k in range(3):
                v0 = .15+.27*k; tube([mf_(u, v0+.08*math.sin(u*5+k+i)) for u in np.linspace(0, 1, 7)], [.022, .012, .01, .01, .022], 'gloss#7a5058', 5, 2)
    blob(.3, tuple(top), 'gloss#4e3a4a', (1.35, 1.2, .5), n=.14, freq=3, sub=3)
    for i in range(26):   # dripping resin
        a, r = g.uniform(0, TAU), g.uniform(.1, .95); z = np.interp(r, [0, .5, .95], [2.0, 1.96, 1.72]); x, y = r*math.cos(a)*.8, r*math.sin(a)*.8+.1; l = g.uniform(.12, .5); tube([(x, y, z), (x, y, z-l*.45), (x, y, z-l*.93), (x, y, z-l)], [.022, .007, .012, .002], 'gloss#b8a878', 6, 3)
    # leathery eggs: lobed, veined, with a four-lipped mouth; two are ripe and one has opened
    def egg(x, y, h, seed, state, rot):
        with at(x, y, .13, (rot[0], rot[1], seed*47)):
            V, F = geo(9); z = (V[:, 2]+1)/2; a = np.arctan2(V[:, 1], V[:, 0]); lip = np.abs(np.sin(2*a)); prof = np.interp(z, [0, .08, .3, .55, .8, .93, 1], [.75, .98, 1.06, .98, .86, .72, .55]); R = .37*prof*(1+.035*np.sin(4*a)*z+.03*ripple(V, 4, seed)); P = np.c_[V[:, 0]*R, V[:, 1]*R, z*(1+.045*np.exp(-((1-z)/.1)**2)*lip-.13*np.exp(-(np.hypot(V[:, 0], V[:, 1])/.2)**2)*(state != 2))]; vn = np.clip(1-np.abs(ripple(V*[1, 1, .55], 5, seed+3))*7, 0, 1)*(z > .1); P += V*(.014*vn*(1-z**4))[:, None]
            cr = np.exp(-(np.minimum(np.abs(V[:, 0]), np.abs(V[:, 1]))/.05)**2)*np.clip((z-.86)/.08, 0, 1); P[:, 2] -= .035*cr
            if state == 2:
                k = P[:, 2] < .8; F = F[k[F].all(1)]
            col = ramp(z+.12*ripple(V, 3, seed+1), (0, '#4a3a34'), (.3, '#8a7a4e'), (.7, '#b0a070'), (.95, '#8a5a50')); col += (lin('#5a2a34')-col)*(vn*.75)[:, None]; col *= (1-.7*cr)[:, None]
            if state:   # the ripe ones glow through the thin belly wall
                f = np.exp(-(((z-.42)/.24)**2+((np.mod(a-(-math.pi/2-math.radians(seed*47))+math.pi, TAU)-math.pi)/.62)**2))-.52+.12*ripple(V, 7, seed)-vn*.35; P, up, F = isocut(P, F, np.r_[f]); q = np.zeros((len(P), 3)); q[:len(col)] = col; q[len(col):] = lin('#7a6a3a'); col = q; u, inv = np.unique(up, return_inverse=True); emit(P[u]*h, inv.reshape(-1, 3), 'glow#c8f050*.75', soft=80)
            emit(P*h, F, 'gloss#ffffff', soft=80, tint=np.clip(col, 0, 1))
            if state == 2:
                for k in range(4):
                    with at(0, 0, .77*h, (0, 0, k*90+45)):
                        def pe(u, v):
                            t = 2*u-1; o = .27+.3*math.sin(v*1.9)-.02*t*t; an = t*.72*(1-v**1.7*.93); return (h*(o*math.cos(an)), h*o*math.sin(an), h*(.2*math.sin(v*2.6)-.1*v*v+.02*math.sin(t*9)*v))
                        p = sheet(pe, 10, 9, 'gloss#ffffff', .02*h); shade(p, np.clip(ramp(np.clip((p.V[:, 2]/h)*.0+np.linalg.norm(p.V[:, :2]*0+0, axis=1)+.5+.5*ripple(p.V, 11, 5), 0, 1), (0, '#6a3038'), (.5, '#a8686a'), (1, '#c8a088')), 0, 1))
                ball(.27*h, (0, 0, .7*h), 'glow#a8e838*.8', s=(1, 1, .35), seg=22, rows=10)
                for k in range(5):
                    b = k*1.26+.3; tube([(.1*h*math.cos(b), .1*h*math.sin(b), .74*h), (.2*h*math.cos(b+.3), .2*h*math.sin(b+.3), 1.0*h), (.12*h*math.cos(b+.9), .12*h*math.sin(b+.9), (1.2+.08*(k % 3))*h), (.28*h*math.cos(b+1.1), .28*h*math.sin(b+1.1), (1.27+.1*(k % 2))*h)], [.035*h, .028*h, .02*h, .004*h], 'gloss#c88a80', 8, 6)
            # roots and slime bind it to the floor
            for k in range(6):
                b = k*1.05+seed; tube([(.3*h*math.cos(b), .3*h*math.sin(b), .16*h), (.42*h*math.cos(b+.15), .42*h*math.sin(b+.15), .03), (.62*h*math.cos(b+.3), .62*h*math.sin(b+.3), .0)], [.035*h, .03*h, .008], 'gloss#5a4244', 6, 3)
    for x, y, h, s, st, r in ((.0, -.28, .62, 1, 2, (0, 0)), (.52, .05, .56, 2, 1, (4, 6)), (-.55, -.02, .6, 3, 1, (3, -7)), (.05, .5, .66, 4, 0, (-3, 2)), (.62, -.62, .44, 5, 0, (7, 5)), (-.6, -.68, .48, 6, 1, (6, -5)), (-.62, .62, .5, 7, 0, (-6, -4)), (.68, .66, .48, 8, 0, (-5, 6)), (.06, -1.05, .38, 9, 0, (9, 0))):
        egg(x, y, h, s, st, r)
    for i in range(12):   # glistening slime pools
        a, r = g.uniform(0, TAU), g.uniform(.5, 1.4); ball(g.uniform(.05, .11), (r*math.cos(a), r*math.sin(a), hf(r, a)*(1-(r/1.72)**9)-.004), 'gloss#a8b850', s=(1.3, 1, .16), seg=16, rows=8)


@asset('vehicles', 'space-mining-pod', SP+' colony-sim', 'spaceship small craft arms')
def _():
    y_, g_, s_ = 'paint#e8a41c', 'gunmetal', 'steel'
    # pressure hull with panel seams cut in and a wide bubble canopy
    seam = lambda V, N: -.006*(np.abs(((V[:, 1]+.13) % .3)-.15) < .009)*(V[:, 1] > -.12)-.005*(np.abs(np.abs(V[:, 0])-.3) < .008)*(V[:, 2] > 1.1)*(V[:, 1] > -.1)
    def lv(V, N, T):
        st = (np.abs(V[:, 2]-.72) < .055) & (V[:, 1] > -.12); hz = ((V[:, 1]*1.0+V[:, 2]) % .14 < .07); T = np.where(st[:, None], np.where(hz[:, None], lin('#1c1e22'), T), T); return T*np.where(seam(V, N) < 0, .35, 1)[:, None]
    sculpt([E((0, .12, .92), (.62, .66, .56), '#e8a41c'), B((0, .3, .8), (.5, .42, .32), .16, '#e8a41c'), B((0, .5, 1.28), (.3, .24, .12), .06, '#e8a41c'), cut(E((0, -.5, 1.0), (.5, .42, .42)), .02)]+mir(cut(B((.6, .25, .7), (.1, .34, .15), .04), .02)), .08, 132, 'paint#ffffff', relief=seam, paint=lv, tol=.1)
    ball(.485, (0, -.3, 1.0), 'gloss#142634', s=(1, .82, .84), seg=36, rows=20); torus(.497, .038, (0, -.3, 1.0), g_, rot=(90, 0, 0), seg=44, seg2=9)
    for a in np.arange(16)*TAU/16:
        x, z = .497*math.cos(a), .497*math.sin(a)*.99; cyl(.013, .012, (x, -.342, 1.0+z), s_, axis='y', seg=8, b=0)
    for x in (-.24, .24):   # canopy ribs
        tube([(x*1.0*math.cos(t*.4), -.3-.4*math.sqrt(max(0, 1-(x/.485)**2))*math.cos(t), 1.0+.412*math.sqrt(1-(x/.485)**2)*math.sin(t)) for t in np.linspace(-1.5, 1.5, 15)], .014, g_, 7, 0)
    # work lights on the brow, wipers, sensor mast, hatch and handholds
    box(.92, .07, .06, (0, -.36, 1.53), g_, b=.012); [(cyl(.062, .08, (x, -.43, 1.6), g_, axis='y', seg=22, b=.008), cyl(.05, .012, (x, -.476, 1.6), 'glow#fff4d8*1.7', axis='y', seg=20), torus(.056, .008, (x, -.474, 1.6), s_, axis='y', seg=22, seg2=7), box(.03, .05, .05, (x, -.4, 1.53), s_, b=0)) for x in (-.36, -.12, .12, .36)]
    with at(.2, .45, 1.39):
        cyl(.045, .05, m=g_, seg=18); rod((0, 0, .04), (0, 0, .46), .014, s_); lathe([(0, 0), (.035, .008), (.09, .045), (.087, .05), (.03, .015), (0, .012)], (0, -.02, .36), 'white', 26, (70, 0, 20), sm=2); ball(.022, (0, 0, .48), 'glow#ff4030*1.6', seg=14, rows=9); rod((.05, .04, 0), (.07, .05, .36), .004, s_)
    with at(-.16, .42, 1.395):
        cyl(.17, .03, m=g_, seg=36, b=.006); cyl(.14, .025, (0, 0, .025), y_, seg=36, b=.006); torus(.075, .01, (0, 0, .075), s_, seg=24, seg2=7); [rod((.075*math.cos(a), .075*math.sin(a), .04), (.075*math.cos(a), .075*math.sin(a), .075), .007, s_, seg=6) for a in (0, 2.1, 4.2)]; [bolt((.155*math.cos(a), .155*math.sin(a), .03), .012) for a in np.arange(8)*TAU/8]
    [tube([(s*.42, y, 1.3), (s*.5, y, 1.36), (s*.5, y+.2, 1.36), (s*.42, y+.2, 1.3)], .012, s_, 7, 3) for s in sides() for y in (.0, )]
    for s in sides():
        # thruster nacelle with intake, cooling fins, bell and blue throat
        with at(s*.8, .28, .72):
            lathe([(0, -.46), (.1, -.46), (.13, -.44), (.17, -.38), (.195, -.28), (.2, .2), (.185, .3), (.15, .33), (0, .33)], m=y_, seg=40, axis='y', sm=0); lathe([(.13, -.475), (.165, -.45), (.165, -.4), (.12, -.4), (.105, -.3)], m=g_, seg=34, axis='y'); [box(.012, .05, .22, (0, -.42, 0), s_, (0, a, 0), b=0, c=True) for a in range(0, 180, 30)]
            [torus(.202, .012, (0, y, 0), g_, axis='y', seg=36, seg2=7) for y in (-.2, .12)]; [box(.02, .2, .05, (.205*math.cos(a), -.04, .205*math.sin(a)), g_, (0, -math.degrees(a)+90, 0), b=0, c=True) for a in np.arange(12)*TAU/12]
            lathe([(.1, .3), (.105, .36), (.16, .5), (.185, .62), (.175, .62), (.15, .5), (.09, .36), (0, .35)], m='darksteel', seg=26, axis='y', sm=1); [torus(np.interp(y, [.36, .5, .62], [.108, .163, .187]), .007, (0, y, 0), s_, axis='y', seg=24, seg2=5) for y in (.4, .47, .54, .6)]; cyl(.088, .01, (0, .37, 0), 'glow#7ad0ff*1.9', axis='y', seg=24); lathe([(.07, .38), (.05, .5), (0, .72)], m='glow#3a9aff*1.2', seg=20, axis='y')
            box(.24, .3, .1, (-s*.2, 0, .02), g_, b=.02, c=True); [tube([(-s*.12, -.2+.1*k, -.16), (-s*.26, -.2+.1*k, -.2), (-s*.36, -.16+.1*k, -.1)], .014, 'rubber#22262a', 7, 5) for k in range(3)]; [bolt((-s*.2+x, y, .07), .012) for x in (-.07, .07) for y in (-.1, .1)]
        # landing skid on sprung struts
        tube([(s*.44, -.62, .16), (s*.44, -.52, .045), (s*.44, .1, .035), (s*.44, .7, .045), (s*.44, .8, .12)], .034, g_, 10, 5); [box(.1, .16, .016, (s*.44, y, .01), 'rubber#22262a', b=.004) for y in (-.35, .1, .55)]
        for y in (-.22, .48):
            rod((s*.28, y, .52), (s*.44, y, .06), .026, s_, seg=12); rod((s*.3, y, .46), (s*.37, y, .27), .04, g_, seg=14); rod((s*.3, y+.12, .44), (s*.44, y+.03, .07), .012, s_, seg=8); ball(.036, (s*.44, y, .06), g_, seg=14, rows=9)
        # jointed arms: shoulder, piston, elbow, wrist; a bit to the left and a claw to the right
        with node('arm_l' if s > 0 else 'arm_r', s*.45, -.4, .5):
            a, b, c = np.array((0, 0, 0)), np.array((s*.18, -.4, -.1)), np.array((s*.05, -.8, -.03)); cyl(.095, .12, tuple(a), g_, axis='x', seg=26, b=.012, c=True); cyl(.05, .14, tuple(a), s_, axis='x', seg=16, c=True); beam(tuple(a), tuple(b), .1, .085, y_); cyl(.075, .13, tuple(b), g_, axis='z', seg=24, b=.01, c=True); cyl(.04, .15, tuple(b), s_, axis='z', seg=14, c=True); beam(tuple(b), tuple(c), .08, .07, y_); rod(tuple(a+[0, -.03, .1]), tuple(a*.45+b*.55+[0, 0, .085]), .026, g_, seg=12); rod(tuple(a*.45+b*.55+[0, 0, .085]), tuple(b*1.0+[0, .06, .07]), .014, 'chrome', seg=10); tube([tuple(a+[s*.05, .02, -.06]), tuple((a+b)/2+[s*.06, 0, -.13]), tuple(b+[s*.05, 0, -.1]), tuple((b+c)/2+[s*.03, 0, -.12]), tuple(c+[0, .05, -.06])], .013, 'rubber#22262a', 7, 5); [box(.104, .05, .003, tuple(a*(1-t)+b*t+[0, 0, .044]), 'black', (0, 0, 24*s), b=0, c=True) for t in (.35, .5, .65)] if False else None
            if s > 0:
                cyl(.075, .16, tuple(c+[0, -.04, 0]), g_, axis='y', seg=26, b=.012, c=True); torus(.078, .01, tuple(c+[0, -.08, 0]), s_, axis='y', seg=26, seg2=7)
                loft([[tuple(c+[r*(1+.17*max(0, math.cos(3*(q-t*5))))*math.cos(q), -.12-.34*t, r*(1+.17*max(0, math.cos(3*(q-t*5))))*math.sin(q)]) for q in np.arange(24)*TAU/24] for t in np.linspace(0, 1, 13) for r in (.088*(1-t)**.8+.004, )], 'darksteel', soft=35); [cyl(.011, .02, tuple(c+[np.interp(t, [0, 1], [.1, .01])*math.cos(5*t+q), -.12-.34*t, np.interp(t, [0, 1], [.1, .01])*math.sin(5*t+q)]), 'gold', axis='y', seg=8, b=0, c=True) for q in (0, TAU/3, 2*TAU/3) for t in (.1, .3, .5, .7)]
            else:
                cyl(.06, .12, tuple(c+[0, -.03, 0]), g_, axis='y', seg=24, b=.01, c=True); cyl(.085, .03, tuple(c+[0, -.1, 0]), s_, axis='y', seg=26, b=.006, c=True)
                for q in (90, 210, 330):
                    with at(*(c+[0, -.11, 0]), rot=(0, q, 0)):
                        extr(spline([(.035, 0), (.075, 0), (.135, -.1), (.12, -.2), (.03, -.29), (.02, -.275), (.085, -.19), (.09, -.11)][::-1], 2, True), .032, m=y_, plane='xy', b=.005); cyl(.02, .05, (.06, -.015, 0), s_, axis='z', seg=12, c=True); [box(.012, .02, .036, (.088-.018*i, -.2-.026*i, 0), 'darksteel', (0, 0, 35), b=0, c=True) for i in range(3)]
    # ore cage slung behind, full of glinting rock
    with at(0, .72, .42):
        [box(.62, .3, .02, (0, .1, z), g_, b=.004) for z in (-.02, )]; [rod((x, y, 0), (x, y, .34), .012, s_, seg=8) for x in np.linspace(-.3, .3, 6) for y in (.24, )]; [rod((x*.3, y, 0), (x*.3, y, .34), .012, s_, seg=8) for x in sides() for y in (-.02, .11)]; [tube([(-.3, -.03, z), (-.3, .24, z), (.3, .24, z), (.3, -.03, z)], .013, g_, 7, 0) for z in (.17, .34)]
        for i in range(17):
            rock(rand(.06, .1), rand(.06, .09), rand(.05, .08), (-.24+.12*(i % 5), .03+.07*(i//5 % 3), .05+.09*(i//6)), 'plaster~.4'+pick('#6a5a50', '#7a6a5c', '#544a48'), sub=2, cuts=8)
        [crystal(.022, rand(.07, .12), (-.2+.1*i, .1+.03*(i % 2), .27), 'gem#48d8e8', (rand(-35, 35), rand(-35, 35), 0)) for i in range(5)]
    # radiator, tank bottles, registration
    box(.44, .03, .28, (0, .795, .98), g_, b=.006); [box(.4, .02, .012, (0, .815, 1.0+.034*i), s_, b=0) for i in range(7)]; [lathe([(0, 0), (.05, .01), (.07, .05), (.07, .36), (.05, .4), (.02, .41), (.02, .45), (0, .45)], (s*.32, .66, 1.0), 'paint#d8dce0', 24, sm=0) for s in sides()]
    with at(.0, .0, 0): [text('M7', .13, (s*.632, .2, .93), 'black', (0, 0, s*90), .006) for s in sides()]


@asset('scifi', 'wormhole-gate-ring', SP, 'warp jump portal stargate station')
def _():
    n = 12; c0 = np.array((0, 0, 1.75)); wh, or_ = 'paint#d4dae0', 'paint#e0802a'
    [torus(r, .035, (0, y, 1.75), 'steel#4a4f56', axis='y', seg=52, seg2=6) for r in (1.395, 1.65) for y in (-.19, .19)]; torus(1.3, .02, (0, 0, 1.75), 'glow#6ad0ff*1.8', axis='y', seg=64, seg2=6)
    for i in range(n):
        a = i*TAU/n; big = i % 3 == 0
        with at(1.5*math.cos(a), 0, 1.75+1.5*math.sin(a), (0, -math.degrees(a), 0)):
            # armoured segment: tapered block, recessed channel, plating, conduits
            for y in (-.15, .15):
                extr([(-.15, -.3), (.15, -.355), (.2, -.31), (.2, .31), (.15, .355), (-.15, .3)], .15, (0, y, 0), wh, b=.006); box(.12, .012, .34, (.02, y*1.56, 0), 'steel#4a4f56', c=True, b=.003); [box(.07, .008, .018, (.02, y*1.62, -.12+.06*k), 'steel', c=True, b=0) for k in range(5)]; [cyl(.02, .02, (x, y*1.53, z), 'darksteel', axis='y', c=True, seg=6, b=0) for x in (-.1, .14) for z in (-.24, .24)]
            box(.2, .16, .6, (-.03, 0, 0), 'steel#4a4f56', c=True, b=.01); [box(.03, .1, .05, (-.135, 0, z), 'glow#8ae0ff*1.7', c=True, b=0) for z in (-.2, -.07, .07, .2)]; [tube([(.1, y, -.36), (.16, y, -.2), (.16, y, .2), (.1, y, .36)], .018, 'copper', 8, 4) for y in (-.045, 0, .045)]
            box(.13, .3, .055, (.03, 0, .385), 'steel#4a4f56', c=True, b=.01); [cyl(.03, .34, (x, 0, .385), 'steel', axis='y', c=True, seg=14) for x in (-.08, .14)]
            if big:   # chevron clamps focus the field
                for y in (-.21, .21):
                    extr([(-.24, -.05), (.12, -.2), (.3, -.13), (.3, .13), (.12, .2), (-.24, .05)], .1, (0, y*1.12, 0), or_, b=.014); extr([(-.17, 0), (.08, -.11), (.08, .11)], .03, (0, y*1.38, 0), 'glow#ff6a2a*1.6', b=.004); box(.1, .03, .16, (.2, y*1.4, 0), 'steel#4a4f56', c=True, b=.005)
                box(.2, .34, .22, (.32, 0, 0), or_, c=True, b=.02); cyl(.07, .1, (.45, 0, 0), 'steel#4a4f56', axis='x', c=True, seg=22, b=.01); ball(.055, (.51, 0, 0), 'glow#ff5a2a*1.6', seg=20, rows=12); torus(.062, .012, (.49, 0, 0), 'steel', axis='x', seg=22, seg2=7); [cyl(.02, .2, (.3, y, z), 'steel', axis='x', c=True, seg=10) for y in (-.12, .12) for z in (-.14, .14)]
            else:
                box(.05, .3, .3, (.21, 0, 0), wh, c=True, b=.01); [box(.03, .26, .02, (.245, 0, -.1+.05*k), 'steel#4a4f56', c=True, b=0) for k in range(5)]
    # event horizon: rippling throat drawn back into a funnel, cut along its own glow bands
    k, m = 16, 50; V, H = [], []
    for i in range(k+1):
        for j in range(m):
            u = i/k; a = j*TAU/m; r = 1.27*(1-u)**1.25+.035; sp = math.sin(3*a+9*u**.8*2+1.2*math.sin(a*2)); V.append((r*math.cos(a), -.02+1.0*u**2.6+.022*math.sin(r*26-a*3)*(1-u), 1.75+r*math.sin(a))); H.append(sp*.8+.45*math.sin(5*a-14*u)+1.6*u-.35+.8*math.exp(-(u/.05)**2))
    F = [t for i in range(k) for j in range(m) for t in ((i*m+j, i*m+(j+1) % m, (i+1)*m+(j+1) % m), (i*m+j, (i+1)*m+(j+1) % m, (i+1)*m+j))]; P, h, T = np.array(V), np.array(H), np.array(F)
    for lo, c in ((-.75, '#12247a*.8'), (-.1, '#1c4ed0*1.0'), (.55, '#3a8cf8*1.15'), (1.1, '#7ac8ff*1.4'), (9, '#e4f8ff*1.9')):
        if lo < 9:
            Q, up, dn = cut4(P, T, h, lo); h2, Q = Q[:, 3], Q[:, :3]
        else:
            Q, h2, up, dn = P, h, None, T
        if len(dn):
            u, inv = np.unique(np.asarray(dn), return_inverse=True); inv = inv.reshape(-1, 3); emit(Q[u], inv, 'glow'+c, soft=80); emit(Q[u]+[0, .012, 0], inv[:, ::-1], 'glow'+c, soft=80)
        P, h, T = Q, h2, up
    ball(.075, (0, .97, 1.75), 'glow#ffffff*2', seg=18, rows=12)
    for i in range(6):   # arcs leap from the rim toward the throat
        a = i*1.05+.4; q = []
        for t in np.linspace(0, 1, 9):
            r = 1.28-.75*t; b = a+t*.5; j = .05*math.sin(t*math.pi); q.append((r*math.cos(b)+rand(-j, j), -.05-.1*math.sin(t*math.pi)+rand(-j, j), 1.75+r*math.sin(b)+rand(-j, j)))
        tube(q, [.014, .01, .009, .006, .003], 'glow#c8f0ff*2', 5, 0)
    # cradle: deck with grating, buttresses, pistons, cables, console, guide lights
    extr([(-1.15, -.75), (1.15, -.75), (1.35, -.45), (1.35, .45), (1.15, .75), (-1.15, .75), (-1.35, .45), (-1.35, -.45)], .1, m='steel#4a4f56', plane='xy', b=.015); extr([(-1.0, -.62), (1.0, -.62), (1.18, -.38), (1.18, .38), (1.0, .62), (-1.0, .62), (-1.18, .38), (-1.18, -.38)], .05, (0, 0, .1), wh, 'xy', b=.01)
    [box(.9, .022, .02, (0, y, .15), 'steel', b=0) for y in np.linspace(-.55, -.3, 7)]; [box(.02, .3, .014, (x, -.425, .15), 'steel', b=0) for x in np.linspace(-.44, .44, 7)]
    for s in sides():
        for y in (-.32, .32):
            extr([(.52, .14), (1.12, .14), (1.12, .3), (1.32, .92), (1.1, 1.02), (.86, .56), (.52, .3)] if s > 0 else [(-.52, .14), (-.52, .3), (-.86, .56), (-1.1, 1.02), (-1.32, .92), (-1.12, .3), (-1.12, .14)], .09, (0, y, 0), or_, b=.012); [bolt((s*x, y*1.145, z), .03, 'y', s=1 if y > 0 else -1) for x, z in ((.65, .22), (1.0, .22), (1.18, .86))]; box(.2, .02, .06, (s*.95, y*1.15, .42), 'paint#1d1f22', (0, s*-40, 0), b=0)
        rod((s*1.25, 0, .15), (s*1.36, 0, .62), .06, 'steel#4a4f56', seg=18); rod((s*1.36, 0, .6), (s*1.45, 0, .98), .035, 'steel', seg=16); [tube([(s*(.3+.1*k), .5, .14), (s*(.5+.1*k), .62, .2+.03*k), (s*(.95+.05*k), .5, .3), (s*(1.2+.04*k), .28, .7)], .024, 'gloss#22262a', 8, 6) for k in range(3)]
        [(cyl(.035, .02, (s*x, -.66, .1), 'steel#4a4f56', seg=16), ball(.024, (s*x, -.66, .125), 'glow#6ad0ff*1.8', seg=12, rows=7)) for x in (.2, .55, .9)]
    with at(-.95, -.55, .15, (0, 0, -25)):
        box(.2, .14, .5, m='steel#4a4f56', b=.015); box(.3, .2, .03, (0, -.02, .52), wh, (28, 0, 0), b=.006); box(.24, .14, .006, (0, -.03, .55), 'screen#3fc8ff', (28, 0, 0), b=0)


# ---- street food and market
MK = 'cooking-and-time-management tycoon life-sim'


def taco(R, at_=(0, 0, 0), rot=(0, 0, 0), n=1, seed=1):
    """Filled taco standing on its fold, 2R long along X, opening upward. n scales the amount of filling."""
    g = np.random.default_rng(seed)
    with at(*at_, rot=rot):
        for s in sides():
            p = sheet(lambda u, v: (R*v*math.cos(math.pi*u), s*R*(.03+.24*(v*math.sin(math.pi*u))**.7)+R*.012*math.sin(u*23+v*5)*v, R*(v*math.sin(math.pi*u)*.96+.012*math.sin(u*31)*v)), 20, 6, 'food#ffffff', R*.035)
            q = ripple(p.V/R, 11, seed); shade(p, np.clip(ramp(q, (-.8, '#c07c28'), (-.1, '#e8b250'), (.5, '#f4cc74'), (1, '#b46c22')), 0, 1))
        for t in np.linspace(.12, math.pi-.12, 7*n+4):
            r = R*g.uniform(.72, .84); blob(R*g.uniform(.1, .15), (r*math.cos(t), R*g.normal(0, .04), r*math.sin(t)), 'food'+pick('#6a3a1c', '#7c4522', '#5a2e16'), n=.3, freq=3, sub=1 if n < 3 else 2)
        for k in range(2):   # ruffled lettuce either side
            y = (-1)**k*R*.12; p = sheet(lambda u, v: (R*(.8+.28*v)*math.cos(math.pi*(.05+.9*u)), y*(1+.5*v)+R*.05*math.sin(u*44+k*2)*v, R*((.8+.28*v)*math.sin(math.pi*(.05+.9*u))+.02*math.sin(u*31+k))), 26*n if n < 3 else 60, 2, 'leaf#ffffff', 0); shade(p, np.clip(lin('#6cb83a')*(1+.45*ripple(p.V/R, 7, seed+k))[:, None], 0, 1))
        for i in range(9*n):   # diced tomato and grated cheese
            t = g.uniform(.25, 2.9); r = R*g.uniform(.9, 1.02); w = R*.075; box(w, w, w, (r*math.cos(t), R*g.normal(0, .07), r*math.sin(t)), 'gloss'+pick('#d8301e', '#e84a2a'), tuple(g.uniform(0, 90, 3)), b=0)
        for i in range(20*n):
            t = g.uniform(.2, 2.95); r = R*g.uniform(.93, 1.05); a = g.uniform(0, 3); d = np.array((math.cos(a)*math.sin(t), g.normal(0, .4), -math.cos(a)*math.cos(t)))*R*.09; c = np.array((r*math.cos(t), R*g.normal(0, .09), r*math.sin(t))); rod(tuple(c-d), tuple(c+d), R*.012, 'wax#f8c838', seg=4)


def awning(a, b, w, n, cols, drop=.16, sag=.05, m='cloth'):
    """Striped canvas between edges a (wall) and b (front), w wide along the side, with a scalloped valance. a and b are (x, z)."""
    for i in range(n):
        y0 = -w/2+w*i/n; c = m+cols[i % len(cols)]
        f = lambda u, v: (a[0]+(b[0]-a[0])*v, y0+w/n*u, a[1]+(b[1]-a[1])*v-sag*math.sin(math.pi*v)*(1-.25*math.cos(TAU*u)))
        sheet(f, 3, 7, c, .008); s = 1 if b[0] > a[0] else -1
        sheet(lambda u, v: (b[0]+s*.004*math.sin(u*9), y0+w/n*u, b[1]-drop*v*(.55+.45*math.sin(math.pi*u)**.6)), 8, 2, c, .006)


def bulbs(p, q, n, sag=.12, r=.022):
    """String of festoon lights between two points."""
    p, q = np.array(p, float), np.array(q, float)
    P = [p+(q-p)*t-[0, 0, sag*4*t*(1-t)] for t in np.linspace(0, 1, 2*n+1)]; tube(P, .005, 'rubber#1a1c1e', 5, 0)
    for k in range(n):
        c = P[2*k+1]; cyl(r*.5, r*.9, tuple(c-[0, 0, r*1.1]), 'black', seg=8, b=0); ball(r, tuple(c-[0, 0, r*2]), 'glow#ffd890*1.6', s=(1, 1, 1.2), seg=10, rows=7)


@asset('city', 'food-truck-taco', MK+' open-world-crime-sandbox', 'street vendor van')
def _():
    c, w, dk = 'paint#f09a1e', 'paint#f8f0e0', 'steel#4a4e54'
    # step-van body: walls built round a real kitchen seen through the serving hatch
    z0, z1, y0, y1 = .5, 2.72, -1.55, 2.6; Y0, Y1, H0, H1 = -.5, 1.75, 1.42, 2.38; W = 1.04
    box(2*W+.012, y1-y0+.012, .1, (0, (y0+y1)/2, z0-.012), dk, b=.02); box(.07, y1-y0, z1-z0-.1, (W-.035, (y0+y1)/2, z0+.1), c, b=.01); box(2*W-.14, .07, z1-z0-.1, (0, y1-.035, z0+.1), c, b=.01)
    for a, b, l, h in ((y0, Y0, z0+.1, z1), (Y1, y1, z0+.1, z1), (Y0, Y1, z0+.1, H0), (Y0, Y1, H1, z1)):
        box(.07, b-a, h-l, (-W+.035, (a+b)/2, l), c, b=0)
    extr([(-W, 0), (W, 0), (W, .06), (W-.09, .13), (-W+.09, .13), (-W, .06)], y1-y0, (0, (y0+y1)/2, z1-.0), w, b=.012, tint=None)
    box(2*W-.01, .07, z1-z0-.12, (0, y0+.045, z0+.1), c, b=0); box(2*W-.16, .02, z1-z0-.14, (0, y1-.08, z0+.1), 'steel', b=0)
    # cream wave stripe, rub rails, rivets, corner caps
    for s in sides():
        o = [(y0+.02+(y1-y0-.04)*t, .78+.07*math.sin(t*9)) for t in np.linspace(0, 1, 34)]+[(y0+.02+(y1-y0-.04)*t, 1.05+.09*math.sin(t*9+.5)) for t in np.linspace(1, 0, 34)]; extr(o if s > 0 else o, .012, (s*(W+.004), 0, 0), w, 'yz', b=0); tube([(s*(W+.008), y0+.02, .66), (s*(W+.008), y1-.02, .66)], .02, 'steel#e4e8ec', 8, 0); [ball(.011, (s*W, y, z1-.05), 'steel', seg=6, rows=4) for y in np.linspace(y0+.1, y1-.1, 22)]
    # kitchen: steel backsplash, hood, griddle with meat, shelf of jars, hanging pans
    box(.03, Y1-Y0+.4, 1.05, (.93, .6, 1.42), 'steel', b=0); box(.5, 2.3, .06, (.7, .6, 1.36), 'steel', b=.006); extr([(.4, 2.2), (.95, 2.2), (.95, 2.6), (.65, 2.6)], 1.2, (0, .25, 0), 'steel', 'xz', b=.01); box(.4, .7, .04, (.68, .2, 1.42), 'steel#33363a', b=.005); [blob(.045, (.6+.08*(i % 3), -.05+.09*(i//3), 1.475), 'paint#6a3a1c', (1.2, 1, .6), n=.3, sub=1) for i in range(12)]
    box(.16, 1.0, .025, (.84, 1.2, 1.95), 'steel', b=0); [lathe([(0, 0), (.045, 0), (.045, .11), (.034, .13), (.034, .15), (0, .15)], (.84, .8+.12*i, 1.975), 'gloss'+q, 12) for i, q in enumerate(('#c8302a', '#e8a020', '#3f7a2a', '#8a3a1a', '#f0d050', '#c8302a', '#5a8a3a'))]; [(rod((.9, 1.0+.24*i, 1.86), (.86, 1.0+.24*i, 1.8), .006, 'steel'), cyl(.08, .03, (.88, 1.0+.24*i, 1.62), 'steel#33363a', axis='x', seg=18)) for i in range(3)]; box(.07, 1.1, .035, (-.1, .6, 2.6), 'glow#fff0d0*1.5', b=0)
    # serving counter, condiments and three tacos on paper trays
    box(.5, Y1-Y0+.16, .045, (-W-.2, .62, 1.36), 'steel', b=.01); [beam((-W, .62+s*1.0, 1.06), (-W-.36, .62+s*1.0, 1.35), .03, .03, 'steel') for s in sides()]
    for i, q in enumerate(('#c8302a', '#f0c828', '#4a8a30')):
        with at(-W-.3, -.32+.1*i, 1.405):
            lathe([(0, 0), (.034, 0), (.036, .02), (.034, .12), (.024, .14), (.022, .15), (.008, .19), (0, .195)], m='gloss'+q, seg=18)
    for i in range(3):
        with at(-W-.24, .35+.3*i, 1.405):
            extr(rrect(.2, .17, .02, 3), .012, m='paint#f0e4cc', plane='xy', b=0); [box(.2, .008, .035, (0, s*.085, .006), 'paint#c8302a', b=0) for s in sides()]; taco(.075, (0, -.035, .02), (0, 0, 90), 1, i+2); taco(.075, (0, .035, .02), (0, 0, 90), 1, i+5) if i == 1 else None
    lathe([(0, 0), (.055, 0), (.05, .1), (.055, .12), (.05, .12), (.045, .1), (0, .02)], (-W-.3, 1.3, 1.405), 'steel', 18); [rod((-W-.3+.02*math.cos(a), 1.3+.02*math.sin(a), 1.43), (-W-.3+.045*math.cos(a), 1.3+.045*math.sin(a), 1.6), .005, 'white', seg=6) for a in np.arange(6)]
    # hatch lid propped up as a striped awning with bunting and bulbs
    with at(0, .62, 0):
        awning((-W, 2.46), (-W-.95, 2.735), 2.42, 10, ('#d8382a', '#f8f0e0'), .16, .03); [rod((-W, s*1.16, 2.0), (-W-.92, s*1.17, 2.68), .013, 'steel#e4e8ec', seg=8) for s in sides()]; rod((-W-.95, -1.2, 2.69), (-W-.95, 1.2, 2.69), .014, 'steel#e4e8ec', seg=8)
    bulbs((-W-.9, -.55, 2.56), (-W-.9, 1.8, 2.56), 8, .06, .03)
    for i in range(9):
        y = -.42+.25*i; q = ('#e84a7a', '#3ab0c8', '#f0c828', '#5ab04a', '#c84ac0')[i % 5]; o = [(-.1, 0), (-.1, -.15), (-.066, -.12), (-.033, -.15), (0, -.12), (.033, -.15), (.066, -.12), (.1, -.15), (.1, 0)][::-1]
        with at(-W-.5, y, 2.5+.0, (0, 0, 90)):
            extr(o, .003, m='paint'+q, b=0, holes=[circ(.022, 6, x, -.06)[::-1] for x in (-.055, 0, .055)])
    tube([(-W-.5, -.56, 2.5), (-W-.5, 1.72, 2.5)], .003, 'white', 4, 0)
    # lettering, menu board, pepper decals
    sign('TACOS', .27, (-W-.012, .62, 1.1-.02), 'paint#c8281e', (0, 0, -90), t=.02, serif=True, edge='white', wide=1.1); sign('TACOS', .3, (W+.012, .5, 1.5), 'paint#c8281e', (0, 0, 90), t=.02, serif=True, wide=1.1)
    with at(-W-.012, 2.17, 1.5, (0, 0, -90)):
        box(.66, .025, .86, (0, 0, 0), 'paint#5a3a25', b=.006); box(.58, .01, .78, (0, -.013, .04), 'gloss#20262a', b=0); sign('MENU', .1, (0, -.02, .66), 'glow#ffe8b0*.7', t=.004); [(sign(q, .05, (-.09, -.02, .52-.1*k), 'white', t=.003), sign(p, .05, (.2, -.02, .52-.1*k), 'gloss#f0c030', t=.003)) for k, (q, p) in enumerate((('TACO', '3'), ('NACHO', '4'), ('TORTA', '6'), ('AGUA', '2')))]
    # cab: raked screen, bonnet, grille, lamps, bumper, mirrors, wipers, doors
    pr = [(-1.5, .5), (-2.72, .5), (-2.8, .62), (-2.8, .98), (-2.7, 1.14), (-2.42, 1.24), (-2.0, 2.16), (-1.86, 2.3), (-1.5, 2.36)][::-1]; extr(pr, 1.92, m=c, plane='yz', b=.03, soft=35)
    with at(0, -2.21, 1.7, (-24.5, 0, 0)):
        box(1.72, .02, .83, (0, -.02, -.43), 'gloss#16181a', b=0); box(1.64, .02, .77, (0, -.036, -.39), 'gloss#1a3040', b=.004); box(.03, .024, .78, (0, -.036, -.39), 'gloss#16181a', b=0)
        for s in sides():
            rod((s*.2, -.05, -.42), (s*.62, -.052, -.1), .008, 'gloss#1d1f22', seg=6); beam((s*.34, -.052, -.33), (s*.66, -.052, -.06), .012, .02, 'gloss#16181a')
    for s in sides():
        with at(s*.965, 0, 0):
            extr([(-2.3, 1.28), (-1.98, 2.0), (-1.68, 2.0), (-1.68, 1.28)], .02, m='gloss#1a3040', plane='yz', b=0); tube([(0, -1.62, .62), (0, -1.62, 2.12), (0, -1.98, 2.12), (0, -2.38, 1.24), (0, -2.38, .62)], .008, 'gloss#1d1f22', 5, 0); box(.03, .14, .03, (s*.02, -1.76, 1.16), 'steel#e4e8ec', b=.004)
            tube([(0, -2.3, 1.3), (s*.16, -2.38, 1.36), (s*.2, -2.38, 1.6), (0, -2.14, 1.72)], .012, 'steel#e4e8ec', 7, 3); box(.12, .05, .3, (s*.21, -2.39, 1.34), 'gloss#1d1f22', b=.012); box(.1, .006, .27, (s*.21, -2.363, 1.355), 'steel#e4e8ec', b=0)
        lathe([(.14, 0), (.145, .02), (.125, .035), (.12, .02)], (s*.7, -2.8, .86), 'steel#e4e8ec', 28, (90, 0, 0)); ball(.122, (s*.7, -2.805, .86), 'glow#fff2cc*1.2', s=(1, .3, 1), seg=24, rows=12); ball(.05, (s*.7, -2.8, .66), 'glow#ff9a20*1.1', s=(1.4, .3, .8), seg=14, rows=8); box(.16, .02, .3, (s*.86, y1+.01, .85), 'glow#e02818*.8', b=.004)
    box(.96, .04, .32, (0, -2.8, .68), 'gloss#1d1f22', b=.01); [box(.92, .03, .022, (0, -2.825, .715+.05*i), 'steel#e4e8ec', b=0) for i in range(6)]; ball(.06, (0, -2.84, .84), 'gloss#c8281e', s=(1, .3, 1), seg=18, rows=9)
    tube([(-1.0, -2.62, .46), (-.92, -2.86, .46), (0, -2.93, .46), (.92, -2.86, .46), (1.0, -2.62, .46)], .075, 'steel#e4e8ec', 12, 5); box(.4, .02, .13, (0, -3.012, .4), w, b=.004); sign('T4C0', .08, (0, -3.024, .425), 'gloss#1d1f22', t=.004); tube([(-.85, y1+.06, .5), (.85, y1+.06, .5)], .06, 'steel#e4e8ec', 10, 0)
    # running gear
    for y in (-1.95, 1.72):
        for s in sides():
            wheel(.4, .24, (s*.9, y, .4), rim='steel#e4e8ec', spokes=5, side=s); a = np.linspace(.0, math.pi, 13); loft([[(s*(.9+x), y+r*math.cos(t), .42+r*math.sin(t)) for x, r in ((-.1, .44), (.17, .44), (.17, .5), (-.1, .5))] for t in a], 'gloss#22262a', soft=40)
    [rod((-.7, y, .4), (.7, y, .4), .05, dk) for y in (-1.95, 1.72)]; tube([(.5, 2.0, .42), (.6, 2.4, .38), (.62, 2.75, .34)], .035, 'steel', 9, 4)
    [(lathe([(0, 0), (.13, .02), (.15, .07), (.15, .4), (.12, .47), (.05, .49), (.05, .55), (0, .55)], (x, y1+.2, .72), 'paint#d8dce0', 22), torus(.151, .012, (x, y1+.2, 1.0), 'steel', seg=22, seg2=6)) for x in (-.2, .2)]; box(.72, .36, .04, (0, y1+.18, .68), dk, b=.006); box(.62, .02, 1.5, (0, y1+.01, 1.0), w, b=.008) if False else None
    # roof: giant taco on a plinth, vent and extractor
    with at(0, .75, z1+.12):
        box(.7, 1.3, .06, m='steel#e4e8ec', b=.01); taco(.68, (0, 0, .05), (0, 0, 90), 2, 7); [beam((0, s*.5, .05), (0, s*.62, .3), .04, .2, 'steel') for s in sides()]
    with at(.35, 2.1, z1+.12):
        box(.5, .5, .2, m='steel', b=.015); cyl(.18, .06, (0, 0, .2), dk, seg=26); [box(.34, .03, .012, (0, 0, .262), 'steel', (0, 0, a), b=0) for a in (0, 60, 120)]
    lathe([(.09, 0), (.09, .3), (.16, .3), (.02, .42), (0, .42)], (.5, -.4, z1+.1), 'steel', 22)


@asset('city', 'noodle-stall-lantern', MK, 'ramen asian street food cart')
def _():
    w, d, rd = 'wood#7a4a2a', 'wood#4a2a18', '#b02a1c'
    # cart: framed panels, drawers with rings, spoked wheels, counter
    box(2.0, .8, .06, (0, 0, .3), d, b=.008); [box(.08, .08, 2.12, (x*.96, y*.36, .3), d, b=.006) for x in sides() for y in sides()]; box(1.84, .7, .66, (0, .02, .36), w, b=0)
    for i in range(4):
        x = -.69+.46*i; box(.42, .03, .6, (x, -.36, .39), d, b=.005); boards(.36, .54, 4, .02, (x, -.378, .42), 'wood#8a5a34', vert=True)
        if i in (1, 2):
            box(.36, .03, .22, (x, -.39, .74), 'wood#9a6a3e', b=.006); torus(.03, .005, (x, -.412, .83), 'brass', axis='y', seg=16, seg2=6); ball(.01, (x, -.41, .86), 'brass', seg=8, rows=5)
    for s in sides():
        with at(s*1.1, .05, .34):
            torus(.31, .03, m='wood#5a3420', axis='x', seg=26, seg2=7); torus(.338, .012, m='iron', axis='x', seg=26, seg2=5); cyl(.06, .12, m=d, axis='x', c=True, seg=16); cyl(.028, .15, m='brass', axis='x', c=True, seg=12); [rod((0, .05*math.cos(a), .05*math.sin(a)), (0, .3*math.cos(a), .3*math.sin(a)), .016, 'wood#7a4a2a', seg=7) for a in np.arange(10)*TAU/10]
        box(.09, 1.3, .07, (s*.82, -.1, .24), d, b=.008)
    boards(2.3, .5, 3, .045, (0, -.52, 1.02), 'wood#b07a48', along='x', gap=.004); boards(1.9, .72, 3, .03, (0, .05, 1.02), 'wood#8a5a34', along='x')
    [extr([(0, 0), (-.2, 0), (0, -.24)][::-1], .05, (x, -.42, 1.0), d, 'yz', b=.004) for x in (-.9, 0, .9)]
    # tiled roof with ridge, carved ends and exposed rafters
    for s in sides():
        with at(0, s*.38, 2.62, (s*-24, 0, 0)):
            box(2.62, .92, .03, (0, 0, -.02), d, b=.004)
            for r in range(6):
                y = s*(-.4+.155*r); p = [((x-13)*.0985, .0) for x in range(27)]; [tube([(x, y-s*.085, .036), (x, y+s*.08, .024)], .043, 'tile#3c4650', 8, 0, flat=.75) for x, _z in p[::2]] if r % 1 == 0 else None
            box(2.6, .9, .02, (0, 0, .008), 'tile#343c44', b=0)
        [box(.05, .5, .05, (x, s*.5, 2.36), w, (s*-24, 0, 0), b=0) for x in np.linspace(-1.1, 1.1, 7)]
    tube([(-1.36, 0, 2.86), (1.36, 0, 2.86)], .07, 'tile#343c44', 12, 0); [(lathe([(0, 0), (.1, .01), (.11, .04), (.06, .05), (.05, .035), (0, .035)], (s*1.36, 0, 2.86), 'tile#343c44', 20, (0, s*90, 0)), extr([(-.62, 0), (.62, 0), (0, .3)], .03, (s*1.0, 0, 2.42), w, 'yz', b=0)) for s in sides()]
    box(2.1, .06, .1, (0, -.4, 2.3), d, b=.006); box(2.1, .06, .1, (0, .4, 2.3), d, b=.006)
    # split curtains with brush-stroke characters
    for i in range(5):
        x0 = -.93+i*.376; f = lambda u, v, o=0: (x0+.355*u, -.45-.03*v+.03*math.sin(u*6+i)*v+.008*math.sin(u*21)*v+o, 2.32-.44*v); sheet(f, 10, 6, 'cloth'+rd, .006)
        for q in (((.5, .16), (.5, .84)), ((.2, .34), (.8, .32)), ((.26, .56), (.74, .56)), ((.5, .5), (.2, .84)), ((.52, .54), (.82, .82))) if i % 2 == 0 else (((.18, .24), (.82, .22)), ((.5, .14), (.48, .5)), ((.24, .42), (.3, .8)), ((.24, .44), (.78, .44)), ((.76, .44), (.72, .8)), ((.3, .78), (.74, .78))):
            (a, b), (c, e) = q; tube([f(a+(c-a)*t, b+(e-b)*t, -.006) for t in np.linspace(0, 1, 5)], [.011, .015, .012, .014, .007], 'cloth#f6ecd8', 6, 0, flat=.35)
    rod((-1.0, -.45, 2.325), (1.0, -.45, 2.325), .014, 'wood#c8a060', seg=8)
    # ribbed paper lanterns
    def lantern(x, y, z, s, c):
        with at(x, y, z, s=s):
            P = []; k = 11
            for i in range(k):
                t0 = i/k; r = lambda t: .07+.11*math.sin(math.pi*min(1, max(0, t)))**.55; P += [(r(t0+.0), -.06-.4*t0), (r(t0+.5/k)+.006, -.06-.4*(t0+.5/k))]
            lathe(P[::-1]+[(.07, -.46)][:0], m='glow'+c, seg=24); [lathe([(.06, zz), (.085, zz), (.085, zz+.035), (.06, zz+.035), (.06, zz)], m='gloss#1d1f22', seg=22) for zz in (-.075, -.49)]; tube([(-.08, 0, -.05), (-.05, 0, .03), (0, 0, .06), (.05, 0, .03), (.08, 0, -.05)], .006, 'iron#3b3c40', 6, 3); cyl(.012, .06, (0, 0, -.55), 'brass', seg=10); [tube([(.01*math.cos(a), .01*math.sin(a), -.55), (.016*math.cos(a), .016*math.sin(a), -.68)], .004, 'cloth#c8302a', 4, 0) for a in np.arange(6)]
            for q in (((-.035, -.17), (.035, -.165)), ((0, -.14), (0, -.35)), ((-.045, -.24), (.045, -.235)), ((-.03, -.34), (.035, -.33))):
                (a, b), (c_, e) = q; tube([(a+(c_-a)*t, -.187, b+(e-b)*t) for t in (0, .5, 1)], [.008, .01, .005], 'gloss#1d1f22', 5, 0, flat=.4)
    for s in sides():
        lantern(s*1.17, -.62, 2.3, 1.15, '#ff4a22*.85'); lantern(s*1.17, .3, 2.3, .8, '#ffb050*.9')
    # stock pots, noodle baskets, ladles, chopping board
    for x, r, h, c in ((-.62, .2, .3, '#c88a3a'), (-.14, .17, .26, '#e8dcc0')):
        lathe([(0, 0), (r, 0), (r*1.0, h), (r*1.05, h+.008), (r*.96, h+.008), (r*.95, h-.05), (0, h-.05)], (x, .12, 1.065), 'steel', 36); cyl(r*.94, .008, (x, .12, 1.065+h-.045), 'liquid'+c, seg=30); [torus(.035, .008, (x+s*(r+.02), .12, 1.065+h*.75), 'steel', axis='y', seg=14, seg2=6) for s in sides()]
    for i in range(7):
        a = i*2.4; blob(.03, (-.62+.12*math.cos(a), .12+.12*math.sin(a), 1.325), 'gloss'+pick('#d8a060', '#e8e0c8', '#7ab04a'), (1.2, 1, .5), n=.2, sub=1)
    for i in range(2):
        a = 2.2*i+.5; q = (-.14+.08*math.cos(a), .12+.08*math.sin(a)); lathe([(0, -.1), (.05, -.08), (.058, .02), (.062, .025), (.052, .02), (.046, -.07), (0, -.09)], (*q, 1.33), 'steel', 18); rod((q[0], q[1]-.05, 1.35), (q[0]+.04, q[1]-.3, 1.5), .008, 'wood#b07a48', seg=8)
    rod((-.52, .06, 1.33), (-.4, -.02, 1.62), .009, 'steel', seg=8); box(.34, .24, .03, (.3, .16, 1.052), 'wood#c89a60', b=.006); [cyl(.028-.002*i, .02, (.2+.035*i, .15, 1.09), 'gloss#e8a090', rot=(0, 78, 0), seg=16) for i in range(5)]; [tube([(.42, .1+.02*i, 1.09), (.36, .14+.02*i, 1.1), (.26, .1+.02*i+.1, 1.09)], .008, 'leaf#6ab03a', 6, 3) for i in range(4)]
    # shelf of bowls and bottles across the back
    box(1.85, .2, .025, (0, .33, 1.72), w, b=.004); [[lathe([(0, 0), (.04, 0), (.095, .06), (.09, .06), (0, .01)], (x, .33, 1.745+.028*k), 'ceramic'+q, 20) for k in range(4)] for x, q in ((-.72, '#2a4a7a'), (-.48, rd), (-.24, '#f0ece0'))]; [lathe([(0, 0), (.035, 0), (.036, .13), (.013, .18), (.013, .22), (.017, .225), (0, .23)], (.02+.1*i, .33, 1.745), 'gloss'+q, 14) for i, q in enumerate(('#2a1208', '#c86a1a', '#7a1a12', '#2a1208', '#5a8a3a', '#e8c060', '#7a1a12', '#c86a1a'))]
    # finished ramen on the counter
    for i, x in enumerate((-.62, -.02, .6)):
        with at(x, -.56, 1.067, (0, 0, i*70)):
            lathe([(0, 0), (.055, 0), (.055, .012), (.06, .016), (.105, .045), (.135, .09), (.138, .096), (.13, .096), (.1, .05), (0, .025)], m='ceramic'+(rd, '#1f3a6a', rd)[i], seg=36, sm=0); torus(.134, .003, (0, 0, .095), 'ceramic#f4ecd8', seg=36, seg2=6); cyl(.124, .004, (0, 0, .078), 'liquid#c8842a', seg=30)
            g = np.random.default_rng(i)
            for k in range(13):
                a = g.uniform(0, TAU); r = g.uniform(.03, .075); o = g.uniform(-.03, .03, 2); tube([(o[0]+r*math.cos(a+t)*(1+.2*math.sin(3*t)), o[1]+r*.8*math.sin(a+t), .083+.008*math.sin(t*2+k)) for t in np.linspace(0, 4.2, 9)], .0042, 'wax#f4d878', 5, 0)
            for x_, y_, r in ((.055, .035, 20), (.03, .065, 60)):
                with at(x_, y_, .098, (rand(8, 20), rand(-12, 12), r)):
                    cyl(.036, .008, m='gloss#c88a6a', seg=20, b=.002); torus(.036, .0045, (0, 0, .004), 'gloss#6a3018', seg=20, seg2=6); tube([(.024*(1-t/9)*math.cos(t), .024*(1-t/9)*math.sin(t), .009) for t in np.linspace(0, 7, 14)], .0025, 'gloss#8a4a30', 4, 0)
            for x_, y_ in ((-.05, .045), (-.07, .0)):
                ball(.026, (x_, y_, .088), 'gloss#fbf6ea', s=(1.2, 1, .55), seg=16, rows=9); ball(.014, (x_, y_, .0985), 'gloss#f09a1a', s=(1.1, 1, .5), seg=12, rows=7)
            [extr(rrect(.05, .085, .004, 2), .0015, (.02+.015*k, -.105, .115), 'leaf#14301c', 'xz', b=0, rot=(-14, 0, -8+10*k)) for k in range(2)]; [pipe(.007, .0045, .005, (-.02+.02*math.cos(k*2.4)*(1+k*.1), -.03+.018*math.sin(k*2.4)*(1+k*.1), .094), 'leaf#7ac84a', seg=9, b=0) for k in range(9)]
            [rod((-.16+.012*k, -.06, .102), (.13, .1+.016*k, .106), .0035, 'gloss#7a1a14', seg=6, r2=.0022) for k in range(2)] if i != 1 else None
    with at(.95, -.5, 1.067):
        lathe([(0, 0), (.04, 0), (.042, .1), (.036, .1), (.034, .01), (0, .01)], m='wood#c8a060', seg=18); [rod((.015*math.cos(a), .015*math.sin(a), .02), (.03*math.cos(a), .03*math.sin(a), .2), .0035, 'wood#e0c08a', seg=5) for a in np.arange(9)*.7]
    # menu strips and stools
    [(box(.09, .012, .34, (-.75+.14*i, .27, 1.98), 'wood#d8b880', (0, 0, 0), b=.003), [tube([(-.75+.14*i-.022, .262, 2.27-.07*k), (-.75+.14*i+.022, .262, 2.265-.07*k)], .004, 'gloss#1d1f22', 4, 0) for k in range(4)], tube([(-.75+.14*i, .262, 2.28), (-.75+.14*i+.004, .262, 2.03)], .0035, 'gloss#1d1f22', 4, 0)) for i in range(6)]
    for x in (-.62, 0, .62):
        with at(x, -1.12, 0, (0, 0, x*30)):
            lathe([(0, .5), (.16, .5), (.17, .515), (.17, .54), (.155, .575), (.1, .59), (0, .592)], m='gloss#a8281c', seg=30, sm=0); torus(.168, .007, (0, 0, .52), 'brass', seg=30, seg2=6); [(rod((.11*math.cos(a), .11*math.sin(a), .5), (.17*math.cos(a), .17*math.sin(a), 0), .017, w, seg=9)) for a in np.radians((45, 135, 225, 315))]; [rod((.15*math.cos(a), .15*math.sin(a), .2), (.15*math.cos(b), .15*math.sin(b), .2), .01, w, seg=7) for a, b in zip(np.radians((45, 135, 225, 315)), np.radians((135, 225, 315, 45)))]


def legs_(x, y):
    for a in (.8, 2.4, 3.9, 5.5):
        rod((x+.1*math.cos(a), y+.1*math.sin(a), .55), (x+.16*math.cos(a), y+.16*math.sin(a), 0), .014, 'wood#5a3420')


@asset('city', 'fish-market-stall', MK+' fishing', 'seafood ice vendor')
def _():
    bl, w = '#2f6f94', '#f4f2ea'
    box(2.2, .95, .08, (0, .02, 0), 'steel#4a4e54', b=.01); boards(2.2, .66, 9, .03, (0, -.46, .08), 'gloss~.6'+bl, vert=True); [boards(.92, .66, 4, .03, (s*1.09, .02, .08), 'gloss~.6'+bl, vert=True, rot=(0, 0, 90)) for s in sides()]; box(2.28, .06, .06, (0, -.49, .74), 'paint#ece9e2', b=.008); [box(.06, .06, 2.3, (s*1.1, y, 0), 'paint#ece9e2', b=.006) for s in sides() for y in (-.52, .52)]; box(2.2, .06, .06, (0, .5, 1.12), 'steel', b=0)
    # crushed ice banked in a steel tray
    tl = 17; ht = lambda y: .86+(y+.45)*math.tan(math.radians(tl))
    with at(0, 0, .8, (tl, 0, 0)):
        box(2.16, 1.02, .02, (0, .02, 0), 'steel', b=0); [box(2.16, .02, .1, (0, .02+s*.51, 0), 'steel', b=.003) for s in sides()]; [box(.02, 1.02, .1, (s*1.08, .02, 0), 'steel', b=.003) for s in sides()]
        p = sheet(lambda u, v: (-1.06+2.12*u, -.48+1.0*v, .075+.018*math.sin(u*37+v*9)*math.sin(v*23+u*5)+.012*math.sin(u*71)*math.sin(v*49)), 32, 16, 'snow#e4f0f6', 0)
        g = np.random.default_rng(3)
        for i in range(60):
            r = g.uniform(.012, .026); x, y = g.uniform(-1.04, 1.04), g.uniform(-.47, .5); rock(r*1.3, r, r, (x, y, .088), 'gem#d4ecf8', tuple(g.uniform(0, 360, 3)), cuts=5, sub=0)
        # the catch: silver bass, red snapper, mackerel, salmon steaks, squid, crab, prawns, oysters
        def fsh(x, y, L_, rot, back, belly, kind, z=.105):
            with at(x, y, z, (0, 90, rot)):
                R = [(.012, .014, 0, 0), (.032, .05, .1, 0), (.05, .085, .28, 0), (.05, .09, .45, 0), (.034, .058, .7, 0), (.014, .024, .88, 0), (.008, .026, .93, 0)]; k = L_/.42; n = len(S.parts); fish(L_, [(a*k, b*k*(.8 if kind == 'm' else 1), c, o) for a, b, c, o in R], m='scale~.12#ffffff', fin='leaf'+back, n=10, eye=.0095*k, dorsal=(.3, .62, .034*k), tail=.062*k, pec=.034*k, anal=.024*k)
                for q in S.parts[n:]:
                    if q.mat.startswith('scale'):
                        V = q.V; T = np.linalg.inv(S.stack[-1]); l = V @ T[:3, :3].T+T[:3, 3]; h = l[:, 2]/(.09*k); c = ramp(h, (-1, belly), (-.1, belly), (.35, back), (1, back)); c *= (1-.45*((np.sin(l[:, 1]/k*95+4*np.sin(h*4)) > .35) & (h > .1)))[:, None] if kind == 'm' else 1; q.tint = np.clip(c*(1.25 if kind != 'r' else 1), 0, 1)
        for i in range(4):
            fsh(-.86+.135*i, .22, .44, 8+rand(-5, 5), '#5a7084', '#e8eef0', 's')
        for i in range(4):
            fsh(-.28+.15*i, .24, .42, 6+rand(-6, 6), '#d84a34', '#f8c0a8', 'r')
        for i in range(5):
            fsh(-.9+.12*i, -.24, .32, 4+rand(-6, 6), '#1f4a66', '#dfe8ea', 'm')
        for i in range(4):   # salmon steaks with skin and fat lines
            with at(-.2+.135*i, -.3+.02*(i % 2), .11, (8, -10, 12*i)):
                o = spline([(0, .06), (.05, .045), (.062, 0), (.045, -.05), (.02, -.075), (.01, -.02), (0, -.005), (-.01, -.02), (-.02, -.075), (-.045, -.05), (-.062, 0), (-.05, .045)], 2, True)[::-1]; extr(o, .024, m='gloss#f47a4a', plane='xy', b=.003); tube([(x, y, .012) for x, y in o], .0055, 'gloss#5a6a78', 6, 0, True); [tube([(s*(.012+.012*k), .035-.01*k, .025), (s*(.02+.012*k), 0, .026), (s*(.012+.01*k), -.04, .025)], .0016, 'wax#fbd8c0', 4, 3) for s in sides() for k in range(3)]; cyl(.007, .002, (0, .018, .024), 'gloss#ded3b8', seg=10)
        for x, y, r in ((.55, .3, 10), (.82, .26, -14)):   # crabs
            with at(x, y, .12, (0, 0, r)):
                sculpt([E((0, 0, .01), (.095, .065, .034), '#d8482a'), E((0, .02, .026), (.07, .042, .022), '#e05a34')]+[cut(E((s*.03, -.066, .02), (.012, .012, .01)), .005) for s in sides()], .02, 40, 'gloss#ffffff', relief=lambda V, N: .0025*ripple(V, 40, 3)); [(ball(.0065, (s*.024, -.066, .032), 'gloss#1d1f22', seg=8, rows=6), rod((s*.024, -.055, .02), (s*.024, -.066, .03), .004, 'gloss#d8482a', seg=6)) for s in sides()]
                for s in sides():
                    [tube([(s*.07, -.02+.025*q, .01), (s*.125, -.02+.036*q, .05), (s*.165, -.01+.05*q, .012), (s*.18, .0+.055*q, -.02)], [.011, .009, .006, .002], 'gloss#d8482a', 5, 2) for q in range(4)]; tube([(s*.07, -.045, .012), (s*.125, -.075, .03), (s*.11, -.125, .02)], [.012, .014, .012], 'gloss#d8482a', 8, 4); sculpt([L([(s*.11, -.12, .02), (s*.085, -.155, .022), (s*.055, -.185, .02)], [.02, .022, .004], '#e05a34'), L([(s*.115, -.14, .02), (s*.1, -.185, .02), (s*.07, -.2, .02)], [.012, .009, .003], '#f0c8a0', .006)], .008, 28, 'gloss#ffffff')
        for i in range(9):   # prawns
            with at(.42+.075*(i % 5), .02+.09*(i//5), .11, (0, 0, 24*i)):
                q = [(.045*math.cos(t), .045*math.sin(t), 0) for t in np.linspace(-.6, 3.0, 11)]; tube(q, [.004, .012, .015, .0125, .015, .0125, .0145, .011, .012, .008, .004], 'gloss#f08a5a', 7, 0); [tube([(.037*math.cos(t), .037*math.sin(t), .0), (.02*math.cos(t), .02*math.sin(t), -.006)], .0022, 'gloss#f4a880', 4, 0) for t in np.linspace(.2, 1.6, 5)]; [tube([q[-1], (-.06, .03+.01*s, .02), (-.03+.02*s, -.05, .03)], .0012, 'gloss#e06a3a', 4, 4) for s in sides()]; leaf(.026, .02, q[0], 'gloss#e06a3a', (0, 0, -120), n=3)
        for i in range(7):   # oysters
            with at(.42+.13*(i % 5), -.2-.14*(i//5), .1, (rand(-8, 8), rand(-8, 8), rand(0, 360))):
                f = lambda k, h: lambda u, v: (.055*k*v*(1+.18*math.cos(u*TAU))*math.cos(u*TAU), .042*k*v*math.sin(u*TAU)*(1+.06*math.sin(u*40)*v), h+.02*v*v); sheet(f(1, 0), 14, 3, 'leaf#8a8478', .004); sheet(f(.9, .0045), 14, 2, 'gloss#f0ece4', 0); blob(.021, (.004, 0, .013), 'gloss#c8b8a0', (1.25, .9, .35), n=.15, sub=2)
        for i in range(5):   # lemon halves, parsley
            x, y = (-.33, -.05, .3, .98, .98)[i], (-.03, -.06, -.02, -.05, -.32)[i]
            with at(x, y, .1, (rand(-14, 14), rand(-14, 14), 0)):
                ball(.036, m='gloss#f4cc20', seg=18, rows=7, lo=-90, hi=0); cyl(.0345, .002, (0, 0, .0), 'gloss#fbf2b0', seg=18, b=0); [extr([(.004, 0), (.029, -.0085), (.031, 0), (.029, .0085)], .002, (0, 0, .002), 'gloss#f4d848', 'xy', b=0, rot=(0, 0, a)) for a in range(0, 360, 45)]
        foliage([((x, y, .1), None) for x, y in ((-.95, -.02), (-.6, -.03), (.12, -.04), (.38, -.43), (.75, -.42), (1.0, .12))], .06, 12, .03, .02, tint=('#2f7a2a', '#6ab83a'))
        for x, y, t in ((-.65, -.45, 'BASS 9'), (-.02, -.46, 'SALMON'), (.62, -.46, 'CRAB 12')):
            with at(x, y, .1, (-tl, 0, 0)):
                rod((0, .004, -.02), (0, .004, .1), .005, 'steel', seg=6); box(.2, .008, .1, (0, 0, .08), 'gloss#1d1f22', b=.003); sign(t, .04, (0, -.0065, .11), 'paint#ece9e2', t=.003)
    # striped canopy with scalloped edge, sign and lamps
    with at(0, 0, 0, (0, 0, 90)):
        awning((.62, 2.62), (-1.02, 2.2), 2.5, 10, (bl, w), .16, .04, 'leaf')
    [beam((s*1.1, -.52, 2.2), (s*1.1, -.95, 2.2), .04, .04, 'paint#ece9e2') for s in sides()]; box(2.26, .05, .05, (0, .55, 2.55), 'paint#ece9e2', b=0); [rod((s*1.1, .52, 2.28), (s*1.1, .55, 2.6), .022, 'paint#ece9e2') for s in sides()]
    with at(0, -.5, 1.96):
        box(1.3, .04, .28, (0, 0, 0), 'wood'+bl, b=.01); box(1.24, .012, .22, (0, -.024, .03), 'paint#ece9e2', b=0); sign('FRESH FISH', .13, (0, -.032, .075), 'paint'+bl, t=.01, serif=True); [rod((s*.55, 0, .28), (s*.55, 0, .34), .006, 'steel') for s in sides()]
    for x in (-.55, .55):
        rod((x, .0, 2.4), (x, .0, 2.1), .005, 'gloss#1d1f22', seg=5); lathe([(.02, .1), (.05, .08), (.14, 0), (.146, 0), (.055, .09), (.03, .12), (0, .12)][::-1], (x, .0, 2.0), 'enamel'+bl, 26); ball(.05, (x, .0, 2.02), 'glow#fff0c8*1.6', seg=14, rows=9)
    # hanging scale with a mackerel, crates, bucket, coiled rope
    with at(1.1, -.72, 2.15):
        rod((0, 0, .05), (0, 0, -.12), .005, 'steel'); cyl(.09, .05, (0, 0, -.21), 'paint#ece9e2', axis='y', c=True, seg=30, b=.006); cyl(.078, .004, (0, -.027, -.21), 'paint#fbf8ee', axis='y', seg=26, b=0); [box(.003, .002, .014, (.066*math.sin(a), -.03, -.21+.066*math.cos(a)), 'gloss#1d1f22', (0, math.degrees(a), 0), b=0, c=True) for a in np.arange(16)*TAU/16]; beam((0, -.031, -.21), (.035, -.031, -.16), .006, .002, 'paint#c8302a'); rod((0, 0, -.3), (0, 0, -.42), .005, 'steel'); [rod((0, 0, -.42), (.13*math.cos(a), .13*math.sin(a), -.62), .003, 'steel', seg=5) for a in (0, 2.1, 4.2)]; lathe([(0, 0), (.09, .008), (.135, .045), (.13, .05), (.08, .014), (0, .008)], (0, 0, -.66), 'steel', 28)
    for z, r in ((0, 4), (.28, -5)):
        with at(1.5, -.1, z, (0, 0, r)):
            box(.5, .38, .02, m='paint#2f7fc0', b=0); [box(.5, .02, .25, (0, s*.18, 0), 'paint#2f7fc0', b=.004) for s in sides()]; [box(.02, .34, .25, (s*.24, 0, 0), 'paint#2f7fc0', b=.004) for s in sides()]; [box(.05, .01, .13, (-.18+.09*i, -.193, .05), 'paint#235f94', b=0) for i in range(5)]
    with at(1.5, -.1, .5):
        blob(.2, (0, 0, -.05), 'snow', (1.05, .75, .32), n=.15, freq=3, sub=2); [rock(.05, .04, .035, (rand(-.16, .16), rand(-.11, .11), .02), 'gem#d4ecf8', (rand(0, 90), 0, rand(0, 360)), cuts=5, sub=0) for _ in range(12)]
    with at(-1.42, -.25, 0):
        lathe([(0, .01), (.13, 0), (.17, .3), (.178, .31), (.165, .31), (.125, .02), (0, .02)], m='steel', seg=30); tube([(-.17, 0, .29), (-.13, -.12, .4), (0, -.18, .43), (.13, -.12, .4), (.17, 0, .29)], .005, 'steel', 6, 4); blob(.16, (0, 0, .24), 'snow', (1, 1, .4), n=.15, sub=2)
        for a in (20, 140, 250):
            with at(.05*math.cos(math.radians(a)), .05*math.sin(math.radians(a)), .36, (-70, 0, a)):
                fish(.3, [(.01, .012, 0, 0), (.026, .036, .15, 0), (.034, .055, .4, 0), (.022, .036, .7, 0), (.008, .016, .9, 0)], m='scale~.12#9ab0be', fin='leaf#5a7084', n=11, eye=.008, dorsal=(.3, .62, .03), tail=.05, pec=.03, anal=.02)


@asset('city', 'spice-market-baskets', MK+' open-world-rpg', 'bazaar colourful sacks')
def _():
    C = (('#c23a22', '#e8642e'), ('#e09a14', '#f8c838'), ('#b85a1a', '#e08a3a'), ('#6a7a2c', '#a8b048'), ('#7a2e16', '#b0522a'), ('#d8b828', '#f8e468'), ('#4a2214', '#7c4426')); g = np.random.default_rng(6)
    # patterned rug with knotted fringe
    p = sheet(lambda u, v: ((u-.5)*2.3, (v-.5)*1.75, .009+.004*math.sin(u*19+v*4)*math.sin(v*13)), 54, 40, 'cloth#ffffff', 0); X, Y = np.abs(p.V[:, 0])/1.15, np.abs(p.V[:, 1])/.875; m = np.maximum(X*1.15-.275, Y*.875)/.875
    c = np.tile(lin('#7a2230'), (len(X), 1)); dm = np.abs(((p.V[:, 0]+5) % .46)-.23)/.23+np.abs(((p.V[:, 1]+5) % .46)-.23)/.23
    for k, q in ((dm < .75, '#1f3a5a'), (dm < .5, '#d8a848'), (dm < .28, '#7a2230'), (np.maximum(X*1.15, Y*.875+.275) > .93, '#e0b860'), (np.maximum(X*1.15, Y*.875+.275) > .985, '#1f3a5a'), (np.maximum(X*1.15, Y*.875+.275) > 1.08, '#7a2230')):
        c[k] = lin(q)
    p.tint = c*(1+.12*ripple(p.V, 9, 2))[:, None]; [tube([(s*1.15, y, .012), (s*1.2, y+rand(-.01, .01), .012), (s*(1.24+rand(0, .02)), y+rand(-.02, .02), .005)], [.008, .006, .003], 'cloth#e8d8b0', 4, 2) for s in sides() for y in np.linspace(-.85, .85, 28)]
    # open sacks with rolled rims, heaped with raked spice
    def heap(r, h, c, at_, seed, whole=None):
        n = 32; k = 8; V = [(0, 0, h)]
        for i in range(1, k+1):
            for a in np.arange(n)*TAU/n:
                t = i/k; V.append((r*t*math.cos(a), r*t*math.sin(a), h*(1-t)**1.12+.006*math.sin(a*5+seed)*t+.004*math.sin(a*20+t*9)*(1-t)*4*t))
        F = [(0, 1+j, 1+(j+1) % n) for j in range(n)]+[t for i in range(k-1) for j in range(n) for t in ((1+i*n+j, 1+(i+1)*n+j, 1+(i+1)*n+(j+1) % n), (1+i*n+j, 1+(i+1)*n+(j+1) % n, 1+i*n+(j+1) % n))]; V = np.array(V); emit(V, F, 'sand~.35#ffffff', at_, soft=60, tint=np.clip(ramp(ripple(V, 16, seed)*.5+.45+V[:, 2]/h*.2, (0, c[0]), (1, c[1])), 0, 1))
    for i in range(6):
        x, y = -.72+(i % 3)*.7+.03*(i//3), -.36+(i//3)*.68; c = C[i]; h = .42 if i > 2 else .3
        V, F = [], []; n = 30; prof = [(.02, 0), (.2, .0), (.255, .04), (.285, h*.4), (.27, h*.75), (.255, h*.92), (.275, h+.0), (.305, h+.012), (.318, h-.012), (.31, h-.035), (.292, h-.04)]; prof = spline([(a, 0, b) for a, b in prof], 2)[:, [0, 2]]
        for r, z in prof:
            for a in np.arange(n)*TAU/n:
                f = 1+.022*math.sin(a*7+i+z*9)+.018*math.sin(a*13+z*25+i*2)*(z > .02); V.append((r*f*math.cos(a), r*f*math.sin(a)*.97, z+.008*math.sin(a*4+i)*(z/h)**2))
        k = len(prof); F = [t for q in range(k-1) for j in range(n) for t in ((q*n+j, q*n+(j+1) % n, (q+1)*n+(j+1) % n), (q*n+j, (q+1)*n+(j+1) % n, (q+1)*n+j))]; V = np.array(V); p = emit(V, F, 'canvas#ffffff', (x, y, .014), soft=70, tint=np.clip(lin('#cbb48c')*(1+.16*ripple(V, 7, i)-.25*np.exp(-V[:, 2]/.05))[:, None], 0, 1))
        heap(.262, .2, c, (x, y, h-.01), i)
        [ball(rand(.004, .009), (x+.27*math.cos(a), y+.27*math.sin(a), h+.022), 'leaf'+c[1], seg=6, rows=4) for a in g.uniform(0, TAU, 9)]
        a = -1.1+.5*(i % 3); o = np.array((x+.1*math.cos(a), y+.1*math.sin(a), h+.115))
        with at(*o, rot=(0, -24, math.degrees(a))):   # brass scoop, half buried
            sheet(lambda u, v: (.0+.1*v, .038*math.sin((u-.5)*2.9)*(1-.35*v**4), -.036*math.cos((u-.5)*2.9)*(1-.35*v**4)+.012), 14, 7, 'brass', .0025); tube([(.1, 0, -.004), (.13, 0, .004), (.21, 0, .012), (.24, 0, .01)], [.012, .0065, .008, .011], 'brass', 9, 4)
        with at(x, y-.305, h*.52, (-3, 0, rand(-4, 4))):   # hand-lettered tag on a loop
            box(.17, .006, .085, m='paint#f4e6c4', b=0, c=True); sign(('PAPRIKA', 'CURCUMA', 'MASALA', 'ZAATAR', 'CLOVE', 'SAFFRON')[i], .026, (0, -.004, -.012), 'gloss#4a1c12', t=.0025); tube([(-.06, 0, .04), (0, .01, .12), (.06, 0, .04)], .002, 'cloth#a98d5d', 4, 3)
    # woven basket of dried chillies, bowl of star anise, cinnamon bundles
    def weave(r, h, at_, m='#b08048'):
        with at(*at_):
            cyl(r*.8, .012, m='wood'+m, seg=26, b=0); n = 26
            for k in range(9):
                z = .012+h*k/8; R = r*(.8+.2*(k/8)**.7); tube([((R+.006*(-1)**(j+k))*math.cos(j*TAU/n/1), (R+.006*(-1)**(j+k))*math.sin(j*TAU/n/1), z) for j in range(n)], h/17, 'wood'+m, 4, 0, True)
            [tube([(r*.8*math.cos(a), r*.8*math.sin(a), .0), (r*.93*math.cos(a), r*.93*math.sin(a), h*.4), (r*math.cos(a), r*math.sin(a), h)], .006, 'wood#8a5c30', 5, 2) for a in np.arange(13)*TAU/13]; torus(r+.004, .013, (0, 0, h+.01), 'wood#8a5c30', seg=34, seg2=7)
    weave(.2, .17, (-.98, -.66, .014)); weave(.17, .13, (.98, -.7, .014))
    for i in range(26):
        a, r = g.uniform(0, TAU), .13*math.sqrt(g.random()); b = g.uniform(0, TAU); l = g.uniform(.07, .11); q = np.array((-.98+r*math.cos(a), -.66+r*math.sin(a), .175+.045*(1-r/.13)+g.uniform(0, .02))); d = np.array((math.cos(b), math.sin(b), g.uniform(-.2, .35)))*l; n = np.array((-math.sin(b), math.cos(b), .3))*.014; p = tube([q-d*.5, q+n, q+d*.5], [.007, .011, .0015], 'gloss'+pick('#a81c12', '#c42a18', '#8a1410'), 6, 2); tube([q-d*.5, q-d*.72+[0, 0, .006]], [.003, .002], 'leaf#6a7a30', 5, 0)
    for i in range(13):
        a, r = i*2.4, .034*math.sqrt(i); 
        with at(.98+r*math.cos(a), -.7+r*math.sin(a), .15+.03*(1-r/.13), (rand(-25, 25), rand(-25, 25), rand(0, 90))):
            [ball(.017, (.018*math.cos(t), .018*math.sin(t), 0), 'leaf#6a3a1c', s=(1.25, .42, .5), rot=(0, 0, math.degrees(t)), seg=6, rows=4) for t in np.arange(7)*TAU/7]
    for i, (x, y, r) in enumerate(((.33, -.76, 14), (.52, -.78, -8))):
        with at(x, y, .03, (0, 0, r)):
            for k, (u, z) in enumerate(((-.022, 0), (.0, 0), (.022, 0), (-.011, .02), (.011, .02), (0, .04))):
                [tube([(u+s*.0055, -.1-.006*(k % 3), z), (u+s*.0055, .1, z)], .0065, 'wood#9a5a30', 7, 0) for s in sides()]
            tube([(.034*math.cos(a), 0, .016+.034*math.sin(a)) for a in np.arange(14)*TAU/14], .003, 'cloth#d8c090', 5, 0, True)
    # low stand of jars and a balance at the back, garlic and chillies strung overhead
    box(2.0, .28, .04, (0, .82, .5), 'wood#7a4a2a', b=.006); [box(.05, .24, .5, (s*.9, .82, 0), 'wood#5a3420', b=.005) for s in sides()]; box(1.8, .03, .1, (0, .82, .3), 'wood#5a3420', b=0)
    for i in range(6):
        x = -.86+.17*i; c = C[(i*2+1) % 7]; lathe([(0, 0), (.055, 0), (.06, .01), (.06, .12), (.05, .14), (0, .14)], (x, .84, .542), 'sand~.35'+c[1], 18); lathe([(.05, .139), (.056, .145), (.056, .17), (0, .17)], (x, .84, .542), 'wood#c79a63', 18); box(.05, .003, .035, (x, .778, .585), 'paint#f4e6c4', b=0)
    with at(.5, .82, .54):
        lathe([(0, 0), (.09, 0), (.095, .01), (.06, .025), (.02, .04), (.014, .06), (.02, .16), (.012, .18), (.012, .36), (.02, .375), (0, .4)], m='brass', seg=26, sm=1); tube([(-.24, 0, .315), (-.1, 0, .34), (0, 0, .35), (.1, 0, .355), (.24, 0, .345)], [.005, .008, .012, .008, .005], 'brass', 8, 4)
        for s, z in ((-1, .3), (1, .33)):
            [rod((s*.24, 0, z+.01), (s*.24+.075*math.cos(a), .075*math.sin(a), z-.2), .002, 'brass', seg=4) for a in (0, 2.1, 4.2)]; lathe([(0, 0), (.05, .006), (.085, .03), (.082, .033), (.045, .011), (0, .006)], (s*.24, 0, z-.23), 'brass', 24)
        heap(.055, .04, C[1], (-.24, 0, .08), 3); [cyl(.02-.003*i, .03, (.22+.035*i, 0, .108), 'brass', seg=12, b=.003) for i in range(2)]
    [rod((s*.97, .88, 0), (s*.97, .88, 1.5), .026, 'wood#5a3420', seg=10) for s in sides()]; rod((-1.08, .88, 1.46), (1.08, .88, 1.46), .022, 'wood#7a4a2a', seg=10)
    for i in range(6):
        x = -.8+.32*i; cord([(x, .88, 1.46), (x+.004, .86, 1.2), (x, .87, .92)], .006, 'cloth#a98d5d', 2, seg=5, lobes=2) if False else tube([(x, .87, 1.45), (x, .86, .95)], .005, 'cloth#a98d5d', 5, 0)
        for k in range(11 if i % 2 == 0 else 6):
            z = 1.38-(.038 if i % 2 == 0 else .075)*k; a = k*2.4
            if i % 2 == 0:
                q = np.array((x, .86, z)); d = np.array((math.cos(a)*.6, math.sin(a)*.6, -.8)); tube([q, q+d*.04+[0, 0, .01], q+d*.1], [.007, .011, .0015], 'gloss'+pick('#a81c12', '#c42a18'), 6, 2)
            else:
                lathe([(0, -.045), (.024, -.04), (.036, -.018), (.028, .008), (.009, .024), (.006, .04), (0, .042)], (x+.026*math.cos(a), .86+.026*math.sin(a), z), 'leaf#f0e8dc', 9, (rand(-30, 30), rand(-30, 30), 0), flute=(6, .05))


@asset('city', 'pretzel-crepe-kiosk', MK, 'snack stand round')
def _():
    pk, w, gd = 'paint#e27f9a', 'paint#fbf6ec', 'gold'
    N8 = np.radians(np.arange(8)*45+22.5); oc = lambda r: [(r*math.cos(a), r*math.sin(a)) for a in N8]
    extr(oc(1.16), .08, m='paint#7a3a4a', plane='xy', b=.012); extr(oc(1.08), .8, (0, 0, .08), pk, 'xy', b=0); extr(oc(1.13), .05, (0, 0, .88), w, 'xy', b=0, holes=[[(x*.55, y*.55) for x, y in oc(1)[::-1]]])
    for k in range(8):   # moulded panels and turned pilasters
        with at(rot=(0, 0, k*45)):
            r = 1.08*math.cos(math.pi/8)
            for z, h, b in ((.18, .6, .6), ):
                box(.02, b, h, (r+.004, 0, z), w, b=.008); box(.02, b-.09, h-.09, (r+.0105, 0, z+.045), pk, b=.006); tube([(r+.022, y, zz) for y, zz in spline([(-.2, .25), (-.2, .71), (0, .66), (.2, .71), (.2, .25), (0, .3)], 3, True)], .008, gd, 5, 0, True) if k != 6 else None
        a = N8[k]; lathe([(.055, .08), (.055, .14), (.035, .17), (.045, .4), (.035, .8), (.055, .84), (.055, .88)], (1.08*math.cos(a), 1.08*math.sin(a), 0), w, 14, sm=0)
        lathe([(.05, .98), (.05, 1.02), (.03, 1.06), (.036, 1.5), (.028, 2.1), (.05, 2.16), (.05, 2.22), (0, 2.22)], (1.02*math.cos(a), 1.02*math.sin(a), 0), w, 14, sm=0); torus(.034, .007, (1.02*math.cos(a), 1.02*math.sin(a), 1.35), gd, seg=14, seg2=6)
    extr(oc(1.28), .05, (0, 0, .93), 'wood#a8733f', 'xy', b=.014, holes=[[(x*.55, y*.55) for x, y in oc(1)[::-1]]]); extr(oc(.75), .012, (0, 0, .882), 'wood#7a4a2a', 'xy', b=0)
    # scalloped canopy: swept striped gores with piping, valance, finial and bulbs
    for i in range(16):
        a0, a1 = math.radians(i*22.5), math.radians(i*22.5+22.5); c = 'cloth'+('#e0406a' if i % 2 else '#fbf4ea')
        R = lambda u: 1.45/math.cos(((a0+(a1-a0)*u)-math.radians(0)+math.pi/8*0) % (math.pi/4)-math.pi/8)*math.cos(math.pi/8)*1.04
        f = lambda u, v: ((R(u)*(1-v)**1.0+.05*v)*math.cos(a0+(a1-a0)*u), (R(u)*(1-v)+.05*v)*math.sin(a0+(a1-a0)*u), 2.2+.62*v**1.35+.05*math.sin(math.pi*u)*(1-v)*.5); sheet(f, 4, 9, c, .012)
        sheet(lambda u, v: (R(u)*1.004*math.cos(a0+(a1-a0)*u), R(u)*1.004*math.sin(a0+(a1-a0)*u), 2.205-.17*v*(.5+.5*math.sin(math.pi*u)**.6)), 8, 2, c, .008); q = f(0, 0); tube([f(0, v) for v in np.linspace(0, 1, 7)], .012, gd, 6, 0) if i % 2 == 0 else None
        am = (a0+a1)/2; ball(.028, (R(.5)*1.01*math.cos(am), R(.5)*1.01*math.sin(am), 2.0), 'glow#ffe0a0*1.6', seg=10, rows=7)
    lathe([(0, 0), (.1, 0), (.11, .03), (.05, .07), (.035, .13), (.06, .17), (.03, .2), (0, .2)], (0, 0, 2.78), gd, 24, sm=1)
    # the giant salted pretzel
    def pretzel(s, at_, rot, seg=12, salt=60, seed=1):
        with at(*at_, rot=rot, s=s):
            K = [(.1, -.36), (.2, -.2), (-.02, .0), (-.2, .16), (-.36, .02), (-.4, -.22), (-.24, -.42), (0, -.44), (.24, -.42), (.4, -.22), (.36, .02), (.2, .16), (.02, 0), (-.2, -.2), (-.1, -.36)]; K = [(-.16, .41), (-.05, .2), (.06, .04), (.2, -.14), (.37, -.24), (.47, -.08), (.42, .2), (.2, .39), (0, .43), (-.2, .39), (-.42, .2), (-.47, -.08), (-.37, -.24), (-.2, -.14), (-.06, .04), (.05, .2), (.16, .41)]
            q = spline([(x, -(.05 if i in (2, ) else 0)+(.03 if i in (14, ) else 0)-(.045 if i in (0, 16) else 0), -z) for i, (x, z) in enumerate(K)], 4); t = np.linspace(-1, 1, len(q)); p = tube(q, list(.088-.034*np.abs(t)**2.2), 'food~.5#ffffff', seg, 0); shade(p, np.clip(ramp(ripple(p.V, 4, seed)*.4+.5+0*t[0], (0, '#7c3c12'), (.5, '#a8561c'), (1, '#c8782e')), 0, 1)); g = np.random.default_rng(seed)
            for i in range(salt):
                k = g.integers(3, len(q)-3); a = g.uniform(-1.3, 1.3); r = .088-.034*abs(t[k])**2.2; d = q[k+1]-q[k-1]; d /= np.linalg.norm(d); u = np.cross(d, (0, 1, 0)); rock(.026, .02, .018, tuple(q[k]+np.array((0, -1, 0))*r*math.cos(a)+u*r*math.sin(a)), 'gloss#fffdf6', tuple(g.uniform(0, 360, 3)), cuts=5, sub=0)
    pretzel(1.25, (0, 0, 3.48), (0, 0, 0), 14, 90); rod((0, .03, 2.95), (0, .03, 3.12), .035, gd)
    sign('PRETZELS', .15, (0, -1.31, 2.27), 'gloss#f8d860', t=.02, serif=True, edge='#7a2a3a') if False else None
    sign('CREPES', .115, (0, -1.013, .5), 'paint#8a1f3a', t=.012, serif=True); [ball(.016, (x, -1.012, .45), gd, s=(1, .5, 1), seg=10, rows=6) for x in (-.1, 0, .1)]
    # crepe griddle with batter spreader and a folded crepe, pretzel tree, sauces, till, cone stack
    with at(-.45, -.98, .98):
        cyl(.2, .06, m='steel', seg=34, b=.01); cyl(.19, .02, (0, 0, .06), 'gloss#202226', seg=34, b=.004); p = cyl(.168, .006, (0, 0, .08), 'food#ffffff', seg=34, b=0); shade(p, np.clip(ramp(ripple(p.V, 15, 3)*.6+.5, (0, '#d89a48'), (.6, '#f2d494'), (1, '#f8e4b0')), 0, 1)); rod((.02, -.03, .092), (.16, -.12, .16), .006, 'wood#c79a63', seg=7); rod((-.035, .0, .092), (.075, -.06, .092), .007, 'wood#c79a63', seg=7); [cyl(.014, .02, (.06*i-.06, -.2, .02), 'gloss#202226', axis='y', seg=12, b=0) for i in range(3)]
    with at(-.86, -.62, .98, (0, 0, -38)):
        cyl(.13, .008, m='ceramic', seg=28, b=.002); sheet(lambda u, v: (.0+.11*v*math.sin((u-.5)*1.5), -.06+.12*v*math.cos((u-.5)*1.5), .014+.012*math.sin(u*9)*v), 14, 7, 'food#eec988', .012); sheet(lambda u, v: (.004+.1*v*math.sin((u-.5)*1.4), -.058+.108*v*math.cos((u-.5)*1.4), .034+.01*math.sin(u*8+1)*v), 14, 7, 'food#e4b468', .008); [ball(.014, (.03*math.cos(a), .02*math.sin(a), .05), 'gloss#d8202a', s=(1, 1, 1.15), seg=10, rows=7) for a in (0, 2, 4)]; tube([(-.06, .05, .046), (-.02, .0, .052), (.02, .05, .05), (.05, .0, .05)], .004, 'gloss#3a1a0c', 5, 4)
    with at(.32, -1.03, .98):
        lathe([(0, 0), (.09, 0), (.09, .012), (.03, .025), (.012, .03), (.012, .56), (.022, .58), (0, .6)], m=gd, seg=24)
        for i in range(4):
            z = .17+.12*i; a = i*50; rod((0, 0, z+.07), (.1*math.sin(math.radians(a)), -.1*math.cos(math.radians(a)), z+.09), .006, gd, seg=7); pretzel(.19, (.1*math.sin(math.radians(a)), -.1*math.cos(math.radians(a)), z), (0, 0, a), 7, 10, i+2)
    for i, c in enumerate(('#5a2a12', '#d8304a', '#f0c030')):
        with at(.74+.09*i, -.72+.09*i, .98):
            lathe([(0, 0), (.036, 0), (.038, .02), (.036, .12), (.024, .14), (.024, .152), (.008, .19), (0, .195)], m='gloss'+c, seg=16)
    [lathe([(0, 0), (.006, 0), (.036, .15), (.033, .15), (0, .02)], (.99, -.3, .985+.02*i), 'paint#f0c878', 14) for i in range(5)]
    with at(.3, .62, .92):
        box(.34, .3, .14, m='gloss#c8304a', b=.02); extr([(-.15, 0), (.12, 0), (.12, .2), (-.0, .2)], .3, (0, 0, .14), 'gloss#c8304a', 'yz', b=.012)
    bulbs((-1.0, -.42, 2.1), (.42, -1.0, 2.1), 0, .1) if False else None


@asset('city', 'ice-cream-van-pastel', MK+' open-world-crime-sandbox', 'vehicle vendor summer')
def _():
    pk, w, mt = 'paint#f7afc6', 'paint#fdf7ea', 'paint#a9e4d4'; st = 'steel#e4e8ec'
    # rounded body shell: superellipse sections swept from bonnet to tail, two-tone with a pinstripe
    ys = [-2.06, -2.03, -1.92, -1.7, -1.5, -1.32, -1.05, -.85, -.6, 1.7, 1.9, 1.98]; top = [.78, .9, 1.0, 1.05, 1.1, 1.36, 1.86, 2.05, 2.12, 2.12, 2.06, 1.95]; hw = [.7, .8, .88, .92, .935, .94, .945, .95, .95, .95, .92, .84]
    ysF = np.unique(np.r_[np.linspace(-2.06, 1.98, 44), ys]); T_, W_ = np.interp(ysF, ys, top), np.interp(ysF, ys, hw); n = 44; V, col = [], []
    for y, t, h in zip(ysF, T_, W_):
        for a in np.arange(n)*TAU/n:
            c, s = math.cos(a), math.sin(a); e = .3; zc, zh = (t+.36)/2, (t-.36)/2; z = zc+zh*abs(s)**e*(1 if s > 0 else -1); x = h*abs(c)**e*(1 if c > 0 else -1)*(1-.07*max(0, (z-1.0)/1.1)); V.append((x, y, z))
    V = np.array(V); m = len(ysF); F = np.array([t for i in range(m-1) for j in range(n) for t in ((i*n+j, (i+1)*n+j, (i+1)*n+(j+1) % n), (i*n+j, (i+1)*n+(j+1) % n, i*n+(j+1) % n))][::1])[:, ::-1]
    f = V[:, 2]-(.9+.09*np.sin(V[:, 1]*2.4+.6)); P, up, dn = isocut(V, F, f)
    # cut the serving hatch out of the left side
    def part(P, Fc, m_):
        q = P[Fc].mean(1); k = ~((q[:, 0] < -.5) & (q[:, 1] > -.25) & (q[:, 1] < 1.35) & (q[:, 2] > 1.12) & (q[:, 2] < 1.86)); u, inv = np.unique(Fc[k], return_inverse=True); emit(P[u], inv.reshape(-1, 3), m_, soft=50)
    part(P, up, w); part(P, dn, pk); [extr([(x, z) for x, z in V[i*n:(i+1)*n][:, [0, 2]]], .01, (0, y, 0), q, 'xz', b=0) for i, y, q in ((0, -2.055, pk), (m-1, 1.972, pk))]
    for s in sides():
        tube([(s*(np.interp(y, ys, hw)+.004), y, .9+.09*math.sin(y*2.4+.6)) for y in np.linspace(-1.95, 1.9, 40)], .011, st, 6, 0)
    X = -.95
    # hatch: frame, counter, tubs under glass, cones, awning, menu lollies
    box(.05, 1.72, .06, (X+.03, .55, 1.09), st, b=.008); box(.05, 1.72, .06, (X+.07, .55, 1.86), st, b=.008); [box(.05, .06, .78, (X+.05, .55+s*.83, 1.1), st, b=.008) for s in sides()]; box(.36, 1.8, .04, (X-.13, .55, 1.08), st, b=.012); [beam((X, .55+s*.7, .92), (X-.25, .55+s*.7, 1.07), .025, .025, st) for s in sides()]
    box(1.6, 1.8, .02, (0, .55, .98), 'steel', b=0); box(.02, 1.8, .9, (.55, .55, 1.0), mt, b=0); box(.45, 1.5, .1, (X+.33, .55, 1.0), 'steel', b=0)
    for i, c in enumerate(('#f8a8c0', '#fbeec0', '#7a4a30', '#a8dcb0', '#c8a0dc', '#f8c070')):
        with at(X+.33, -.04+.235*i, 1.1):
            box(.36, .2, .03, m=st, b=0); blob(.1, (0, 0, .05), 'snow'+c, (1.6, .9, .55), n=.18, freq=3, sub=2)
    for i in range(3):
        with at(X-.17, 1.0+.13*i, 1.1):
            [lathe([(0, 0), (.006, 0), (.036, .13), (.04, .14), (.03, .14), (0, .02)], (0, 0, .03*k), 'food#d8a050', 12, (180, 0, 0) if False else (0, 0, 0)) for k in range(4)]
    with at(0, .55, 0):
        awning((X+.03, 1.98), (X-.55, 1.8), 1.8, 10, ('#f58aa8', '#fdf7ea'), .13, .03); [rod((X, s*.86, 1.5), (X-.53, s*.86, 1.79), .01, st, seg=7) for s in sides()]
    for i, (y, k) in enumerate(((-.55, 0), (1.62, 1))):   # painted treats either side of the hatch
        with at(X-.012 if i else X-.014, y, 1.3, (0, 3.5, -90)):
            extr(rrect(.34, .5, .05, 5, 0, .25), .012, m=mt, b=0)
            for j in range(4):
                a, b = -.08+.16*(j % 2), .28 if j < 2 else .05; extr(np.vstack([[(-.045, 0), (.045, 0)], [(.045*math.cos(t), .11+.045*math.sin(t)) for t in np.linspace(0, math.pi, 8)]])+[a, b+.04], .02, (0, -.008, 0), 'gloss'+('#e8405a', '#f0b820', '#5ab8e0', '#7a4a30')[j], b=.003); box(.016, .012, .045, (a, -.008, b-.003), 'food#e0bc84', b=0)
    # cab glass, wipers, mirrors, doors, grille, lamps
    with at(0, -1.225, 1.62, (-29.5, 0, 0)):
        extr(rrect(1.62, .68, .1, 5, 0, 0), .02, (0, -.052, -.09), 'gloss#1c1e22', b=0); extr(rrect(1.54, .6, .08, 5, 0, 0), .02, (0, -.064, -.09), 'gloss#1f3a4a', b=.004)
        [rod((s*.12, -.085, -.39), (s*.55, -.085, -.16), .008, 'gloss#1c1e22', seg=6) for s in sides()]
    for s in sides():
        o = [(-1.02, 1.12), (-.5, 1.12), (-.5, 1.78), (-.78, 1.78)]; extr(o, .02, (s*.925, 0, 0), 'gloss#1f3a4a', 'yz', b=.003, rot=(0, 0, 0)) if s > 0 else extr([(-1.02, 1.12), (-.72, 1.12), (-.72, 1.78), (-.78, 1.78)], .02, (s*.925, 0, 0), 'gloss#1f3a4a', 'yz', b=.003)
        tube([(s*.955, -.42 if s > 0 else -.7, .5), (s*.955, -.42 if s > 0 else -.7, 1.1)], .006, 'gloss#5a4a50', 4, 0); box(.03, .13, .028, (s*.965, -.56, 1.0), st, b=.005); tube([(s*.9, -1.12, 1.2), (s*1.05, -1.2, 1.24), (s*1.08, -1.2, 1.36)], .011, st, 7, 3); ball(.085, (s*1.08, -1.2, 1.42), pk, s=(1, .4, 1), seg=18, rows=11); cyl(.07, .006, (s*1.08, -1.168, 1.42), st, axis='y', seg=18, b=0)
        with at(s*.66, -1.99, .84):
            lathe([(.12, -.02), (.135, .02), (.125, .045), (.108, .05), (.105, .03)], m=st, seg=30, rot=(90, 0, 0)); ball(.106, (0, -.03, 0), 'glow#fff4d4*1.2', s=(1, .35, 1), seg=22, rows=12); ball(.038, (0, -.055, -.19), 'glow#ffa030*1.1', s=(1.3, .4, .8), seg=12, rows=7)
        ball(.06, (s*.78, 1.985, .85), 'glow#e82030*.8', s=(.7, .3, 1.5), seg=14, rows=9)
    extr(rrect(.74, .2, .09, 5, 0, 0), .03, (0, -2.06, .72), 'gloss#3a2a30', b=.006); [box(.68, .02, .016, (0, -2.08, .64+.04*i), st, b=0) for i in range(5)]; extr(star(5, .06, .03), .02, (0, -2.09, .75), 'gloss#e8405a', b=.004)
    for y, d in ((-2.12, -1), (2.04, 1)):
        tube([(-.95, y-d*.22, .44), (-.86, y-.0, .44), (0, y+d*.05, .44), (.86, y, .44), (.95, y-d*.22, .44)], .055, st, 11, 5)
    box(.34, .015, .1, (0, -2.232, .4), w, b=.003); sign('1C3', .065, (0, -2.241, .417), 'gloss#1c1e22', t=.004)
    for y in (-1.38, 1.3):
        for s in sides():
            wheel(.33, .2, (s*.84, y, .33), rim=w, spokes=0, side=s); lathe([(0, .05), (.03, .05), (.06, .035), (.1, .01), (.13, 0)][::-1], (s*.935, y, .33), st, 18, (0, s*90, 0)); loft([[(s*(.86+x), y+r*math.cos(t), .34+r*math.sin(t)) for x, r in ((-.1, .37), (.12, .37), (.12, .415), (-.1, .415))] for t in np.linspace(-.05, math.pi+.05, 15)], mt, soft=40)
    # lettering, sprinkles, bunting, chime speaker and a giant sundae cone on the roof
    sign('ICE CREAM', .17, (X-.012, .55, .66), 'gloss#e0346a', (0, 0, -90), t=.02, serif=True, edge='white', wide=1.05); sign('ICE CREAM', .24, (-X+.004, .5, 1.3), 'gloss#e0346a', (0, 0, 90), t=.02, serif=True, wide=1.05)
    g = np.random.default_rng(2); [box(.01, .06, .018, (s*.957, g.uniform(-.9, 1.8), .46+.01*(_ % 9)+(_ > 8)*.09), 'gloss'+g.choice(['#f0c030', '#5ab8e0', '#7ac86a', '#ffffff', '#e8405a']), (g.uniform(0, 180), 0, 0), b=.004, c=True) for s in sides() for _ in range(18)]
    lathe([(.0, 0), (.03, 0), (.035, .08), (.1, .2), (.105, .21), (.09, .2), (.02, .08)], (.4, -.62, 2.2), st, 24, (90, 0, 0)); box(.06, .1, .1, (.4, -.6, 2.1), st, b=.004)
    with at(0, .5, 2.1):
        lathe([(0, 0), (.24, 0), (.25, .02), (.22, .05), (.1, .07), (0, .07)], m=st, seg=34)
        k = 26; cn = lambda a, z: ((.055+.225*z/.62)*(1+.0)*math.cos(a), (.055+.225*z/.62)*math.sin(a), .06+z); lathe([(.05, .06), (.06, .06), (.282, .68), (0, .68)], m='food#d89a48', seg=30); [tube([cn(d*z*3.2+a, z) for z in np.linspace(0, .6, 12)], .011, 'food#eec07a', 5, 0) for d in (-1, 1) for a in np.arange(9)*TAU/9]; torus(.285, .022, (0, 0, .68), 'food#eec07a', seg=36, seg2=8)
        def scoop(r, z, c, s):
            V, F = geo(11); lo = np.clip(-V[:, 2]+.1, 0, 1); a = np.arctan2(V[:, 1], V[:, 0]); R = r*(1+.035*fbm(V, 4, s, 3)+.14*np.exp(-((V[:, 2]+.62)/.16)**2)*(1+.4*np.sin(a*9+s))); emit(V*R[:, None]+[0, 0, z], F, 'snow~.5'+c, soft=70)
        scoop(.27, .8, '#f8a8c4', 1); scoop(.235, 1.1, '#fbefc8', 2); scoop(.19, 1.36, '#a8dcc0', 3)
        V, F = geo(12); k_ = V[:, 2] > .15+.28*np.sin(np.arctan2(V[:, 1], V[:, 0])*7); Fk = F[k_[F].all(1)]; u, inv = np.unique(Fk, return_inverse=True); emit(V[u]*.203+[0, 0, 1.36], inv.reshape(-1, 3), 'gloss#4a2412', soft=70); ball(.062, (0, 0, 1.6), 'gloss#d8182a', seg=20, rows=13); tube([(0, 0, 1.65), (.02, 0, 1.72), (.06, 0, 1.78)], .006, 'leaf#5a7a2a', 5, 3)
        [box(.036, .011, .011, tuple(np.array((math.cos(a)*math.cos(e), math.sin(a)*math.cos(e), math.sin(e)))*.206+[0, 0, 1.36]), 'gloss'+pick('#f0c030', '#5ab8e0', '#ffffff', '#e8405a'), (rand(0, 90), rand(0, 90), rand(0, 180)), b=0, c=True) for a, e in zip(g.uniform(0, TAU, 40), g.uniform(.5, 1.4, 40))]
        with at(.16, .02, 1.08, (0, 22, 0)):
            extr([(-.05, 0), (.05, 0), (.05, .5), (-.05, .5)], .02, m='food#c88a48', b=.004); [box(.1, .024, .008, (0, 0, .06*i+.03), 'food#a86a30', b=0) for i in range(8)]


@asset('food', 'kebab-skewers-grill', MK, 'barbecue bbq charcoal meat')
def _():
    m = 'steel#3a3c40'; g = np.random.default_rng(5)
    # folded steel trough with air slots, rolled rim, wooden handles, splayed legs and shelf
    for s in sides():
        o = [(-.4, 0), (.4, 0), (.4, .17), (-.4, .17)]; extr(o, .012, (0, s*.2, .6), m, 'xz', b=.002, holes=[[(x-.022, .05), (x-.022, .065), (x+.022, .065), (x+.022, .05)] for x in np.linspace(-.33, .33, 8)]); box(.012, .39, .17, (s*.4, 0, .6), m, b=0); tube([(-.41, s*.206, .772), (.41, s*.206, .772)], .009, 'steel', 8, 0); tube([(s*.406, -.206, .772), (s*.406, .206, .772)], .009, 'steel', 8, 0)
        tube([(s*.405, -.08, .7), (s*.46, -.075, .7), (s*.46, .075, .7), (s*.405, .08, .7)], .008, 'steel', 8, 2); cyl(.016, .13, (s*.462, 0, .7), 'wood#8a5a34', axis='y', c=True, seg=14, b=.004)
        for y in sides():
            tube([(s*.37, y*.18, .62), (s*.4, y*.205, .3), (s*.44, y*.235, .012)], .014, m, 10, 2); cyl(.022, .014, (s*.441, y*.236, 0), 'gloss#22242a', seg=14, b=.003); [cyl(.007, .01, (s*x, y*.208, .73), 'steel', axis='y', seg=6, c=True, b=0) for x in (.38, )]
    box(.8, .39, .012, (0, 0, .6), m, b=0); [rod((-.41, y, .24), (.41, y, .24), .006, 'steel', seg=7) for y in np.linspace(-.2, .2, 9)]; [rod((x, -.21, .235), (x, .21, .235), .007, 'steel', seg=7) for x in (-.4, 0, .4)]
    # coals, ash-dusted and glowing at the heart, with low flames
    for i in range(74):
        a = i*2.39996; k = math.sqrt((i+.5)/74); x, y = .365*k*math.cos(a), .165*k*math.sin(a); h = i % 5
        rock(rand(.045, .07), rand(.04, .06), rand(.035, .05), (x, y, .625+.012*(1-k)+(.02 if i % 3 == 0 else 0)), 'glow'+('#ff4a10*1.1' if h == 0 else '#ff8a20*1.4') if h in (0, 2) else 'leaf'+pick('#2a2624', '#4a4644', '#8a8680', '#1c1a1a'), sub=1, cuts=7)
    [flame(rand(.05, .1), .02, (rand(-.3, .3), rand(-.12, .12), .635), n=3) for _ in range(9)]
    # skewers: seared cubes, peppers, onion and tomato
    def meat(y, s, seed, w=.05):
        V, F = geo(7); P = np.sign(V)*np.abs(V)**.55*[.5, .46, .48]*w*(1+.13*waves(V, 2.6, seed))[:, None]; q = ripple(V, 4, seed); ch = np.exp(-(((V[:, 1]*2.4+seed) % 1-.5)/.16)**2)*(np.abs(V[:, 2]) > .3); c = ramp(q, (-1, '#5a2410'), (0, '#95491f'), (.6, '#bb6a30')); emit(P, F, 'food~.5#ffffff', (0, y, 0), soft=70, tint=np.clip(c*(1-.75*ch)[:, None], 0, 1))
    for i in range(6):
        with at(-.31+.124*i, 0, .803, (0, [0, 35, -20, 60, 10, -40][i], [0, 1.5, -2, 1, -1, 2][i])):
            box(.006, .62, .0025, (0, -.03, 0), 'steel', c=True, b=0); extr([(-.003, 0), (.003, 0), (0, .025)], .0025, (0, .28, -.00125), 'steel', 'xy', b=0); tube([(.014*math.sin(t), -.352-.014+.014*math.cos(t), 0) for t in np.linspace(0, TAU, 12)[:-1]], .003, 'steel', 6, 0, True)
            y = -.17
            for k in range(9):
                kind = 'mpmomtmpm'[(k+(i % 2)*0)]
                if kind == 'm':
                    meat(y+.02, 1, i*11+k); y += .047
                elif kind == 'p':
                    c = ('#d42a1c', '#3f9a34', '#f0b020')[(i+k) % 3]; f = lambda u, v: ((u-.5)*.05, .004+.009*math.cos((u-.5)*3)+.003*math.sin(v*5), (v-.5)*.05); p = sheet(f, 6, 5, 'gloss'+c, .007, (0, y, 0)); y += .017
                elif kind == 'o':
                    [sheet(lambda u, v: ((u-.5)*.046*(1-.2*q), .003+.007*q+.007*math.cos((u-.5)*3), (v-.5)*.044), 5, 4, 'gloss'+('#f0e2ec' if q else '#c890b8'), .003, (0, y, 0)) for q in range(2)]; y += .02
                else:
                    ball(.021, (0, y+.014, 0), 'gloss#e0301c', s=(1, .9, 1), seg=16, rows=10); y += .036
    # tongs, sauce with brush, plate of flatbread and herbs below; steam curls
    with at(-.2, 0, .247):
        lathe([(0, 0), (.07, 0), (.12, .014), (.118, .018), (.065, .006), (0, .006)], m='ceramic#e8e2d4', seg=32)
        for k in range(3):
            V, F = geo(9); emit(V*[.085-.006*k, .062, .011]*(1+.06*waves(V, 3, k))[:, None]+[.01*k, 0, .017+.013*k], F, 'food#ffffff', soft=70, tint=np.clip(ramp(ripple(V*[1, 1, 0], 5, k+3), (-.6, '#e8c890'), (.2, '#dcae68'), (.8, '#8a5424')), 0, 1))
        foliage([((.0, 0, .062), None)], .035, 12, .03, .016, tint=('#2f7a2a', '#6ab83a')); [extr([(.02*math.cos(t), .02*math.sin(t)) for t in np.linspace(0, math.pi, 9)], .012, (.05, -.05+.022*i, .05), 'gloss#f4d030', b=.002, rot=(20, 0, 70)) for i in range(2)]
    with at(.2, .02, .247):
        lathe([(0, 0), (.04, 0), (.055, .05), (.056, .055), (.05, .055), (.036, .008), (0, .008)], m='ceramic#a8381f', seg=26); cyl(.05, .003, (0, 0, .043), 'gloss#6a1c0c', seg=24, b=0); rod((.01, 0, .045), (.09, .02, .13), .006, 'wood#c79a63', seg=8); box(.022, .012, .03, (.012, 0, .035), 'fur#d8c8a0', (0, 40, 0), b=0) if False else None
    lathe([(0, 0), (.026, 0), (.028, .01), (.028, .1), (.017, .125), (.017, .135), (.006, .17), (0, .172)], (.32, .06, .247), 'gloss#c8301c', 18)


@asset('food', 'corn-roasted-cob-stand', MK, 'elote grilled street snack')
def _():
    g = np.random.default_rng(4)
    # rustic rack with a chalk label, parchment, lime and chilli dish
    boards(.44, .22, 3, .018, (0, 0, 0), 'wood#9a6a3c'); [box(.02, .2, .1, (s*.19, 0, .018), 'wood#8a5a34', b=.003) for s in sides()]; box(.42, .19, .014, (0, .0, .118), 'wood#b07a48', b=.003); box(.42, .012, .07, (0, -.1075, .034), 'wood#8a5a34', b=.003); sign('ELOTE', .04, (0, -.114, .05), 'gloss#f8f0dc', t=.004, serif=True); [cyl(.004, .004, (x, -.1135, .07), 'steel', axis='y', seg=8, c=True, b=0) for x in (-.19, .19)]
    def cob(k, dress):
        # rows of plump kernels set round a tapering core, some charred
        prof = lambda z: np.interp(z, [0, .02, .06, .13, .17, .195], [.0165, .0215, .0235, .0215, .0155, .006]); lathe([(0, .0)]+[(prof(z)*.9, z) for z in np.linspace(0, .195, 9)]+[(0, .197)], m='food#d89a28', seg=16)
        V0, F0 = geo(2); F0 = F0[(V0[F0][:, :, 0] > -.3).all(1)]; u0, inv = np.unique(F0, return_inverse=True); V0, F0 = V0[u0], inv.reshape(-1, 3); V0 = np.sign(V0)*np.abs(V0)**.75; P, F, T = [], [], []; n = 13
        for j in range(21):
            z = .008+.0091*j; r = prof(z); w = TAU*r/n*.56
            for i in range(n):
                a = i*TAU/n+.03*math.sin(j*.7+k)+.02*g.normal(); d = np.array((math.cos(a), math.sin(a), 0)); t = np.array((-d[1], d[0], 0)); u = np.array((0, 0, 1)); q = d*r*.93+u*(z+.0008*g.normal()); s = g.uniform(.9, 1.08); P.append(q+(V0[:, :1]*d*.0052+V0[:, 1:2]*t*w+V0[:, 2:]*u*.0051)*s); F.append(F0+len(P)*len(V0)-len(V0)); ch = max(0, math.sin(a*2+k*2)*.7+.5*math.sin(z*60+k)+g.normal(0, .25)-.35); T.append(np.tile(ramp(np.array([ch]), (0, '#f6c62c' if g.random() > .25 else '#f9d860'), (.35, '#d88a1c'), (.8, '#5a2a0e')), (len(V0), 1)))
        emit(np.vstack(P), np.vstack(F), 'gloss#ffffff', soft=80, tint=np.clip(np.vstack(T), 0, 1))
        if dress:   # crema ribbons, crumbled cheese, chilli dust
            for q in range(3):
                tube([((prof(z)+.0035)*math.cos(z*70*(1 if q % 2 else -1)+q*2), (prof(z)+.0035)*math.sin(z*70*(1 if q % 2 else -1)+q*2), z) for z in np.linspace(.03, .185, 34)], .0028, 'gloss#fdf8ea', 6, 0)
            for c, m, n_, s in (('w', 'leaf#fffaf0', 50, (.0016, .0034)), ('r', 'leaf#c8301a', 36, (.0009, .0018))):
                for _ in range(n_):
                    z, a = g.uniform(.03, .19), g.uniform(0, TAU); r = prof(z)+.005; e = g.uniform(*s); rock(e*2, e*2, e*2, (r*math.cos(a), r*math.sin(a), z), m, tuple(g.uniform(0, 360, 3)), cuts=4, sub=0)
    for i in range(3):
        with at(-.125+.125*i, .0, .132, ((-5, 4), (3, -3), (-4, -5))[i]+(i*50,)):
            tube([(0, 0, -.1), (0, 0, .02)], [.0045, .005], 'wood#d8b27a', 8, 0); lathe([(0, .012), (.012, .014), (.019, .03), (.012, .034), (0, .034)], m='leaf#b8c878', seg=14)
            with at(0, 0, .033):
                cob(i, i == 1)
            for k in range(8):   # peeled husk curling down, veined
                a = math.radians(k*45+10*i); L_ = rand(.09, .13); w = rand(.016, .022); ph = rand(0, 6); up = k % 4 == 1
                def hk(u, v):
                    t = u-.5; o = (.027 if up else .017)+L_*(.62*v**1.3 if not up else .2*v); z = .03+L_*((.42*math.sin(min(v*2.1, 1.9))-.95*max(0, v-.38)**1.25) if not up else .95*v); ww = w*math.sin(math.pi*min(1, .16+.84*v))**.7*(1-.1*v); return ((o+.006*math.sin(v*8+ph)-.5*t*t*w*2)*math.cos(a)-2*ww*t*math.sin(a), (o+.006*math.sin(v*8+ph)-.5*t*t*w*2)*math.sin(a)+2*ww*t*math.cos(a), z+.0016*math.sin(t*38)*v)
                p = sheet(hk, 9, 10, 'leaf#ffffff', 0); M_ = np.linalg.norm(p.V-p.V.mean(0), axis=1); u_ = np.repeat(np.linspace(0, 1, 11), 10) if False else ripple(p.V, 60, k); shade(p, np.clip(ramp(u_, (-.8, '#8aa048'), (0, '#c8cc80'), (.8, '#e4dca4')), 0, 1))
            for k in range(9):   # corn silk
                a = k*.7; tube([(.004*math.cos(a), .004*math.sin(a), .222), (.012*math.cos(a), .012*math.sin(a), .24), (.028*math.cos(a+.4), .028*math.sin(a+.4), .236+.006*(k % 3))], [.0009, .0008, .0004], 'hair#c89a50', 4, 3)
    # on the counter: lime wedges, salt dish
    for x, y, r in ((.145, -.145, 20), (.185, -.135, 80)):
        with at(x, y, .016, (0, 0, r)):
            V, F = geo(9); k_ = V[:, 2] > -.02; ball(.018, (0, 0, -.0), 'gloss#5aa82a', s=(1.2, 1, 1), seg=20, rows=8, lo=-90, hi=0); lathe([(0, .0), (.0165, .0), (.018, -.001)], m='gloss#e4f0b0', seg=20); [extr([(.002, 0), (.0135, -.0046), (.015, 0), (.0135, .0046)], .001, (0, 0, .0004), 'gloss#b4dc60', 'xy', b=0, rot=(0, 0, a)) for a in range(0, 360, 40)]
    with at(-.16, -.15, 0):
        lathe([(0, 0), (.022, 0), (.036, .018), (.034, .019), (.02, .004), (0, .004)], m='ceramic#a8401f', seg=26); lathe([(0, .02), (.012, .017), (.03, .013), (0, .012)], m='sand~.1#c8361c', seg=22)


@asset('food', 'churros-chocolate-dip', MK, 'spanish fried dessert')
def _():
    g = np.random.default_rng(7)
    # star-ridged churros crusted with sugar, each with its own curl
    def churro(q, r=.0098, sugar=120, dip=0., seed=1):
        q = spline(q, 4); n = len(q); T = np.gradient(q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; u = np.cross(T[0], (.3, .5, .1)); u /= np.linalg.norm(u); R_, C, K = [], [], []; m = 24; a = np.arange(m)*TAU/m
        for i in range(n):
            u = u-T[i]*(u @ T[i]); u /= np.linalg.norm(u); v = np.cross(T[i], u); t = i/(n-1); e = r*min(1, .55+7*min(t, 1-t)); f = (1+.17*np.cos(6*a+t*2.4))*(1+.03*math.sin(i*2.2+seed)); R_.append(q[i]+(u*np.cos(a)[:, None]+v*np.sin(a)[:, None])*(e*f)[:, None]); k = np.cos(6*a+t*2.4); C.append(ramp(k+.5*math.sin(i*1.3+seed), (-1.2, '#8a4714'), (0, '#c47a2c'), (1.2, '#e2a450')))
        V = np.vstack(R_+[q[:1]-T[:1]*r*.2, q[-1:]+T[-1:]*r*.2]); c = np.vstack(C+[lin('#d89a4a')[None], lin('#d89a4a')[None]]); F = [t for i in range(n-1) for j in range(m) for t in ((i*m+j, i*m+(j+1) % m, (i+1)*m+(j+1) % m), (i*m+j, (i+1)*m+(j+1) % m, (i+1)*m+j))]+[(n*m, (j+1) % m, j) for j in range(m)]+[(n*m+1, (n-1)*m+j, (n-1)*m+(j+1) % m) for j in range(m)]
        emit(V, F, 'food~.25#ffffff', soft=70, tint=np.clip(c, 0, 1))
        for _ in range(sugar):
            i = g.integers(int(n*dip), n-1); j = g.integers(0, m); p = R_[i][j]+(q[i]-R_[i][j])*.04; s = g.uniform(.0007, .0014); box(s, s, s, tuple(p), 'gloss#fffaf0', tuple(g.uniform(0, 90, 3)), b=0, c=True)
        if dip:
            k = max(3, int(n*dip)); rr = [r*1.17*(.75 if i == 0 else 1)*(1+.05*math.sin(i*3)) for i in range(k)]; tube(q[:k], rr, 'gloss#3a180a', 16, 0); e = q[0]; tube([e, e-[0, 0, .012], e-[0, 0, .02]], [.005, .003, .0035], 'gloss#3a180a', 8, 2)
    # printed paper cone with a crimped rim, standing in a wire holder
    n = 48; cn = lambda u, v, o=0: ((.018+.036*v+.0016*math.cos(u*TAU*24)*v**6+o)*math.cos(u*TAU), (.018+.036*v+.0016*math.cos(u*TAU*24)*v**6+o)*math.sin(u*TAU), .012+.138*v)
    for i in range(12):
        sheet(lambda u, v: cn((i+u)/12, v), 8, 8, 'leaf'+('#d02c24' if i % 2 else '#fbf4e4'), 0); 
    sheet(lambda u, v: cn(1-u, v, -.0012), 48, 6, 'leaf#fbf4e4', 0); cyl(.018, .002, (0, 0, .0125), 'leaf#fbf4e4', seg=24, b=0)
    [torus(r, .0016, (0, 0, z), 'steel', seg=40, seg2=7) for r, z in ((.049, .118), (.0315, .055), (.042, .002))]; [tube([(.0315*math.cos(a), .0315*math.sin(a), .055), (.05*math.cos(a), .05*math.sin(a), .118)], .0014, 'steel', 6, 0) for a in np.arange(4)*TAU/4+.78]; [tube([(.0315*math.cos(a), .0315*math.sin(a), .055), (.036*math.cos(a), .036*math.sin(a), .03), (.042*math.cos(a), .042*math.sin(a), .002)], .0014, 'steel', 6, 3) for a in np.arange(4)*TAU/4+.78]
    for i in range(8):
        a = i*2.4; r = .034*math.sqrt((i+.3)/8); d = np.array((math.cos(a), math.sin(a), 0)); h = .2+.022*(i*5 % 4)/3; b = d*r*.42+[0, 0, .035]; t = d*r*1.75+[0, 0, h]; s = np.array((-d[1], d[0], 0))*rand(-.012, .012); churro([b, b*.6+t*.4+s*.6, b*.3+t*.7+s, t], sugar=60, seed=i)
    # cup of thick chocolate on a saucer, one churro mid-dip, a looped churro and spilled sugar
    with at(.125, -.02, 0):
        lathe([(0, 0), (.03, 0), (.034, .003), (.056, .009), (.058, .011), (.054, .0115), (.032, .006), (0, .005)], m='ceramic#f6f1e6', seg=44); torus(.0555, .0011, (0, 0, .0112), 'gloss#c8281e', seg=44, seg2=5)
        with at(0, 0, .006):
            lathe([(0, 0), (.02, 0), (.021, .003), (.031, .016), (.036, .036), (.0365, .046), (.034, .0462), (.033, .036), (.028, .016), (0, .008)], m='ceramic#f6f1e6', seg=44, sm=1); torus(.0364, .0009, (0, 0, .041), 'gloss#c8281e', seg=44, seg2=5); tube([(.034, 0, .038), (.052, 0, .038), (.055, 0, .024), (.044, 0, .013), (.03, 0, .015)], .0034, 'ceramic#f6f1e6', 10, 5, flat=1.2)
            sheet(lambda u, v: (.0337*v*math.cos(u*TAU), .0337*v*math.sin(u*TAU), .0365+.0012*math.sin(v*16-u*TAU)*(1-v)), 36, 9, 'gloss#3a180a', 0)
            churro([(-.006, -.004, .03), (-.02, -.012, .062), (-.036, -.018, .098), (-.05, -.03, .13)], sugar=60, dip=.3, seed=20); tube([(.012*math.cos(t)*(1-t/14), .01*math.sin(t)*(1-t/14), .0378) for t in np.linspace(0, 9, 26)], .0011, 'gloss#fbf1dc', 5, 0)
    churro([(.02+.026*math.cos(t), -.095+.018*math.sin(t), .0102+(.012 if t > 5.2 else 0)*min(1, (t-5.2)*1.4)) for t in np.linspace(-.7, 6.4, 13)], .0092, 80, 0, 30); churro([(-.1, -.05, .01), (-.075, -.066, .0105), (-.048, -.072, .01), (-.02, -.085, .01)] if False else [(-.13, -.02, .01), (-.115, -.05, .0102), (-.09, -.078, .01), (-.055, -.1, .01)], sugar=60, seed=31)
    extr(spline([(-.16, -.13, 0), (.2, -.135, 0), (.205, .07, 0), (-.155, .075, 0)], 1, True)[:, :2], .0012, (0, 0, -.0012), 'leaf#e8dcc0', 'xy', b=0)
    for _ in range(90):
        s = g.uniform(.0007, .0013); box(s, s, s, (g.normal(-.0, .06), g.normal(-.075, .025), .0002), 'gloss#fffaf0', (0, 0, g.uniform(0, 90)), b=0)
    [tube([(-.1+.012*k, -.005+.004*k, .005), (-.06+.012*k, .025+.004*k, .005)], .0042, 'wood#8a4a24', 9, 0) for k in range(3)]


@asset('food', 'cotton-candy-pink', MK+' party-minigames', 'candyfloss fair sweet')
def _():
    g = np.random.default_rng(3)
    # clouds of spun sugar: billowed core wrapped in fine drifting strands
    def floss(x, y, c, s, seed):
        with at(x, y, .27*s, s=s):
            V, F = geo(20); q = np.stack([waves(V, 1.9, seed+k) for k in range(3)], 1); W_ = V+.16*q; r = .086*(1+.3*np.abs(fbm(W_, 1.5, seed+5, 3))+.1*np.abs(waves(W_, 4.5, seed+2))); P = V*r[:, None]*[1, .96, 1.16]; hi = np.clip(.55+.45*fbm(W_, 2.6, seed+9, 3), 0, 1); emit(P, F, 'leaf#ffffff', soft=80, tint=np.clip(lin(c[1])+(lin(c[2])-lin(c[1]))*hi[:, None], 0, 1))
            sk = (P, F, V, np.tile(lin(c[1]), (len(P), 1)))
            for i in range(16):   # strands swept round the stick
                z = g.uniform(-.92, .92); a0 = g.uniform(0, TAU); sp = g.uniform(1.2, 2.6); t = np.linspace(0, 1, 13); tl = g.normal(0, .22); D = np.stack([np.cos(a0+sp*t)*np.sqrt(1-np.clip(z+tl*t, -.97, .97)**2), np.sin(a0+sp*t)*np.sqrt(1-np.clip(z+tl*t, -.97, .97)**2), np.clip(z+tl*t, -.97, .97)], 1); wv = .16*np.stack([waves(D, 1.9, seed+k) for k in range(3)], 1); R = .086*(1+.3*np.abs(fbm(D+wv, 1.5, seed+5, 3))+.1*np.abs(waves(D+wv, 4.5, seed+2)))*(1.0+g.uniform(.0, .025)*np.sin(t*math.pi)); p = tube(D*R[:, None]*[1, .96, 1.16], list(.0017*np.sin(math.pi*np.clip(t, .04, .96))**.6), 'leaf#ffffff', 5, 0, flat=.5); shade(p, lin(c[1]))
            tn = np.clip(lin(c[0])*1.15+(lin(c[2])-lin(c[0]))*np.clip(hi*.7+.25, 0, 1)[:, None], 0, 1)
            hairs((P, F, V, tn), 1500, .046, .03, lambda P: np.stack([-P[:, 1], P[:, 0], .02*np.sin(P[:, 0]*40+P[:, 2]*30)], 1), .13, seed=seed+1, tips=1.0, curl=.45)
            for i in range(0):   # torn wisps drifting off
                a, z = g.uniform(0, TAU), g.uniform(-.05, .1); b = np.array((.085*math.cos(a), .085*math.sin(a), z)); tube([b*.9, b*1.12+[0, 0, .008], b*1.24+g.normal(0, .008, 3), b*1.34+g.normal(0, .014, 3)], [.004, .002, .0012, .0003], 'leaf'+c[2], 5, 4)
            [ball(g.uniform(.0014, .0024), tuple((lambda d: d*.093*[1, .96, 1.12])((lambda d: d/np.linalg.norm(d))(g.normal(size=3)))), 'gem#ffffff', seg=6, rows=4) for _ in range(26)]
        # spiral-printed paper cone with rolled seam
        for i in range(6):
            sheet(lambda u, v: ((.0045+.0175*v)*s*math.cos(TAU*(i+u)/6+v*7), (.0045+.0175*v)*s*math.sin(TAU*(i+u)/6+v*7), (.002+.2*v)*s), 5, 22, 'leaf'+(c[3] if i % 2 else '#fbf6ea'), 0)
        lathe([(0, .002*s), (.0045*s, .002*s)], (x, y, 0), 'leaf#fbf6ea', 14)
    P_, B_ = ('#ee86b8', '#fbb6d6', '#ffe0ef', '#e0407e'), ('#7ab8ee', '#b0dafa', '#e0f3ff', '#3a86d0')
    # vendor stand: scalloped tray on a turned foot with holes for the cones, bulbs round the rim
    with at(0, 0, 0):
        lathe([(0, 0), (.085, 0), (.088, .006), (.07, .014), (.03, .02), (.022, .03), (.026, .05), (.02, .07), (.03, .09), (.06, .1), (.06, .104), (0, .104)], m='gloss#fbf4e6', seg=40, sm=0); o = [((.2+.008*abs(math.sin(a*8)))*math.cos(a), (.12+.008*abs(math.sin(a*8)))*math.sin(a)) for a in np.arange(96)*TAU/96]; extr(o, .016, (0, 0, .104), 'gloss#e0407e', 'xy', b=.003); extr([(x*.93, y*.9) for x, y in o], .004, (0, 0, .12), 'gloss#fbf4e6', 'xy', b=0)
        for a in np.arange(20)*TAU/20:
            ball(.0065, (.204*math.cos(a), .125*math.sin(a), .112), 'glow#ffe6a0*1.4', seg=10, rows=7)
        for i in range(24):   # candy sprinkled on the tray
            a, r = g.uniform(0, TAU), math.sqrt(g.random()); x, y = .17*r*math.cos(a), .09*r*math.sin(a); ball(.0055, (x, y, .128), 'gloss'+pick('#f0c030', '#5ab8e0', '#e8405a', '#7ac86a', '#fbf4e6'), s=(1, 1, .8), seg=10, rows=6)
    for x, y, c, s, k in ((-.105, .0, P_, 1.0, 1), (.105, .02, B_, .95, 40)):
        lathe([(.018, .124), (.024, .124), (.024, .15), (.018, .15)], (x, y, 0), 'gloss#e0407e', 22)
        with at(x, y, .122, (0, 5 if x > 0 else -5, 0)):
            floss(0, 0, c, s, k)
    with at(.0, -.075, .124):   # a small one lying in a striped bag
        pass
