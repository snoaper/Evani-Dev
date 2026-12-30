"""Batch 10: wasteland and household and shop."""
from parts10 import *  # noqa: F401,F403


# ---- wasteland
PA = 'extraction-shooter survival-crafting open-world-rpg'


@asset('buildings', 'scrap-barricade-gate', PA+' tower-defense', 'post apocalypse wall junk')
def _():
    for s in sides():
        for i in range(4):
            box(.62, .05, rand(2.0, 2.7), (s*(.95+i*.58), rand(-.05, .05), 0), pick('rust', 'metal#6a7a7a', 'rust', 'paint#5a7a8a'), (rand(-3, 3), rand(-4, 4), 0), b=.01)
        rod((s*.72, .1, 0), (s*.72, .1, 3.0), .08, 'rust'); rod((s*2.9, .15, 0), (s*2.9, .15, 2.6), .06, 'rust'); beam((s*1.0, .1, .9), (s*3.0, .1, 1.1), .08, .14, 'driftwood'); beam((s*1.0, .12, 1.9), (s*3.0, .1, 1.6), .08, .14, 'driftwood'); beam((s*1.8, .1, 1.5), (s*1.9, 1.2, 0), .1, .1, 'driftwood', (1, 0, 0))
        [torus(.3, .11, (s*(1.4+k*.62), -.34, .12+.0*k), 'tyre', seg=26, seg2=9) for k in range(2)]; torus(.3, .11, (s*1.65, -.36, .34), 'tyre', seg=26, seg2=9); [rod((s*(1.0+i*.45), 0, 2.2), (s*(1.05+i*.45), -.35, 2.75), .02, 'steel', .003) for i in range(5)]
        pts = [(s*(.7+2.3*t), .0+.12*math.cos(t*60), 2.7+.12*math.sin(t*60)) for t in np.linspace(0, 1, 100)]; tube(pts, .007, 'rust', 4, 0)
    with node('gate', -.62, 0, .1, (0, 0, -24)):
        [box(.06, .05, 2.1, (x, 0, 0), 'rust') for x in (.03, 1.2)]; [box(1.2, .05, .06, (.62, 0, z), 'rust') for z in (0, 1.0, 2.04)]; [rod((.06+i*.19, 0, .05), (.06+i*.19, 0, 2.05), .014, 'rust') for i in range(7)]; box(.9, .03, .7, (.62, -.04, 1.15), 'paint#c8a020', (0, 4, 0), b=.005); text('KEEP OUT', .13, (.62, -.062, 1.42), 'black', rot=(0, 4, 0), t=.01)
    box(1.7, .1, .25, (0, .05, 2.85), 'driftwood', (0, 2, 0)); ball(.13, (0, -.05, 3.2), 'bone', s=(.85, 1, 1), seg=18, rows=12); [ball(.036, (s*.045, -.155, 3.2), 'black', seg=10, rows=7) for s in sides()]


@asset('tools', 'gas-mask-respirator', PA+' military-fps', 'post apocalypse filter wearable')
def _():
    k = 'rubber#3a3e38'
    V = sdf([((0, .02, .2), None, (.1, .11, .13), 0, '#ffffff'), ((0, -.08, .13), (0, -.12, .115), .05, .042, '#ffffff'), ((0, -.02, .1), None, (.065, .07, .06), 0, '#ffffff')], .02, 64, k)
    for s in sides():
        y = front(V, s*.045, .215)
        with at(s*.045, y+.006, .215, (0, 0, s*18)):
            cyl(.038, .02, m='gunmetal', axis='y', c=True, seg=28); cyl(.031, .023, (0, -.001, 0), 'gem#c8a040', axis='y', c=True, seg=26)
        with at(s*.055, -.1, .1, (0, 0, s*42)):
            cyl(.036, .05, (0, -.03, 0), 'metal#5a6a4a', axis='y', c=True, seg=28); [torus(.036, .003, (0, -.015-.013*i, 0), 'black', axis='y', seg=26, seg2=5) for i in range(3)]; [cyl(.004, .003, (.02*math.cos(a), -.0555, .02*math.sin(a)), 'black', axis='y', c=True, seg=7) for a in np.arange(8)*TAU/8]
        [tube([(s*.09, .0, z), (s*.108, .06, z+.005), (s*.07, .125, z+.01), (0, .138, z+.01)], .006, 'black', 7, flat=2.2) for z in (.17, .25)]; box(.012, .02, .02, (s*.103, .015, .24), 'chrome', b=.003)
    cyl(.026, .02, (0, -.165, .115), 'gunmetal', axis='y', c=True, seg=22); [rod((x, -.177, .102), (x, -.177, .128), .002, 'black') for x in (-.012, -.004, .004, .012)]


@asset('vehicles', 'scrap-buggy-armoured', PA+' vehicular-combat rally-and-off-road', 'post apocalypse car spikes')
def _():
    r = 'rust'
    [(wheel(.48 if y > 0 else .42, .34, (s*.98, y, .48 if y > 0 else .42), rim='rust', spokes=6, side=s)) for s in sides() for y in (-1.45, 1.25)]
    box(1.3, 3.2, .16, (0, -.05, .5), 'gunmetal', b=.02); hull([(s*a, y, z) for s in sides() for a, y, z in ((.62, -2.0, .55), (.62, -1.0, .55), (.5, -1.95, .85), (.62, -.85, 1.05), (.66, .5, 1.0), (.66, .5, .55))], 'paint#8a4a2a', .02); box(1.0, .8, .5, (0, 1.2, .66), 'gunmetal', b=.03); [box(.12, .7, .14, (s*.3, 1.2, 1.16), 'steel', b=.02) for s in sides()]; [cyl(.05, .3, (s*(.3), 1.0+i*.2, 1.25), 'chrome', rot=(0, s*35, 0)) for s in sides() for i in range(3)]
    for s in sides():
        tube([(s*.62, -.75, 1.0), (s*.55, -.35, 1.75), (s*.55, .45, 1.78), (s*.62, .75, 1.0)], .035, r, 9, 0); beam((s*.68, -.8, .62), (s*.68, .6, .62), .04, .5, pick('metal#5a6a6a', r), (0, 0, 1)); [rod((s*.68, -.6+i*.35, .85), (s*.95, -.65+i*.35, .95), .03, 'steel', .003) for i in range(4)]; tube([(s*.4, 1.6, .75), (s*.55, 1.9, .8), (s*.55, 2.1, 1.3)], .05, 'chrome', 9); cyl(.11, .1, (s*.4, -2.03, .72), 'black', axis='y', c=True, seg=20); cyl(.095, .02, (s*.4, -2.085, .72), 'glow#fff0c0*1.5', axis='y', c=True, seg=20)
    [rod((-.55, y, z), (.55, y, z), .035, r) for y, z in ((-.35, 1.75), (.45, 1.78))]; [rod((x, -.35, 1.76), (x, .45, 1.79), .012, r) for x in np.arange(-.45, .5, .15)]; [rod((x, -.72, 1.05), (x*.9, -.36, 1.74), .01, r) for x in np.arange(-.45, .5, .15)]; box(1.7, .12, .2, (0, -2.12, .45), r, b=.02); [rod((-.75+i*.25, -2.15, .55), (-.75+i*.25, -2.55, .6), .045, 'steel', .003) for i in range(7)]; box(.45, .45, .12, (0, .15, .85), 'leather#3a2a20', b=.04); box(.45, .12, .6, (0, .42, .9), 'leather#3a2a20', (-10, 0, 0), b=.04)
    rod((.45, .45, 1.8), (.45, .55, 2.9), .01, 'steel'); extr([(0, 0), (.5, .04), (.38, .14), (.5, .26), (0, .3)], .012, (.45, .54, 2.55), 'cloth#a82a20', b=0); rod((0, .1, 1.8), (0, .1, 1.95), .04, 'gunmetal'); [rod((s*.05, .3, 2.02), (s*.05, -.7, 2.02), .025, 'gunmetal') for s in sides()]; box(.2, .35, .16, (0, .15, 1.94), 'gunmetal', b=.02)


@asset('city', 'burning-barrel-fire', PA+' open-world-crime-sandbox', 'street oil drum flame warmth')
def _():
    lathe([(0, .02), (.28, .02), (.29, 0), (.29, .28), (.3, .29), (.29, .3), (.29, .57), (.3, .58), (.29, .59), (.29, .88), (.275, .88), (.275, .6), (0, .58)], m='rust', seg=38); torus(.285, .014, (0, 0, .88), 'rust', seg=38, seg2=7); [box(.05, .02, .1, (.288*math.sin(a), -.288*math.cos(a), .14+.0*a), 'glow#ff7a20*1.5', (0, 0, math.degrees(a)), b=.004) for a in np.arange(8)*TAU/8]; cyl(.27, .1, (0, 0, .6), 'black', seg=26)
    [rod((.18*math.cos(a), .18*math.sin(a), .65), (-.12*math.cos(a+.6), -.12*math.sin(a+.6), 1.05), .03, 'bark#3a2a20') for a in np.arange(5)*TAU/5]; flame(.75, .17, (0, 0, .68)); [flame(.45, .1, (.13*math.cos(a), .13*math.sin(a), .68), n=3) for a in (.4, 2.5, 4.6)]; [ball(.008, (rand(-.2, .2), rand(-.2, .2), rand(1.2, 1.7)), 'glow#ffa030*2', seg=6, rows=4) for _ in range(10)]; box(.3, .4, .15, (.55, .1, 0), 'brick#8a5a48', (0, 0, 20)); [rod((.45, -.3+i*.08, .04), (.85, -.35+i*.08, .04), .035, 'driftwood') for i in range(3)]


@asset('buildings', 'ruined-building-corner', PA+' tactical-fps', 'post apocalypse rubble destroyed')
def _():
    c, b = 'concrete#a8a49a', 'brick#8a5a4a'
    box(4.4, 4.4, .12, m='concrete#8a8880')
    prof = [(-2, 0), (2, 0), (2, 5.6), (1.5, 5.2), (1.1, 4.5), (.5, 4.3), (.2, 3.4), (-.5, 3.2), (-.9, 2.3), (-1.5, 2.1), (-2, 1.2)]
    wins = [rrect(.8, 1.2, .01, 1, x=1.2, y=1.5), rrect(.8, 1.1, .01, 1, x=1.2, y=3.6), rrect(.8, 1.2, .01, 1, x=-.4, y=1.5)]
    w2 = [np.array(w)*[-1, 1] for w in wins]
    extr(np.array(prof), .28, (0, 1.9, .1), b, b=0, holes=[np.array(w) for w in wins]); extr(np.array(prof)*[-1, 1], .28, (1.9, 0, .1), b, 'yz', b=0, holes=[w[::-1] for w in w2])
    [box(1.0, .4, .1, (x, 1.87, z-.01), c) for x, z in ((1.2, .9), (1.2, 2.95), (-.4, .9))]; [box(.4, 1.0, .1, (1.87, -x, z-.01), c) for x, z in ((1.2, .9), (1.2, 2.95), (-.4, .9))]
    extr([(1.78, 1.78), (-.3, 1.78), (.1, 1.3), (.0, .8), (.6, .5), (.5, .0), (1.0, -.3), (1.78, -.9)][::-1], .18, (0, 0, 2.75), c, 'xy', b=0); [rod((x, y, 2.83), (x-.35*q, y-.3*(1-q), 2.7), .012, 'rust') for x, y, q in ((.1, 1.4, 1), (.05, .9, 1), (.6, .45, .5), (.55, .1, 1), (1.0, -.25, .3), (1.4, -.6, 0))]
    for i in range(34):
        q = rand(0, 1); rock(rand(.2, .7)*(1.2-q), rand(.2, .6)*(1.2-q), rand(.15, .4)*(1.2-q), (1.5-2.9*q+rand(-.3, .3), 1.4-2.7*rand(0, 1)*q-rand(0, .3), .1), pick('concrete#a8a49a', 'brick#8a5a4a', 'concrete#8a8880'), sub=1)
    beam((-1.2, -.6, .2), (1.2, 1.0, 1.5), .16, .16, 'driftwood'); [tuft(9, .35, .02, .1, at_=(x, y, .1)) for x, y in ((-1.8, 1.6), (-1.7, -1.5), (1.5, -1.8), (-.6, -1.7))]


@asset('scifi', 'radiation-barrels-leaking', PA+' survival-horror', 'toxic waste hazard')
def _():
    def drum(p, r, c='paint#d8a820'):
        with at(*p, r):
            lathe([(0, .02), (.27, .02), (.285, 0), (.285, .28), (.295, .29), (.285, .3), (.285, .57), (.295, .58), (.285, .59), (.285, .86), (.27, .84), (0, .84)], m=c, seg=36); cyl(.04, .02, (.15, 0, .84), 'steel', seg=14)
            with at(0, -.288, .435):
                cyl(.11, .008, m='black', axis='y', c=True, seg=28); cyl(.02, .012, (0, -.001, 0), 'gloss#f0c820', axis='y', c=True, seg=14); [extr([(.03*math.cos(t), .03*math.sin(t)) for t in np.linspace(a+.52, a-.52, 5)]+[(.095*math.cos(t), .095*math.sin(t)) for t in np.linspace(a-.52, a+.52, 7)], .012, (0, -.001, 0), 'gloss#f0c820', b=0) for a in (1.57, 3.665, 5.76)]
    drum((-.32, .1, 0), (0, 0, -8)); drum((.32, .18, 0), (0, 0, 14)); drum((.05, -.45, .285), (0, 90, -28), 'paint#c89018')
    G = 'glow#8aff2a*.9'
    o = spline([(.42, -.95), (.75, -.85), (.85, -.5), (.65, -.35), (.55, -.6), (.35, -.55), (.05, -.8), (.15, -1.05)], 5, True); extr(np.array(o), .012, (0, 0, .006), G, 'xy', b=.004); [ball(rand(.02, .05), (rand(.35, .7), rand(-.9, -.6), .015), G, s=(1, 1, .7), seg=12, rows=7) for _ in range(7)]
    tube([(-.32, -.19, .86), (-.33, -.2, .7), (-.31, -.205, .55), (-.32, -.2, .3)], [.025, .018, .022, .01], G, 7, flat=.6)


@asset('tools', 'water-purifier-makeshift', PA, 'post apocalypse filter still')
def _():
    planks(1.3, .6, .04, 4, (0, 0, .7), 'driftwood'); [rod((s*.55, q*.22, 0), (s*.55, q*.22, .7), .035, 'rust') for s in sides() for q in sides()]; planks(1.1, .45, .03, 3, (0, 0, .22), 'driftwood')
    with at(-.38, 0, .74):
        lathe([(0, 0), (.15, 0), (.15, .4), (.05, .5), (.05, .55), (0, .55)], m='gem#9ac8e0', seg=28); cyl(.145, .3, (0, 0, .01), 'liquid#7a6a3a', seg=26); cyl(.055, .05, (0, 0, .53), 'plastic#2a6ab0')
    with at(.02, 0, .74):
        [rod((.12*math.cos(a), .12*math.sin(a), 0), (.09*math.cos(a), .09*math.sin(a), .5), .012, 'rust') for a in (.5, 2.6, 4.7)]; lathe([(.0, .25), (.025, .25), (.11, .4), (.11, .68), (.1, .68), (.1, .4), (0, .28)], m='gem#c8e0e8', seg=26); [cyl(.097, .07, (0, 0, .4+.075*i), m, seg=22) for i, m in enumerate(('sand', 'black', 'soil'))]
    with at(.42, 0, .74):
        lathe([(0, 0), (.12, 0), (.12, .24), (.06, .3), (.06, .34), (.05, .34), (0, .33)], m='glass', seg=26); cyl(.115, .15, (0, 0, .008), 'liquid#5ac0e8', seg=24)
    tube([(-.38, 0, 1.29), (-.36, 0, 1.55), (-.05, 0, 1.6), (.02, 0, 1.42)], .012, 'copper', 8); tube([(.02, 0, .99), (.05, -.02, .9), (.25, -.05, .92), (.38, 0, 1.15), (.42, 0, 1.06)], .012, 'rubber', 8); [cyl(.13, .3, (x, 0, .25), c, seg=22) for x, c in ((-.3, 'paint#3a6a8a'), (.05, 'rust'), (.36, 'paint#7a3a2a'))]; box(.12, .02, .14, (-.38, -.155, .85), 'paint#c8302a', b=0); text('H2O', .06, (.02, -.32, .705), 'white', t=.006)


@asset('city', 'shopping-cart-scavenger', PA+' walking-sim', 'post apocalypse trolley junk')
def _():
    s_ = 'steel'
    c = lambda t, z: ((.2+.05*z)*1, -.45+.12*(1-z)*0-.03*z, 0)
    W0, W1, y0, y1 = .2, .27, -.4, .4
    for i in range(9):
        t = i/8; y = y0+(y1-y0)*t
        for s in sides():
            rod((s*W0, y, .45), (s*W1, y*1.1, .9), .005, s_, seg=5)
    for z in np.linspace(0, 1, 6):
        w = W0+(W1-W0)*z; [rod((s*w, y0*(1+.1*z), .45+.45*z), (s*w, y1*(1+.1*z), .45+.45*z), .005, s_, seg=5) for s in sides()]; [rod((-w, y*(1+.1*z), .45+.45*z), (w, y*(1+.1*z), .45+.45*z), .005, s_, seg=5) for y in (y0, y1)]
    [rod((-W0+i*.057, y0, .45), (-W0+i*.057, y1, .45), .005, s_, seg=5) for i in range(8)]; [rod((x, y0, .45), (x*1.35, y0*1.1, .9), .005, s_, seg=5) for x in np.linspace(-.16, .16, 6)]
    for s in sides():
        tube([(s*.2, -.4, .14), (s*.2, .35, .16), (s*.22, .42, .45), (s*.27, .5, .98)], .014, s_, 8, 3); rod((s*.2, -.38, .14), (s*.2, -.38, .45), .012, s_); [(torus(.045, .018, (s*.2, y, .065), 'rubber', axis='x', seg=18, seg2=7), rod((s*.2, y, .065), (s*.2, y, .15), .012, s_)) for y in (-.38, .33)]
    rod((-.27, .5, .98), (.27, .5, .98), .018, 'plastic#c8302a'); box(.36, .5, .28, (0, .05, .48), 'cloth#5a6a4a', (0, 0, 5), b=.08); cyl(.1, .42, (.02, -.15, .9), 'cloth#a85a3a', axis='x', c=True, seg=22); [torus(.101, .01, (x, -.15, .9), 'rope', axis='x', seg=20, seg2=6) for x in (-.1, .13)]; box(.24, .2, .2, (-.06, .2, .74), 'paper#b08a5a', (0, 0, -15), b=.005); rod((.16, .1, .6), (.24, .16, 1.35), .016, 'driftwood'); extr([(0, 0), (.3, -.03), (.26, .1), (.3, .2), (0, .2)], .01, (.24, .16, 1.13), 'cloth#c8a030', b=0); lathe([(0, 0), (.07, 0), (.07, .16), (.03, .2), (.03, .23), (0, .23)], (.1, .28, .76), 'gem#6aa8d0', 20); torus(.15, .055, (-.3, -.05, .62), 'tyre', axis='x', seg=24, seg2=8)


@asset('characters', 'wasteland-survivor-hooded', PA+' survival-horror', 'post apocalypse scavenger human')
def _():
    c, r, l = person(1.78, sk='#c89a78', top='#6a5a48', low='#4a4a44', shoe='#3a2c22', hair='#3a2c22', hs='short', sleeve='#7a6a54', belt='leather#4a3220', arms=(((-.22, 0, .62), (-.25, -.16, .6)), ((.22, .0, .6), (.24, -.1, .5))))
    z = c[2]
    sheet(lambda u, v: ((.135+.02*math.sin(v*3))*math.sin((u-.5)*4.5), .03+.14*math.cos((u-.5)*4.5)*(1 if v < .9 else .95)-.0, z+.15*math.cos(v*1.9)-.09*v), 24, 9, 'cloth#6a5a40', .012); ball(.128, (0, .035, z+.055), 'cloth#6a5a40', s=(1.02, 1, .92), seg=24, rows=14)
    lathe([(.09, .04), (.14, .0), (.2, -.07), (.24, -.13), (.22, -.13), (.13, -.02), (.08, .02)], (0, 0, 1.5), 'cloth#8a4a30', 28, flute=(9, .05)); box(.13, .05, .08, (0, c[1]-.1, z-.095), 'rubber#3a3e38', b=.02); [cyl(.03, .03, (s*.05, c[1]-.125, z-.06), 'gunmetal', rot=(90, 0, s*30), c=True, seg=16) for s in sides()]; box(.17, .03, .05, (0, c[1]-.1, z+.0), 'gem#c8902a', b=.012)
    box(.34, .2, .42, (0, .22, 1.02), 'cloth#5a5a40', b=.05); cyl(.08, .42, (0, .22, 1.5), 'cloth#7a3a28', axis='x', c=True, seg=20); tube([(-.15, -.12, 1.42), (0, -.17, 1.2), (.17, -.13, 1.0)], .016, 'leather#4a3220', 8, flat=2); [box(.07, .035, .08, (x, -.15, .92), 'leather#6a4a30', b=.01) for x in (-.12, .12)]; [box(.1, .03, .13, (s*.1, -.07, .45), 'rust', b=.01) for s in sides()]
    x, y, zz = r
    rod((x, y+.05, zz-.0), (x+.0, y-.75, zz+.35), .018, 'steel'); [torus(.02, .006, (x, y-.05-.03*i, zz+.045+.0135*i), 'rope', axis='y', seg=14, seg2=5) for i in range(5)]; [rod((x, y-.62, zz+.29), (x+q*.09, y-.68, zz+.32), .007, 'rust', .001) for q in sides()]; extr(gear(10, .09, .02), .02, (x, y-.75, zz+.35), 'rust', 'yz', b=0)


@asset('city', 'gas-pump-abandoned', PA+' driving-and-truck-sim', 'petrol station rusty retro')
def _():
    r = 'paint#b04a34'
    box(1.1, .8, .14, m='concrete', b=.02); box(.6, .42, 1.35, (0, 0, .14), r, b=.05); box(.62, .44, .06, (0, 0, .5), 'chrome', b=.01); box(.64, .46, .08, (0, 0, .14), 'rust'); cyl(.3, .16, (0, 0, 1.78), 'gloss#f0e8d0', axis='y', c=True, seg=38); torus(.3, .02, (0, -.08, 1.78), 'chrome', axis='y', seg=38, seg2=7); text('GAS', .16, (0, -.087, 1.71), 'gloss#c8302a', t=.012); cyl(.08, .06, (0, 0, 1.47), 'chrome')
    box(.44, .02, .34, (0, -.215, 1.02), 'black', b=.004); [box(.38, .012, .08, (0, -.226, 1.23-.1*i), 'gloss#f4eed8', b=0) for i in range(3)]; [text(t, .055, (0, -.234, 1.242-.1*i), 'black', t=.004) for i, t in enumerate(('0013', '0472', '199'))]; box(.42, .02, .2, (0, -.215, .66), 'rust', (0, 0, 0), b=.01)
    tube([(.3, -.05, 1.25), (.48, -.1, 1.2), (.52, -.12, .6), (.42, -.12, .3), (.36, -.1, .55), (.36, -.08, .88)], .018, 'rubber', 9, 5); box(.05, .1, .14, (.35, -.08, .86), 'chrome', b=.01); rod((.35, -.08, .97), (.35, -.2, 1.05), .012, 'chrome'); [tuft(9, .28, .018, .08, at_=(x, y, 0)) for x, y in ((-.55, -.4), (.55, .35), (-.4, .43), (.2, -.45))]; [cyl(.05, .5, (s*.7, -.2, 0), 'paint#d8b030') for s in sides()]


# ---- household and shop
HS = 'life-sim job-simulator tycoon'


@asset('home', 'ironing-board-shirt', HS, 'laundry iron clothes')
def _():
    o = np.array(spline([(.62, .16), (-.35, .17), (-.6, .09), (-.68, 0), (-.6, -.09), (-.35, -.17), (.62, -.16)], 5, True)); extr(o, .03, (0, 0, .86), 'cloth#6a9ac0', 'xy', b=.012); extr(inset(o, .02), .015, (0, 0, .838), 'steel', 'xy', b=0)
    [[rod((q*.42, s*.05*q, .84), (-q*.45, s*.05*q+.0, .03), .012, 'white') for s in (1,)] for q in sides()]; [rod((q*.45, -.18, .03), (q*.45, .18, .03), .014, 'white') for q in sides()]; [cyl(.018, .03, (q*.45, s*.18, .03), 'black', axis='y', c=True) for q in sides() for s in sides()]
    sheet(lambda u, v: (-.3+.5*v, (u-.5)*.62, .897+.0*u-(0 if abs(u-.5) < .27 else ((abs(u-.5)-.27)*1.9)**1.0*.55)+.003*math.sin(v*30)), 22, 12, 'cloth#f4f4f8', .006); [extr([(0, 0), (.06, .05), (.0, .1)], .008, (.2, s*.0, .902), 'cloth#e8e8f0', 'xy', b=0, rot=(0, 0, 90*s-90)) for s in sides()]; [ball(.005, (-.25+i*.08, 0, .904), 'gloss#c8ccd4', s=(1, 1, .4), seg=8, rows=5) for i in range(5)]
    with at(.45, 0, .895, (0, 0, 80)):
        S_ = np.array(spline([(0, -.13), (.05, -.04), (.055, .1), (-.055, .1), (-.05, -.04)], 4, True)); extr(S_, .012, (0, 0, .006), 'chrome', 'xy', b=.002); loft([[(p[0]*k, p[1]*k+.01*(1-k), z) for p in S_] for z, k in ((.012, .97), (.045, .85), (.065, .55))], 'plastic#d8506a'); tube([(0, -.06, .06), (0, -.05, .1), (0, .02, .115), (0, .08, .1), (0, .085, .055)], .013, 'plastic#f4f0f0', 10, 4); tube([(0, .09, .09), (.05, .16, .12), (.12, .2, .02), (.2, .12, .01)], .004, 'black', 6)


@asset('home', 'mop-bucket-wringer', HS, 'cleaning janitor wet floor')
def _():
    y = 'plastic#e8b820'
    loft([[(x*w, q*d, z) for x, q in rrect(2, 2, .35, 4)] for z, w, d in ((.09, .15, .2), (.1, .16, .21), (.38, .2, .27), (.4, .21, .28), (.4, .19, .26), (.12, .15, .2))], y); box(.36, .48, .01, (0, 0, .3), 'liquid#7ab8c8', b=0); [(torus(.03, .014, (s*.13, q*.18, .044), 'rubber', axis='x', seg=16, seg2=7), rod((s*.13, q*.18, .05), (s*.13, q*.18, .1), .01, 'steel')) for s in sides() for q in sides()]
    box(.3, .16, .2, (0, .17, .38), 'plastic#d0a010', b=.02); [box(.26, .012, .012, (0, .08, .41+i*.03), 'black', b=0) for i in range(5)]; tube([(.17, .17, .5), (.2, .17, .75), (.2, .1, .85)], .014, 'steel', 8); cyl(.02, .1, (.2, .08, .87), 'rubber', rot=(50, 0, 0))
    rod((-.05, -.1, .38), (-.2, .2, 1.55), .014, 'wood#c8a060'); box(.14, .04, .05, (-.04, -.11, .37), 'plastic#2a6ab0', (14, -7, 0), b=.01); [tube([(-.09+i*.012, -.11+.02*(i % 3-1), .37), (-.1+i*.015, -.12+.05*(i % 3-1), .33), (-.11+i*.017, -.12+.06*(i % 3-1), .27)], .011, 'cloth#e8e4d8', 5, 2) for i in range(11)]
    for s in sides():
        beam((.52, s*.13, 0), (.52, s*.02, .6), .28, .015, y, (0, 1, 0))
    with at(.52, -.085, .28, (10.4, 0, 0)):
        extr([(-.1, 0), (.1, 0), (0, .17)], .012, (0, -.012, 0), 'black', b=0); box(.012, .01, .07, (0, -.022, .05), y, b=0); box(.012, .01, .012, (0, -.022, .025), y, b=0)


@asset('home', 'broom-dustpan-set', HS, 'cleaning sweep')
def _():
    with at(-.12, 0, 0, (-6, 4, 0)):
        rod((0, 0, .16), (0, 0, 1.35), .012, 'wood#c89a5a'); ball(.014, (0, 0, 1.35), 'plastic#c8302a', seg=10, rows=7); hull([(s*a, q*b, z) for s in sides() for q in sides() for a, b, z in ((.03, .02, .22), (.14, .028, .15), (.14, .028, .13))], 'plastic#c8302a', .006); [rod((x, y, .135), (x*1.2, y*1.35, .005), .0055, 'straw', .0035, 5) for x in np.linspace(-.13, .13, 24) for y in (-.018, 0, .018)]
    with at(.2, -.05, 0, (0, 0, -15)):
        c = 'plastic#2a7ab0'
        hull([(s*a, y, z) for s in sides() for a, y, z in ((.13, -.15, 0), (.13, -.15, .004), (.11, .1, .02), (.11, .1, .026))], c); [hull([(s*a, y, z) for a, y, z in ((.13, -.15, 0), (.124, -.15, .006), (.11, .1, .02), (.104, .1, .02), (.11, .1, .08), (.104, .1, .08))], c) for s in sides()]; box(.22, .008, .07, (0, .1, .015), c, b=.003); tube([(0, .1, .06), (0, .18, .09), (0, .28, .1)], .014, c, 10); [torus(.012, .003, (0, .27, .099), 'black', axis='y', seg=12, seg2=5)]; [ball(rand(.004, .012), (rand(-.09, .09), rand(-.1, .06), .02), pick('soil', 'paper#e8e0d0', 'leaf#a87a3a'), s=(1, 1, .5), seg=7, rows=4) for _ in range(16)]


@asset('home', 'clothes-rack-garments', HS, 'shop boutique fashion wardrobe')
def _():
    [rod((s*.75, 0, .08), (s*.75, 0, 1.6), .018, 'chrome') for s in sides()]; rod((-.8, 0, 1.6), (.8, 0, 1.6), .018, 'chrome'); rod((-.75, 0, .2), (.75, 0, .2), .014, 'chrome'); [(rod((s*.75, -.25, .08), (s*.75, .25, .08), .018, 'chrome'), [ball(.035, (s*.75, q*.24, .035), 'black', seg=12, rows=8) for q in sides()]) for s in sides()]
    C = ('#c8405a', '#2a4a7a', '#e8c040', '#4a8a6a', '#e8e4dc', '#7a4a8a', '#d87030')
    for i in range(7):
        x = -.6+i*.19; c = C[i]; L = (.75, .95, .6, 1.05, .7, .85, .65)[i]
        with at(x, 0, 0, (0, 0, rand(-7, 7))):
            tube([(0, 0, 1.52), (0, .01, 1.56), (0, .02, 1.62), (0, -.0, 1.635), (0, -.02, 1.615)], .004, 'chrome', 6); tube([(0, -.2, 1.44), (0, -.08, 1.5), (0, 0, 1.53), (0, .08, 1.5), (0, .2, 1.44)], .009, 'pine', 7)
            loft([[(a*t, b*w+.0, z) for a, b in rrect(2, 2, .8, 4)] for z, w, t in ((1.52, .05, .02), (1.48, .13, .032), (1.43, .205, .036), (1.2, .18, .04), (1.44-L*.6, .19, .045), (1.44-L, .24, .055))], 'cloth'+c, sm=1); [tube([(0, s*.19, 1.42), (0, s*.25, 1.25), (.0, s*.26, .98)], [.035, .04, .034], 'cloth'+c, 9, 3, flat=1.6) for s in sides() if i % 3 != 1]


@asset('home', 'cash-register-antique', HS, 'shop till brass money vintage')
def _():
    b, w = 'brass', 'walnut'
    box(.46, .42, .12, m=w, b=.012)
    with node('drawer', 0, -.1, .02):
        box(.42, .3, .085, (0, 0, 0), w, b=.004); cyl(.012, .06, (0, -.155, .04), b, axis='x', c=True); [box(.075, .18, .006, (-.16+i*.08, -.03, .083), 'black', b=0) for i in range(5)]; [cyl(.013, .006, (-.16+i*.08+rand(-.012, .012), -.03+rand(-.05, .05), .088), pick('gold', 'copper', 'steel'), seg=14) for i in range(5) for _ in range(2)]
    hull([(s*.2, y, z) for s in sides() for y, z in ((-.16, .12), (.18, .12), (-.14, .2), (0, .38), (.05, .42), (.18, .42))], b, .01); hull([(s*.13, y, z) for s in sides() for y, z in ((.04, .41), (.16, .41), (.05, .53), (.15, .53))], b, .012); box(.2, .01, .06, (0, .036, .45), 'black', b=0); [text(t, .035, (-.06+i*.06, .03, .462), 'white', t=.003) for i, t in enumerate('425')]
    for j in range(4):
        for i in range(6):
            p = np.array((-.14+i*.056, -.14+j*.036, .2+j*.0465)); d = np.array((0, -.045, .035)); rod(tuple(p), tuple(p+d), .004, 'steel'); cyl(.015, .008, tuple(p+d), 'gloss#f4ecd8' if (i+j) % 4 else 'gloss#c8302a', rot=(52, 0, 0), c=True, seg=16)
    rod((.2, .05, .25), (.26, .05, .25), .012, 'steel'); rod((.26, .05, .25), (.26, -.08, .33), .008, 'steel'); cyl(.014, .05, (.275, -.08, .33), w, axis='x', c=True); [tube([(s*.17, -.165, .15), (s*.1, -.168, .19), (0, -.166, .155), (-s*.02, -.167, .175)], .005, 'gold', 6) for s in sides()]


@asset('home', 'supermarket-shelf-stocked', HS, 'grocery store aisle products')
def _():
    w = 'metal#e4e6e4'
    box(1.5, .05, 1.8, (0, .22, 0), w); [box(.04, .48, 1.8, (s*.75, 0, 0), w) for s in sides()]; Z = (.1, .52, .94, 1.36)
    [(box(1.46, .44, .03, (0, 0, z), w), box(1.46, .012, .05, (0, -.23, z-.01), 'plastic#d8302a'), [box(.07, .004, .03, (-.55+i*.27, -.238, z), 'white', b=0) for i in range(5)]) for z in Z]; box(1.54, .5, .16, (0, 0, 1.8), 'plastic#d8302a', b=.02); text('SALE', .1, (0, -.255, 1.83), 'white', t=.01)
    for i in range(9):
        for k in range(2):
            x, z = -.66+i*.165, Z[0]+.03+k*.155
            c = ('#e8a020', '#3a8a4a', '#c8302a')[i//3]; cyl(.062, .15, (x, -.1, z), 'chrome', seg=20); cyl(.0635, .11, (x, -.1, z+.02), 'paper'+c, seg=20); box(.05, .002, .04, (x, -.164, z+.05), 'white', b=0)
    for i in range(8):
        c = ('#e8c030', '#d8502a', '#3a6ab0', '#8a4a9a')[i//2]; box(.15, .1, .3+.02*(i % 2), (-.62+i*.178, -.1, Z[1]+.03), 'paper'+c, (0, 0, rand(-3, 3)), b=.004); extr(circ(.045, 16), .003, (-.62+i*.178, -.155, Z[1]+.2), 'white', b=0)
    for i in range(12):
        c = ('#d8302a', '#5a9a3a', '#e8902a')[i//4]; lathe([(0, 0), (.042, 0), (.045, .15), (.02, .23), (.02, .27), (0, .27)], (-.65+i*.118, -.1, Z[2]+.03), 'gem'+c, 14); cyl(.022, .025, (-.65+i*.118, -.1, Z[2]+.295), 'white', seg=12)
    for i in range(6):
        c = ('#f0d8a0', '#e8a0b0', '#a0d0e8')[i//2]; blob(.1, (-.6+i*.24, -.08, Z[3]+.13), 'plastic'+c, (1, .75, 1.15), n=.12, sub=2); box(.09, .005, .07, (-.6+i*.24, -.163, Z[3]+.09), 'white', b=0)


@asset('home', 'mannequin-evening-dress', HS+' visual-novel', 'fashion shop tailor gown')
def _():
    lathe([(0, 0), (.2, 0), (.19, .025), (.03, .05), (0, .05)], m='walnut', seg=32); cyl(.016, .9, (0, 0, .04), 'brass')
    V = sdf([((0, 0, 1.02), None, (.17, .115, .13), 0, '#ffffff'), ((0, 0, 1.16), (0, 0, 1.3), .1, .125, '#ffffff'), ((0, .01, 1.42), None, (.17, .09, .06), 0, '#ffffff'), ((-.07, -.08, 1.31), None, (.06, .05, .06), 0, '#ffffff'), ((.07, -.08, 1.31), None, (.06, .05, .06), 0, '#ffffff'), ((0, .015, 1.45), (0, .01, 1.58), .055, .05, '#ffffff')], .025, 56, 'cloth#e8dcc4'); lathe([(0, .05), (.02, .045), (.012, .02), (.05, 0), (0, 0)], (0, .01, 1.62), 'walnut', 22)
    c = 'cloth#7a1a3a'
    sheet(lambda u, v: ((lambda a, r, k: (r*1.02*math.sin(a)*(1+k*math.cos(a*11)), .005-r*.78*math.cos(a)*(1+k*math.cos(a*11)), 1.18-1.1*v))((u-.5)*TAU*.9999, float(np.interp(v, [0, .13, .3, .7, 1], [.122, .195, .21, .27, .39])), .07*v)), 90, 14, c, .008)
    sheet(lambda u, v: ((lambda a, r: (r*1.0*math.sin(a), -.0-r*.88*math.cos(a), 1.17+.2*v+.035*v*math.cos(a*2-math.pi)))((u-.5)*TAU*.9999, float(np.interp(v, [0, .4, 1], [.126, .175, .176])))), 48, 8, c, .008); torus(.128, .012, (0, 0, 1.175), 'gold', seg=36, seg2=6, rot=(0, 0, 0)); [tube([(s*.09, -.12, 1.38), (s*.105, -.05, 1.48), (s*.1, .07, 1.46), (s*.09, .115, 1.36)], .007, c, 7, flat=2) for s in sides()]; [ball(.0085, (.066*math.sin(a), -.066*math.cos(a)+.012, 1.5-.018*math.cos(a)), 'gloss#f8f4ec', seg=8, rows=6) for a in np.arange(20)*TAU/20]
    cyl(.03, .016, (.09, -.115, 1.18), 'gem#e04a7a', axis='y', c=True, seg=16)


@asset('home', 'sewing-machine-vintage', HS, 'tailor fabric thread antique')
def _():
    k, g = 'gloss#16181c', 'gold'
    box(.46, .24, .05, m='walnut', b=.012); box(.4, .18, .025, (0, 0, .05), k, b=.008); tube([(.13, 0, .07), (.13, 0, .2), (.12, 0, .28), (.02, 0, .3), (-.1, 0, .29), (-.15, 0, .27)], [.04, .035, .038, .032, .03, .033], k, 18, 5, flat=.85); box(.055, .06, .12, (-.15, 0, .19), k, b=.012); rod((-.15, -.012, .19), (-.15, -.012, .08), .003, 'chrome'); rod((-.15, .008, .19), (-.15, .008, .09), .005, 'chrome'); box(.03, .035, .006, (-.15, -.005, .083), 'chrome', b=.002); box(.09, .09, .004, (-.15, 0, .0745), 'chrome', b=0)
    with node('handwheel', .185, 0, .25):
        torus(.06, .012, m='chrome', axis='x', seg=34, seg2=8); [rod((0, 0, 0), (0, .06*math.cos(a), .06*math.sin(a)), .006, 'chrome') for a in np.arange(5)*TAU/5]; cyl(.018, .05, m=g, axis='x', c=True); cyl(.009, .04, (.03, .045, .03), 'walnut', axis='x', c=True)
    cyl(.004, .08, (.02, 0, .33), 'chrome'); cyl(.017, .05, (.02, 0, .335), 'cloth#c8302a', seg=20); [cyl(.02, .005, (.02, 0, z), 'pine', seg=20) for z in (.332, .384)]; tube([(.02, -.018, .37), (-.08, -.02, .335), (-.15, -.035, .28), (-.15, -.014, .1)], .0012, 'cloth#c8302a', 4, 0)
    [tube([(x, -.0335 if x < .06 else -.04, z) for x, z in q], .0025, g, 6) for q in ([(.08, .3), (.03, .285), (-.02, .305), (-.07, .285)], [(.13, .12), (.145, .16), (.115, .2), (.135, .24)])]; sheet(lambda u, v: (-.32+.3*u, -.16+.3*v, .083-.03*max(0, .45-u)*3+.004*math.sin(v*20+u*9)), 18, 16, 'cloth#5a8ab0', .004); [cyl(.012, .022, (.12+.035*i, -.085, .075), 'cloth'+c, seg=14) for i, c in enumerate(('#e8c040', '#4a9a5a'))]


@asset('city', 'recycling-bins-row', HS+' city-builder', 'waste sorting eco street')
def _():
    for i, (c, k) in enumerate((('#2a6ab0', 'paper#f0ece0'), ('#e0b020', 'plastic#e85a4a'), ('#3a8a4a', 'gem#5ab07a'))):
        with at(-.75+i*.75, 0, 0):
            m = 'plastic'+c
            hull([(s*a, q*b+.0, z) for s in sides() for q in sides() for a, b, z in ((.22, .24, .08), (.28, .32, .95))], m, .03); box(.6, .7, .05, (0, 0, .95), m, b=.015); box(.58, .08, .06, (0, .35, .93), m, b=.02); [(torus(.08, .03, (s*.24, .28, .11), 'rubber', axis='x', seg=22, seg2=8), cyl(.05, .04, (s*.24, .28, .11), m, axis='x', c=True)) for s in sides()]; [box(.03, .02, .6, (s*.13, -.3+.0, .25), m, (-6, 0, 0), b=.005) for s in sides()]
            with node('lid_%d' % i, 0, .33, 1.0, ((-58, 0, 0) if i == 1 else (0, 0, 0))):
                hull([(s*a, y, z) for s in sides() for a, y, z in ((.3, 0, 0), (.3, -.69, 0), (.27, -.05, .07), (.27, -.62, .05))], m, .01)
            with at(0, -.275, .6, (-6.5, 0, 0)):
                for q in range(3):
                    with at(0, -.018, 0, (0, q*120, 0)):
                        extr([(-.045, .06), (.03, .06), (.03, .045), (.065, .072), (.03, .1), (.03, .085), (-.045, .085)], .008, m='white', b=0)
            if i == 1:
                [blob(.09, (rand(-.15, .15), rand(-.18, .18), 1.0), pick('plastic#e85a4a', 'plastic#5ab0d8', 'plastic#f0f0ec'), n=.4, sub=2) for _ in range(8)]
    [box(.2, .28, .02, (-.72+.02*k, -.62, .02*k), 'paper#c8a070', (0, 0, 8*k), b=0) for k in range(4)]; lathe([(0, 0), (.04, 0), (.04, .16), (.016, .22), (.016, .28), (0, .28)], (.95, -.55, .04), 'gem#5ab07a', 16, (90, 0, 30))


@asset('home', 'barber-chair-red', HS, 'salon haircut retro')
def _():
    r, k = 'leather#b02a2a', 'chrome'
    lathe([(0, 0), (.32, 0), (.32, .03), (.12, .07), (.09, .1), (.08, .4), (0, .4)], m=k, seg=40); cyl(.12, .04, (0, 0, .38), k); box(.58, .56, .06, (0, 0, .42), k, b=.02); box(.5, .52, .13, (0, -.02, .48), r, b=.05); box(.5, .13, .62, (0, .27, .55), r, (-12, 0, 0), b=.05); [box(.48, .02, .012, (0, .19-.0*i+.027*i, .7+i*.13), 'leather#8a1e1e', (-12, 0, 0), b=.004) for i in range(4)]; [rod((s*.06, .4, 1.12), (s*.06, .42, 1.28), .012, k) for s in sides()]; box(.28, .11, .16, (0, .41, 1.24), r, (-12, 0, 0), b=.05)
    for s in sides():
        tube([(s*.3, -.2, .48), (s*.32, -.24, .72), (s*.32, .15, .74), (s*.3, .22, .5)], .022, k, 10, 3); box(.09, .4, .05, (s*.32, -.04, .75), r, b=.022); beam((s*.2, -.28, .42), (s*.2, -.52, .16), .03, .03, k)
    box(.48, .16, .03, (0, -.56, .14), k, (18, 0, 0), b=.008); [box(.42, .01, .008, (0, -.6+i*.03, .162+.01*i), 'black', (18, 0, 0), b=0) for i in range(4)]; rod((.12, .1, .3), (.42, .2, .42), .014, k); ball(.024, (.43, .205, .425), 'black', seg=12, rows=8)
