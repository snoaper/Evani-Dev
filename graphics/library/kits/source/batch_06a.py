"""Batch 6: platform-game obstacles and pickups, energy weapons, trains, bedroom and bathroom, strange plants."""
from families import *  # noqa: F401,F403

PF = '3d-platformer 2d-platformer endless-runner speed-platformer one-tap-casual'


def coin(r, t, m='gold', face=None):
    lathe([(0, -t*.32), (r*.78, -t*.32), (r*.82, -t/2), (r*.96, -t/2), (r, -t*.35), (r, t*.35), (r*.96, t/2), (r*.82, t/2), (r*.78, t*.32), (0, t*.32)], m=m, seg=40, rot=(90, 0, 0))
    if face:
        face()


# ---- platform-game pieces
@asset('play', 'coin-star-spinning', PF+' idle-and-incremental', 'pickup collectible gold')
def _():
    with node('coin', 0, 0, .3):
        coin(.28, .06, face=lambda: extr(star(5, .17, .075), .052, m='gold', b=.006))


@asset('play', 'gem-pickup-heart', PF+' match-3', 'collectible health life')
def _():
    t = np.linspace(0, TAU, 44, endpoint=False)
    h = np.c_[16*np.sin(t)**3, 13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t)][::-1]*.017
    with node('heart', 0, 0, .3):
        loft([[(x*k, y, z*k) for x, z in h] for y, k in ((-.12, .3), (-.1, .62), (-.05, .92), (0, 1), (.05, .92), (.1, .62), (.12, .3))], 'gem#e0283f', soft=70); ball(.035, (-.12, -.095, .1), 'white', s=(1.3, .4, .8), rot=(0, 35, 0), seg=12, rows=8)


@asset('play', 'spring-pad-bouncy', PF, 'jump trampoline obstacle')
def _():
    lathe([(0, 0), (.45, 0), (.47, .03), (.44, .1), (0, .1)], m='gloss#3f4a5a', seg=32)
    tube([(.26*math.cos(t), .26*math.sin(t), .11+.32*t/26) for t in np.linspace(0, 26, 90)], .028, 'chrome', 8, 0)
    with node('pad', 0, 0, .44):
        lathe([(0, 0), (.4, 0), (.44, .04), (.4, .1), (.3, .12), (0, .12)], m='gloss#e8402a', seg=36); torus(.42, .03, (0, 0, .05), 'gloss#f4c430', seg=36, seg2=8); extr(star(5, .2, .09), .02, (0, 0, .115), 'gloss#f4c430', 'xy')


@asset('play', 'spike-ball-chain', PF+' puzzle-platformer', 'hazard obstacle mace swinging')
def _():
    box(.5, .5, .16, (0, 0, 2.6), 'gunmetal', b=.03); torus(.09, .025, (0, 0, 2.55), 'iron', axis='y')
    chain((0, 0, 2.5), (0, 0, 1.0), .16, .022)
    ball(.42, (0, 0, .62), 'blackiron', seg=28, rows=18)
    for i in range(24):
        z = 1-2*(i+.5)/24
        a = i*2.39996
        n = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
        rod(tuple(n*.38+[0, 0, .62]), tuple(n*.62+[0, 0, .62]), .075, 'steel', .003, 10)


@asset('play', 'moving-platform-hover', PF, 'level lift block')
def _():
    with node('platform', 0, 0, .5):
        extr(rrect(2.4, 1.2, .25, 5), .2, m='gloss#2f8fd0', plane='xy', b=.04); extr(rrect(2.2, 1.0, .2, 5), .05, (0, 0, .19), 'gloss#f0f4f8', 'xy', b=.015)
        for x in (-.7, 0, .7):
            extr([(-.18, -.18), (0, -.02), (.18, -.18), (.18, 0), (0, .18), (-.18, 0)], .012, (x, 0, .238), 'gloss#2f8fd0', 'xy', b=0)
        for x in sides():
            lathe([(0, .02), (.22, 0), (.26, -.06), (.18, -.18), (0, -.18)], (x*.7, 0, 0), 'gunmetal', 24); cyl(.15, .03, (x*.7, 0, -.2), 'glow#5fd8ff*1.5', seg=20); lathe([(0, 0), (.13, 0), (0, -.24)], (x*.7, 0, -.2), 'gem#8fe4ff', 14)


@asset('play', 'question-crate-surprise', PF+' party-minigames', 'mystery block item box')
def _():
    c = 'gloss#7a4ad0'
    with node('crate', 0, 0, .5):
        box(.92, .92, .92, (0, 0, 0), c, c=True, b=.05)
        for f in ((0, 0, 0), (0, 0, 90), (0, 0, 180), (0, 0, 270), (90, 0, 0), (-90, 0, 0)):
            with at(rot=f):
                for s in sides():
                    box(.98, .05, .1, (0, -.47, s*.44), 'gold', c=True, b=.015); box(.1, .049, .98, (s*.44, -.47, 0), 'gold', c=True, b=.015)
                tube([(-.14, -.47, .13), (-.1, -.47, .24), (.03, -.47, .27), (.14, -.47, .18), (.1, -.47, .06), (0, -.47, -.01), (0, -.47, -.09)], .04, 'glow#fff0a0*.8', 9); ball(.05, (0, -.47, -.22), 'glow#fff0a0*.8', s=(1, .8, 1), seg=14, rows=9)


@asset('play', 'checkpoint-flag-goal', PF+' golf-and-mini-golf', 'finish level marker')
def _():
    lathe([(0, 0), (.32, 0), (.34, .06), (.2, .12), (.12, .22), (0, .22)], m='gloss#f0f4f8', seg=30); torus(.3, .03, (0, 0, .06), 'gloss#e8402a', seg=32, seg2=8); cyl(.045, 2.5, (0, 0, .15), 'gloss#f0f4f8'); ball(.1, (0, 0, 2.7), 'gold')
    with node('flag', .04, 0, 1.75):
        for i in range(6):
            for j in range(4):
                sheet(lambda u, v: ((i+u)*.18, .07*math.sin((i+u)*1.15), (j+v)*.2), 2, 1, 'cloth#22252c' if (i+j) % 2 else 'cloth#f2f2ee', .012)


@asset('play', 'conveyor-saw-blade', PF+' puzzle-platformer factory-automation', 'hazard obstacle circular trap')
def _():
    box(2.6, .7, .18, m='gunmetal', b=.03); box(2.2, .1, .02, (0, 0, .175), 'black')
    for s in sides():
        box(.12, .72, .19, (s*1.2, 0, .004), 'paint#f0b820'); box(.1, .72, .19, (s*1.05, 0, .004), 'black')
    with node('saw', -.3, 0, .32):
        e = []
        for i in range(20):
            a = i*18
            e += [(.62*math.cos(math.radians(a)), .62*math.sin(math.radians(a))), (.5*math.cos(math.radians(a+4)), .5*math.sin(math.radians(a+4)))]
        extr(e, .025, m='steel', b=.003); cyl(.18, .06, m='paint#e8402a', axis='y', seg=26); cyl(.07, .1, m='darksteel', axis='y')
        for i in ring(5, .34, 0, 'y'):
            cyl(.05, .029, m='black', axis='y', seg=14)


@asset('play', 'power-up-lightning', PF+' kart-racer hero-shooter', 'pickup collectible energy speed')
def _():
    with node('bolt', 0, 0, .42):
        extr([(-.02, -.36), (.2, .06), (.05, .06), (.14, .36), (-.12, .36), (-.2, -.06), (-.05, -.06)], .11, m='glow#ffd83a*1.1', b=.025)
        torus(.42, .022, m='glow#5fd8ff*1.3', rot=(72, 0, 20), seg=44, seg2=7); torus(.46, .014, m='glow#5fd8ff*1.3', rot=(68, 0, -50), seg=44, seg2=7)
    for i in range(5):
        a = i*1.26
        ball(.022, (.42*math.cos(a), .42*math.sin(a), .42+.25*math.sin(a*2)), 'glow#fff4b0*1.5', seg=8, rows=6)


@asset('play', 'cannon-launcher-cartoon', PF+' physics-puzzle', 'barrel blaster circus')
def _():
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.42, .05, .36):
            cartwheel(.36, .09, m='gloss#f4c430', spokes=6, tyre='gloss#3f4a5a')
        extr([(-.35, .25), (.55, .1), (.6, .3), (.1, .75), (-.2, .75)], .1, (s*.28, 0, 0), 'gloss#e8402a', 'yz', b=.02)
    with node('barrel', 0, 0, .68, (48, 0, 0)):
        lathe([(0, -.42), (.15, -.4), (.28, -.28), (.32, -.05), (.27, .3), (.25, .62), (.33, .68), (.34, .78), (.24, .8), (.2, .6), (0, .4)], m='gloss#2f6fd0', seg=34, sm=0); ball(.06, (0, 0, -.45), 'gold')
        for z, r in ((-.02, .325), (.35, .27)):
            torus(r, .025, (0, 0, z), 'gold', seg=34, seg2=8)
        for i in ring(5, .29, 90):
            with at(0, 0, .17, (0, 0, 90)):
                extr(star(5, .08, .035), .02, m='gloss#f4f4f0')
        rod((0, .26, -.3), (0, .32, -.44), .008, 'rope'); ball(.03, (0, .33, -.46), 'glow#ff8a2a*1.5', seg=10, rows=7)


# ---- energy weapons
EW = 'arena-fps hero-shooter boomer-shooter extraction-shooter'


def raygun(body, glow, L=.3, h=.07, w=.05, coil=0, fins=0, drum=False, dish=0., m2='gunmetal', scope=False, stock=False):
    """Science-fiction gun pointing along -Y with its grip at the origin."""
    c = body
    loft([[(w*k*math.cos(a), y, .06+h*q*math.sin(a)) for a in np.arange(16)*TAU/16] for y, k, q in ((.1, .28, .3), (.07, .5, .5), (0, .56, .56), (-L*.35, .5, .5), (-L*.5, .32, .34))], c, sm=3)
    extr(spline([(.05, .03), (.0, .035), (.012, -.05), (.03, -.09), (.075, -.085), (.07, -.03)], 3, True), w*.62, m=m2, plane='yz', b=.006)
    tube([(0, .0, .025), (0, -.035, -.005), (0, -.02, -.035), (0, .012, -.035)], .004, m2, 7); box(.007, .008, .026, (0, -.012, -.022), 'chrome')
    cyl(.012, L*.55, (0, -L*.72, .06), 'chrome', axis='y')
    for i in range(coil):
        torus(.024-.0012*i, .0055, (0, -L*.55-i*.021, .06), f'glow{glow}*1.4', axis='y', seg=22, seg2=7)
    for i in range(fins):
        cyl(.034-.004*i, .005, (0, -L*.55-i*.024, .06), 'copper', axis='y', seg=26)
    if dish:
        lathe([(.008, 0), (dish*.6, .02), (dish, .06), (dish*.95, .062), (dish*.5, .028), (0, .015)], (0, -L*.88, .06), c, 28, (90, 0, 0)); ball(.012, (0, -L*1.08, .06), f'glow{glow}*1.6')
    else:
        lathe([(.012, 0), (.022, .01), (.02, .035), (.014, .035), (0, .02)], (0, -L*.97, .06), m2, 20, (90, 0, 0)); cyl(.0125, .004, (0, -L*.97-.029, .06), f'glow{glow}*1.6', axis='y')
    if drum:
        cyl(.045, .05, (0, -.05, .015), m2, axis='x', seg=26); cyl(.034, .054, (0, -.05, .015), f'glow{glow}*1.2', axis='x', seg=24)
    if scope:
        cyl(.016, .12, (0, -.02, .06+h*.56+.02), m2, axis='y'); cyl(.013, .122, (0, -.02, .06+h*.56+.02), f'glow{glow}', axis='y'); box(.01, .05, .02, (0, -.02, .06+h*.5), m2)
    if stock:
        extr([(.08, .075), (.26, .085), (.27, -.01), (.22, 0), (.1, .035)], w*.5, m=c, plane='yz', b=.008); box(w*.55, .012, .1, (0, .272, -.012), 'rubber')
    for s in sides():
        box(.004, L*.28, .012, (s*w*.545, -L*.1, .055), f'glow{glow}*1.2', b=0)


for name, words, kw in (
    ('raygun-retro-red', 'pistol laser 1950s', dict(body='gloss#d8342a', glow='#ffe04a', fins=4, dish=.045)),
    ('plasma-pistol-green', 'pistol sidearm laser', dict(body='paint#5a6a5a', glow='#5aff6a', L=.24, coil=3)),
    ('laser-rifle-blue', 'rifle beam', dict(body='paint#dfe4e8', glow='#3fb0ff', L=.62, h=.08, coil=5, scope=True, stock=True)),
    ('ion-cannon-heavy', 'cannon heavy', dict(body='paint#4a4f58', glow='#ff7a2a', L=.6, h=.14, w=.12, coil=6, drum=True, stock=True)),
    ('gravity-gun-purple', 'physics beam tool', dict(body='paint#e0a020', glow='#b05aff', L=.42, h=.12, w=.1, dish=.09, stock=True, coil=4)),
    ('freeze-ray-ice', 'ice gadget beam', dict(body='gloss#a8d8ec', glow='#8fecff', L=.34, h=.08, dish=.05, coil=4, drum=True))):
    asset('scifi', name, EW+(' physics-sandbox' if 'grav' in name else ''), 'weapon gun energy '+words)(lambda kw=kw: raygun(**kw))


@asset('scifi', 'energy-sword-blue', EW+' character-action', 'weapon melee blade laser')
def _():
    grip(.017, .16, (0, 0, 0), 'rubber', 10)
    lathe([(0, 0), (.02, 0), (.024, .012), (.017, .02), (0, .02)], (0, 0, -.02), 'chrome', 22)
    extr([(-.055, .0), (.055, .0), (.09, .06), (.055, .045), (.03, .03), (-.03, .03), (-.055, .045), (-.09, .06)], .034, (0, 0, .165), 'gunmetal', b=.006); cyl(.012, .04, (0, 0, .175), 'glow#4fc8ff*1.4', axis='y')
    loft([[(-w, 0, z), (0, -.006, z), (w, 0, z), (0, .006, z)] for w, z in ((.03, .2), (.034, .5), (.03, .85), (.002, .98))], 'glow#4fc8ff*1.3', soft=10); loft([[(-w, 0, z), (0, -.0075, z), (w, 0, z), (0, .0075, z)] for w, z in ((.01, .2), (.012, .5), (.01, .85), (.001, .95))], 'glow#e8faff*1.8', soft=10)


@asset('scifi', 'shock-baton-riot', EW+' stealth-action', 'weapon melee electric stun')
def _():
    grip(.018, .15, (0, 0, 0), 'rubber', 8); lathe([(.02, 0), (.035, .01), (.032, .02), (.02, .03)], (0, 0, .15), 'gunmetal', 24); cyl(.0145, .42, (0, 0, .17), 'black')
    for i in range(7):
        torus(.0165, .004, (0, 0, .26+i*.045), 'glow#ffe04a*1.3', seg=20, seg2=6)
    cyl(.022, .035, (0, 0, .585), 'chrome')
    for s in sides():
        tube([(s*.014, 0, .61), (s*.022, 0, .64), (s*.01, 0, .665)], [.006, .005, .002], 'chrome', 7)
    tube([(-.01, 0, .665), (-.003, .006, .672), (.003, -.006, .66), (.01, 0, .665)], .002, 'glow#a8e8ff*2', 5, 0); box(.012, .006, .02, (0, -.019, .1), 'paint#c8302a')


@asset('scifi', 'grenade-plasma', EW, 'explosive weapon throwable')
def _():
    ball(.045, (0, 0, .05), 'glow#4fc8ff*1.1', seg=26, rows=16)
    for i in ring(4, .0, 45):
        tube([(.02, 0, .003), (.047, 0, .025), (.05, 0, .05), (.047, 0, .075), (.02, 0, .097)], .008, 'gunmetal', 8, 3, flat=1.6)
    torus(.049, .0065, (0, 0, .05), 'paint#d8dce0', seg=32, seg2=8); cyl(.024, .012, (0, 0, .0), 'gunmetal'); cyl(.024, .02, (0, 0, .09), 'gunmetal'); cyl(.012, .01, (0, 0, .11), 'glow#ff4030*1.4')


@asset('scifi', 'drone-rocket-pod', EW+' mech-combat space-dogfighting', 'weapon missile launcher turret')
def _():
    box(.5, .8, .4, (0, 0, .35), 'paint#5a626c', b=.05); extr([(-.35, 0), (.35, 0), (.18, .38), (-.18, .38)], .3, m='gunmetal', b=.03)
    for i in range(3):
        for j in range(2):
            x, z = (i-1)*.145, .46+j*.17
            pipe(.066, .055, .12, (x, -.42, z), 'black', 20, axis='y'); lathe([(0, 0), (.045, 0), (.045, .1), (.02, .17), (0, .18)], (x, -.32, z), 'paint#e8842a', 16, (90, 0, 0))
    for s in sides():
        extr([(-.3, 0), (.35, 0), (.28, .3), (-.1, .3)], .03, (s*.27, 0, .4), 'paint#e0a020', 'yz'); box(.012, .3, .03, (s*.292, 0, .43), 'glow#3fd0ff*1.2', b=0)


# ---- trains
RL = 'tycoon driving-and-truck-sim city-builder job-simulator'


def railwheels(ys, r=.45, m='gunmetal', x=.72, n0=0):
    for i, y in enumerate(ys):
        with node(f'axle_{n0+i+1}', 0, y, r+.12):
            cyl(.07, x*2, m='darksteel', axis='x')
            for s in sides():
                lathe([(0, -.05), (r, -.05), (r, .04), (r*1.1, .05), (r*1.1, .08), (r*.8, .08), (r*.75, .02), (r*.3, .02), (r*.25, .09), (0, .09)], (s*x, 0, 0), m, 28, (0, -s*90, 0))


def rails(L):
    for s in sides():
        box(.07, L, .12, (s*.72, 0, 0), 'steel#8a7468')
    for i in range(int(L/.65)):
        box(2.3, .24, .1, (0, -L/2+.33+i*.65, -.1), 'walnut')


@asset('vehicles', 'steam-locomotive', RL+' open-world-adventure', 'train railway engine western')
def _():
    rails(9.4)
    k, r = 'paint#23282e', 'paint#a8302a'
    railwheels((-3.3, -2.5), .32); railwheels((-1.1, .25, 1.6), .62, r, n0=2)
    box(1.1, 7.6, .25, (0, 0, .95), 'gunmetal'); lathe([(0, -3.9), (.6, -3.85), (.72, -3.7), (.72, 1.5), (0, 1.5)], (0, 0, 1.95), k, 32, (-90, 0, 0)); cyl(.7, .06, (0, -3.88, 1.95), 'gunmetal', axis='y', seg=32); cyl(.22, .08, (0, -3.93, 1.95), 'brass', axis='y')
    for y in (-3.0, -1.4, .2, 1.3):
        torus(.725, .025, (0, y, 1.95), 'brass', axis='y', seg=36, seg2=6)
    lathe([(.2, 0), (.17, .5), (.2, .8), (.38, 1.05), (.38, 1.15), (.28, 1.15), (.16, .8), (0, .7)], (0, -3.1, 2.6), k, 24); lathe([(.3, 0), (.24, .1), (.24, .35), (.12, .5), (0, .52)], (0, -1.9, 2.6), 'brass', 22); lathe([(.3, 0), (.26, .3), (.1, .42), (0, .42)], (0, -.6, 2.6), k, 22)
    box(2.0, 1.9, 1.0, (0, 2.6, 1.2), r, b=.03)
    for x in sides():
        for y in (1.72, 3.48):
            box(.12, .12, 1.0, (x*.94, y, 2.2), r)
        rod((x*.85, -3.6, 2.2), (x*.85, 1.6, 2.2), .02, 'brass'); cyl(.28, .9, (x*.85, -2.9, .85), k, axis='y'); beam((x*.98, -2.5, .72), (x*.98, 1.6, .74), .06, .1, 'steel'); None
        cyl(.07, .1, (x*1.0, .25, .74), 'steel', axis='x')
    [box(.5, .05, .8, (x*.68, 1.72, 2.25), 'gloss#22384a') for x in sides()]
    beam((0, 1.4, 3.25), (0, 3.9, 3.25), 2.3, .1, k)
    box(.36, .3, .4, (0, -3.65, 2.75), 'brass'); cyl(.14, .06, (0, -3.82, 2.95), 'glow#fff0c0*1.4', axis='y')
    for i in range(9):
        x = (i-4)*.2
        beam((x*.9, -3.95, .95), (x*1.05, -4.55+.1*abs(i-4), .15), .06, .06, r, (0, 1, 0))
    beam((-1.0, -4.42, .16), (1.0, -4.42, .16), .1, .1, r)


@asset('vehicles', 'diesel-locomotive', RL, 'train railway engine freight')
def _():
    rails(11.4)
    y, d = 'paint#e8a020', 'paint#2a3a5a'
    railwheels((-4.0, -2.7, 2.7, 4.0), .45)
    box(2.4, 10.4, .3, (0, 0, 1.15), 'gunmetal'); box(1.7, 6.4, 1.7, (0, 1.6, 1.45), y, b=.08); box(2.4, 1.9, 2.3, (0, -2.6, 1.45), y, b=.08); box(1.7, 1.4, 1.1, (0, -4.2, 1.45), y, b=.1); box(1.72, 6.42, .4, (0, 1.6, 1.8), d); box(2.42, 1.92, .4, (0, -2.6, 1.8), d); box(2.6, 2.1, .12, (0, -2.6, 3.75), d)
    for s in sides():
        box(.8, .04, .7, (s*.55, -3.56, 2.75), 'gloss#1c2c38'); box(.04, 1.3, .7, (s*1.2, -2.6, 2.75), 'gloss#1c2c38'); rod((s*1.15, -1.5, 2.3), (s*1.15, 5.0, 2.3), .025, 'white')
        for i in range(6):
            rod((s*1.15, -1.4+i*1.25, 1.45), (s*1.15, -1.4+i*1.25, 2.3), .022, 'white', seg=6)
        for i in range(8):
            box(.03, .5, .6, (s*.86, -.9+i*.72, 2.35), 'black', b=.004)
        for k in sides():
            box(.2, 2.6, .5, (s*1.0, k*3.35, .5), 'gunmetal')
        cyl(.12, .05, (s*.55, -4.92, 2.2), 'glow#fff0c0*1.4', axis='y')
    for i in range(3):
        cyl(.5, .12, (0, 0+i*1.7, 3.12), 'gunmetal', seg=26)
    box(1.4, 3.2, .5, (0, .2, .5), 'black', b=.1); extr([(-1.0, .3), (1.0, .3), (1.1, 1.1), (-1.1, 1.1)], .12, (0, -5.25, 0), d); box(.3, .3, .3, (0, -5.35, .85), 'darksteel'); box(.3, .3, .3, (0, 5.3, .85), 'darksteel')


@asset('vehicles', 'bullet-train-nose', RL+' speed-platformer', 'high speed rail engine')
def _():
    rails(14)
    w = 'gloss#f2f4f5'
    e = np.arange(24)*TAU/24
    def sec(y, hw, h0, h1):
        zc, hh = (h0+h1)/2, (h1-h0)/2
        c, s = np.cos(e), np.sin(e)
        return np.c_[np.sign(c)*np.abs(c)**.5*hw, np.full(24, y), zc+np.sign(s)*np.abs(s)**.5*hh]
    loft([sec(-6.9, .35, .5, .85), sec(-6.2, .85, .4, 1.3), sec(-4.6, 1.3, .35, 2.2), sec(-2.6, 1.45, .35, 3.1), (sec(-.5, 1.48, .35, 3.4)), sec(3, 1.48, .35, 3.4), sec(6.8, 1.48, .35, 3.4)], w, sm=3)
    railwheels((-4.0, -2.9, 4.0, 5.1), .4)
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.62, -4.75, 2.16), (.8, -3.4, 2.98), (.95, -3.2, 2.75), (.85, -4.4, 2.05))], 'gloss#16222c')
    for s in sides():
        for i in range(8):
            box(.04, .8, .6, (s*1.47, -.9+i*.95, 2.1), 'gloss#16222c')
        tube([(s*.9, -6.0, 1.05), (s*1.31, -4.6, 1.25), (s*1.47, -2.6, 1.35), (s*1.5, -.5, 1.35), (s*1.5, 6.75, 1.35)], .09, 'gloss#1f5ab8', 6, 4, flat=.35)
        extr([(-.3, 0), (.25, .08), (.3, .18), (-.2, .1)], .05, (s*.62, -6.32, .82), 'glow#f4f8ff*1.5', 'xz', rot=(0, 0, s*-52))


@asset('vehicles', 'passenger-carriage-red', RL, 'train railway coach')
def _():
    rails(10.4)
    r = 'paint#9a2a2a'
    railwheels((-3.9, -2.8, 2.8, 3.9), .42); box(2.4, 9.8, .25, (0, 0, 1.0), 'gunmetal'); box(2.5, 9.4, 1.15, (0, 0, 1.25), r, b=.03); box(2.5, 9.4, .35, (0, 0, 3.1), r, b=.03); box(2.42, 9.3, .75, (0, 0, 2.38), 'gloss#22384a', b=0); box(2.54, 9.42, .06, (0, 0, 2.32), 'gold')
    extr(np.vstack([[(-1.3, 0), (1.3, 0)], [(x, .42*math.sqrt(max(0, 1-(x/1.32)**2))) for x in np.linspace(1.28, -1.28, 14)]]), 9.7, (0, 0, 3.44), 'paint#3f444a')
    for s in sides():
        for i in range(10):
            box(.05, .14, .76, (s*1.235, -4.63+i*1.029, 2.375), r)
        box(.05, .8, 1.9, (s*1.24, -4.1, 1.3), 'paint#7a2020'); rod((s*1.29, -3.75, 1.9), (s*1.29, -3.75, 2.3), .02, 'gold')
        for k in sides():
            box(.14, 1.9, .4, (s*.95, k*3.35, .45), 'gunmetal')
            box(.7, .3, .05, (s*1.3, k*4.1, .7), 'gunmetal')
    for i in range(4):
        cyl(.16, .14, (0, -3.3+i*2.2, 3.84), 'gunmetal')
    for k in sides():
        box(.2, .4, .2, (0, k*5.05, .95), 'darksteel')
        for s in sides():
            cyl(.16, .3, (s*.75, k*5.0, 1.05), 'gunmetal', axis='y')


@asset('vehicles', 'freight-wagon-box', RL, 'train railway boxcar cargo')
def _():
    rails(8.4)
    w = 'wood#8a4a30'
    railwheels((-3.0, -2.0, 2.0, 3.0), .4); box(2.4, 8.0, .22, (0, 0, .95), 'gunmetal'); box(2.4, 7.8, 2.4, (0, 0, 1.17), 'wood#5a3020')
    for s in sides():
        for i in range(26):
            if abs(i-12.5) > 3.2:
                box(.05, .28, 2.4, (s*1.21, -3.75+i*.3, 1.17), w)
        with node('door_l' if s > 0 else 'door_r', s*1.26, .15, 1.2):
            box(.06, 1.9, 2.3, m=w); beam((s*.04, -.9, .1), (s*.04, .9, 2.2), .12, .04, 'gunmetal', (1, 0, 0)); beam((s*.04, .9, .1), (s*.04, -.9, 2.2), .12, .04, 'gunmetal', (1, 0, 0))
        box(.08, 5.2, .08, (s*1.29, 1.0, 3.5), 'gunmetal')
        for i in range(4):
            rod((s*1.27, -3.7, 1.5+i*.4), (s*1.27, -3.3, 1.5+i*.4), .02, 'gunmetal', seg=6)
    for k in sides():
        box(2.4, .06, 2.4, (0, k*3.9, 1.17), w); box(.25, .4, .2, (0, k*4.15, .95), 'darksteel')
    gable(7.8, 2.4, .35, (0, 0, 3.57), 'paint#4a4f55', w, .12, .06, (0, 0, 90)); box(.5, 7.8, .05, (0, 0, 3.98), 'walnut')


@asset('vehicles', 'tanker-wagon-oil', RL, 'train railway cargo fuel')
def _():
    rails(8.6)
    railwheels((-3.1, -2.1, 2.1, 3.1), .4); box(2.0, 8.2, .22, (0, 0, .95), 'gunmetal')
    lathe([(0, -3.8), (.7, -3.7), (1.1, -3.4), (1.15, -3.2), (1.15, 3.2), (1.1, 3.4), (.7, 3.7), (0, 3.8)], (0, 0, 2.3), 'gloss#23262b', 36, (-90, 0, 0))
    for y in (-2.6, 0, 2.6):
        torus(1.16, .03, (0, y, 2.3), 'steel', axis='y', seg=40, seg2=6); box(1.5, .25, .35, (0, y, 1.1), 'gunmetal')
    lathe([(.42, 0), (.42, .3), (.36, .4), (0, .42)], (0, 0, 3.38), 'gloss#23262b', 26); None
    for s in sides():
        rod((s*1.12, -3.6, 1.9), (s*1.12, 3.6, 1.9), .025, 'white'); box(.02, 1.8, .8, (s*1.145, 1.4, 1.95), 'paint#e8a020', b=0); beam((s*1.15, -.25, 1.1), (s*.55, -.25, 3.45), .05, .05, 'white', (0, 1, 0)); beam((s*1.15, .25, 1.1), (s*.55, .25, 3.45), .05, .05, 'white', (0, 1, 0))
        for i in range(7):
            t = i/6
            rod((s*(1.15-.6*t), -.25, 1.1+2.35*t), (s*(1.15-.6*t), .25, 1.1+2.35*t), .018, 'white', seg=6)
    for k in sides():
        box(.25, .4, .2, (0, k*4.25, .95), 'darksteel')


@asset('vehicles', 'mine-cart-ore', RL+' dungeon-crawler endless-runner', 'mining rail trolley gold')
def _():
    for s in sides():
        box(.05, 2.4, .07, (s*.36, 0, 0), 'steel#8a7468')
    for i in range(5):
        box(1.05, .18, .08, (0, -.96+i*.48, -.08), 'walnut')
    n = 0
    for y in (-.4, .4):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*.38, y, .22):
                cyl(.16, .05, m='iron', axis='x', seg=24); cyl(.18, .015, (-s*.03, 0, 0), 'iron', axis='x', seg=24); cyl(.05, .08, m='darksteel', axis='x')
    box(.62, 1.1, .1, (0, 0, .3), 'gunmetal')
    A = [(-.36, -.52, .4), (.36, -.52, .4), (.36, .52, .4), (-.36, .52, .4)]
    B = [(-.5, -.72, .98), (.5, -.72, .98), (.5, .72, .98), (-.5, .72, .98)]
    for i in range(4):
        a, b, c, d = (np.array(q) for q in (A[i], A[(i+1) % 4], B[(i+1) % 4], B[i]))
        sheet(lambda u, v: (a+(b-a)*u)*(1-v)+(d+(c-d)*u)*v, 4, 3, 'rust#7a5a48', .035)
    box(.72, 1.04, .04, (0, 0, .39), 'rust#7a5a48'); tube([(*p[:2], .98) for p in B], .03, 'iron', 8, 0, True)
    for i in range(24):
        a, k = i*2.4, math.sqrt(i/24)
        rock(rand(.16, .28), rand(.16, .28), rand(.14, .22), (.38*k*math.cos(a), .58*k*math.sin(a), .8+.2*(1-k)), 'stone#6a6560', sub=1) if i % 4 else rock(.17, .15, .14, (.38*k*math.cos(a), .58*k*math.sin(a), .9+.18*(1-k)), 'gold', sub=1)


@asset('vehicles', 'tram-city-vintage', RL+' open-world-crime-sandbox', 'streetcar trolley public transport')
def _():
    for s in sides():
        box(.08, 9.4, .05, (s*.72, 0, 0), 'steel#8a7468')
    railwheels((-1.6, 1.6), .36)
    g, c = 'paint#2f6a4a', 'paint#f0e6cc'
    box(2.2, 8.0, .3, (0, 0, .5), 'gunmetal'); box(2.3, 8.2, 1.0, (0, 0, .8), g, b=.12); box(2.2, 8.0, .85, (0, 0, 1.8), 'gloss#22384a', b=.05); box(2.3, 8.2, .3, (0, 0, 2.62), c, b=.08); box(1.6, 6.4, .3, (0, 0, 2.9), c, b=.1); box(2.32, 8.22, .06, (0, 0, 1.74), c)
    for s in sides():
        for i in range(8):
            box(.08, .16, .86, (s*1.11, -3.92+i*1.12, 1.79), c)
        box(.05, .9, 1.75, (s*1.15, -3.3, .85), c, b=.01); box(.06, .7, .8, (s*1.155, -3.3, 1.7), 'gloss#22384a')
        for k in sides():
            box(.1, .1, .86, (s*.6, k*4.02, 1.79), c); box(.1, .1, .86, (s*1.08, k*4.0, 1.79), c)
    for k in sides():
        cyl(.16, .08, (0, k*4.12, 1.3), 'glow#fff0c0*1.3', axis='y'); box(.9, .06, .22, (0, k*4.12, 2.65), 'black'); extr([(-.9, .25), (.9, .25), (.7, .6), (-.7, .6)], .1, (0, k*4.2, 0), 'gunmetal')
    text('CITY 7', .14, (0, -4.17, 2.69), 'glow#ffd84a')
    rod((0, .3, 3.2), (0, 2.8, 4.6), .03, 'gunmetal'); cyl(.25, .15, (0, .3, 3.2), 'gunmetal'); cyl(.09, .05, (0, 2.8, 4.6), 'copper', axis='x')


@asset('city', 'railway-crossing-signal', RL, 'level crossing barrier lights')
def _():
    box(.6, .6, .15, m='concrete'); cyl(.06, 3.2, (0, 0, .15), 'white')
    for a in (45, -45):
        with at(0, -.09-.03*(a > 0), 2.9, (0, a, 0)):
            box(1.3, .025, .18, m='white', c=True)
            for s in sides():
                box(.3, .031, .192, (s*.505, 0, 0), 'paint#c8302a', c=True, b=.003)
    for s in sides():
        cyl(.24, .02, (s*.36, -.05, 2.2), 'black', axis='y', seg=28); cyl(.12, .06, (s*.36, -.09, 2.2), 'glow#ff3020*1.4' if s > 0 else 'gloss#5a1410', axis='y', seg=22); rod((0, 0, 2.2), (s*.36, 0, 2.2), .03, 'gunmetal')
    lathe([(0, .16), (.08, .15), (.13, .02), (.14, 0), (0, .02)], (0, 0, 3.35), 'gunmetal', 20)
    with node('barrier', 0, .2, 1.0, (0, 0, 0)):
        box(.3, .3, .5, (0, 0, -.35), 'gunmetal'); box(.5, .2, .3, (-.4, 0, -.15), 'gunmetal')
        for i in range(8):
            box(.5, .06, .12, (.4+i*.5, 0, -.06), 'paint#c8302a' if i % 2 else 'white', b=.004)
        for i in range(3):
            cyl(.04, .06, (1.3+i*1.3, 0, .06), 'glow#ff3020*1.3')


@asset('buildings', 'railway-station-small', RL, 'train platform building')
def _():
    box(12, 5.6, .9, m='brick#9a6a52'); box(12.1, 5.7, .12, (0, 0, .85), 'concrete'); box(12, .3, .02, (0, -2.5, .97), 'paint#e8c040', b=0)
    box(6.4, 3.0, 3.0, (0, 1.1, .97), 'brick', b=.02); gable(6.4, 3.0, 1.5, (0, 1.1, 3.97), 'slate', 'brick', .3, .12)
    with at(0, -.4, .97):
        door(1.2, 2.2, (0, 0, 0), m='enamel#2f5a4a', frame='white'); [window(.9, 1.3, (x, 0, .8), bars=(1, 1), lit='glow#ffe0a0*.4') for x in (-2.4, -1.35, 1.35, 2.4)]
    beam((0, -.3, 3.75), (0, -2.3, 3.45), 7.6, .1, 'paint#2f5a4a')
    for x in (-3.5, -1.2, 1.2, 3.5):
        lathe([(0, 0), (.13, 0), (.07, .15), (.06, 2.2), (.12, 2.4), (0, 2.4)], (x, -2.05, .97), 'paint#2f5a4a', 14)
    for i in range(25):
        extr([(-.15, 0), (.15, 0), (0, -.22)], .03, (-3.65+i*.304, -2.34, 3.42), 'white')
    for x in (-4.8, 4.8):
        rod((x, .8, .97), (x, .8, 3.6), .05, 'blackiron'); ball(.18, (x, .8, 3.75), 'glow#fff0c0*1.1'); [box(1.5, .1, .05, (x*.98, .2+i*.12, 1.4), 'oak') for i in range(4)]
        for s in sides():
            box(.06, .45, .43, (x*.98+s*.6, .38, .97), 'blackiron')
    cyl(.42, .12, (0, -.75, 3.0), 'white', axis='y', seg=32); torus(.42, .05, (0, -.75, 3.0), 'blackiron', axis='y', seg=32, seg2=7); box(.03, .14, .3, (0, -.75, 3.0), 'black'); box(.2, .14, .03, (.09, -.75, 3.0), 'black'); None
    text('STATION', .34, (0, -2.4, 3.62), 'white')


# ---- bedroom and bathroom
BB = HOME+' colony-sim'


@asset('home', 'bathtub-clawfoot', BB, 'bathroom furniture')
def _():
    def f(o):
        return lambda u, v: ((.38-o)*(.72+.28*v)*np.sign(math.cos(u*TAU))*abs(math.cos(u*TAU))**.85, (.82-o)*(.8+.2*v)*np.sign(math.sin(u*TAU))*abs(math.sin(u*TAU))**.85, .16+o*.6+(.46-o*.6)*v**1.3)
    sheet(f(0), 40, 8, 'gloss#f4f4f0', 0); sheet(lambda u, v: f(.04)(1-u, v), 40, 8, 'gloss#fbfbf8', 0)
    for o, z in ((0, .162), (.04, .19)):
        extr([(f(o)(u, 0)[0], f(o)(u, 0)[1]) for u in np.arange(40)/40], .01, (0, 0, z-.006), 'gloss#f8f8f4', 'xy', b=0)
    tube([(f(.02)(u, 1)[0]*1.02, f(.02)(u, 1)[1]*1.02, .625) for u in np.arange(40)/40], .032, 'gloss#fbfbf8', 10, 0, True)
    extr([(f(.05)(u, .72)[0], f(.05)(u, .72)[1]) for u in np.arange(40)/40], .01, (0, 0, .46), 'liquid#8fd0e0', 'xy', b=0)
    for x in sides():
        for y in sides():
            tube([(x*.24, y*.52, .2), (x*.33, y*.6, .13), (x*.3, y*.6, .04)], [.03, .034, .022], 'gold', 9); ball(.035, (x*.3, y*.61, .025), 'gold', s=(1, 1.2, .7))
    tube([(0, .85, 0), (0, .85, .72), (0, .8, .82), (0, .7, .78)], .016, 'gold', 9); [cyl(.022, .03, (s*.07, .85, .74), 'white', axis='x') for s in sides()]
    for i in range(16):
        ball(rand(.03, .06), (rand(-.2, .2), rand(-.55, .3), .475), 'snow', s=(1, 1, .7), seg=10, rows=7)
    ball(.045, (.1, .4, .5), 'gloss#f4c430', s=(.8, 1.1, .8)); ball(.028, (.1, .37, .55), 'gloss#f4c430'); lathe([(.012, 0), (0, .03)], (.1, .345, .548), 'gloss#e8702a', 8, (90, 0, 0))


@asset('home', 'toilet-ceramic', BB, 'bathroom wc')
def _():
    w = 'gloss#f6f6f2'
    loft([[(x*a, y*b+c, z) for x, y in circ(1, 28)] for z, a, b, c in ((0, .12, .2, .02), (.1, .11, .18, .02), (.24, .15, .21, -.02), (.38, .19, .25, -.05), (.4, .19, .25, -.05))], w, sm=3)
    with at(0, -.05, .405):
        extr(np.c_[circ(1, 30)*[.195, .255]], .02, m='gloss#ffffff', plane='xy', b=.006, holes=[circ(1, 26)*[.12, .17]]); extr(circ(1, 26)*[.125, .175], .004, (0, 0, -.004), 'liquid#a8d8e4', 'xy', b=0)
    with node('lid', 0, .19, .43, (-82, 0, 0)):
        extr(circ(1, 30)*[.195, .24]+[0, -.24], .022, m='gloss#ffffff', plane='xy', b=.008)
    box(.4, .18, .36, (0, .33, .42), w, b=.03); box(.43, .21, .035, (0, .33, .78), w, b=.012); cyl(.03, .012, (0, .33, .815), 'chrome'); box(.2, .2, .42, (0, .28, 0), w, b=.03)


@asset('home', 'shower-cabin-glass', BB, 'bathroom')
def _():
    box(.95, .95, .1, m='gloss#f4f4f0', b=.02); box(.8, .8, .01, (0, 0, .095), 'gloss#dfe4e4'); cyl(.05, .008, (0, 0, .104), 'chrome'); box(.95, .04, 2.1, (0, .455, .098), 'marble'); box(.04, .95, 2.1, (-.455, 0, .098), 'marble')
    with node('door', .455, .43, .12):
        box(.02, .86, 1.95, (0, -.43, 0), 'glass'); box(.05, .03, .3, (.0, -.78, .9), 'chrome')
    box(.9, .02, 1.95, (0, -.455, .12), 'glass')
    for x, y in ((.455, -.455), (-.455, -.455), (.455, .455)):
        box(.056, .056, 2.0, (x, y, .096), 'chrome')
    for a, b in (((-.45, -.455, 2.1), (.455, -.455, 2.1)), ((.455, -.455, 2.1), (.455, .45, 2.1))):
        beam(a, b, .045, .045, 'chrome')
    tube([(0, .42, .9), (0, .42, 2.0), (0, .3, 2.08), (0, .2, 2.05)], .012, 'chrome', 9); lathe([(.015, .03), (.1, .008), (.1, 0), (0, 0)], (0, .2, 2.01), 'chrome', 26); box(.24, .05, .05, (0, .41, 1.0), 'chrome', b=.015)
    for s in sides():
        cyl(.025, .04, (s*.14, .41, 1.025), 'chrome', axis='x')
    box(.3, .1, .015, (-.2, .39, 1.3), 'chrome')
    for i, c in enumerate(('#e86aa0', '#4aa8d0')):
        cyl(.025, .13, (-.27+i*.09, .39, 1.315), 'gloss'+c); cyl(.012, .025, (-.27+i*.09, .39, 1.445), 'white')


@asset('home', 'washbasin-mirror', BB, 'bathroom sink vanity')
def _():
    box(.7, .45, .7, (0, 0, .05), 'oak', b=.008); box(.66, .4, .05, m='black'); box(.76, .5, .04, (0, 0, .75), 'marble', b=.006)
    for s in sides():
        box(.33, .015, .62, (s*.172, -.23, .09), 'wood#a87a48', b=.004); ball(.012, (s*.03, -.245, .45), 'brass')
    lathe([(0, 0), (.08, 0), (.17, .07), (.19, .12), (.182, .122), (.15, .07), (.05, .018), (0, .015)], (0, -.02, .79), 'gloss#fbfbf8', 36); tube([(0, .19, .79), (0, .19, 1.0), (0, .13, 1.05), (0, .05, 1.0)], .012, 'chrome', 9); box(.012, .05, .012, (0, .2, 1.03), 'chrome')
    with at(0, .21, 1.6):
        torus(.3, .02, m='brass', axis='y', seg=44, seg2=8); cyl(.295, .012, m='chrome', axis='y', seg=44)
    cup(.03, .09, .004, (.26, .08, .79), 'ceramic#7aa8a8')
    for i, c in enumerate(('#e84a4a', '#4a8ae8')):
        rod((.255+i*.01, .08, .8), (.235+i*.05, .07, .95), .004, 'gloss'+c); box(.012, .01, .03, (.235+i*.05, .066, .94), 'white')
    lathe([(0, 0), (.03, 0), (.03, .09), (.01, .11), (.01, .13), (0, .13)], (-.26, .08, .79), 'gloss#e8c4a8', 18); tube([(-.26, .08, .92), (-.26, .08, .94), (-.26, .04, .94)], .005, 'gold', 6, 0)


@asset('home', 'wardrobe-antique', BB+' survival-horror', 'bedroom furniture closet')
def _():
    m = 'mahogany'
    box(1.3, .6, .12, (0, 0, .08), m); box(1.24, .55, 1.7, (0, 0, .2), m, b=.008); box(1.36, .64, .08, (0, 0, 1.9), m, b=.02); extr(spline([(-.62, 0), (-.35, .06), (0, .2), (.35, .06), (.62, 0)], 4), .05, (0, -.28, 1.97), m)
    for x in sides():
        for y in sides():
            ball(.05, (x*.58, y*.24, .05), m)
        with node('door_l' if x < 0 else 'door_r', x*.61, -.28, .22):
            box(.6, .03, 1.64, (-x*.305, 0, 0), 'wood#8a4630', b=.004)
            for z, h in ((.1, .62), (.84, .7)):
                box(.42, .014, h, (-x*.305, -.018, z), m, b=.006); extr(inset(np.array(rrect(.4, h-.02, .05, 3)), .035), .012, (-x*.305, -.024, z+h/2), 'wood#8a4630', b=.004)
            torus(.02, .004, (-x*.56, -.03, .78), 'brass', axis='y', seg=16, seg2=6)


@asset('home', 'bunk-bed-kids', BB, 'bedroom furniture children')
def _():
    for x in sides():
        for y in sides():
            box(.08, .08, 1.7, (x*.48, y*.98, 0), 'pine')
        for z in (.3, 1.15):
            box(.03, 1.9, .14, (x*.48, 0, z), 'pine')
    for k, (z, c) in enumerate(((.32, '#3f7fc0'), (1.17, '#e0703a'))):
        box(.92, 1.9, .04, (0, 0, z), 'pine'); box(.9, 1.86, .15, (0, 0, z+.04), 'white', b=.04); box(.94, 1.3, .08, (0, -.27, z+.15), 'cloth'+c, b=.035); box(.55, .34, .1, (0, .72, z+.18), 'cloth#f4f1ea', b=.045)
        extr(star(5, .13, .055), .012, (0, -.3, z+.226), 'cloth#f4e06a', 'xy')
    for s in sides():
        for z in (.55, 1.4, 1.58):
            box(.9, .03, .07, (0, s*.98, z), 'pine')
    box(.03, 1.3, .07, (.48, .25, 1.52), 'pine')
    for s in sides():
        beam((.54, -.6+s*.18, 0), (.54, -.6+s*.18, 1.6), .035, .06, 'pine', (1, 0, 0))
    for i in range(5):
        box(.05, .36, .05, (.545, -.6, .22+i*.27), 'pine')


@asset('home', 'dressing-table-mirror', BB+' visual-novel', 'bedroom furniture vanity')
def _():
    w = 'white'
    box(1.1, .45, .04, (0, 0, .72), w, b=.01); box(1.04, .4, .14, (0, 0, .58), w)
    for x in sides():
        for y in sides():
            lathe([(0, 0), (.015, 0), (.02, .1), (.03, .5), (.025, .54), (0, .58)], (x*.48, y*.16, 0), w, 14)
    for i in range(3):
        box(.3, .015, .1, ((i-1)*.34, -.205, .6), 'paint#f4f0ea', b=.004); ball(.012, ((i-1)*.34, -.22, .65), 'gold')
    for k, (x, a, W, H) in enumerate(((0, 0, .5, .72), (-.4, 28, .26, .6), (.4, -28, .26, .6))):
        with at(x, .17-.06*(k > 0), .77, (0, 0, a)):
            o = np.vstack([[(-W/2, 0), (W/2, 0)], [(W/2*math.cos(t), H-.12+.12*math.sin(t)) for t in np.linspace(0, math.pi, 14)]])
            extr(o, .03, m='gold', b=.006); extr(inset(o, .028), .034, m='chrome', b=0)
    with at(0, -.48, 0):
        cyl(.17, .08, (0, 0, .38), 'cloth#d88aa0', b=.03); legs(.28, .28, .38, .03, w)
    lathe([(0, 0), (.02, 0), (.028, .03), (.01, .05), (.012, .07), (0, .08)], (-.38, -.08, .76), 'gem#e8a0c0', 16); lathe([(0, 0), (.028, 0), (.028, .035), (0, .04)], (-.29, -.1, .76), 'gold', 18); [box(.02, .02, .06, (.36+i*.03, -.08, .76), 'gloss'+c, b=.006) for i, c in enumerate(('#c42a4a', '#e86a8a'))]


@asset('home', 'cot-baby-mobile', BB, 'bedroom nursery crib furniture')
def _():
    w = 'white'
    for x in sides():
        for y in sides():
            box(.05, .05, .95, (x*.33, y*.62, 0), w); ball(.035, (x*.33, y*.62, .97), 'pine')
        for z in (.3, .86):
            box(.04, 1.22, .05, (x*.33, 0, z), w)
        for i in range(11):
            rod((x*.33, -.5+i*.1, .32), (x*.33, -.5+i*.1, .88), .01, w, seg=7)
        for z in (.3, .86):
            box(.64, .04, .05, (0, x*.62, z), w)
        for i in range(5):
            rod((-.2+i*.1, x*.62, .32), (-.2+i*.1, x*.62, .88), .01, w, seg=7)
    box(.62, 1.2, .03, (0, 0, .3), 'pine'); box(.6, 1.18, .1, (0, 0, .33), 'cloth#f4f1ea', b=.03); box(.62, .7, .05, (0, -.2, .42), 'cloth#a8d0e0', b=.022); box(.36, .24, .06, (0, .42, .42), 'cloth#f8e8b0', b=.028)
    tube([(0, .64, .85), (0, .66, 1.45), (0, .45, 1.65), (0, .1, 1.62)], .012, w, 8); cyl(.05, .02, (0, .1, 1.55), 'pine')
    for i, c in enumerate(('#f0c040', '#e87a8a', '#7ac0d8', '#a8d07a')):
        a = i*TAU/4+.4
        x, y = .17*math.cos(a), .1+.17*math.sin(a)
        rod((0, .1, 1.56), (x, y, 1.55), .005, 'pine'); rod((x, y, 1.55), (x, y, 1.36), .002, 'rope', seg=4); extr(star(5, .05, .025), .02, (x, y, 1.33), 'cloth'+c, rot=(0, 0, i*30))


@asset('home', 'vacuum-cleaner-upright', BB+' job-simulator', 'cleaning appliance')
def _():
    box(.32, .3, .09, (0, -.05, .02), 'gloss#c8322a', b=.035); box(.3, .02, .03, (0, -.205, .03), 'black')
    for s in sides():
        cyl(.05, .03, (s*.15, .08, .05), 'black', axis='x')
    with at(0, .06, .08, (-14, 0, 0)):
        cyl(.065, .3, (0, 0, .05), 'glass'); cyl(.05, .18, (0, 0, .06), 'cloth#8a8278'); lathe([(.07, 0), (.075, .08), (.05, .14), (.03, .16), (0, .16)], (0, 0, .35), 'gloss#c8322a', 26); torus(.067, .008, (0, 0, .05), 'gloss#c8322a', seg=26, seg2=7); rod((0, .02, .48), (0, .02, 1.05), .015, 'chrome'); tube([(0, .02, 1.03), (0, .03, 1.15), (0, -.03, 1.22), (0, -.07, 1.15), (0, -.02, 1.08)], .015, 'black', 9); tube([(.06, .03, .1), (.12, .08, .4), (.05, .08, .7), (0, .03, .82)], .016, 'rubber#5a5f66', 9)


@asset('home', 'laundry-basket-iron', BB+' job-simulator', 'ironing board washing')
def _():
    with at(0, 0, .82):
        extr(spline([(-.17, .6), (.17, .6), (.19, .2), (.18, -.2), (.1, -.5), (0, -.64), (-.1, -.5), (-.18, -.2), (-.19, .2)], 4, True), .035, m='cloth#7aa8c8', plane='xy', b=.012)
    for a, b in (((-.14, .42, 0), (-.1, -.3, .82)), ((.14, .42, 0), (.1, -.3, .82)), ((0, -.42, 0), (0, .4, .82))):
        rod(a, b, .012, 'steel')
    rod((-.2, .42, .012), (.2, .42, .012), .012, 'steel'); rod((-.16, -.42, .012), (.16, -.42, .012), .012, 'steel')
    with at(0, .28, .857, (0, 0, 15)):
        extr(spline([(-.055, .11), (.055, .11), (.06, .02), (0, -.13), (-.06, .02)], 4, True), .015, m='chrome', plane='xy'); extr(spline([(-.05, .105), (.05, .105), (.052, .02), (0, -.1), (-.052, .02)], 4, True), .035, (0, 0, .015), 'gloss#3f8ac0', 'xy', b=.012); tube([(0, .09, .05), (0, .08, .1), (0, -.03, .1), (0, -.06, .05)], .012, 'gloss#3f8ac0', 9)
    with at(.55, .05, 0):
        lathe([(0, 0), (.18, 0), (.25, .32), (.24, .32), (.17, .015), (0, .015)], m='plastic#e8e4da', seg=30); torus(.25, .015, (0, 0, .32), 'plastic#e8e4da', seg=30, seg2=7)
        for i in range(9):
            blob(.11, (.12*math.cos(i*2.4), .12*math.sin(i*2.4), .3+.02*(i % 3)), 'cloth'+pick('#e86a6a', '#6a9ae0', '#f4f0e4', '#e8c04a', '#7ab88a'), (1.2, 1, .7), n=.2, sub=2)


# ---- strange plants
AL = 'space-exploration survival-crafting open-world-adventure metroidvania'
TE = '#2fc8b8'


@asset('nature', 'alien-tree-spiral', AL, 'plant flora extraterrestrial')
def _():
    q = [(.35*math.cos(t)*(1-t/16), .35*math.sin(t)*(1-t/16), 3.2*t/13) for t in np.linspace(0, 13, 60)]
    tube(q, list(np.linspace(.2, .06, 60)), 'bark#5a4a78', 12, 0); lathe([(0, 0), (.6, 0), (.35, .1), (.2, .3), (0, .3)], (.3, 0, 0), 'bark#5a4a78', 16, sm=2, flute=(6, .12))
    for i in range(9):
        p = np.array(q[12+i*5])
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), .35])
        e = p+d*(.75-.05*i)
        tube([p, p+d*.35+[0, 0, .1], e], [.05, .035, .02], 'bark#5a4a78', 7); ball(.2-.012*i, tuple(e), 'gem#ff7ac8', s=(1, 1, .8), seg=18, rows=12); torus(.17-.01*i, .018, tuple(e), 'glow#ffd0f0*1.2', seg=24, seg2=6)
    ball(.28, (0, 0, 3.35), 'gem#ff7ac8', seg=22, rows=14); torus(.27, .025, (0, 0, 3.35), 'glow#ffd0f0*1.2', seg=30, seg2=6)


@asset('nature', 'giant-mushroom-glowing', AL, 'fungus plant fantasy cave')
def _():
    tube([(0, 0, 0), (.05, 0, .8), (-.05, 0, 1.6), (0, 0, 2.1)], [.32, .2, .17, .24], 'plaster#d8d0c0', 18, 4); lathe([(0, .55), (.5, .48), (.95, .22), (1.15, -.1), (1.1, -.16), (.7, -.02), (.2, .06), (0, .06)], (0, 0, 2.1), 'gloss#4a3fc0', 36, sm=2)
    for i in ring(30, .0):
        beam((.25, 0, 2.13), (1.06, 0, 1.97), .012, .07, 'glow#6ff0e0*.7')
    for i in range(16):
        a, r = i*2.4, .25+.75*math.sqrt(i/16)*.95
        z = np.interp(r, [0, .5, .95, 1.15], [.55, .48, .22, -.1])
        ball(.07+.03*(i % 3), (r*math.cos(a), r*math.sin(a), 2.1+z-.01), 'glow#6ff0e0*1.1', s=(1, 1, .4), rot=(-40*r*math.sin(a), 40*r*math.cos(a), 0), seg=12, rows=6)
    for x, y, h in ((.6, -.3, .55), (-.55, -.35, .75), (-.4, .5, .45)):
        tube([(x, y, 0), (x*1.05, y, h*.6), (x*1.1, y, h)], [.06, .045, .05], 'plaster#d8d0c0', 10); lathe([(0, .2), (.15, .14), (.24, 0), (.1, .02), (0, .02)], (x*1.1, y, h-.03), 'gloss#4a3fc0', 20, sm=2)


@asset('nature', 'pitcher-plant-alien', AL, 'plant flora carnivorous')
def _():
    for i in range(8):
        leaf(.7, .16, (0, 0, .02), 'leaf#3a7a6a', (0, -30, i*45+10), droop=.7, t=.006)
    for k, (a, h, s) in enumerate(((-80, .9, 1), (40, .65, .8), (160, .75, .85))):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        p = d*.35+[0, 0, .05]
        tube([(0, 0, .05), tuple(d*.15+[0, 0, .1]), tuple(p+[0, 0, .1])], .03, 'leaf#3a7a6a', 8)
        with at(*p, (0, 0, a+90), s):
            lathe([(0, 0), (.08, .03), (.15, .2), (.14, .45), (.12, .6), (.18, .72), (.2, .74), (.15, .7), (.1, .6), (.11, .3), (0, .25)], m='gloss#c84a8a', seg=26, sm=2, flute=(8, .02)); torus(.18, .028, (0, 0, .73), 'gloss#f0d04a', seg=30, seg2=9); cyl(.115, .02, (0, 0, .5), 'glow#a8ff5a*.9', seg=22)
            sheet(lambda u, v: ((u-.5)*.34*math.sin(math.pi*(v*.8+.2)), .17-.3*v, .75+.26*math.sin(v*2.2)), 8, 8, 'leaf#8a3a7a', .012)
            for q in range(5):
                ball(.012, (.05*(q-2), -.198, .69-.02*abs(q-2)), 'glow#a8ff5a*1.2', seg=8, rows=5)


@asset('nature', 'crystal-flower-cluster', AL+' match-3', 'plant flora gem')
def _():
    rock(.7, .6, .2, m='stone#3f3a52', sub=2)
    for k, (x, y, h, c) in enumerate(((0, 0, .75, '#7a5af0'), (.2, -.1, .5, '#f05a9a'), (-.2, .05, .55, '#4ac0f0'), (.02, .2, .4, '#f0a83a'))):
        tube([(x, y, .12), (x*1.3, y*1.3, h*.6), (x*1.5, y*1.5, h)], .014, 'leaf#5a8a8a', 7)
        with at(x*1.5, y*1.5, h):
            for i in ring(6, .02):
                crystal(.032, .2, (0, 0, 0), 'gem'+c, (0, 52, 0), n=5, tip=.5)
            crystal(.03, .16, (0, 0, 0), 'glow#fff4d0*1.1', n=5)
        for s in sides():
            leaf(.14, .04, (x*1.2, y*1.2, h*.4), 'leaf#5a8a8a', (0, -35, s*70+k*40), t=.003)


@asset('nature', 'tentacle-weed-purple', AL+' survival-horror', 'plant flora creepy')
def _():
    lathe([(0, 0), (.5, 0), (.35, .15), (.15, .25), (0, .25)], m='skin#4a2a5a', seg=24, sm=2, flute=(6, .1))
    for i in range(11):
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), 0])
        n = np.array([-d[1], d[0], 0])*(1 if i % 2 else -1)
        h = rand(.7, 1.5)
        q = spline([d*.1+[0, 0, .15], d*.25+[0, 0, h*.4], d*.2+n*.12+[0, 0, h*.75], d*.4+n*.05+[0, 0, h], d*.52-n*.06+[0, 0, h*.88]], 4)
        r = np.linspace(.06, .008, len(q))
        tube(q, list(r), 'skin#8a4aa8', 9, 0)
        for j in range(3, len(q)-2, 2):
            ball(r[j]*.45, tuple(q[j]+d*r[j]*.85), 'glow#d8a0ff*.9', s=(.7, .7, 1), seg=7, rows=5)


@asset('nature', 'pod-plant-hatching', AL+' survival-horror tower-defense', 'egg alien flora')
def _():
    lathe([(0, 0), (.6, 0), (.45, .08), (0, .12)], m='soil#4a4038', seg=20, flute=(5, .08))
    for i in range(7):
        a = i*.9
        tube([(0, 0, .1), (.35*math.cos(a), .35*math.sin(a), .16), (.75*math.cos(a+.2), .7*math.sin(a+.2), .02)], [.06, .05, .015], 'bark#4a5a3a', 7)
    lathe([(0, .05), (.2, .1), (.33, .4), (.3, .75), (.2, .95), (.12, .96), (.2, .7), (.18, .4), (0, .3)], m='skin#6a8a4a', seg=32, sm=2, flute=(8, .04)); cyl(.17, .02, (0, 0, .7), 'glow#c8ff4a*1.2', seg=20)
    for i in ring(4, .13, 45):
        loft([[(.02*k+x, y*.1*k, z) for x, y in circ(1, 6)*[.02, 1]]+[] for x, z, k in ((0, .9, 1.0), (.1, 1.05, .95), (.22, 1.12, .6), (.32, 1.08, .1))], 'skin#6a8a4a', sm=3)
    for i in range(12):
        a, z = i*2.4, .2+.6*(i/12)
        r = np.interp(z, [.1, .4, .75, .95], [.22, .34, .31, .21])
        ball(.03, (r*math.cos(a), r*math.sin(a), z), 'glow#c8ff4a*.9', s=(1, 1, .7), seg=9, rows=6)


@asset('nature', 'fern-giant-prehistoric', AL+' walking-sim', 'plant jungle jurassic')
def _():
    tube([(0, 0, 0), (.02, 0, .4), (0, 0, .8)], [.16, .12, .14], 'bark#5a4430', 12)
    for i in range(24):
        a, z = i*2.4, .1+.65*i/24
        with at(0, 0, z, (0, 0, math.degrees(a))):
            box(.05, .06, .05, (.12, 0, 0), 'bark#4a3626', (0, -30, 0))
    for i in range(13):
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), 0])
        k = 1-.3*(i/13)
        plume([d*.05+[0, 0, .78], d*.45*k+[0, 0, 1.2+.02*i], d*1.0*k+[0, 0, 1.2+.03*i], d*1.45*k+[0, 0, .85+.04*i]], .27, 22, 'leaf', ('#2f6a2f', '#8ac04f'), .024, .3, .3, (.02, .004), 'leaf#5a7a3a')
    for i in range(3):
        a = i*2.1
        tube([(.04*math.cos(a), .04*math.sin(a), .8), (.06*math.cos(a), .06*math.sin(a), 1.15), (.12*math.cos(a), .12*math.sin(a), 1.25), (.13*math.cos(a), .13*math.sin(a), 1.17), (.09*math.cos(a), .09*math.sin(a), 1.17)], [.02, .018, .022, .018, .01], 'leaf#8aa84a', 7)


@asset('nature', 'coral-reef-colourful', AL+' fishing', 'underwater sea plant')
def _():
    rock(1.5, 1.1, .3, m='stone#7a7468', cuts=20)
    for x, y, c, h, n in ((-.45, .1, '#e8504a', .75, 9), (.42, .15, '#f0a03a', .6, 8)):
        with at(x, y, .2):
            branches(h, .05, 1, n, m='skin'+c, spread=36, up=.7, gnarl=.05, start=.25, ratio=.65)
    sheet(lambda u, v: ((u-.5)*.75*(.25+.75*v)+.0, .28+.05*math.sin(u*9), .25+.65*v*(1-.4*(2*u-1)**2)), 18, 8, 'skin#a84ac0', .02)
    for i in range(9):
        a = i*2.4
        x, y, h = .1+.12*math.cos(a), -.22+.1*math.sin(a), rand(.15, .38)
        lathe([(0, 0), (.035, 0), (.045, h), (.032, h+.01), (.025, h*.6), (0, h*.6)], (x, y, .2), 'skin#4ac0b0', 11)
    blob(.2, (-.15, -.28, .3), 'skin#e8c84a', (1.2, 1, .75), n=.03, freq=2)
    for i in range(26):
        a, e = i*2.4, 1.2*i/26
        ball(.018, (-.15+.23*math.cos(a)*math.cos(e), -.28+.19*math.sin(a)*math.cos(e), .3+.15*math.sin(e)), 'skin#c89a2a', seg=6, rows=4)
    for i in range(12):
        x, y = .5+rand(-.1, .1), -.2+rand(-.1, .1)
        tube([(x, y, .15), (x+.03*math.sin(i), y, .35), (x+.06*math.sin(i*2), y, .5)], [.014, .012, .008], 'skin#f08ab0', 6); ball(.014, (x+.06*math.sin(i*2), y, .5), 'skin#fbd0e0', seg=7, rows=5)


@asset('nature', 'vine-wall-overgrown', AL+' dungeon-crawler', 'ivy ruin plant jungle')
def _():
    for r in range(6):
        for c in range(4):
            if r > 3 and c > 3-(r-3):
                continue
            box(.6 if c+(r % 2) else .3, .4+rand(-.03, .03), .33, (-1.05+c*.62+(.15 if r % 2 else 0), 0, r*.345), 'stone#8a8578', b=.03)
    for i in range(9):
        x = -1.15+i*.26
        h = 2.0 if x < .2 else 1.5
        q = [(x+.12*math.sin(z*3+i), -.23-.02*math.sin(z*5), z) for z in np.linspace(.0, h*rand(.7, 1), 9)]
        tube(q, [.022, .012, .005], 'bark#4a4a2a', 6, 2)
        for p in spline(q, 4):
            for s in sides():
                if rand() < .75:
                    leaf(rand(.1, .16), .09, (p[0], p[1]-.01, p[2]), 'leaf'+pick('#3f7a34', '#5a9a42', '#2f6a30'), (rand(-30, 30), 40, -90+s*rand(20, 60)), droop=.3, t=0)
    for i in range(6):
        ball(.045, (rand(-1, .4), -.27, rand(.3, 1.7)), 'leaf#e84a8a', s=(1, .7, 1), seg=8, rows=6)
    for i in range(8):
        tuft(14, .3, .02, .07, at_=(-1.2+i*.32, -.35, 0))


@asset('nature', 'thorn-bramble-barrier', AL+' tower-defense dungeon-crawler', 'hazard plant spikes')
def _():
    for i in range(9):
        t = i/8
        q = [(-1.2+rand(0, .5), rand(-.3, .3), 0)]
        for k in range(4):
            q.append((-1.0+k*.55+rand(-.2, .2), rand(-.35, .35), rand(.2, 1.1)))
        q.append((1.2-rand(0, .4), rand(-.3, .3), 0))
        r = rand(.03, .055)
        P = spline(q, 7)
        tube(P, r, 'bark#4a3040', 8, 0)
        for j in range(2, len(P)-2, 2):
            d = S.rng.normal(size=3); d /= np.linalg.norm(d)
            rod(tuple(P[j]), tuple(P[j]+d*r*3.6), r*.55, 'bone#c8a890', .001, 5)
    for i in range(6):
        ball(.05, (rand(-.9, .9), rand(-.3, .3), rand(.3, .9)), 'gloss#7a1f3a', seg=10, rows=7)
