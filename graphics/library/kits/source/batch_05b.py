"""Batch 5: containers and loot, military vehicles and positions, meals, fairground rides and medieval buildings."""
from batch_05kit import *  # noqa: F401,F403

LOOT = RPG+' action-roguelite idle-and-incremental'

# ---- containers and loot
@asset('fantasy', 'barrel-oak-banded', LOOT+' physics-sandbox', 'container cask wood')
def _():
    lathe([(0, .02), (.24, .02), (.25, 0), (.27, 0), (.31, .2), (.325, .42), (.31, .64), (.27, .84), (.25, .84), (.24, .81), (0, .81)], m='oak', seg=22, soft=25)
    for z, r in ((.06, .285), (.24, .319), (.6, .319), (.78, .285)):
        lathe([(r-.012, -.03), (r+.006, -.028), (r+.006, .028), (r-.012, .03), (r-.012, -.03)], (0, 0, z), 'iron', 22, soft=25)
    cyl(.03, .02, (0, -.325, .42), 'walnut', axis='y')


@asset('fantasy', 'crate-wooden-nailed', LOOT+' physics-sandbox', 'container box wood')
def _():
    box(.66, .66, .66, (0, 0, .02), 'wood#6f4a2a', b=0)
    for f in range(4):
        with at(0, 0, .35, (0, 0, f*90)):
            for i in range(4):
                box(.6, .03, .135, (0, -.335, -.29+i*.145), 'pine', grain='x')
            for s in sides():
                box(.09, .05, .7, (s*.305, -.335, -.35), 'pine')
            for z in (-.35, .26):
                box(.52, .048, .09, (0, -.335, z), 'pine', grain='x')
            beam((-.25, -.352, -.25), (.25, -.352, .25), .08, .02, 'pine', (0, -1, 0))
            studs([(sx*.305, -.361, z) for sx in (-1, 1) for z in (-.3, .3)], .009, 'iron', (90, 0, 0))
    for i in range(5):
        box(.7, .132, .03, (0, -.28+i*.14, .67), 'pine', grain='x')


@asset('fantasy', 'coin-pile-gold', LOOT+' merge-puzzle one-tap-casual', 'treasure money currency')
def _():
    lathe([(0, 0), (.3, 0), (.2, .07), (.08, .13), (0, .14)], m='gold', seg=26, sm=2)
    for i in range(150):
        a, r = i*2.39996, .33*math.sqrt(i/150)
        z = np.interp(r, [0, .08, .2, .3, .34], [.14, .13, .07, .012, .002])
        with at(r*math.cos(a), r*math.sin(a), z, (rand(-24, 24), rand(-24, 24), 0)):
            cyl(.023, .0045, m='gold', seg=12, b=.001)
    for x, y, h in ((-.27, -.16, 7), (.27, -.12, 5)):
        for i in range(h):
            cyl(.024, .0048, (x+rand(-.002, .002), y, i*.0052), 'gold', seg=18, b=.001)
    for x, y, z, c in ((.06, -.12, .125, 'gem#c0243a'), (-.1, .03, .14, 'gem#2a58c8'), (.12, .08, .12, 'gem#1f9a5a')):
        hull([(p*.026, q*.026, .0) for p, q in circ(1, 8)]+[(p*.016, q*.016, .013) for p, q in circ(1, 8)]+[(0, 0, -.03)], c, (x, y, z), (rand(-30, 30), rand(-30, 30), 0))


@asset('fantasy', 'coin-bag-leather', LOOT+' merge-puzzle', 'treasure money pouch')
def _():
    lathe([(0, 0), (.08, .0), (.115, .05), (.1, .12), (.045, .165), (.04, .18), (.07, .215), (.066, .216), (.034, .18), (0, .17)], m='cloth#8a5a34', seg=36, sm=2, flute=(11, .03)); torus(.043, .008, (0, 0, .172), 'rope#d8b04a', seg=24, seg2=7)
    tube([(.04, -.02, .172), (.08, -.05, .15), (.09, -.055, .1)], .005, 'rope#d8b04a', 6); cyl(.03, .008, (0, -.105, .075), 'gold', axis='y', seg=24, rot=(-8, 0, 0))
    for i, (x, y) in enumerate(((.13, -.07), (.16, -.02), (-.12, -.09), (.11, -.11))):
        with at(x, y, .001+.002*i, (rand(-5, 5), 0, 0)):
            cyl(.022, .0045, m='gold', seg=20, b=.001)


@asset('fantasy', 'gem-collection-cut', LOOT+' match-3 merge-puzzle', 'jewel ruby emerald sapphire diamond')
def _():
    def gemc(n, r, c, x, y, tab=.58, cr=.32, pav=.75, a=0):
        with at(x, y, r*pav*.93, (18, 0, a)):
            g, t = circ(r, n), circ(r*tab, n, start=180/n)
            hull(np.vstack([np.c_[g, np.zeros(n)], np.c_[t, np.full(n, r*cr)], np.c_[g*.55, np.full(n, -r*pav*.5)], [[0, 0, -r*pav]]]), 'gem'+c)
    gemc(8, .04, '#c0203a', -.09, 0); gemc(6, .042, '#1f9a5a', 0, .03, .62); gemc(12, .042, '#dff0f8', .095, .005); gemc(5, .035, '#7a3fd0', -.045, -.075); gemc(4, .038, '#2a58d0', .045, -.07, .66, a=20); gemc(10, .028, '#f0a82a', .12, -.075)


@asset('fantasy', 'key-ring-ornate', LOOT+' escape-room-and-hidden-object', 'keys unlock door')
def _():
    torus(.05, .004, (0, .03, .012), 'iron', seg=36, seg2=8)
    for a, m, k in ((-28, 'gold', 0), (0, 'iron', 1), (27, 'copper', 2)):
        with at(0, .03, .012-.0007*k, (0, 0, a)):
            with at(0, -.05, 0):
                if k == 0:
                    for i in ring(3, .011, 90):
                        torus(.009, .0028, (0, 0, 0), m, seg=18, seg2=7)
                else:
                    torus(.014, .0032, (0, -.004, 0), m, seg=24 if k == 1 else 4, seg2=7)
                cyl(.006, .006, (0, -.021, 0), m, axis='y', seg=14); rod((0, -.018, 0), (0, -.1, 0), .0034, m)
                for y, w in ((-.096, .018), (-.086, .012), (-.078, .017))[:2+(k != 1)]:
                    box(w, .006, .0045, (w/2, y, -.0022), m, b=.0008)


@asset('fantasy', 'scroll-magic-sealed', LOOT+' deckbuilder-roguelike', 'parchment spell paper')
def _():
    for s in sides():
        P = [((.008+.0017*t)*math.cos(t*s), (.008+.0017*t)*math.sin(t*s)) for t in np.linspace(0, 11, 34)]
        with at(s*.085, 0, .028):
            sheet(lambda u, v: (np.interp(u, np.linspace(0, 1, 34), [p[0] for p in P]), (v-.5)*.2, np.interp(u, np.linspace(0, 1, 34), [p[1] for p in P])), 33, 4, 'paper', .0014)
            for q in sides():
                cyl(.007, .03, (0, q*.11, 0), 'mahogany', axis='y', seg=14); ball(.012, (0, q*.13, 0), 'gold', seg=14, rows=9)
    sheet(lambda u, v: ((u-.5)*.17, (v-.5)*.2, .003+.004*(2*u-1)**4), 12, 6, 'paper', .0014)
    for i in range(6):
        box(.1, .003, .0006, (-.01+.005*(i % 2), .075-i*.018, .0044), 'leather#4a3426', b=0)
    torus(.022, .0016, (0, -.055, .0048), 'glow#5fb0ff*1.3', seg=28, seg2=5); extr(star(6, .02, .009), .0008, (0, -.055, .0044), 'glow#5fb0ff*1.3', 'xy', b=0)
    cyl(.013, .004, (.055, -.07, .0045), 'wax#a3262a', seg=16)


@asset('fantasy', 'chest-royal-open', LOOT, 'treasure container gold')
def _():
    for s in sides():
        box(.8, .03, .34, (0, s*.235, .03), 'mahogany'); box(.03, .5, .34, (s*.385, 0, .03), 'mahogany')
    box(.78, .48, .03, (0, 0, .03), 'mahogany')
    for x in (-.39, .39):
        for y in (-.245, .245):
            box(.07, .07, .37, (x, y, .02), 'gold', b=.012); ball(.035, (x, y, .02), 'gold', seg=12, rows=8)
    box(.74, .012, .05, (0, -.253, .32), 'gold'); box(.74, .012, .05, (0, -.253, .03), 'gold'); box(.13, .02, .13, (0, -.258, .2), 'gold', b=.008); cyl(.015, .01, (0, -.27, .27), 'black', axis='y')
    with node('lid', 0, .25, .37, (-68, 0, 0)):
        e = np.vstack([arc(.25, 0, 180, 14, -.25, 0), arc(.225, 180, 0, 14, -.25, 0)])
        extr(e, .8, m='mahogany', plane='yz')
        for x in (-.365, 0, .365):
            extr(np.vstack([arc(.262, 0, 180, 14, -.25, 0), arc(.219, 180, 0, 14, -.25, 0)])[:, :]+[0, -.002], .06, (x, 0, 0), 'gold', 'yz')
    for i in range(90):
        a, r = i*2.4, math.sqrt(i/90)
        with at(.34*r*math.cos(a), .2*r*math.sin(a), .36-.1*r*r, (rand(-30, 30), rand(-30, 30), 0)):
            cyl(.024, .005, m='gold', seg=11, b=.001)
    ball(.3, (0, 0, .2), 'gold', s=(1.15, .7, .48), seg=24, rows=12); tube([(.1, -.1, .36), (.2, -.2, .37), (.25, -.27, .33), (.26, -.28, .22)], .009, 'gloss#f4efe4', 8)
    for x, y, c in ((-.1, -.08, '#c0243a'), (.05, .06, '#2a58c8'), (-.22, .02, '#1f9a5a')):
        crystal(.028, .05, (x, y, .34), 'gem'+c, (20, 10, 0), n=8, base=.5)


@asset('fantasy', 'urn-clay-painted', LOOT+' physics-sandbox', 'pot vase ancient')
def _():
    pr = [(0, 0), (.09, 0), (.1, .015), (.075, .04), (.15, .16), (.185, .3), (.15, .43), (.075, .5), (.07, .55), (.105, .59), (.1, .6), (.06, .555), (0, .5)]
    lathe(pr, m='terracotta', seg=36, sm=2)
    for z0, z1, c in ((.27, .33, '#2a2422'), (.18, .195, '#2a2422'), (.4, .415, '#2a2422')):
        f = lambda z: np.interp(z, [.16, .23, .3, .365, .43], [.153, .1785, .187, .177, .152])+.0015
        lathe([(f(z0), z0), (f((z0+z1)/2), (z0+z1)/2), (f(z1), z1)], m='plaster'+c, seg=36)
    for i in ring(12, .19):
        with at(rot=(0, 0, 90)):
            extr([(-.03, -.018), (.0, .02), (.03, -.018)], .003, (0, 0, .3), 'plaster#e0b070', b=0)
    for s in sides():
        tube([(s*.075, 0, .53), (s*.16, 0, .55), (s*.2, 0, .47), (s*.165, 0, .39)], .013, 'terracotta', 9)


@asset('fantasy', 'sack-grain-tied', LOOT+' farming-sim city-builder', 'bag burlap food container')
def _():
    lathe([(0, 0), (.2, 0), (.25, .06), (.24, .3), (.2, .48), (.08, .58), (.07, .61), (.13, .68), (.125, .682), (.05, .61), (0, .6)], m='canvas#b89a62', seg=30, sm=2, flute=(7, .035)); torus(.077, .014, (0, 0, .605), 'rope', seg=22, seg2=8)
    with at(.36, -.12, 0):
        lathe([(0, 0), (.16, 0), (.2, .05), (.19, .22), (.2, .27), (.225, .29), (.2, .3), (.17, .27), (0, .25)], m='canvas#b89a62', seg=28, sm=2, flute=(6, .03)); ball(.17, (0, 0, .235), 'straw#e0b84a', s=(1, 1, .32), seg=22, rows=10)
        for i in range(30):
            a, r = i*2.4, .15*math.sqrt(i/30)
            ball(.011, (r*math.cos(a), r*math.sin(a), .29-1.0*r*r), 'food#e8c462', s=(1, 1.7, .8), rot=(0, 0, i*47), seg=6, rows=4)


# ---- military vehicles and positions
MV = WAR+' vehicular-combat turn-based-wargame'
OD = 'drab#5d6844'
DK = 'drab#49523a'
GM = 'gunmetal'


def jerrycan(at_, rot=(0, 0, 0), m=DK):
    with at(*at_, rot=rot):
        extr(rrect(.34, .44, .05, 4), .16, (0, 0, .22), m, b=.02)
        for q in sides():
            beam((-.1, q*.082, .1), (.1, q*.082, .34), .025, .01, m, (0, 1, 0)); beam((.1, q*.082, .1), (-.1, q*.082, .34), .025, .01, m, (0, 1, 0))
        for x in (-.04, .0, .04):
            tube([(-.08, x, .43), (-.07, x, .48), (.06, x, .48), (.07, x, .43)], .01, m, 7, 3)
        cyl(.028, .05, (.12, 0, .43), GM, seg=12)


def stowage(L, r, at_, rot=(0, 0, 0), m='wrap#7a7248', straps=2):
    """Rolled canvas with buckled straps, along X."""
    with at(*at_, rot=rot):
        lathe([(0, -L/2), (r*.4, -L/2+.012), (r*.55, -L/2), (r*.8, -L/2+.012), (r, -L/2+.03), (r*1.02, 0), (r, L/2-.03), (r*.8, L/2-.012), (r*.55, L/2), (r*.4, L/2-.012), (0, L/2)], m=m, seg=20, axis='x', flute=(5, .03))
        for i in range(straps):
            x = -L/2+L*(i+.5)/straps
            pipe(r*1.09, r*.98, .035, (x, 0, 0), 'strap#4a3524', 20, axis='x'); box(.045, .014, .05, (x, -r*1.09, -.025), GM, b=.003)


def shovel(at_, rot=(0, 0, 0)):
    with at(*at_, rot=rot):
        rod((-.35, 0, 0), (.3, 0, 0), .018, 'board#8a6238', seg=9); box(.03, .02, .12, (-.37, 0, -.06), GM, b=.006)
        extr(spline([(.28, .03), (.32, .1), (.52, .1), (.62, 0), (.52, -.1), (.32, -.1), (.28, -.03)], 3, True), .012, m=GM, b=.003)


def star_(r, at_, rot=(0, 0, 0), ring_=True, m='drab#e4e2d8'):
    with at(*at_, rot=rot):
        extr(star(5, r*.9, r*.35), .006, m=m, b=0)
        if ring_:
            pipe(r*1.12, r, .006, m=m, seg=36, axis='y', b=0)


def crew_tub(P, m, t=.03, over=0):
    pass


@asset('military', 'halftrack-transport', MV, 'armoured truck vehicle')
def _():
    thrift(3.5)
    for s in sides():
        x = s*.95
        with at(x, 1.2, 0):
            e = spline([(-1.25, .5), (-1.12, .2), (-.85, .05), (.85, .05), (1.12, .16), (1.28, .42), (1.12, .68), (.0, .72), (-1.0, .74)], 5, True)
            extr(np.array(e), .36, m='rubber', plane='yz', b=.02, holes=[inset(np.array(e) if area2(np.array(e)) > 0 else np.array(e)[::-1], .06)])
            q = np.vstack([e, e[:1]]); l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
            out = []
            for i in range(44):
                a, b = (np.array([np.interp((l[-1]*i/44+k) % l[-1], l, q[:, j]) for j in (0, 1)]) for k in (0, .03))
                d = unit(b-a); t = np.array([0, d[0], d[1]]); n = np.array([0, d[1], -d[0]])
                n = n if n[1:] @ (a-[0, .4]) > 0 else -n
                out.append((np.array([0, *a])+n*.012, np.c_[np.cross(t, n), t, n], (.37, .062, .05), rand(.8, 1)))
            slabs(out, 'rubber', bev=.01)
            for y, r in ((-.98, .27), (1.02, .24)):
                pipe(r, r*.72, .1, (0, y, .42), GM, 28, axis='x'); cyl(r*.4, .4, (0, y, .42), 'darksteel', axis='x', seg=18)
                for i in ring(8, 0, axis='x'):
                    with at(0, 0, 0):
                        pass
                extr(gear(12, r*1.04, r*.14), .06, (0, y, .42), 'darksteel', 'yz') if y < 0 else None
                cyl(r*.75, .05, (0, y, .42), OD, axis='x', seg=26)
            for i in range(4):
                for z in (.2,):
                    for q_ in sides():
                        cyl(.135, .09, (q_*.09, -.55+i*.37, z), 'rubber', axis='x', seg=22); cyl(.09, .1, (q_*.092, -.55+i*.37, z), OD, axis='x', seg=18)
            box(.1, 1.3, .1, (0, 0, .3), OD, b=.02); box(.1, .5, .22, (0, 0, .36), OD, b=.02); cyl(.07, .36, (0, .0, .62), 'darksteel', axis='x', seg=16)
        with node('wheel_l' if s > 0 else 'wheel_r', s*.95, -2.1, .48):
            tyre(.48, .27, rim=OD, side=s, hub=.56, tread='block', n=24, nuts=8)
        P = spline([(-2.86, .98), (-2.6, 1.07), (-2.0, 1.1), (-1.6, .98), (-1.3, .74)], 5)
        extr(np.vstack([P, P[::-1]-[0, .035]]), .44, (s*.95, 0, 0), OD, 'yz', b=.006); extr([(-2.8, .95), (-1.35, .76), (-1.3, .9), (-2.0, 1.06)], .03, (s*.74, 0, 0), OD, 'yz')
        lamp((s*.92, -2.72, 1.2), .1, m=OD, guard=True); cyl(.03, .1, (s*.92, -2.66, 1.04), GM, seg=10); box(.3, .85, .04, (s*1.12, -.8, .62), GM, b=.01)
    box(.9, 5.6, .24, (0, .0, .6), GM, b=.02)
    # armoured bonnet with a shuttered radiator, side louvres, winch and bumper
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.6, -2.82, .82), (.6, -2.82, 1.3), (.5, -2.78, 1.42), (.72, -1.1, 1.66), (.78, -1.1, 1.5), (.78, -1.1, .82))], OD)
    for i in range(8):
        box(1.06, .05, .02, (0, -2.845, .9+i*.058), DK, (-38, 0, 0), b=.004)
    for s in sides():
        with at(s*.69, -1.95, 1.0, (0, 0, s*95.5)):
            for i in range(5):
                box(.6, .035, .02, (0, -.012, i*.075), DK, (-32, 0, 0), b=.004)
        box(.02, 1.5, .02, (s*.02, -1.95, 1.545), GM, (8, 0, 0), b=0)
        beam((s*.42, -2.75, .72), (s*.42, -3.05, .72), .1, .14, GM)
    cyl(.13, .6, (0, -3.0, .72), 'steel', axis='x', seg=20); [cyl(.2, .03, (q*.31, -3.0, .72), GM, axis='x', seg=22) for q in sides()]; box(2.0, .09, .2, (0, -3.18, .62), OD, b=.02); torus(.05, .014, (0, -3.24, .68), 'darksteel', axis='y', seg=16, seg2=7)
    # cab: flat armour, slots, half doors
    box(1.96, .05, .8, (0, -1.1, .82), OD, b=.008)
    for s in sides():
        beam((s*.93, -1.08, 1.6), (s*.9, -.82, 2.08), .1, .05, OD, (0, -1, .5)); extr([(-1.1, .82), (-1.1, 1.6), (-.82, 2.1), (-.1, 2.1), (-.1, .82)], .045, (s*.98, 0, 0), OD, 'yz', b=.008)
        box(.02, .72, .62, (s*1.008, -.5, .92), DK, b=.006); box(.03, .1, .03, (s*1.03, -.25, 1.42), GM, b=.006); box(.02, .28, .1, (s*1.008, -.45, 1.8), 'black', b=.004); bolts([(s*1.004, y, z) for y in (-1.02, -.16) for z in (.9, 1.2, 1.5)], .014, OD, (s, 0, 0), False)
        with at(s*.44, -.945, 1.82, (-28, 0, 0)):
            box(.74, .03, .4, (0, 0, -.2), OD, b=.006); box(.42, .012, .07, (0, -.02, -.02), 'black', b=0); box(.5, .03, .05, (0, -.03, .07), OD, b=.006)
        seat((s*.42, -.5, 1.18), .42, 'strap#5a4a30', h=.45); box(.8, .7, .04, (s*.42, -.5, .84), GM)
        mirror((s*.98, -1.0, 1.75), (s*1.2, -1.15, 1.9), .12, .18, OD)
    steering((.42, -.82, 1.45), .18, -50, .3)
    # troop body
    for s in sides():
        box(.05, 2.85, 1.0, (s*1.14, 1.35, .98), OD, b=.01); box(.09, 2.88, .06, (s*1.14, 1.35, 1.96), OD, b=.014)
        for i in range(5):
            box(.04, .06, .94, (s*1.18, .05+i*.65, 1.0), OD, b=.008); bolts([(s*1.2, .05+i*.65, z) for z in (1.1, 1.45, 1.8)], .013, OD, (s, 0, 0), False)
        for i in range(5):
            box(.36, .52, .06, (s*.88, .2+i*.55, 1.3), 'strap#6b5638', b=.02); box(.05, .5, .34, (s*1.08, .2+i*.55, 1.44), 'strap#6b5638', b=.02)
        box(.4, 2.7, .3, (s*.88, 1.3, .98), DK, b=.01); star_(.26, (s*1.203, 1.05, 1.45), (0, 0, s*90)); shovel((s*1.21, 2.1, 1.16), (0, 0, s*90))
        stowage(1.0, .12, (s*1.24, .5, 2.02), (0, 0, 90)) if s > 0 else jerrycan((s*1.27, -.0, .98), (0, 0, s*90))
        for i in range(2):
            jerrycan((s*.62, 2.86, 1.05), (0, 0, 180)) if i == 0 else None
    box(2.3, .05, .98, (0, 2.77, .98), OD, b=.01); box(.72, .03, .86, (0, 2.81, 1.02), DK, b=.008); [cyl(.02, .12, (-.38, 2.83, z), GM, seg=8) for z in (1.15, 1.7)]; box(2.2, 2.8, .05, (0, 1.35, .92), GM, b=0); box(1.6, .3, .06, (0, 2.95, .55), GM, b=.01)
    for s in sides():
        box(.14, .04, .1, (s*.98, 2.81, 1.0), 'glow#c8281f', b=.01)
    star_(.32, (0, -1.75, 1.605), (-98, 0, 0))
    with node('gun', 0, -.1, 2.15):
        torus(.42, .03, m=GM, seg=32, seg2=8); [rod((q*.4, 0, -.06), (q*.4, -.35, -.02), .022, GM) for q in sides()]; cyl(.05, .16, m='darksteel', seg=16); box(.09, .16, .08, (0, 0, .12), 'darksteel')
        box(.085, .62, .13, (0, .0, .19), GM, b=.01); box(.06, .3, .03, (0, -.06, .32), GM); pipe(.036, .018, .5, (0, -.55, .26), 'darksteel', 18, axis='y'); [pipe(.041, .036, .012, (0, -.36-i*.06, .26), 'darksteel', 18, axis='y') for i in range(7)]; cyl(.017, .62, (0, -1.0, .26), 'darksteel', axis='y', seg=14); lathe([(.017, 0), (.026, .05), (.026, .07)], (0, -1.28, .26), 'darksteel', 14, (90, 0, 0))
        for s in sides():
            rod((s*.03, .32, .2), (s*.05, .42, .19), .01, GM); cyl(.016, .12, (s*.05, .42, .16), 'board#5a3a25', seg=10)
        box(.12, .24, .18, (.13, -.02, .12), DK, b=.01); tube([(.12, -.02, .3), (.1, -.02, .33), (.04, -.02, .29)], .02, 'brass', 7, 4, flat=2.4)


@asset('military', 'jeep-open-top', MV+' open-world-adventure rally-and-off-road', 'car scout vehicle')
def _():
    thrift(3.5)
    n = 0
    for y in (-1.05, 1.0):
        cyl(.05, 1.2, (0, y, .37), 'darksteel', axis='x', seg=14); ball(.13, (.12, y, .37), GM, s=(1, .9, 1), seg=20, rows=12)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*.66, y, .37):
                tyre(.37, .19, rim=OD, side=s, hub=.58, tread='block', n=24, nuts=5)
            for i in range(4):
                box(.055, .62-.12*i, .012, (s*.44, y, .3+.014*i), 'darksteel', b=0)
            rod((s*.42, y+.06, .32), (s*.4, y+.12, .62), .022, GM)
    for s in sides():
        box(.07, 3.1, .1, (s*.36, .0, .42), GM, b=.01)
        # tub side with the low door cut, front wing
        extr([(-.52, .5), (-.5, .98), (-.34, .98), (-.22, .72), (-.1, .64), (.36, .64), (.48, .74), (.58, .97), (1.55, .97), (1.55, .52), (1.42, .52), (1.36, .7), (1.2, .82), (.8, .82), (.63, .7), (.57, .5)], .035, (s*.73, 0, 0), OD, 'yz', b=.008)
        tube([(s*.73, -.33, .98), (s*.73, -.2, .72), (s*.73, -.08, .65), (s*.73, .34, .65), (s*.73, .47, .75), (s*.73, .58, .97), (s*.73, 1.55, .97)], .016, OD, 8, 3)
        q = spline([(.52, .5), (.6, .74), (.8, .86), (1.2, .86), (1.4, .72), (1.48, .5)], 4)
        extr(np.vstack([q, q[::-1]-[0, .03]]), .3, (s*.6, 0, 0), OD, 'yz', b=.004)
        P = [(-1.72, .82), (-1.5, .86), (-.75, .86), (-.56, .72), (-.5, .5)]
        q = spline(P, 4); extr(np.vstack([q, q[::-1]-[0, .03]]), .32, (s*.65, 0, 0), OD, 'yz', b=.006); extr([(-1.68, .55), (-1.68, .84), (-.6, .84), (-.55, .55), (-.72, .55), (-.8, .7), (-1.3, .7), (-1.4, .55)], .02, (s*.5, 0, 0), OD, 'yz')
        lamp((s*.4, -1.735, .73), .085, m=OD, guard=False); lamp((s*.63, -1.72, .9), .035, m=OD); box(.05, .5, .03, (s*.755, .12, .52), GM)
        with at(s*.33, .1, .62):
            box(.42, .42, .16, (0, .02, -.06), OD, b=.015); box(.42, .44, .1, (0, 0, .1), 'strap#6a6240', b=.035); [box(.02, .42, .012, (x, 0, .198), 'strap#55502f', b=0) for x in (-.1, 0, .1)]
            with at(0, .22, .14, (-10, 0, 0)):
                tube([(-.2, .03, 0), (-.2, .03, .46), (.2, .03, .46), (.2, .03, 0)], .016, OD, 8, 0); box(.4, .07, .42, (0, 0, .03), 'strap#6a6240', b=.03)
        star_(.17, (s*.752, 1.02, .72), (0, 0, s*90), False) if s < 0 else shovel((s*.77, .12, .57), (0, 0, s*90))
        box(.09, .04, .07, (s*.6, 1.57, .62), 'glow#c8281f', b=.008); torus(.04, .011, (s*.66, 1.58, .78), GM, axis='y', seg=16, seg2=7)
        tube([(s*.6, 1.58, .97), (s*.6, 1.6, 1.0)], .01, GM, 6, 0)
    # bonnet, slatted grille, bumper
    loft([[(x, y, z) for x, z in ((-w, .56), (w, .56), (w, z1-.03), (w*.86, z1), (-w*.86, z1), (-w, z1-.03))] for y, w, z1 in ((-1.68, .46, .92), (-1.2, .49, .955), (-.56, .52, .99))], OD, soft=30); box(1.44, .045, .42, (0, -1.7, .5), OD, b=.012)
    for i in range(9):
        extr(rrect(.032, .28, .015, 3), .02, (-.24+i*.06, -1.717, .73), 'black', b=0)
    for s in sides():
        box(.05, .1, .07, (s*.5, -1.0, .9), 'strap#2a1f16', b=.01); [box(.012, .24, .02, (s*.515, -1.3+i*.0, .72+i*.05), 'black', b=0) for i in range(3)]
    star_(.2, (0, -1.12, .967), (-86, 0, 0)); box(1.5, .09, .15, (0, -1.86, .42), OD, b=.02); [beam((s*.36, -1.55, .47), (s*.36, -1.84, .47), .06, .08, GM) for s in sides()]; [torus(.045, .013, (s*.45, -1.92, .52), 'darksteel', axis='y', seg=16, seg2=7) for s in sides()]
    box(1.42, 2.1, .03, (0, .5, .5), OD, b=0); box(1.44, .035, .47, (0, 1.545, .5), OD, b=.01); box(1.3, .04, .36, (0, -.5, .6), OD, b=.01); box(.12, 1.5, .1, (0, .1, .52), GM, b=.03)
    box(1.06, .42, .1, (0, 1.06, .72), 'strap#6a6240', b=.035); box(1.06, .07, .38, (0, 1.32, .76), 'strap#6a6240', (-8, 0, 0), b=.03)
    # dash with dials, controls, windscreen
    box(1.36, .05, .2, (0, -.42, .8), OD, b=.015); [cyl(.03+.012*(i == 2), .012, (-.12+i*.08, -.39, .9), 'black', axis='y', seg=20) or cyl(.022+.012*(i == 2), .014, (-.12+i*.08, -.389, .9), 'white', axis='y', seg=18) for i in range(4)]
    steering((.33, -.2, 1.02), .185, -48, .36); [rod((.03+i*.07, -.05, .6), (.02+i*.07, .0, .85), .008, GM) or ball(.018, (.02+i*.07, .0, .86), 'black', seg=10, rows=7) for i in range(3)]; [box(.05, .02, .07, (.24+i*.1, -.44, .62), 'rubber', (-20, 0, 0)) for i in range(3)]
    with node('windscreen', 0, -.5, .96):
        for z in (0, .47):
            box(1.38, .035, .04, (0, 0, z), OD, b=.01)
        for x in (-.67, 0, .67):
            box(.04, .035, .47, (x, 0, .02), OD, b=.01)
        for s in sides():
            box(.61, .008, .43, (s*.335, 0, .04), 'glass', b=0); tube([(s*.33, -.022, .45), (s*.2, -.026, .2)], .006, 'black', 6, 0); beam((s*.19, -.028, .34), (s*.2, -.028, .08), .01, .014, 'rubber', (0, 1, 0)); cyl(.018, .06, (s*.67, 0, .0), GM, axis='x', seg=12)
    with node('spare_wheel', -.24, 1.72, .87, (0, 0, 90)):
        tyre(.36, .19, rim=OD, side=1, hub=.58, tread='block', n=24, nuts=5)
    box(.3, .08, .3, (-.24, 1.6, .74), GM); jerrycan((.42, 1.66, .66), (0, 0, 180)); box(.4, .2, .03, (.42, 1.66, .64), OD); [cyl(.03, .1, (.42+q*.15, 1.75, .8), 'strap#2a1f16', axis='x', seg=8) for q in ()]
    rod((.68, 1.5, .97), (.72, 1.56, 2.3), .006, 'black', r2=.002, seg=6); cyl(.03, .1, (.68, 1.5, .95), 'black', seg=12); stowage(1.0, .085, (0, 1.42, 1.18))


@asset('military', 'armoured-car-8x8', MV, 'apc fighting vehicle wheeled')
def _():
    thrift(5)
    g, d = 'drab#79806c', 'drab#5f6655'
    n = 0
    for y in (-2.3, -.95, .7, 2.05):
        cyl(.08, 2.0, (0, y, .55), 'darksteel', axis='x', seg=14)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.15, y, .55):
                tyre(.55, .37, rim=g, side=s, hub=.54, tread='block', n=20, nuts=8, dish=.04)
            q = arc(.66, 8, 172, 14)
            extr(np.vstack([q, q[::-1]*.95]), .26, (s*1.24, y, .55), d, 'yz', b=.006)
    # faceted hull: belly, sponsons, glacis
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.72, -2.95, .52), (.88, -3.3, .95), (.88, 3.05, 1.0), (.72, 2.95, .5))], d)
    hull([(x*a, y, z) for x in sides() for a, y, z in ((1.02, -3.52, 1.12), (.85, -3.45, .98), (1.34, -2.45, 1.18), (1.34, 3.18, 1.18), (1.05, -2.2, 1.84), (1.06, 3.1, 1.84), (1.2, 3.12, 1.0))], g)
    for s in sides():
        with at(s*.45, -2.86, 1.485, (-61.5, 0, 0)):
            box(.52, .05, .3, (0, 0, -.15), d, b=.012); box(.4, .02, .1, (0, -.03, -.03), 'gloss#1a2c38', b=.006); box(.5, .05, .04, (0, -.03, .1), d, b=.01)
        lamp((s*.82, -3.44, 1.24), .085, m=d, guard=True); lamp((s*.62, -3.47, 1.22), .05, m=d); torus(.07, .02, (s*.5, -3.42, .95), 'darksteel', axis='y', seg=18, seg2=8)
        slope = math.degrees(math.atan2(.285, .66))
        with at(s*1.203, 0, 1.5, (0, 0, s*90)):
            with at(rot=(-slope, 0, 0)):
                for i, x in enumerate((-1.2, -.35, .5, 1.35, 2.2)):
                    box(.78, .05, .5, (s*x+0, -.035, -.27), d, b=.012); bolts([(s*x+a*.32, -.065, z) for a in sides() for z in (-.2, .15)], .02, 'darksteel')
        beam((s*1.33, -2.4, 1.1), (s*1.33, 3.1, 1.1), .06, .1, d); [box(.2, .32, .03, (s*1.4, y, .62), GM, b=.006) for y in (-.12,)]; [rod((s*1.4, y, .63), (s*1.36, y, 1.05), .014, GM) for y in (-.26, .02)]
        jerrycan((s*1.2, 2.86, 1.85), (0, 0, s*90), d); stowage(1.3, .13, (s*.86, 1.9, 1.98), (0, 0, 90)); box(.14, .04, .1, (s*1.05, 3.2, 1.25), 'glow#c8281f', b=.01)
        text('407', .26, (s*1.29, 2.55 if s < 0 else 2.3, 1.22), 'drab#e4e2d8', (-slope, 0, s*90), t=.012) if False else None
    extr([(-.9, .0), (.9, .0), (.72, .62), (-.72, .62)], .05, (0, -3.1, 1.24), d, b=.01, rot=(-56, 0, 0)) if False else None
    box(1.5, .06, .92, (0, 3.17, .9), d, b=.02); box(.66, .05, .78, (0, 3.21, .96), g, b=.015); [cyl(.035, .16, (-.36, 3.24, z), GM, seg=12) for z in (1.1, 1.5)]; box(.05, .05, .2, (.24, 3.25, 1.25), GM, b=.01); shovel((0, 3.24, 1.78), (0, 0, 180))
    for x, y in ((-.55, -1.85), (.55, -1.85)):
        cyl(.28, .06, (x, y, 1.83), d, seg=30); cyl(.23, .03, (x, y, 1.885), g, seg=30); torus(.05, .01, (x, y+.1, 1.92), GM, axis='x', seg=16, seg2=6, arc_=180, rot=(0, 0, 0)); [box(.12, .07, .09, (x+q*.14, y-.26, 1.84), 'gloss#1a2c38', b=.01) for q in sides()]
    grille(.9, .7, (.4, 2.75, 1.85), (-90, 0, 0), 9, GM, d); exhaust((-1.0, 2.55, 1.8), .06, .4)
    with node('turret', 0, .1, 1.85):
        cyl(.82, .06, m='darksteel', seg=40)
        hull([(x*a, y, z) for x in sides() for a, y, z in ((.42, -1.02, .1), (.78, -.35, .06), (.82, .85, .06), (.38, -.78, .5), (.6, -.2, .6), (.62, .72, .6), (.7, 1.0, .14))], g)
        box(.5, .32, .36, (0, -.9, .12), d, b=.05); box(.36, .12, .26, (0, -1.08, .17), GM, b=.04)
        pipe(.075, .03, .7, (0, -1.45, .3), GM, 20, axis='y'); cyl(.052, 1.75, (0, -2.6, .3), GM, axis='y', seg=20); cyl(.072, .32, (0, -2.35, .3), GM, axis='y', seg=20); pipe(.085, .035, .34, (0, -3.55, .3), GM, 20, axis='y')
        for i in range(3):
            for s in sides():
                box(.02, .06, .05, (s*.08, -3.65+i*.09, .275), 'black', b=0)
        cyl(.022, .55, (.2, -1.3, .26), 'darksteel', axis='y', seg=12); box(.24, .3, .24, (-.42, -.5, .5), d, b=.03); box(.16, .02, .13, (-.42, -.655, .56), 'gloss#6a2a3a', b=.01)
        cyl(.3, .07, (.26, .25, .58), d, seg=30); cyl(.25, .03, (.26, .25, .645), g, seg=30); [box(.1, .05, .06, (0, -.0, 0), 'gloss#1a2c38', b=.008) for i in ()]
        for i in ring(6, .0):
            with at(.26, .25, 0, (0, 0, i*60)):
                pass
        for i in range(6):
            a = i*TAU/6+.5
            with at(.26+.3*math.cos(a), .25+.3*math.sin(a), .6, (0, 0, math.degrees(a)+90)):
                box(.13, .06, .08, m='gloss#1a2c38', b=.012)
        box(.06, .4, .09, (.26, -.12, .82), GM, b=.01); cyl(.014, .5, (.26, -.5, .87), 'darksteel', axis='y', seg=10); rod((.26, -.06, .66), (.26, -.06, .84), .025, GM); box(.1, .12, .1, (.36, -.1, .78), d, b=.01)
        for s in sides():
            for i in range(4):
                with at(s*(.72-.03*i), -.36+i*.13, .36, (38, s*28, 0)):
                    pipe(.045, .036, .22, (0, 0, 0), GM, 16); cyl(.036, .03, (0, 0, .13), 'black', seg=14)
            text('407', .22, (s*.735, .45, .22), 'drab#e4e2d8', (-17, 0, s*90), t=.012)
        rails([(-.6, 1.0, .12), (-.6, 1.32, .12), (.6, 1.32, .12), (.6, 1.0, .12)], .014, GM, h=.34); box(1.2, .34, .02, (0, 1.16, .1), GM, b=0); stowage(.95, .13, (0, 1.16, .27)); [rod((q*.5, .85, .6), (q*.56, .95, 2.1+.3*q), .008, 'black', r2=.002, seg=6) or cyl(.03, .14, (q*.5, .85, .56), 'black', seg=12) for q in sides()]


@asset('military', 'howitzer-field', MV+' artillery', 'cannon artillery gun')
def _():
    thrift(2.5)
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.85, 0, .55):
            tyre(.55, .22, rim=OD, side=s, hub=.62, tread='block', n=28, nuts=8, holes=8)
        A, B = np.array((s*.32, .2, .52)), np.array((s*1.0, 3.05, .16))
        d = unit(B-A)
        beam(tuple(A), tuple(B), .13, .19, OD); beam(tuple(A+d*.1+[0, 0, .1]), tuple(B-d*.1+[0, 0, .1]), .16, .02, DK)
        for t in (.35, .6, .82):
            q = A+(B-A)*t
            box(.17, .05, .22, (q[0], q[1], q[2]-.11), DK, (0, 0, -s*13), b=.01)
        with at(s*1.02, 3.1, 0, (0, 0, -s*13)):
            extr([(-.3, .0), (.3, .0), (.26, .42), (-.26, .42)], .035, m=GM, b=.008); box(.08, .2, .1, (0, -.12, .16), OD); [box(.03, .16, .3, (q*.14, -.08, .04), GM, b=.008) for q in sides()]; torus(.07, .018, (0, -.3, .28), 'darksteel', axis='x', seg=18, seg2=8); rod((0, -.45, .2), (0, -.5, .62), .018, 'board#8a6238')
        shovel(tuple(A+(B-A)*.45+[s*.11, 0, .05]), (0, 0, 90-s*13)) if s < 0 else rod(tuple(A+(B-A)*.3+[.1, 0, .05]), tuple(A+(B-A)*.85+[.1, 0, .05]), .022, 'board#8a6238')
        # shield: angled plates, sight port, rivets, folded top
        with at(s*.5, -.36, .5, (10, 0, 0)):
            extr([(-.38*s, 0), (.36*s, -.05), (.4*s, .55), (.3*s, .9), (-.26*s, .95), (-.26*s, .32), (-.38*s, .28)][::s], .018, m=OD, b=.004); extr([(-.26*s, .96), (.3*s, .91), (.24*s, 1.12), (-.22*s, 1.16)][::s], .018, (0, .04, 0), OD, b=.004, rot=(-8, 0, 0))
            box(.03, .04, .85, (s*.14, .025, .04), DK); bolts([(s*x, -.01, z) for x, z in ((.3, .1), (.33, .45), (.26, .8), (-.2, .88), (-.2, .5), (.05, .06), (.05, .88))], .014, OD, washer=False)
            box(.16, .012, .1, (s*.0, -.012, .62), 'black', b=.003) if s < 0 else None
        ram((s*.27, .28, .62), (s*.21, -.35, 1.06), .035)
    cyl(.085, 1.5, (0, 0, .55), GM, axis='x', seg=24); box(.55, .72, .22, (0, .1, .46), OD, b=.03); cyl(.24, .16, (0, .08, .66), 'darksteel', seg=28)
    for s in sides():
        extr([(-.2, .0), (.24, .0), (.12, .36), (-.08, .36)], .05, (s*.2, .08, .74), OD, 'yz', b=.01); cyl(.075, .08, (s*.22, .1, 1.04), 'darksteel', axis='x', seg=20)
    with node('barrel', 0, 0, 1.0, (-24, 0, 0)):
        extr([(-1.35, -.2), (-1.35, -.12), (.72, -.1), (.72, -.26), (.3, -.34), (-.5, -.32)], .24, m=OD, plane='yz', b=.012); [box(.05, 2.05, .04, (s*.1, -.32, -.12), 'steel', b=.004) for s in sides()]
        lathe([(0, 0), (.1, 0), (.135, .06), (.135, .62), (.115, .7), (.11, 1.3), (.098, 1.38), (.088, 3.25), (.095, 3.28), (.095, 3.3), (0, 3.3)], (0, .72, .02), OD, 28, (90, 0, 0))
        # muzzle brake, breech, recoil cylinders
        lathe([(.09, 0), (.14, .04), (.145, .12), (.105, .16), (.105, .2), (.145, .24), (.145, .34), (.12, .38), (.055, .38), (.05, .3)], (0, -2.55, .02), GM, 28, (90, 0, 0)); [box(.02, .06, .12, (s*.142, -2.78, -.04), 'black', b=0) for s in sides()]
        box(.32, .34, .36, (0, .82, -.16), GM, b=.03); box(.2, .1, .22, (0, 1.0, -.09), 'steel', b=.015); rod((.16, .86, .08), (.3, .9, .16), .02, 'steel'); ball(.032, (.3, .9, .16), 'black', seg=12, rows=8); [box(.02, .7, .22, (s*.2, .95, -.1), OD, b=.006) for s in sides()]
        for x, z in ((-.09, .2), (.09, .2), (0, -.24)):
            cyl(.05, 1.75, (x, -.38, z), OD if z > 0 else GM, axis='y', seg=20); cyl(.03, .12, (x, -1.3, z), 'steel', axis='y', seg=14); cyl(.058, .06, (x, -1.22, z), 'darksteel', axis='y', seg=20)
        for y in (-1.1, -.3, .42):
            box(.32, .07, .42, (0, y, -.18), DK, b=.03)
    for x, y, r, a in ((-.42, .38, .15, 'x'), (.42, .4, .13, 'x')):
        torus(r, .014, (x, y, .92), 'steel', axis=a, seg=26, seg2=8); cyl(.03, .05, (x, y, .92), 'darksteel', axis=a, seg=14); [rod((x, y, .92), (x, y+r*math.cos(t), .92+r*math.sin(t)), .008, 'steel', seg=6) for t in (0, 2.1, 4.2)]; rod((x, y, .92), (x*.6, y, .92), .02, 'darksteel'); rod((x+math.copysign(.0, x), y+r, .92), (x+math.copysign(.07, x), y+r, .92), .013, 'board#5a3a25')
    box(.07, .1, .16, (-.36, .12, 1.25), 'black', b=.012); cyl(.022, .1, (-.36, .2, 1.36), 'black', axis='y', seg=14); rod((-.36, .1, 1.05), (-.36, .1, 1.27), .015, GM)
    # ammunition: shells on a crate and one lid ajar
    box(.9, .45, .03, (1.75, 1.2, .0), 'board#8a6a44'); [box(.9, .03, .24, (1.75, 1.2+q*.21, .02), 'board#8a6a44', b=.005) or box(.03, .4, .24, (1.75+q*.435, 1.2, .02), 'board#8a6a44', b=.005) for q in sides()]
    for i in range(5):
        with at(1.43+i*.16, 1.2, .1):
            lathe([(0, 0), (.066, 0), (.066, .018), (.056, .026), (.056, .3), (.06, .305), (.06, .315), (.056, .32), (.05, .42), (.03, .52), (.018, .56), (.012, .6), (0, .605)], m='drab#6a6a3a', seg=22); pipe(.0585, .055, .03, (0, 0, .33), 'paint#d8b030', 22); lathe([(.021, 0), (.012, .05), (0, .055)], (0, 0, .555), 'brass', 16)
    for i in range(3):
        with at(1.4+.18*i, .55+.1*(i % 2), .062, (0, 90, 25*i-20)):
            lathe([(.05, .35), (.056, .35), (.058, 0), (.064, -.01), (.064, -.022), (0, -.022)][::-1], m='brass', seg=22)


@asset('military', 'pillbox-bunker-concrete', WAR+' tower-defense base-building-rts', 'fortification building')
def _():
    thrift(1.5, 34000)
    c = 'concrete#96948a'
    slot = lambda x0, y0, a: (lambda: hull([(p[0]*q, p[1], p[2]) for q in sides() for p in ((.55, -1.6, 1.16), (.55, -1.6, 1.46), (.95, -2.75, 1.05), (.95, -2.75, 1.58))], 'black', rot=(0, 0, a)))  # noqa: E731
    carve(lambda: extr(circ(2.62, 8, start=22.5), 2.02, m=c, plane='xy', b=.05), slot(0, 0, 0), slot(0, 0, 90), slot(0, 0, -90), lambda: box(1.1, 1.6, 1.72, (0, 2.3, 0), 'black'), lambda: cyl(1.75, 1.65, (0, 0, .15), 'black', seg=24))
    # board marks of the shuttering, chips and spalls showing bar
    for k in range(8):
        with at(rot=(0, 0, k*45)):
            if k in (0, 2, 6, 4):
                R = [(-1, 1)] if False else []
            for i in range(6):
                z = .2+i*.3
                if k % 2:
                    box(1.96, .012, .02, (0, -2.422, z), 'concrete#7f7d74', b=0)
                else:
                    for s in sides():
                        box(.36 if 1.0 < z+.02 < 1.6 or k == 4 else .95, .012, .02, (s*(.8 if 1.0 < z+.02 < 1.6 or k == 4 else .49), -2.422, z), 'concrete#7f7d74', b=0)
    for a, z, r in ((45, .7, .2), (-45, 1.5, .16), (135, 1.0, .22), (-45, .5, .12)):
        with at(rot=(0, 0, a)):
            blob(r, (.3, -2.405, z), 'grit#6a675e', (1.4, .14, 1), n=.3, freq=4, sub=3); [rod((.3-r*.9, -2.43, z+(i-.5)*r*.7), (.3+r*.8, -2.44, z+(i-.5)*r*.6), .012, 'rust', seg=6) for i in range(2)]
    extr(circ(2.95, 8, start=22.5), .3, (0, 0, 1.98), c, 'xy', b=.06); extr(circ(2.6, 8, start=22.5), .2, (0, 0, 2.26), c, 'xy', b=.09); extr(circ(1.5, 8, start=22.5), .2, (0, 0, 2.44), c, 'xy', b=.07)
    terrain(lambda X, Y: (np.maximum(.0, .09*(1-(np.hypot(X, Y)/2.35)**4))+.03*smooth(np.c_[X, Y, X*0], 2.5, 3), mix('#5a5238', '#74824a', .5+.5*smooth(np.c_[X, Y, X*0], 3, 8))), 2.45, 16, (0, 0, 2.43), 'leaf', False, .05)
    grass(620, 2.25, .24, .03, (0, 0, 2.47), ('#4a5a2c', '#a2a45a'), lambda x, y: math.hypot(x, y) > 1.05, dry=.25)
    cyl(.34, .1, (0, 0, 2.62), GM, seg=30); cyl(.3, .05, (0, 0, 2.71), 'metal#5a5d62', seg=30); torus(.08, .018, (0, .0, 2.77), 'darksteel', axis='x', seg=16, seg2=7, arc_=180); [cyl(.07, .45, (q*.8, .7, 2.5), 'metal#5a5d62', seg=18) or lathe([(.14, 0), (.14, .03), (.0, .1)], (q*.8, .7, 2.95), 'metal#5a5d62', 18) for q in sides()]
    # machine guns in the slots
    for a in (0, 90, -90):
        with at(rot=(0, 0, a)):
            box(.12, .8, .18, (0, -1.75, 1.2), GM, b=.015); pipe(.045, .02, .62, (0, -2.35, 1.3), 'darksteel', 18, axis='y'); [pipe(.052, .045, .015, (0, -2.1-i*.09, 1.3), 'darksteel', 18, axis='y') for i in range(6)]; cyl(.02, .45, (0, -2.8, 1.3), 'darksteel', axis='y', seg=12); lathe([(.02, 0), (.034, .06), (.034, .09)], (0, -2.98, 1.3), 'darksteel', 14, (90, 0, 0))
    # rear steel door in its porch
    box(1.0, .08, 1.7, (0, 2.0, 0), 'metal#4a4f45', b=.012); [box(1.0, .05, .08, (0, 2.06, z), GM, b=.01) for z in (.25, 1.35)]; torus(.13, .02, (.18, 2.12, .9), 'steel', axis='y', seg=26, seg2=8); [rod((.18, 2.12, .9), (.18+.13*math.cos(t), 2.12, .9+.13*math.sin(t)), .012, 'steel', seg=6) for t in (0, 2.1, 4.2)]; [cyl(.03, .2, (-.5, 2.07, z), 'darksteel', seg=12) for z in (.25, 1.35)]
    for q in sides():
        masonry(.9, 1.7, 'grit#8f8c82', .28, .45, .1, at_=(q*1.02, 3.0, 0), rot=(0, 0, 90*q+90), bev=.02) if False else None
    # sandbags: two staggered courses, each sagging over the next
    def bag(x, y, z, a):
        V, F = ico(3)
        q = np.sign(V)*np.abs(V)**.72*[.36, .2, .115]
        q[:, 2] += -.018*np.cos(q[:, 0]*9)+.008*waves(V, 4, S.count)
        q[:, 1] *= 1-.35*np.clip(np.abs(q[:, 0])/.36-.75, 0, 1)*2
        emit(q, F, 'wrap'+pick('#a8946a', '#9c8760', '#b39e74'), (x, y, z), (rand(-4, 4), rand(-4, 4), a), soft=70)
    for row, (z, off, cnt) in enumerate(((.1, 0, 25), (.29, .5, 24), (.47, 0, 12))):
        for i in range(cnt):
            a = math.radians(-218+(i+off)*10.4+(66 if row == 2 else 0))
            if row < 2 and i in (3, 4, 20) and z > .2:
                continue
            r = 3.12+(.02 if row % 2 else -.02)
            bag(r*math.cos(a), r*math.sin(a), z, math.degrees(a)+90+rand(-6, 6))
    for i in range(12):
        a = i*2.4
        rock(rand(.1, .24), rand(.1, .2), rand(.06, .14), (rand(2.6, 3.5)*math.cos(a), rand(2.7, 3.5)*math.sin(a), 0), 'grit#8d8a80', sub=2)


@asset('military', 'barbed-wire-hedgehog', WAR+' tower-defense base-building-rts', 'fortification obstacle')
def _():
    thrift(1.2, 34000)
    # rolled angle iron: an L section swept along its length
    def angle(L):
        t = .016
        q = [(0, 0), (.13, 0), (.13, t), (t+.012, t), (t, t+.012), (t, .13), (0, .13)]
        with at(0, 0, -L/2):
            p = extr(np.array(q)-.045, L, m='rust', plane='xy', b=.004)
            for z in (.18, .3, L-.3, L-.18):
                cyl(.014, .008, (.05, -.045, z), 'black', axis='y', seg=12)
            bolts([(.03, -.046, L/2+q_*.07) for q_ in sides()], .02, 'iron', (0, -1, 0))
    for x in (-1.3, 1.3):
        with at(x, 0, .56, (0, 0, 25+x*9)):
            for k in range(3):
                with at(rot=(0, 0, k*120)):
                    with at(rot=(54.7, 0, 0)):
                        angle(1.5)
            extr([(-.13, -.13), (.13, -.13), (.13, .13), (-.13, .13)], .014, m='rust', b=.003, rot=(35, 0, 20)); box(.16, .16, .16, (0, 0, -.08), 'rust', (45, 35, 0), b=.02)
    w = 'metal#7c7672'
    for k, (y, r, p, turns) in enumerate(((0, .43, 0, 9), (.05, .37, 1.5, 8))):
        N = 190
        P = np.array([(-1.95+3.9*t+.05*math.sin(t*31+k), y+(r+.03*math.sin(t*19))*math.cos(t*TAU*turns+p), .47+(r+.025*math.sin(t*23))*math.sin(t*TAU*turns+p)) for t in np.linspace(0, 1, N)])
        P[:, 2] = np.maximum(P[:, 2], .012)
        D = np.gradient(P, axis=0); D /= np.linalg.norm(D, axis=1)[:, None]
        U = np.cross(D, (1, .2, 0)); U /= np.linalg.norm(U, axis=1)[:, None]; W = np.cross(D, U)
        # two strands twisted round each other
        Q = spline(P, 2)
        for s in sides():
            a = np.arange(N)*1.5+(0 if s > 0 else math.pi)
            tube(P+.0055*(np.cos(a)[:, None]*U+np.sin(a)[:, None]*W), .0052, w, 4, 0)
        for i in range(2, N-2, 4):
            a, d, u = P[i], D[i], U[i]
            v = unit(np.cross(d, u))
            f = rand(0, TAU)
            for s in sides():
                e = unit(u*math.cos(f+s*.7)+v*math.sin(f+s*.7))
                rod(tuple(a-e*.04+d*s*.006), tuple(a+e*.045+d*s*.02), .0048, w, .0008, 4)
            tube([tuple(a+d*(j-3)*.0045+.0115*(math.cos(j*1.6)*u+math.sin(j*1.6)*v)) for j in range(7)], .0045, w, 4, 0)
    for x in (-.55, .5):
        tube([(x, .05, 0), (x+.01, .05, .5), (x, .05, .98)], .018, 'rust', 8, 2)
        for z in (.35, .62, .92):
            torus(.036, .009, (x+.03, .05, z), 'rust', seg=14, seg2=6, axis='x', rot=(0, 0, 30))
    for i in range(9):
        x = rand(-1.7, 1.7)
        rock(rand(.08, .2), rand(.08, .16), rand(.04, .1), (x, rand(-.4, .4), 0), 'grit#7d766a', sub=2); tuft(7, .16, .012, .05, at_=(x+.15, rand(-.4, .4), 0), tint=('#5a5f34', '#a8a060'))
    lathe([(0, 0), (.07, 0), (.07, .16), (.066, .17), (.06, .165), (.06, .02), (0, .02)], (.2, -.45, .07), 'metal#9a8f84', 18, (90, 0, 35)) if True else None


@asset('military', 'missile-launcher-truck', MV+' artillery base-building-rts', 'rocket vehicle lorry')
def _():
    thrift(6)
    n = 0
    for s in sides():
        box(.13, 7.1, .27, (s*.42, .1, .82), GM, b=.015)
    for y in (-2.6, .9, 2.2):
        cyl(.09, 1.9, (0, y, .55), 'darksteel', axis='x', seg=16); ball(.22, (0, y, .55), GM, seg=18, rows=11)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.02, y, .55):
                tyre(.55, .36, rim=OD, side=s, hub=.56, tread='block', n=22, nuts=8)
            q = spline([(-.68, .1), (-.55, .5), (-.2, .68), (.2, .68), (.55, .5), (.68, .1)], 3)
            extr(np.vstack([q, q[::-1]*.955]), .42, (s*1.03, y, .55), DK, 'yz', b=.006)
    # armoured cab
    with at(0, -2.75, .95):
        hc = lambda: hull([(x*a, y, z) for x in sides() for a, y, z in ((1.14, -.88, .0), (1.16, -.92, .5), (1.16, .82, .0), (1.16, .82, .5), (1.04, -.66, 1.42), (1.02, -.4, 1.5), (1.04, .8, 1.5))], OD)  # noqa: E731
        carve(hc, lambda: extr([(-.95, .6), (-.05, .6), (-.05, 1.28), (-.86, 1.28)], .5, (0, -.85, 0), 'black'), lambda: extr([(.95, .6), (.05, .6), (.05, 1.28), (.86, 1.28)][::-1], .5, (0, -.85, 0), 'black'),
              lambda: extr([(-.58, .62), (.28, .62), (.28, 1.25), (-.42, 1.25)], 4, m='black', plane='yz'), lambda: box(1.96, 1.42, 1.2, (0, .06, .16), 'black', b=.03))
        hull([(x*a, y+e, z) for x in sides() for e in (0, .012) for a, y, z in ((.98, -.865, .58), (.88, -.715, 1.3))], 'glass#8fb0b8')
        for s in sides():
            hull([(s*(a+e), y, z) for e in (0, .012) for a, y, z in ((1.12, -.6, .6), (1.12, .3, .6), (1.05, .3, 1.27), (1.05, -.44, 1.27))], 'glass#8fb0b8'); box(.012, .014, 1.2, (s*1.165, .4, .05), 'black', (0, 0, 0), b=0); box(.03, .14, .035, (s*1.185, .22, .46), GM, b=.006)
            lamp((s*.86, -.93, .2), .11, m=DK, guard=True); mirror((s*1.08, -.62, 1.25), (s*1.34, -.82, 1.2), .17, .36, DK); seat((s*.5, .2, .4), .44, 'strap#4a4a34', h=.55); box(.28, .36, .04, (s*1.08, -.1, -.2), GM); beam((s*.45-.18, -.9, .66), (s*.45+.2, -.8, 1.08), .012, .02, 'black', (0, 1, 0))
        steering((.5, -.42, .95), .19, -40, .3); grille(1.2, .34, (0, -.935, .08), n=6, m=DK, frame=OD); box(2.2, .16, .26, (0, -.98, -.24), GM, b=.04); hazard(.6, .1, (-.7, -1.065, -.16), n=5, a='drab#e4e2d8')
        torus(.42, .03, (.35, .25, 1.53), GM, seg=26, seg2=7); [torus(.06, .016, (q*.4, -1.09, -.1), 'darksteel', axis='y', seg=16, seg2=7) for q in sides()]; star_(.24, (0, -.2, 1.512), (-90, 0, 0)); beacon((-.6, .4, 1.5), .055)
    for s in sides():
        cyl(.27, 1.0, (s*.88, -.7, .82), DK, axis='y', seg=26); [pipe(.285, .268, .05, (s*.88, y, .82), GM, 26, axis='y') for y in (-1.0, -.4)]; box(.42, .95, .34, (s*1.0, 3.2, .72), DK, b=.02); box(.14, .04, .1, (s*.95, 3.7, .85), 'glow#c8281f', b=.01)
        with node('jack_l' if s > 0 else 'jack_r', s*1.0, 3.45, .72) if False else at(s*.98, 1.55, .5):
            pass
    box(2.3, 4.75, .1, (0, 1.2, 1.15), DK, b=.015); [box(2.2, .06, .012, (0, -.95+i*.36, 1.25), GM, b=0) for i in range(13)]; jerrycan((.95, -.98, 1.25), (0, 0, 0)); jerrycan((.55, -.98, 1.25), (0, 0, 0)); [box(.5, .5, .36, (-.75, -.8, 1.25), DK, b=.02)]
    # turntable, elevating arms and tubes
    cyl(.78, .12, (0, 1.6, 1.25), GM, seg=36); cyl(.68, .22, (0, 1.6, 1.36), 'darksteel', seg=36); box(1.5, 1.9, .14, (0, 1.85, 1.56), OD, b=.02)
    for s in sides():
        extr([(2.35, 1.6), (3.0, 1.6), (2.92, 1.86), (2.68, 1.86)], .08, (s*.72, 0, 0), OD, 'yz', b=.01); ram((s*.62, 1.25, 1.75), (s*.62, 1.05, 2.72), .075)
    with node('launcher', 0, 2.8, 1.75, (-32, 0, 0)):
        for s in sides():
            box(.12, 3.5, .16, (s*.62, -1.62, -.14), OD, b=.015); cyl(.09, .2, (s*.72, 0, -.02), 'darksteel', axis='x', seg=18)
        for y in (-.35, -1.6, -2.95):
            for z in (-.1, 1.34):
                box(2.06, .1, .07, (0, y, z), DK, b=.012)
            for x in (-1.0, 1.0):
                box(.07, .1, 1.48, (x, y, -.1), DK, b=.012)
        for i in range(4):
            for j in range(3):
                x, z = -.72+i*.48, .16+j*.46
                pipe(.212, .19, 3.6, (x, -1.62, z), OD, 20, axis='y'); [pipe(.224, .2, .05, (x, y, z), DK, 20, axis='y') for y in (.13, -3.38)]
                lathe([(.0, -.3), (.165, -.3), (.165, 0), (.15, .12), (.1, .28), (.05, .38), (.022, .42), (.02, .47), (0, .475)], (x, -3.24, z), 'drab#b8452e', 18, (90, 0, 0)); pipe(.168, .16, .03, (x, -3.2, z), 'drab#e4e2d8', 18, axis='y', b=0); cyl(.15, .04, (x, .1, z), 'black', axis='y', seg=18); lathe([(.12, 0), (.08, .06), (.05, .06)], (x, .12, z), GM, 16, (-90, 0, 0))
        box(.3, .5, .28, (1.2, -.9, .3), DK, b=.02); hoses([(1.1, -.7, .3), (1.05, -.3, .0), (.9, .1, -.1)], 2, .05)


@asset('military', 'landmine-antitank', WAR+' survival-crafting', 'explosive trap weapon')
def _():
    c = 'drab#5d6844'
    lathe([(0, 0), (.15, 0), (.158, .004), (.165, .012), (.17, .02), (.1715, .027), (.169, .032), (.1715, .037), (.1715, .05), (.166, .062), (.152, .07), (.112, .074), (.108, .071), (.106, .066), (0, .066)], m=c, seg=60)
    # ribbed pressure plate over a rubber boot
    lathe([(0, .06), (.103, .062), (.099, .07), (.102, .074), (.097, .078), (.0, .078)], m='rubber', seg=48); lathe([(0, .074), (.092, .076), (.092, .087), (.088, .091), (.05, .092), (.046, .088), (.036, .088), (.034, .094), (0, .094)], m='metal#4a4f45', seg=48)
    for i in ring(12, .069):
        box(.034, .008, .005, (0, 0, .0905), 'metal#4a4f45', b=.0015)
    for i in ring(16, .162):
        box(.012, .011, .034, (0, 0, .018), c, b=.003)
    for i in ring(6, .13, 15):
        cyl(.007, .004, (0, 0, .0715), 'darksteel', seg=14); box(.011, .0018, .0012, (0, 0, .0752), 'black', b=0)
    lathe([(.026, .09), (.026, .099), (.023, .102), (.016, .102), (.015, .1), (0, .1)], m='enamel#c23a26', seg=32, flute=(14, .02)); box(.028, .005, .004, (0, 0, .1), 'darksteel', b=.001)
    cyl(.009, .03, (.0, .172, .038), 'darksteel', axis='y', seg=14); torus(.012, .0022, (.0, .196, .038), 'steel', axis='x', seg=22, seg2=7)
    tube([(.166, -.036, .042), (.178, -.034, .044), (.212, -.022, .047), (.217, 0, .048), (.212, .022, .047), (.178, .034, .044), (.166, .036, .042)], .0045, 'steel', 10, 5); [box(.012, .016, .022, (.17, q*.036, .032), 'darksteel', b=.003) for q in sides()]
    for t, h, y, m_ in (('MINE', .017, -.139, 'drab#e2c24a'), ('AT 15', .009, -.156, 'drab#e2c24a')):
        k = len(t)
        for i, ch in enumerate(t):
            a = (i-(k-1)/2)*(h*1.15)/abs(y)
            if ch != ' ':
                with at(rot=(0, 0, math.degrees(a))):
                    text(ch, h, (0, y, .0735-.0017*(h < .01)), m_, (-86 if h > .01 else -72, 0, 0), t=.0012)
    for i, (x, y) in enumerate(((.235, .13), (-.22, -.11), (-.2, .16), (.12, -.215))):
        rock(.04+.02*(i % 2), .035, .022, (x, y, 0), 'grit#7d766a', sub=3); tuft(9, .055, .005, .018, at_=(x+.03, y+.02, 0), tint=('#5a5f34', '#a8a060'))
    rod((-.1, -.24, .004), (.02, -.262, .004), .0026, 'steel', seg=9); torus(.012, .0016, (-.112, -.238, .0045), 'steel', seg=22, seg2=7)


@asset('military', 'dog-tags-medal-set', WAR+' visual-novel', 'soldier collectible award')
def _():
    thrift(2.5, 36000)
    def tag(z, a, x, lines):
        with at(x, 0, z, (0, 0, a)):
            o = rrect(.028, .05, .0139, 9)
            extr(o, .0013, m='steel', plane='xy', b=.0003, holes=[circ(.0021, 16, 0, .0205)])
            # rolled rim
            p = inset(o, .0007); tube(np.c_[p, np.full(len(p), .00125)], .00075, 'steel', 7, 0, True)
            p = circ(.0025, 16, 0, .0205); tube(np.c_[p, np.full(len(p), .0012)], .00045, 'steel', 6, 0, True)
            for i, t in enumerate(lines):
                text(t, .0026, (0, .0105-i*.0062, .00118), 'steel#a8adb3', (-90, 0, 0), t=.0007, w=.00055)
    tag(.0008, 14, -.032, ('HAYES', 'J W', '48 201 7', 'O POS', 'NONE')); tag(.0026, -10, -.004, ('HAYES', 'J W', '48 201 7', 'O POS', 'NONE'))
    # ball chain with its links, and the short one
    P = spline([(-.03, .0205, .0032), (-.052, .038, .0016), (-.066, .066, .0014), (-.05, .1, .0014), (-.008, .11, .0014), (.032, .094, .0014), (.038, .06, .0014), (.02, .036, .0018), (-.002, .022, .0042)], 14)
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    k = int(l[-1]/.0036)
    C = [np.array([np.interp(l[-1]*i/k, l, P[:, j]) for j in range(3)]) for i in range(k+1)]
    for i, p in enumerate(C):
        ball(.00125, tuple(p), 'steel', seg=9, rows=6)
    tube(P, .0004, 'steel', 5, 0); p, q = C[k//2], C[k//2+2]; rod(tuple(p), tuple(q), .0017, 'steel', seg=12)
    # medal: ribbon with woven stripes, suspension, star with faceted rays, wreath and enamel
    with at(.082, 0, 0):
        W = .034
        cs = ('#23407e', '#efe9da', '#b3222a', '#b3222a', '#efe9da', '#23407e')
        for i, c in enumerate(cs):
            u0, u1 = i/len(cs), (i+1)/len(cs)
            sheet(lambda u, v: (((u0+(u1-u0)*u)-.5)*W*(1-.0*v), .054-.05*v, .0034+.0011*math.sin(v*7)*(1-v*.3)), 3, 18, 'weave'+c, .0009)
        extr([(-W/2, .004), (W/2, .004), (0, -.012)], .0011, (0, 0, .0022), 'weave#8a1c24', 'xy', b=.0003)
        for y, h in ((.0565, .0062),):
            box(W+.004, h, .0034, (0, y, .0016), 'gold', b=.0009); [ball(.0011, (-.016+j*.0064, y, .0052), 'gold', seg=10, rows=6) for j in range(6)]; box(.03, .0016, .0016, (0, y+.004, .0006), 'steel')
        torus(.0042, .0009, (0, -.0125, .0026), 'gold', seg=26, seg2=9); torus(.0026, .0007, (0, -.0172, .0026), 'gold', seg=20, seg2=8, axis='x')
        with at(0, -.045, .0004):
            n = 5
            for i in range(n):
                a = math.radians(90+i*72)
                t, l_, r_ = [np.array([math.cos(a+d)*R, math.sin(a+d)*R, 0]) for d, R in ((0, .0265), (math.pi/5, .0112), (-math.pi/5, .0112))]
                up = np.array([0, 0, .0052])
                hull([t+[0, 0, .001], l_+[0, 0, .001], r_+[0, 0, .001], t, l_, r_, up, np.zeros(3)], 'gold'); ball(.0017, tuple(t*1.02+[0, 0, .001]), 'gold', seg=12, rows=8)
                am = a+math.pi/5
                for j in range(3):
                    hull([(math.cos(am+q*.1)*.009, math.sin(am+q*.1)*.009, z) for q in (-1, 1) for z in (.0004, .0026)]+[(math.cos(am+(j-1)*.16)*(.0205-.0025*abs(j-1)), math.sin(am+(j-1)*.16)*(.0205-.0025*abs(j-1)), .0009)], 'gold')
            for s in sides():
                for j in range(9):
                    a = math.radians(-90+s*(14+j*17))
                    with at(.0136*math.cos(a), .0136*math.sin(a), .0036, (0, -14, math.degrees(a)+s*52)):
                        ball(.0026, s=(1.35, .55, .4), m='gloss#2f7a44', seg=12, rows=7)
            cyl(.0104, .0052, m='gold', seg=44, b=.0006); cyl(.0089, .0058, m='gloss#b3222a', seg=40, b=.0004); torus(.0089, .0005, (0, 0, .0057), 'gold', seg=40, seg2=8)
            for i in range(5):
                a = [math.radians(90+i*72+d) for d in (0, 36, -36)]
                hull([(math.cos(a[0])*.0066, math.sin(a[0])*.0066, .0058), (math.cos(a[1])*.0027, math.sin(a[1])*.0027, .0058), (math.cos(a[2])*.0027, math.sin(a[2])*.0027, .0058), (0, 0, .0076), (0, 0, .0056)], 'gold')


@asset('military', 'field-tent-command', WAR+' base-building-rts', 'camp barracks shelter')
def _():
    thrift(1.6, 34000)
    c, dk = 'canvas#6c7150', 'canvas#565b3e'
    L, W, H, E = 5.0, 3.6, 2.5, 1.25

    def roof(s, o=0.):
        def f(u, v):
            x = (u-.5)*(L+.3)
            bay = abs(math.sin(math.pi*u*4))
            sag = .1*math.sin(math.pi*v)*bay+.035*bay*(1-abs(2*v-1))
            return x, s*((W/2+.22)*v), H+.02+o-(H-E+.13)*v-sag+.012*math.sin(u*70+v*5)*v*(1-v)*2
        return f
    for s in sides():
        sheet(roof(s), 64, 14, c, .022, soft=75)
        # seams along each pole line, a scalloped valance, laced wall
        for i in range(5):
            u = .03+.94*i/4
            tube([np.add(roof(s, .016)(u, v), (0, 0, 0)) for v in np.linspace(0, 1, 9)], .014, dk, 6, 0, flat=.5)
        sheet(lambda u, v: ((u-.5)*(L+.3), s*(W/2+.23+.012*math.sin(u*60)*v), E-.105-(.17+.045*abs(math.sin(u*math.pi*14)))*v), 100, 2, dk, .008)
        sheet(lambda u, v: ((u-.5)*L, s*(W/2+(.03*math.sin(u*47)+.016*math.sin(u*113))*(.25+.75*v)+.03*v), E*(1-v)+.0), 90, 7, c, .014)
        for i in range(3):
            with at(-1.6+i*1.6, s*(W/2+.055), .5, (0, 0, 0 if s < 0 else 180)):
                box(.62, .02, .44, m=dk, b=.004); [box(.02, .012, .4, (-.2+j*.133, -.012, .02), 'black', b=0) for j in range(4)]; tube([(-.34, -.03, .47), (.34, -.03, .47)], .035, c, 10, 0)
        for i in range(5):
            x = -L/2+L*i/4
            a, b = np.array((x, s*(W/2+.23), E-.1)), np.array((x+(i-2)*.12, s*(W/2+1.15), .06))
            rod(tuple(a), tuple(b), .009, 'rope', seg=6); q = a+(b-a)*.62; box(.03, .11, .02, tuple(q), 'board#8a6238', (s*52, 0, 0)); torus(.018, .005, tuple(a), 'steel', axis='y', seg=12, seg2=5)
            with at(b[0], b[1]+s*.02, 0, (s*-24, 0, 0)):
                lathe([(.0, -.1), (.022, -.02), (.026, .15), (.03, .17), (0, .18)], m='board#6b4a2c', seg=10); torus(.027, .008, (0, 0, .09), 'rope', seg=12, seg2=6)
        # end poles and guys
        lathe([(.045, 0), (.04, H), (.012, H+.03), (.01, H+.16), (0, H+.18)], (s*L/2, 0, 0), 'board#6b4a2c', 14); rod((s*L/2, 0, H+.05), (s*(L/2+1.5), 0, .06), .009, 'rope', seg=6); lathe([(0, -.1), (.024, -.02), (.028, .17), (0, .19)], (s*(L/2+1.5), 0, 0), 'board#6b4a2c', 10, (0, s*-24, 0))
        for q in sides():
            rod((q*L/2, s*W/2*.97, 0), (q*L/2, s*W/2*.97, E), .028, 'board#6b4a2c', seg=9)
        # front flaps rolled and tied back
        sheet(lambda u, v: (-L/2+.02+.05*math.sin(u*17)*v, s*(W/2*(1-u*(.78-.32*v**2))+.0), (E+(H-E-.03)*u*(1-.0)) * (1-v)), 26, 16, c, .012)
        tube([(-L/2-.02, s*.42, 2.0), (-L/2-.06, s*.62, 1.35), (-L/2-.05, s*.98, .5), (-L/2-.03, s*1.0, .02)], [.04, .075, .07, .055], c, 12, 6); torus(.085, .012, (-L/2-.055, s*.66, 1.28), 'rope', seg=18, seg2=6, rot=(s*18, 0, 0)); torus(.08, .012, (-L/2-.05, s*.9, .75), 'rope', seg=18, seg2=6, rot=(s*18, 0, 0))
    rod((-L/2-.1, 0, H-.02), (L/2+.1, 0, H-.02), .035, 'board#6b4a2c', seg=12); extr([(-W/2, 0), (W/2, 0), (W/2, E), (0, H-.05), (-W/2, E)], .015, (L/2-.02, 0, 0), c, 'yz', b=0); tube([(L/2+.0, 0, H-.1), (L/2+.0, 0, 0)], .02, dk, 6, 0)
    terrain(lambda X, Y: (X*0+.012, mix('#7a6a48', '#8f7d58', .5+.5*smooth(np.c_[X, Y, X*0], 3, 4))), .1, 2, (0, 0, -.0), 'soil', True, 0) if False else box(L-.1, W-.12, .02, (0, 0, 0), 'canvas#5a5a44', b=0)
    # map table, lamp, radio, crates and stools
    planks(1.5, .8, .035, 5, (-.7, 0, .74), 'board#a8824e')
    for a in sides():
        for b in sides():
            beam((-.7+a*.62, b*.33, 0), (-.7+a*.62, -b*.33, .73), .05, .035, 'board#7a5836', (1, 0, 0))
    sheet(lambda u, v: (-.7+(u-.5)*1.0, (v-.5)*.62, .782+.02*max(0, u-.9)*10*math.sin(v*3)+.004*math.sin(u*9+v*5)), 20, 10, 'paper#d8cca0', .003)
    for i in range(5):
        tube([(-1.1+.19*i, -.24+.1*(i % 3), .789), (-1.0+.19*i, -.05, .789), (-1.05+.2*i, .2-.05*i, .789)], .003, ('gloss#b03020', 'gloss#2a5a9a')[i % 2], 5, 4); lathe([(0, 0), (.004, .02), (.012, .024), (0, .034)], (-1.05+.18*i, .1-.07*(i % 3), .787), ('gloss#b03020', 'gloss#2a5a9a')[i % 2], 10)
    with at(-.7, 0, 1.62):
        rod((0, 0, .1), (0, 0, .85), .006, 'black', seg=6); lathe([(.02, .1), (.05, .07), (.15, 0), (.145, -.002), (.05, .06), (0, .07)], m='drab#3f4a34', seg=24); ball(.035, (0, 0, .01), 'glow#ffe0a0*1.6', seg=14, rows=9)
    with at(-.15, .22, .785):
        box(.3, .18, .2, m='drab#4a5238', b=.012); [cyl(.02, .02, (-.08+i*.08, -.095, .06), 'black', axis='y', seg=14) for i in range(3)]; box(.12, .01, .05, (0, -.092, .11), 'glow#d8b060*.6', b=0); rod((.12, .05, .2), (.13, .05, .72), .004, 'black', seg=5)
    for x, y, a in ((-1.9, .1, 0), (.5, -.5, 30), (-.7, -.95, 10)):
        with at(x, y, 0, (0, 0, a)):
            for q in sides():
                beam((q*.17, -.16, 0), (q*.17, .16, .42), .03, .025, 'board#7a5836', (1, 0, 0)); beam((q*.17, .16, 0), (q*.17, -.16, .42), .03, .025, 'board#7a5836', (1, 0, 0))
            sheet(lambda u, v: ((u-.5)*.4, (v-.5)*.34, .43-.035*math.sin(math.pi*v)), 4, 8, dk, .012)
    for x, y, z, s_ in ((1.6, .9, 0, .55), (1.65, .92, .42, .5), (1.7, -.8, 0, .6)):
        with at(x, y, z, (0, 0, x*31)):
            box(s_*1.5, s_, .4, m='drab#5a6340', b=.012); [box(.05, s_*1.02, .41, (q*s_*.5, 0, -.004), 'drab#49523a', b=.006) for q in sides()]; box(.09, .02, .06, (0, -s_*.505, .28), 'steel', b=.004); text('MAPS', .08, (0, -s_*.505, .12), 'drab#e4e2d8', t=.004)


# ---- meals
ML = FOOD+' tycoon'


def plate(r=.13, m='ceramic', rim=None):
    lathe([(0, 0), (r*.55, 0), (r*.75, r*.06), (r, r*.15), (r*.985, r*.18), (r*.7, r*.1), (r*.55, r*.06), (0, r*.055)], m=m, seg=44)
    if rim:
        torus(r*.965, r*.012, (0, 0, r*.165), rim, seg=44, seg2=5)
    return r*.055


@asset('food', 'hot-dog-mustard', ML, 'fast food sausage bun')
def _():
    for s in sides():
        tube([(-.075, s*.017, .021), (-.05, s*.019, .022), (.05, s*.019, .022), (.075, s*.017, .021)], [.012, .021, .021, .012], 'food#d8a050', 16, 5)
    tube([(-.092, 0, .036), (-.08, 0, .035), (0, 0, .032), (.08, 0, .035), (.092, 0, .036)], [.006, .0125, .013, .0125, .006], 'gloss#a83c22', 14, 4)
    tube([(-.075+.15*t, .006*math.sin(t*TAU*5), .046) for t in np.linspace(0, 1, 60)], .0024, 'gloss#f0c020', 6, 0)
    for i in range(14):
        ball(.0045, (-.07+i*.0105, (-1 if i % 2 else 1)*.014, .04), 'leaf#7ab04a', s=(1.3, .7, .6), rot=(0, 0, i*50), seg=7, rows=4)


@asset('food', 'french-fries-box', ML, 'fast food chips snack')
def _():
    loft([[(x*w, y*d, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, d in ((0, .032, .016), (.085, .045, .024))], 'gloss#d02a24', soft=5)
    extr(spline([(-.045, .08), (-.03, .105), (0, .115), (.03, .105), (.045, .08)], 3), .001, (0, .0235, 0), 'gloss#d02a24', b=0) ; extr(star(5, .016, .007), .001, (0, -.0215, .045), 'gloss#f0c020', rot=(-5, 0, 0), b=0)
    for i in range(30):
        x, y = -.036+.0103*(i % 8), -.012+.008*(i//8)
        with at(x, y, .06, (rand(-10, 10), x*260+rand(-6, 6), rand(0, 45))):
            box(.0068, .0068, rand(.055, .085), m='food'+pick('#e8b84a', '#f0c860', '#dca838'), b=.001)


@asset('food', 'ramen-bowl-egg', ML, 'noodles soup japanese')
def _():
    lathe([(0, 0), (.045, 0), (.047, .012), (.08, .035), (.105, .075), (.102, .077), (.075, .042), (0, .03)], m='gloss#a82a24', seg=44); torus(.1035, .0018, (0, 0, .076), 'gloss#1c1a1c', seg=44, seg2=6); cyl(.095, .004, (0, 0, .058), 'liquid#c8843a', seg=40)
    for i in range(15):
        a, r = i*2.4, rand(.01, .05)
        x, y = r*math.cos(a), r*math.sin(a)
        tube([(x+.028*math.cos(t+i), y+.022*math.sin(t*1.3+i), .062+.004*math.sin(t*2+i)) for t in np.linspace(0, 5.5, 9)], .0024, 'food#f0d488', 6, 3)
    for x, y, a in ((.035, .045, 20), (.062, .015, -30)):
        with at(x, y, .068, (0, 0, a)):
            ball(.022, (0, 0, 0), 'gloss#f8f2e4', s=(1, 1.3, .6), seg=20, rows=10, hi=0); extr(circ(.022, 22, ry=.0286), .001, m='gloss#f8f2e4', plane='xy', b=0); ball(.011, (0, 0, 0), 'gloss#f09a20', s=(1, 1, .5), seg=14, rows=7)
    for i in range(3):
        with at(-.05+.012*i, .03-.022*i, .067+.003*i, (8, -10, i*25)):
            cyl(.024, .005, m='food#b87850', seg=20); torus(.017, .0035, (0, 0, .004), 'food#e8c8a8', seg=20, seg2=5)
    box(.045, .001, .07, (.0, .08, .055), 'leaf#1f3a28', (-14, 0, 0), b=0)
    for i in range(16):
        torus(.0045, .0014, (rand(-.03, .03), rand(-.07, -.03), .067), 'leaf#7ac04a', seg=10, seg2=5)
    for s in sides():
        rod((-.11, -.02+s*.006, .086), (.13, -.05+s*.004, .083), .0022, 'gloss#1c1a1c', .0035, 7)


@asset('food', 'spaghetti-meatballs', ML, 'pasta italian dinner')
def _():
    z = plate(.14, 'ceramic#f0ece2', 'gloss#2f5a8a')
    for i in range(46):
        a, k = i*2.4, i/46
        R = .075*math.sqrt(k)+.012
        h = .012+.04*(1-k)
        x, y = .02*math.cos(a*3), .02*math.sin(a*2)
        tube([(x+R*math.cos(a+t), y+R*math.sin(a+t)*.95, z+h+.005*math.sin(t*3+i)) for t in np.linspace(0, 4.4, 9)], .0026, 'food#f0d080', 5, 2)
    lathe([(0, .062), (.03, .06), (.05, .048), (.045, .044), (0, .045)], (0, 0, z), 'liquid#b8281a', 26, flute=(5, .15), sm=2)
    for x, y, h in ((0, .01, .068), (.032, -.016, .06), (-.03, -.012, .061), (.005, -.042, .052)):
        blob(.019, (x, y, z+h), 'food#6a3a22', n=.1, freq=4, sub=2)
    for i in range(3):
        leaf(.026, .015, (.004, .012, z+.085), 'leaf#3f8a34', (0, -12, i*120), t=.0005)
    for s, x in ((-1, -.17), (1, .17)):
        box(.012, .1, .003, (x, -.06, 0), 'steel', b=.001)
        if s < 0:
            for k in range(4):
                box(.003, .045, .003, (x-.0075+k*.005, .035, 0), 'steel', b=.0008)
            box(.02, .025, .003, (x, 0, 0), 'steel', b=.001)
        else:
            box(.017, .09, .002, (x, .035, .0005), 'steel', b=.0008)


@asset('food', 'steak-dinner-plate', ML, 'meat grill dinner')
def _():
    z = plate(.14, 'gloss#2a2d33')
    extr(spline([(-.075, -.02), (-.03, -.045), (.03, -.04), (.055, -.005), (.03, .03), (-.02, .035), (-.065, .02)], 5, True), .024, (-.015, -.02, z), 'food#7a3a22', 'xy', b=.007)
    for i in range(6):
        y = -.05+i*.014
        beam((-.07+abs(i-2)*.006, y-.01, z+.0245), (.03-abs(i-3)*.004, y+.018, z+.0245), .004, .0016, 'food#2a1510')
    box(.018, .018, .009, (-.01, -.012, z+.024), 'food#f8e480', (4, 3, 15), b=.002)
    for i in range(6):
        with at(.055+.006*(i % 2), -.05+i*.004, z+.006*(i//2)+.004, (0, 0, 60+i*4)):
            rod((-.04, 0, 0), (.045, 0, 0), .004, 'leaf#4f8a34'); lathe([(.0045, 0), (.007, .008), (0, .022)], (.045, 0, 0), 'leaf#5f9a4a', 8, (0, 90, 0))
    for x, y in ((-.05, .065), (-.02, .075), (.012, .07), (.04, .055)):
        blob(.018, (x, y, z+.015), 'food#e0b050', (1.2, 1, .85), (0, 0, rand(0, 90)), n=.07, sub=2)
    cup(.02, .022, .002, (.085, .045, z+.004), 'ceramic', r2=.025); cyl(.022, .002, (.085, .045, z+.02), 'liquid#4a2010', seg=22)


@asset('food', 'taco-trio', ML, 'mexican fast food')
def _():
    box(.24, .13, .008, m='wood#7a4a2a', b=.002)
    for k in range(3):
        with at((k-1)*.07, 0, .009, (0, 0, 0)):
            sheet(lambda u, v: ((.011+.012*abs(math.cos(math.pi*v))**1)*(1 if v > .5 else -1)*min(1, abs(2*v-1)*3), -.06*math.cos(math.pi*u), .003+.062*math.sin(math.pi*u)*abs(2*v-1)), 16, 14, 'food#e8b84a', .002)
            for i in range(16):
                y = -.045+.09*(i/15)
                h = .058*math.sqrt(max(.05, 1-(y/.062)**2))
                q = i % 4
                if q == 0:
                    ball(.009, (rand(-.008, .008), y, h-.006), 'food#6a3a20', seg=8, rows=5)
                elif q == 1:
                    leaf(.026, .016, (rand(-.005, .005), y, h-.004), 'leaf#7ab84a', (0, -35, rand(0, 360)), t=.0006)
                elif q == 2:
                    box(.009, .009, .009, (rand(-.008, .008), y, h-.002), 'gloss#d8362a', (20, 30, 10), b=.002)
                else:
                    rod((-.01, y, h+.003), (.01, y+.006, h+.005), .0016, 'food#f4c83a', seg=5)
    ball(.016, (.1, -.045, .012), 'leaf#7ac040', s=(1, .6, .6), rot=(0, 0, 40))


@asset('food', 'roast-chicken-platter', ML, 'turkey dinner feast')
def _():
    lathe([(0, 0), (.14, 0), (.19, .015), (.21, .03), (.205, .033), (.14, .01), (0, .01)], m='silver', seg=44)
    c = '#c07a30'
    P = [((0, .03, .075), None, (.075, .105, .062), 0, c), ((0, -.05, .08), None, (.062, .07, .052), 0, c)]
    for s in sides():
        P += [((s*.06, .05, .065), (s*.055, .125, .085), .036, .017, c), ((s*.055, .125, .085), (s*.045, .165, .09), .014, .011, c), ((s*.075, -.04, .075), (s*.095, .02, .055), .021, .015, c)]
    sdf(P, .012, 58, 'gloss')
    for s in sides():
        for q in sides():
            ball(.0115, (s*.045+q*.007, .172, .091), 'bone', seg=10, rows=7)
        cyl(.014, .014, (s*.048, .152, .083), 'white', rot=(-80, 0, 0))
    for i in range(18):
        a = i*TAU/18
        x, y = .16*math.cos(a), .16*math.sin(a)
        if i % 3 == 0:
            blob(.018, (x, y, .025), 'food#e0b050', n=.06, sub=2)
        elif i % 3 == 1:
            leaf(.06, .04, (x*.9, y*.9, .016), 'leaf#4f9a3a', (0, -25, math.degrees(a)), t=.001)
        else:
            ball(.013, (x, y, .025), 'gloss#c8302a', seg=12, rows=8)


@asset('food', 'cheese-board-wine', ML+' visual-novel', 'appetiser grapes picnic')
def _():
    extr(rrect(.34, .2, .03, 4), .015, m='walnut', plane='xy', b=.003)
    extr(np.vstack([[(0, 0)], arc(.095, -20, 25, 8)]), .045, (-.15, .03, .015), 'food#f0c040', 'xy', b=.002)
    for x, y, z, r in ((-.075, .034, .05, .008), (-.1, .03, .035, .006), (-.09, .01, .028, .006)):
        ball(r, (x, y-.0, z+.01), 'food#d8a42a', seg=10, rows=7)
    lathe([(0, 0), (.042, 0), (.045, .006), (.045, .022), (.042, .028), (0, .028)], (.03, .045, .015), 'food#f4ecd8', 32)
    for i in range(4):
        box(.05, .035, .004, (-.09+i*.012, -.06, .016+i*.004), 'food#f4d868', (0, 10, 12), b=0)
    for i in range(20):
        a, k = i*2.4, i/20
        ball(.0095, (.11+.028*(1-k)*math.cos(a), -.045+.022*(1-k)*math.sin(a), .024+.03*k), 'gloss#5a2a6a', seg=10, rows=7)
    bottle([(.03, 0), (.036, .006), (.036, .16), (.032, .18), (.014, .215), (.0135, .27), (.016, .275)], 'liquid#5a1020', .6, at_=(.22, .06, 0), glass='gloss#1f3a28', seg=26); lathe([(.0365, .05), (.0365, .13)], (.22, .06, 0), 'paper', 26)
    lathe([(0, 0), (.034, .001), (.004, .008), (.004, .07), (.03, .095), (.038, .125), (.03, .16), (.0285, .16), (.0355, .125), (.028, .098), (0, .078)], (.23, -.05, 0), 'glass', 28); lathe([(0, .08), (.028, .1), (.034, .118), (0, .118)], (.23, -.05, 0), 'liquid#6a1024', 26)


@asset('food', 'bento-box-lunch', ML, 'japanese rice lunch')
def _():
    box(.232, .152, .008, (0, 0, .001), 'gloss#1c1a1c', b=0)
    for s in sides():
        box(.24, .005, .045, (0, s*.0775, 0), 'gloss#a82a24', b=.001); box(.005, .16, .045, (s*.1175, 0, 0), 'gloss#a82a24', b=.001)
    box(.004, .15, .04, (.01, 0, 0), 'gloss#a82a24', b=.001); box(.105, .004, .04, (.064, .005, 0), 'gloss#a82a24', b=.001)
    blob(.062, (-.052, 0, .012), 'food#f6f3ea', (.95, 1.15, .45), n=.05, freq=5); ball(.009, (-.052, 0, .042), 'gloss#c82a3a', seg=14, rows=9)
    for i in range(22):
        ball(.0014, (-.052+rand(-.03, .03), rand(-.045, .045), .0395-abs(rand(0, .003))), 'black', seg=5, rows=3)
    for i in range(4):
        with at(.03+i*.022, -.036, .024, (0, 0, 0)):
            cyl(.0165, .02, (0, 0, -.004), 'leaf#1f3a28', seg=22); cyl(.0148, .021, (0, 0, -.0035), 'food#f6f3ea', seg=22); cyl(.006, .022, (0, 0, -.003), 'gloss#f08030' if i % 2 else 'leaf#7ac04a', seg=14)
        with at(.03+i*.022, .03, .02):
            box(.018, .03, .016, (0, 0, -.006), 'food#f0c84a', b=.004)
    for i in range(3):
        ball(.013, (.032+i*.03, .061, .024), 'leaf#4f8a34' if i != 1 else 'gloss#d8322a', seg=12, rows=8)
    for s in sides():
        rod((-.12, -.1+s*.004, .004), (.12, -.1+s*.003, .004), .003, 'gloss#1c1a1c', .002, 7)


@asset('food', 'pancakes-berry-stack', ML, 'breakfast dessert syrup')
def _():
    z = plate(.13, 'ceramic#dce8ec')
    for i in range(5):
        with at(rand(-.005, .005), rand(-.005, .005), z+i*.0135, (rand(-2, 2), rand(-2, 2), 0)):
            lathe([(0, 0), (.066, .0), (.072, .006), (.066, .0125), (0, .013)], m='food#d8a45a', seg=34, sm=0); cyl(.064, .001, (0, 0, .0125), 'food#a8682a', seg=34)
    t = z+5*.0135
    box(.026, .026, .011, (0, 0, t), 'food#f8e480', (0, 0, 25), b=.003); lathe([(0, .002), (.03, .003), (.045, .001), (.04, -.001)], (0, 0, t), 'liquid#8a4212', 28, flute=(4, .2))
    for a in (10, 100, 215, 300):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        tube([tuple(d*.035+[0, 0, t+.001]), tuple(d*.068+[0, 0, t]), tuple(d*.0755+[0, 0, t-.02]), tuple(d*.0765+[0, 0, t-.045])], [.007, .006, .0045, .006], 'liquid#8a4212', 8)
    for i in range(11):
        a, r = i*2.4, .02+.014*(i % 3)
        ball(.0075, (r*math.cos(a), r*math.sin(a), t+.01), 'gloss#34408a' if i % 2 else 'gloss#c8203a', seg=11, rows=8)
    leaf(.02, .012, (0, 0, t+.016), 'leaf#5fa84a', (0, -25, 40), t=.0005); leaf(.02, .012, (0, 0, t+.016), 'leaf#5fa84a', (0, -25, 170), t=.0005)


# ---- fairground
FR = 'tycoon party-minigames open-world-crime-sandbox'
LC = ('#e8402a', '#f0b82a', '#2f8fd0', '#3fa85a', '#e86aa0', '#8a5ad0')


@asset('buildings', 'ferris-wheel', FR, 'fairground amusement ride')
def _():
    R = 7
    for s in sides():
        for q in sides():
            beam((s*1.5, q*3.6, 0), (s*1.0, 0, 8.6), .28, .28, 'white', (1, 0, 0))
        box(.5, 8, .3, (s*1.5, 0, 0), 'gunmetal')
    with node('wheel', 0, 0, 8.6):
        cyl(.45, 2.4, m='paint#e8402a', axis='x')
        for s in sides():
            torus(R, .1, (s*.75, 0, 0), 'paint#e8402a', axis='x', seg=48, seg2=7); torus(R*.62, .06, (s*.75, 0, 0), 'white', axis='x', seg=40, seg2=6)
            for i in ring(12, 0, 0, 'x'):
                rod((s*.75, 0, .3), (s*.75, 0, R), .06, 'white', seg=6)
                for k in range(3):
                    ball(.09, (s*.85, 0, 2.5+k*1.7), 'glow#ffe08a*1.4', seg=8, rows=5)
        for i in ring(12, 0, 0, 'x'):
            rod((-.75, 0, R), (.75, 0, R), .06, 'gunmetal', seg=7)
    for i in range(12):
        a = TAU*i/12
        with node(f'cabin_{i+1}', 0, -R*math.sin(a), 8.6+R*math.cos(a)):
            c = 'paint'+LC[i % 6]
            box(1.2, 1.3, .55, (0, 0, -1.6), c, b=.1); lathe([(0, .35), (.8, .0), (.78, -.05), (0, .0)][::-1], (0, 0, -.45), c, 8)
            for x in sides():
                rod((x*.5, 0, -1.1), (x*.5, 0, 0), .04, 'white', seg=6)
    box(4.5, 3, .5, (0, -5.6, 0), 'wood#8a6a4a')


@asset('buildings', 'carousel-horses', FR, 'fairground merry go round ride')
def _():
    cyl(3.2, .35, m='paint#a82a3a', seg=40); cyl(3.1, .06, (0, 0, .35), 'pine', seg=40)
    with node('platform', 0, 0, .41):
        lathe([(0, 0), (.6, 0), (.55, .3), (.5, 2.6), (.7, 2.9), (0, 2.9)], m='white', seg=16)
        for i in ring(8, .54):
            box(.03, .25, 1.6, (0, 0, .7), 'gold', b=.01)
        for k in range(16):
            a0, a1 = k*TAU/16, (k+1)*TAU/16
            sheet(lambda u, v: ((3.3-3.3*v)*math.cos(a0+(a1-a0)*u), (3.3-3.3*v)*math.sin(a0+(a1-a0)*u), 2.95+1.3*v**1.25), 2, 6, 'canvas'+('#c8302a' if k % 2 else '#f4ecd8'), .03)
            with at(rot=(0, 0, math.degrees((a0+a1)/2))):
                extr([(-.62, 0), (.62, 0), (.62, -.18), (0, -.42), (-.62, -.18)], .05, (3.26, 0, 2.98), 'paint#e8b83a', 'yz'); ball(.07, (3.32, 0, 2.6), 'glow#ffe08a*1.4', seg=10, rows=7)
        lathe([(0, 0), (.15, 0), (.1, .15), (.2, .3), (0, .55)], (0, 0, 4.2), 'gold', 14)
        for i in range(8):
            a = i*45
            h = .25*(i % 2)
            with at(rot=(0, 0, a)):
                with at(2.3, 0, h):
                    cyl(.03, 2.9-h, (0, 0, .0), 'gold', seg=10)
                    with at(rot=(0, 0, 180)):
                        w = ('#f4f0e6', '#d8a868', '#7a4a30', '#c8ccd0')[i % 4]
                        P = [((0, .3, .95), (0, -.28, .98), .17, .16, w), ((0, -.35, 1.05), (0, -.55, 1.35), .13, .08, w), ((0, -.55, 1.38), (0, -.8, 1.24), .09, .055, w)]
                        for s in sides():
                            P += [((s*.08, -.32, .9), (s*.09, -.55, .68), .06, .045, w), ((s*.09, -.55, .68), (s*.09, -.42, .5), .042, .035, w), ((s*.08, .35, .9), (s*.09, .5, .65), .075, .045, w), ((s*.09, .5, .65), (s*.09, .68, .5), .042, .035, w)]
                        sdf(P, .03, 30, 'gloss')
                        box(.36, .3, .06, (0, 0, 1.12), 'gloss'+LC[i % 6], b=.025); tube([(0, -.5, 1.48), (0, -.38, 1.3), (0, -.24, 1.14)], [.05, .06, .03], 'fur#5a3a2a', 7); tube([(0, .46, 1.0), (0, .66, .92), (0, .7, .6)], [.05, .06, .01], 'fur#5a3a2a', 7)


@asset('buildings', 'circus-tent-big-top', FR, 'fairground show marquee')
def _():
    n = 24
    for k in range(n):
        c = 'canvas#c8302a' if k % 2 else 'canvas#f4ecd8'
        a0, a1 = k*TAU/n, (k+1)*TAU/n
        def f(u, r, z):
            a = a0+(a1-a0)*u
            return r*math.cos(a), r*math.sin(a), z
        sheet(lambda u, v: f(u, 7-6.7*v, 3.4+5.0*v**1.7+.0), 2, 8, c, .05); sheet(lambda u, v: f(u, 6.8, 3.4*(1-v)), 2, 1, c, .05)
        am = (a0+a1)/2
        with at(rot=(0, 0, math.degrees(am))):
            extr([(-.9, 0), (.9, 0), (.55, -.45), (0, -.62), (-.55, -.45)], .06, (7.0, 0, 3.45), 'canvas#e8b83a', 'yz')
        if k % 2:
            rod((7*math.cos(a0), 7*math.sin(a0), 3.5), (8.6*math.cos(a0), 8.6*math.sin(a0), 0), .03, 'rope', seg=5)
    cyl(.12, 9.5, (0, 0, 0), 'white'); ball(.2, (0, 0, 9.6), 'gold'); sheet(lambda u, v: (1.6*u, .12*math.sin(u*7), 8.9+.6*v*(1-u)), 10, 2, 'cloth#2f6fb0', .02)
    with at(0, -7.2, 0):
        for s in sides():
            box(.35, .5, 3.4, (s*1.6, 0, 0), 'paint#2f4f9a'); ball(.24, (s*1.6, 0, 3.6), 'glow#ffe08a*1.3')
        box(3.6, .55, .9, (0, 0, 3.0), 'paint#2f4f9a'); text('CIRCUS', .5, (0, -.3, 3.2), 'gold'); box(2.8, .3, 2.9, (0, .3, 0), 'black')


@asset('buildings', 'roller-coaster-loop', FR, 'fairground amusement ride track')
def _():
    P = [(-9, 0, .8), (-6.5, 0, .8), (-3, .1, .9)]+[(3.2*math.sin(t), .2+1.2*t/TAU, 4.2-3.3*math.cos(t)) for t in np.linspace(.0, TAU, 18)][1:-1]+[(3, 1.4, .9), (6.5, 1.5, .8), (9, 1.5, .8)]
    Q = spline(P, 4)
    T = np.gradient(Q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
    B = np.tile([0, 1., 0], (len(Q), 1)); B -= T*(B*T).sum(1)[:, None]; B /= np.linalg.norm(B, axis=1)[:, None]
    N = np.cross(T, B)
    N *= -1 if N[0][2] > 0 else 1
    for s in sides():
        tube(Q+B*s*.5, .08, 'paint#e8402a', 7, 0)
    tube(Q+N*.45, .16, 'paint#e8402a', 9, 0)
    for i in range(0, len(Q), 2):
        beam(tuple(Q[i]-B[i]*.5), tuple(Q[i]+B[i]*.5), .1, .06, 'gunmetal', tuple(N[i])); rod(tuple(Q[i]), tuple(Q[i]+N[i]*.45), .05, 'gunmetal', seg=5)
    for x in (-8.5, -5.5, 5.5, 8.5):
        cyl(.14, .5, (x, 0 if x < 0 else 1.5, 0), 'white')
    for s in sides():
        beam((s*4.6, 1.0, 0), (s*3.5, .9, 4.4), .25, .25, 'white', (0, 1, 0))
        beam((s*4.6, 1.0, 0), (s*1.3, .8, 7.7), .2, .2, 'white', (0, 1, 0))
    for k in range(3):
        i = 4+k*4
        with node(f'car_{k+1}', *(Q[i])):
            box(1.35, .95, .5, (0, 0, .08), 'gloss'+('#2f8fd0', '#f0b82a', '#f0b82a')[k], b=.12); box(.15, .8, .7, (-.45, 0, .3), 'black', b=.05); rod((.3, -.4, .75), (.3, .4, .75), .03, 'steel')


@asset('buildings', 'bumper-car', FR+' vehicular-combat car-soccer', 'fairground dodgem ride')
def _():
    c = 'gloss#2f6fd0'
    loft([[(1.0*math.cos(a)*(.95 if abs(math.sin(a)) > .7 else 1)*k*.68, 1.0*math.sin(a)*k*.95, z) for a in np.arange(28)*TAU/28] for z, k in ((.12, .9), (.25, 1), (.5, .98), (.62, .85))], c, soft=60)
    tube([(.7*math.cos(a), .97*math.sin(a), .22) for a in np.arange(28)*TAU/28], .09, 'rubber', 10, 0, True)
    box(.85, .75, .1, (0, .12, .6), 'black', b=.03); box(.8, .5, .15, (0, .25, .62), 'leather#e8e0cc', b=.05); box(.8, .16, .5, (0, .5, .6), 'leather#e8e0cc', (-12, 0, 0), b=.06)
    rod((0, -.35, .55), (0, -.15, .85), .025, 'steel'); torus(.15, .018, (0, -.15, .86), 'black', rot=(55, 0, 0), seg=22, seg2=6)
    for s in sides():
        cyl(.09, .06, (s*.33, -.88, .5), 'glow#fff4d0*1.2', axis='y'); extr([(-.8, 0), (-.2, .1), (.6, 0), (-.2, -.06)], .02, (s*.695, 0, .43), 'gloss#f0c030', 'yz')
    extr(star(5, .15, .06), .02, (0, -.62, .61), 'gloss#f0c030', 'xy'); rod((0, .72, .5), (0, .8, 2.6), .025, 'steel'); box(.1, .35, .02, (0, .8, 2.6), 'copper')


@asset('buildings', 'ticket-booth-striped', FR, 'fairground kiosk')
def _():
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            for i in range(6):
                box(.27, .06, 1.05, (-.675+i*.27, -.8, .1), 'paint#c8302a' if i % 2 else 'white', b=.004)
    box(1.7, 1.7, .1, m='walnut'); box(1.8, 1.8, .07, (0, 0, 1.15), 'walnut')
    for x in sides():
        for y in sides():
            box(.09, .09, 1.1, (x*.8, y*.8, 1.2), 'white')
    box(1.5, .02, 1.05, (0, .8, 1.22), 'paint#c8302a'); box(1.75, .1, .4, (0, -.86, 2.2), 'paint#2f4f9a'); text('TICKETS', .22, (0, -.92, 2.29), 'gold')
    for k in range(8):
        a0, a1 = math.radians(k*45), math.radians(k*45+45)
        sheet(lambda u, v: (1.3*(1-v)*math.cos(a0+(a1-a0)*u), 1.3*(1-v)*math.sin(a0+(a1-a0)*u), 2.55+.85*v), 2, 4, 'canvas#c8302a' if k % 2 else 'canvas#f4ecd8', .03)
    ball(.09, (0, 0, 3.45), 'gold'); box(.3, .2, .12, (.4, -.6, 1.22), 'gunmetal')
    for i in range(3):
        box(.1, .05, .002, (-.4+i*.02, -.75, 1.222+i*.002), 'paper#f0c860', (0, 0, i*14), b=0)


@asset('buildings', 'high-striker-hammer', FR, 'fairground strength game bell')
def _():
    box(1.0, 1.2, .2, (0, -.2, 0), 'paint#2f4f9a', b=.03); cyl(.2, .1, (0, -.45, .2), 'rubber'); box(.45, .14, 3.8, (0, .2, .2), 'white'); box(.12, .02, 3.6, (0, .12, .3), 'black')
    for i in range(9):
        box(.13, .012, .28, (-.15, .125, .4+i*.4), 'paint'+LC[i % 6], b=0); box(.13, .012, .28, (.15, .125, .4+i*.4), 'paint'+LC[i % 6], b=0)
    with node('puck', 0, .1, 1.7):
        box(.16, .08, .14, m='gloss#e8402a', b=.02)
    extr(circ(.42, 24), .1, (0, .2, 4.3), 'paint#e8402a'); extr(star(8, .52, .4), .06, (0, .21, 4.3), 'gold'); lathe([(0, .12), (.06, .11), (.1, .02), (.16, -.02), (.15, -.03), (0, .0)], (0, .08, 4.28), 'gold', 24)
    for i in range(12):
        a = i*30
        ball(.035, (.36*math.cos(math.radians(a)), .13, 4.3+.36*math.sin(math.radians(a))), 'glow#fff0a0*1.5', seg=8, rows=6)
    with at(.75, -.5, 0, (0, -12, 0)):
        rod((0, 0, .15), (0, 0, 1.15), .022, 'oak'); cyl(.11, .34, (0, 0, .12), 'walnut', axis='x')
        for s in sides():
            torus(.11, .012, (s*.14, 0, .12), 'iron', axis='x', seg=22, seg2=6)


@asset('buildings', 'popcorn-cart', FR+' cooking-and-time-management', 'fairground food stall snack')
def _():
    r = 'paint#c42a2a'
    box(.9, .6, .7, (0, 0, .45), r, b=.02); box(.92, .02, .08, (0, -.305, 1.0), 'gold')
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.5, .1, .38):
            torus(.36, .022, m='gold', axis='x', seg=36, seg2=7); cyl(.05, .08, m='gold', axis='x')
            for i in ring(10, 0, 0, 'x'):
                rod((0, 0, .04), (0, 0, .35), .008, r, seg=5)
        rod((s*.3, -.22, 0), (s*.3, -.22, .46), .025, 'gold')
        for y in sides():
            box(.035, .035, .75, (s*.42, y*.27, 1.15), 'gold')
        beam((s*.35, .3, 1.0), (s*.35, .8, 1.1), .04, .04, 'walnut')
    rod((-.4, .8, 1.1), (.4, .8, 1.1), .02, 'walnut'); box(.8, .5, .7, (0, 0, 1.16), 'glass'); lathe([(0, 0), (.32, 0), (.26, .16), (.1, .26), (0, .27)], (0, 0, 1.17), 'food#f8ecc0', 26, flute=(7, .04))
    for i in range(80):
        a, k = i*2.4, math.sqrt(i/80)
        blob(.028, (.32*k*math.cos(a), .21*k*math.sin(a), 1.2+.25*(1-k*k)), 'food#fbf4dc' if i % 4 else 'food#f0d070', n=.25, freq=3, sub=1)
    cyl(.1, .1, (0, 0, 1.7), 'steel'); hip(1.0, .7, .35, (0, 0, 1.9), r, .06)
    for i in range(10):
        extr([(-.05, 0), (.05, 0), (0, -.1)], .01, (-.47+i*.105, -.415, 1.9), 'canvas#f4ecd8' if i % 2 else 'canvas#e8b83a')
    text('POPCORN', .13, (0, -.312, .75), 'white')


@asset('buildings', 'shooting-gallery-ducks', FR+' rail-shooter', 'fairground game stall')
def _():
    box(3.2, .5, 1.0, (0, -1.0, 0), 'paint#c8302a'); box(3.4, .7, .06, (0, -1.0, 1.0), 'walnut')
    for i in range(6):
        box(.26, .012, .9, (-1.35+i*.54, -1.256, .05), 'paint#f0c030', b=0)
    for s in sides():
        box(.12, 2.4, 2.9, (s*1.6, 0, 0), 'paint#2f4f9a')
    box(3.2, .08, 2.9, (0, 1.15, 0), 'paint#7ac0e8')
    for k in range(3):
        y, z = .35+k*.27, .85+k*.42
        P = [(-1.54, 0)]+[(x, z+.09*math.sin(x*9+k*2)) for x in np.linspace(-1.54, 1.54, 40)]+[(1.54, 0)]
        extr(P[::-1], .04, (0, y, 0), 'paint'+('#1f5a9a', '#2f7ab8', '#4a9ad0')[k], b=0)
        for i in range(4):
            with node(f'duck_{k*4+i+1}', -1.15+i*.72+.2*(k % 2), y+.045, z+.08):
                d = 'gloss#f0c82a'
                ball(.14, (0, 0, .06), d, s=(1.15, .3, .75), seg=18, rows=10); ball(.075, (-.12, 0, .2), d, s=(1, .5, 1), seg=14, rows=9); lathe([(.03, 0), (0, .07)], (-.18, 0, .19), 'gloss#e8702a', 8, (0, -90, 0)); ball(.012, (-.14, -.04, .22), 'black', seg=6, rows=5); torus(.05, .012, (0, -.045, .06), 'gloss#c8302a', axis='y', seg=18, seg2=5)
    for i in range(12):
        beam((-1.65+i*.3, -1.6, 2.65), (-1.65+i*.3, 1.2, 3.15), .3, .03, 'canvas#c8302a' if i % 2 else 'canvas#f4ecd8')
    for x in (-.8, .5):
        with at(x, -1.0, 1.1, (0, 0, 90)):
            gun(rec=(.16, .05, .034), barrel=(.3, .01), stock='wood', mag=None, guard=.12, fm='walnut', gripped=False)


@asset('buildings', 'balloon-stall-cart', FR+' virtual-pet', 'fairground vendor balloons')
def _():
    box(.8, .5, .5, (0, 0, .35), 'paint#3fa8b0', b=.03); box(.9, .6, .05, (0, 0, .85), 'walnut')
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.46, 0, .28):
            cartwheel(.28, .04, m='white', spokes=8, tyre='gunmetal')
        beam((s*.3, .25, .8), (s*.3, .75, .95), .035, .035, 'walnut')
    rod((-.32, .75, .95), (.32, .75, .95), .016, 'walnut'); rod((0, 0, .9), (0, 0, 1.3), .02, 'steel')
    for i in range(16):
        a, k = i*2.4, math.sqrt((i+.5)/16)
        x, y, z = .55*k*math.cos(a), .55*k*math.sin(a), 2.6-.5*k*k+.12*(i % 2)
        with at(x, y, z, (-18*y, 18*x, 0)):
            lathe([(0, -.2), (.03, -.18), (.13, -.03), (.145, .06), (.1, .16), (0, .195)], m='gloss'+LC[i % 6], seg=20, sm=3); lathe([(0, .0), (.018, 0), (.004, .02)], (0, 0, -.215), 'gloss'+LC[i % 6], 8)
        tube([(x, y, z-.2), (x*.4, y*.4, 1.75), (0, 0, 1.28)], .003, 'white', 4, 3)


# ---- medieval town
MD = 'open-world-rpg city-builder colony-sim base-building-rts'


@asset('buildings', 'blacksmith-forge', MD, 'medieval smithy workshop')
def _():
    box(6, 5, .2, m='stone'); box(2.8, 4.4, 2.6, (-1.4, .2, .2), 'stone#8f8a7e', b=.03); gable(6.0, 4.8, 1.9, (0, .1, 2.9), 'tile#5a4a42', None, .3, .12); extr([(-2.4, 0), (2.4, 0), (0, 1.85)], 2.8, (-1.4, .1, 2.8), 'wood#7a5230', 'yz')
    for y in (-2.0, 2.2):
        box(.2, .2, 2.7, (2.7, y, .2), 'walnut'); beam((2.7, y*.98, 2.2), (2.1, y*.98, 2.85), .1, .12, 'walnut', (0, 1, 0))
    beam((-2.9, -2.0, 2.85), (2.9, -2.0, 2.85), .16, .18, 'walnut'); beam((-2.9, 2.25, 2.85), (2.9, 2.25, 2.85), .16, .18, 'walnut')
    box(1.4, 1.2, .9, (.9, 1.4, .2), 'brick'); box(1.0, .8, .06, (.9, 1.35, 1.08), 'glow#ff6a1a*1.4')
    loft([[(x*w, y*d, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, d in ((1.9, .8, .65), (2.6, .35, .35), (5.6, .3, .3))], 'brick', (.9, 1.5, 0), soft=5)
    for x in sides():
        box(.18, .3, 1.0, (.9+x*.6, 1.8, 1.0), 'brick')
    cyl(.28, .5, (1.6, -.3, .2), 'bark'); extr([(-.35, .28), (-.1, .22), (-.12, .12), (-.2, 0), (.2, 0), (.12, .12), (.1, .2), (.24, .22), (.24, .3), (-.35, .3)], .16, (1.6, -.3, .7), 'iron')
    lathe([(0, 0), (.3, 0), (.34, .5), (.3, .5), (.27, .05), (0, .05)], (2.2, .8, .2), 'oak', 18); cyl(.29, .02, (2.2, .8, .58), 'liquid', seg=18)
    door(1.0, 2.0, (-1.6, -2.0, .2)); window(.7, .7, (-2.4, -2.0, 1.2), lit='glow#ffb050*.7', frame='walnut')
    beam((-.4, -2.05, 2.5), (-.4, -2.8, 2.5), .06, .06, 'blackiron'); extr([(-.25, 0), (.0, -.06), (.28, 0), (.28, .1), (-.25, .1)], .05, (-.4, -2.6, 2.05), 'blackiron', 'yz')
    for s in sides():
        rod((-.4, -2.6+s*.15, 2.14), (-.4, -2.6+s*.15, 2.5), .008, 'blackiron', seg=5)


@asset('buildings', 'tavern-timbered-inn', MD+' dungeon-crawler', 'medieval pub inn')
def _():
    box(8.4, 6.4, .4, m='stone'); box(8, 6, 2.6, (0, 0, .4), 'stone#a39a88', b=.03)
    with at(0, 0, 0):
        timber(8.5, 6.5, 2.5, 3.0, nx=5, ny=4)
    gable(8.5, 6.5, 3.2, (0, 0, 5.5), 'tile#7a4634', 'plaster', .5, .14); door(1.3, 2.2, (0, -3.0, .4), panels=3)
    for x in (-2.8, -1.6, 1.6, 2.8):
        window(.8, 1.0, (x, -3.0, 1.3), frame='walnut', lit='glow#ffb050*.7')
    for x in (-3.4, -1.7, 0, 1.7, 3.4):
        window(.7, 1.0, (x, -3.31, 3.8), frame='walnut', lit='glow#ffb050*.7', t=.066)
    box(1.1, 1.1, 5.5, (3.0, 1.5, 4.0), 'stone#8f8a7e', b=.03); cyl(.2, .4, (3.0, 1.5, 9.5), 'terracotta')
    beam((-1.1, -3.05, 3.1), (-1.1, -4.1, 3.1), .08, .08, 'blackiron')
    with at(-1.1, -3.75, 2.2):
        box(.08, .75, .75, m='walnut', b=.03)
        for s in sides():
            cyl(.17, .02, (s*.05, -.05, .35), 'gold', axis='x', seg=20); box(.02, .28, .36, (s*.05, -.03, .18), 'gold', b=.01)
            rod((0, s*.3, .72), (0, s*.3, .9), .01, 'blackiron')
    for x in (-3.4, 3.2):
        with at(x, -3.7, 0):
            lathe([(0, 0), (.24, 0), (.31, .35), (.24, .7), (0, .7)], m='oak', seg=18, sm=2); torus(.29, .015, (0, 0, .18), 'iron', seg=22, seg2=5); torus(.29, .015, (0, 0, .52), 'iron', seg=22, seg2=5)
    box(1.5, .4, .06, (1.9, -3.8, .5), 'oak'); box(.1, .35, .5, (1.3, -3.8, 0), 'oak'); box(.1, .35, .5, (2.5, -3.8, 0), 'oak')


@asset('buildings', 'chapel-stone-small', MD+' walking-sim', 'medieval church')
def _():
    w = 'stone#b5ad9c'
    box(5.4, 9.4, .3, m='stone'); box(5, 9, 3.6, (0, 0, .3), w, b=.03)
    gable(9, 5, 3.0, (0, 0, 3.9), 'slate', w, .25, .14, (0, 0, 90))
    for s in sides():
        for i in range(4):
            y = -3.2+i*2.1
            box(.5, .5, 3.2, (s*2.6, y-1.02, .3), 'stone#a0988a', taper=(.6, 1), b=.03)
            with at(s*2.5, y, 1.4, (0, 0, s*90)):
                extr(np.vstack([[(-.35, 0), (.35, 0)], arc(.35, 0, 180, 10, 0, 1.1)]), .16, m='stone#c8c0b0'); extr(np.vstack([[(-.27, .08), (.27, .08)], arc(.27, 0, 180, 10, 0, 1.1)]), .2, m='glow#7a9ae0*.5')
    box(2.4, 2.4, 6.6, (0, -4.8, .3), w, b=.03); loft([[(x*k, y*k, z) for x, y in circ(1.4, 8, start=22.5)] for z, k in ((6.9, .82), (10.6, .02))], 'slate', (0, -4.8, 0), soft=5)
    with at(0, -4.8, 0):
        merlons(2.6, 2.6, 6.88, 5, .3, w)
    box(.09, .09, 1.0, (0, -4.8, 10.5), 'gold'); box(.55, .09, .09, (0, -4.8, 11.1), 'gold')
    with at(0, -6.0, .3):
        extr(np.vstack([[(-.75, 0), (.75, 0)], arc(.75, 0, 180, 14, 0, 1.6)]), .2, m='stone#c8c0b0'); extr(np.vstack([[(-.55, .02), (.55, .02)], arc(.55, 0, 180, 14, 0, 1.6)]), .26, m='walnut'); torus(.6, .1, (0, 0, 3.6), 'stone#c8c0b0', axis='y'); cyl(.55, .1, (0, 0, 3.6), 'glow#e07ab0*.5', axis='y', seg=24)
    for f in range(4):
        with at(0, -4.8, 5.0, (0, 0, 90*f)):
            extr(np.vstack([[(-.35, 0), (.35, 0)], arc(.35, 0, 180, 10, 0, .9)]), .1, (0, -1.2, 0), 'black')


@asset('buildings', 'market-hall-wooden', MD, 'medieval trade covered market')
def _():
    box(8, 5, .25, m='stone#a39a88')
    for i in range(4):
        for s in sides():
            x = -3.6+i*2.4
            box(.28, .28, 2.9, (x, s*2.1, .25), 'walnut'); box(.45, .45, .2, (x, s*2.1, .25), 'stone')
            for q in sides():
                if abs(x+q*.7) < 3.7:
                    beam((x, s*2.1, 2.4), (x+q*.75, s*2.1, 3.1), .12, .14, 'walnut', (0, 1, 0))
    for s in sides():
        beam((-3.9, s*2.1, 3.2), (3.9, s*2.1, 3.2), .24, .26, 'walnut'); beam((s*3.6, -2.2, 3.2), (s*3.6, 2.2, 3.2), .22, .24, 'walnut')
    gable(8, 4.8, 2.1, (0, 0, 3.3), 'tile#8a5238', 'oak', .45, .13); box(.9, .9, 1.0, (0, 0, 5.2), 'oak'); hip(.9, .9, .9, (0, 0, 6.2), 'tile#8a5238', .15)
    for x, y, c in ((-2.4, 0, '#c8302a'), (0, .3, '#e8a02a'), (2.4, 0, '#5a9a3a')):
        planks(1.6, .9, .06, 4, (x, y, 1.0), 'pine')
        for a in sides():
            box(.1, .8, .76, (x+a*.65, y, .25), 'pine')
        for i in range(12):
            ball(.11, (x-.55+(i % 6)*.22, y-.2+(i//6)*.3, 1.16), 'gloss'+c, seg=10, rows=7)


@asset('buildings', 'gatehouse-town', MD+' tower-defense', 'medieval castle gate wall')
def _():
    w = 'stone#9d978a'
    for s in sides():
        cyl(1.5, 7.2, (s*3.0, 0, 0), w, seg=18, b=.05); cyl(1.7, .4, (s*3.0, 0, 7.2), 'stone#7f7a70', seg=18)
        with at(s*3.0, 0, 0):
            for i in ring(9, 1.5):
                box(.35, .55, .55, (0, 0, 7.6), w, b=.03)
            lathe([(1.45, 0), (0, 2.6)], (0, 0, 7.7), 'tile#4a5a70', 18); rod((0, 0, 10.2), (0, 0, 11.4), .04, 'walnut'); sheet(lambda u, v: (.9*u, .06*math.sin(u*7), 10.85+.45*v), 8, 2, 'cloth#b8302a', .015)
            for z in (2.4, 4.8):
                box(.18, .3, .9, (0, -1.45, z), 'black')
    carve(lambda: box(4, 2.4, 6.0, m=w, b=.04), lambda: extr(np.vstack([[(-1.2, -.5), (1.2, -.5)], arc(1.2, 0, 180, 16, 0, 2.3)]), 4, m='stone#7f7a70'))
    for i in range(11):
        a = 180*(i+.5)/11
        with at(0, -1.22, 2.3, (0, 90-a, 0)):
            box(.36, .16, .42, (0, 0, 1.18), 'stone#b8b0a0', b=.02)
    with node('portcullis', 0, -.6, 1.3):
        for i in range(8):
            box(.08, .08, 2.6, (-1.05+i*.3, 0, 0), 'blackiron')
        for i in range(6):
            box(2.3, .1, .07, (0, 0, .15+i*.42), 'blackiron')
    for i in range(5):
        for s in sides():
            box(.45, .35, .5, (-1.6+i*.8, s*1.05, 6.0), w, b=.03)
    extr(np.vstack([[(-.45, 1.0), (-.45, .4)], [(0, 0)], [(.45, .4), (.45, 1.0)]]), .08, (0, -1.24, 4.1), 'paint#b8302a'); extr(star(4, .28, .09), .1, (0, -1.25, 4.65), 'gold')


@asset('buildings', 'thatched-hut-round', MD+' survival-crafting', 'village primitive house')
def _():
    lathe([(0, 0), (2.0, 0), (2.05, .3), (0, .3)], m='stone', seg=22); cyl(1.85, 2.0, (0, 0, .3), 'plaster#c8a880', seg=26)
    for i in ring(13, 1.87, 14):
        rod((0, 0, .3), (0, 0, 2.3), .06, 'bark', seg=7)
    for k, (r, z, r2, h) in enumerate(((2.7, 1.9, 1.7, 1.15), (1.95, 2.75, .95, 1.1), (1.15, 3.6, 0, 1.2))):
        lathe([(r*.86, -.12), (r, 0), (r*.985, .1), (r2, h), (0, h)], (0, 0, z), 'straw#b8954f', 32, flute=(32, .015))
    tube([(0, 0, 4.7), (0, 0, 5.0), (.05, 0, 5.2)], [.2, .1, .02], 'straw#8a6a34', 9); torus(.2, .04, (0, 0, 4.72), 'rope')
    box(.95, .3, 1.75, (0, -1.8, .3), 'walnut'); sheet(lambda u, v: ((u-.5)*.85, -1.97+.03*math.sin(u*16), .32+1.6*v), 20, 2, 'cloth#a85a34', .02)
    for s in sides():
        lathe([(0, 0), (.16, 0), (.24, .2), (.15, .42), (.17, .48), (0, .46)], (s*1.3, -2.1, 0), 'terracotta', 18, sm=2)


@asset('buildings', 'watermill-stone', MD+' farming-sim factory-automation', 'medieval mill river')
def _():
    box(5.4, 4.4, .5, m='stone'); box(5, 4, 2.8, (0, 0, .5), 'stone#a39a88', b=.03)
    timber(5.2, 4.2, 2.0, 3.3, nx=4, ny=3)
    gable(5.2, 4.2, 2.4, (0, 0, 5.3), 'tile#6a4a3a', 'plaster', .4, .13); door(1.0, 2.0, (-1.2, -2.0, .5)); window(.8, .9, (.9, -2.0, 1.5), frame='walnut', lit='glow#ffb050*.5'); window(.8, .9, (0, -2.12, 3.9), frame='walnut')
    with node('water_wheel', 3.2, 0, 1.7):
        for s in sides():
            pipe(1.9, 1.65, .08, (s*.38, 0, 0), 'walnut', 32, axis='x')
            for i in ring(8, 0, 0, 'x'):
                box(.08, .12, 1.7, (s*.38, 0, 0), 'walnut')
        for i in ring(16, 0, 0, 'x'):
            box(.78, .05, .45, (0, 0, 1.5), 'oak', (24, 0, 0))
        cyl(.16, 1.6, m='walnut', axis='x')
    box(1.6, 8.0, .12, (3.3, 0, -.05), 'soil'); sheet(lambda u, v: (2.7+1.2*u, -4+8*v, .16+.02*math.sin(v*20+u*5)), 6, 24, 'liquid#5fa8c0', .04)
    for i in range(16):
        s = -1 if i % 2 else 1
        rock(rand(.3, .5), rand(.3, .5), rand(.25, .4), (3.3+s*.8, -3.8+i*.5, 0), 'stone', sub=2) if not (s < 0 and abs(-3.8+i*.5) < 2.3) else None


@asset('buildings', 'siege-workshop-yard', MD+' grand-strategy', 'medieval military workshop')
def _():
    box(7, 5, .12, m='soil'); box(3.4, 3.0, 2.4, (-1.6, .8, .1), 'wood#7a5230'); gable(3.4, 3.0, 1.4, (-1.6, .8, 2.5), 'straw#a88a4a', 'wood#7a5230', .35, .16); door(1.2, 1.9, (-1.6, -.7, .1), panels=1)
    with at(1.9, 0, .12):
        for s in sides():
            beam((s*.55, -1.5, .3), (s*.55, 1.5, .3), .14, .18, 'oak'); beam((s*.55, .4, .3), (s*.35, -.1, 1.7), .12, .12, 'oak', (0, 1, 0)); beam((s*.55, -.7, .3), (s*.35, -.1, 1.7), .12, .12, 'oak', (0, 1, 0))
            for y in (-1.1, 1.1):
                with at(s*.75, y, .3):
                    cartwheel(.3, .07)
        for y in (-1.4, 0, 1.4):
            box(1.1, .14, .14, (0, y, .24), 'oak')
        rod((-.4, -.1, 1.7), (.4, -.1, 1.7), .06, 'iron')
        with node('arm', 1.9, -.1, 1.82, (-28, 0, 0)):
            beam((0, -.7, 0), (0, 1.9, 0), .12, .14, 'walnut'); box(.5, .5, .5, (0, -.85, -.6), 'stone'); ball(.16, (0, 1.95, .12), 'stone')
    for i in range(6):
        with at(-3.0+i*.05, -1.8, .22+.2*(i//3), (0, 0, 0)):
            cyl(.1, 2.2, (.4+.0, -.3+(i % 3)*.21, 0), 'bark', axis='x', seg=10)
    for i in range(7):
        ball(.17, (.3+(i % 3)*.3+.15*(i//3 % 2), 1.6+.28*((i//3) % 2), .27+(.26 if i > 5 else 0)), 'stone', seg=12, rows=8)


@asset('buildings', 'granary-raised', MD+' farming-sim', 'medieval food storage barn')
def _():
    for x in (-1.5, 0, 1.5):
        for y in (-1.2, 1.2):
            lathe([(0, 0), (.28, 0), (.2, .75), (.38, .8), (.36, .95), (0, .95)], (x, y, 0), 'stone', 12)
    box(4.2, 3.4, .2, (0, 0, .95), 'walnut')
    for f in range(4):
        with at(0, 0, 1.15, (0, 0, f*90)):
            w, d = (3.9, 3.1) if f % 2 == 0 else (3.1, 3.9)
            for i in range(9):
                box(w, .1, .235, (0, -d/2, i*.245), 'wood#8a6238', grain='x')
    box(3.8, 3.0, 2.2, (0, 0, 1.15), 'wood#5a3c22')
    for x in sides():
        for y in sides():
            box(.2, .2, 2.25, (x*1.95, y*1.55, 1.15), 'walnut')
    gable(3.9, 3.1, 1.9, (0, 0, 3.35), 'straw#b8954f', 'wood#8a6238', .5, .22); box(1.1, .14, 1.6, (0, -1.6, 1.2), 'walnut')
    for z in (1.5, 2.4):
        box(1.0, .06, .08, (0, -1.68, z), 'iron')
    for s in sides():
        beam((s*.28, -2.6, 0), (s*.28, -1.75, 1.15), .07, .07, 'oak')
    for i in range(5):
        beam((-.3, -2.5+i*.17, .15+i*.22), (.3, -2.5+i*.17, .15+i*.22), .06, .05, 'oak')
    lathe([(0, 0), (.25, 0), (.3, .1), (.26, .5), (.1, .62), (.14, .72), (0, .72)], (1.5, -2.1, 0), 'canvas#b89a62', 20, sm=2)


@asset('buildings', 'well-roofed-stone', MD+' life-sim', 'village water well')
def _():
    for k in range(4):
        for i in ring(12, .78, 15*(k % 2)):
            box(.26, .4, .21, (0, 0, k*.215), 'stone'+pick('#8d8a83', '#9a958a', '#7f7c75'), b=.025)
    cyl(.68, .02, (0, 0, .35), 'liquid#2f5a7a', seg=24); pipe(.95, .63, .1, (0, 0, .86), 'stone#a39e92')
    for s in sides():
        box(.12, .12, 1.6, (s*.85, 0, .9), 'walnut')
    with node('winch', 0, 0, 1.75):
        cyl(.09, 1.6, m='oak', axis='x'); tube([(.87, 0, 0), (1.0, 0, 0), (1.0, 0, .25), (1.18, 0, .25)], .02, 'blackiron', 7, 0)
        for i in range(8):
            torus(.1, .014, (-.12+i*.03, 0, 0), 'rope', axis='x', seg=16, seg2=5)
    rod((0, -.09, 1.75), (0, -.09, 1.3), .012, 'rope'); lathe([(0, 0), (.13, 0), (.17, .26), (.15, .26), (.12, .03), (0, .03)], (0, -.09, 1.0), 'oak', 16); tube([(-.16, -.09, 1.25), (0, -.09, 1.36), (.16, -.09, 1.25)], .008, 'iron', 6)
    gable(1.9, 1.6, .7, (0, 0, 2.45), 'tile#7a4634', 'walnut', .15, .08)
