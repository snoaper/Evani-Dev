"""Batch 6: energy weapons."""
from batch_06_parts import *  # noqa: F401,F403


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
