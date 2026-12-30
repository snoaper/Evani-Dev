"""Batch 9: hospital, neon city, camping, sports and gym, pets."""
from families import *  # noqa: F401,F403

MD = 'tycoon life-sim job-simulator'


def split(P, z, up):
    """The part of an outline above (up=1) or below (up=-1) a height."""
    out = []
    P = np.asarray(P, float)
    for a, b in zip(P, np.roll(P, -1, 0)):
        if (a[1]-z)*up >= 0:
            out.append(a)
        if (a[1]-z)*(b[1]-z) < 0:
            out.append(a+(b-a)*(z-a[1])/(b[1]-a[1]))
    return np.array(out)


# ---- hospital
@asset('home', 'hospital-bed-adjustable', MD+' survival-horror', 'medical ward patient')
def _():
    w, st = 'plastic#e4eaec', 'chrome'
    for x in sides():
        for y in sides():
            torus(.055, .022, (x*.4, y*.85, .078), 'rubber', axis='x', seg=18, seg2=8); rod((x*.4, y*.85, .08), (x*.4, y*.85, .32), .022, st)
        beam((x*.4, -.95, .33), (x*.4, .95, .33), .04, .06, st); [rod((x*.47, -.35+i*.22, .5), (x*.47, -.35+i*.22, .85), .01, st) for i in range(5)]; tube([(x*.47, -.42, .5), (x*.47, -.42, .85), (x*.47, .6, .85), (x*.47, .6, .5)], .014, st, 8, 2)
    beam((-.3, -.5, .12), (.3, .5, .12), .05, .05, st); box(.86, 1.2, .05, (0, -.38, .42), w); box(.84, 1.18, .12, (0, -.38, .47), 'cloth#cfe4ea', b=.04); box(.9, .85, .05, (0, -.52, .575), 'cloth#6aa8c0', b=.022)
    with node('backrest', 0, .2, .44, (32, 0, 0)):
        box(.86, .8, .05, (0, .4, -.02), w); box(.84, .78, .12, (0, .4, .03), 'cloth#cfe4ea', b=.04); box(.55, .32, .1, (0, .56, .14), 'white', b=.045)
    box(.94, .05, .5, (0, -1.02, .4), w, b=.02); box(.94, .05, .62, (0, .98, .45), w, b=.02); box(.2, .01, .28, (0, -1.052, .52), 'white'); [box(.14, .004, .008, (0, -1.058, .56+i*.04), 'black', b=0) for i in range(5)]


@asset('home', 'iv-drip-stand', MD+' survival-horror', 'medical hospital infusion')
def _():
    for i in ring(5, 0, 18):
        beam((0, 0, .1), (.3, 0, .06), .03, .03, 'chrome'); torus(.022, .012, (.3, 0, .034), 'black', axis='y', seg=14, seg2=6)
    cyl(.014, 1.85, (0, 0, .08), 'chrome'); [tube([(0, 0, 1.92), (s*.14, 0, 1.94), (s*.17, 0, 1.9), (s*.19, 0, 1.94)], .007, 'chrome', 7) for s in sides()]
    loft([[(x*w-.17, y*.028*(w/.065), z) for x, y in rrect(2, 2, .9, 3)] for z, w in ((1.52, .03), (1.55, .065), (1.82, .065), (1.87, .04))], 'gem#d8ecf4'); box(.09, .004, .12, (-.17, -.033, 1.62), 'white', b=0); box(.05, .006, .012, (-.17, -.034, 1.71), 'paint#3a7ac0', b=0)
    cyl(.012, .07, (-.17, 0, 1.44), 'glass'); tube([(-.17, 0, 1.44), (-.16, -.02, 1.2), (-.05, -.08, .9), (.06, -.12, .6), (.18, -.2, .8), (.24, -.26, .95)], .004, 'gem#d8ecf4', 6)
    box(.14, .1, .2, (0, -.06, 1.12), 'plastic#e4eaec', b=.015); box(.1, .008, .06, (0, -.113, 1.23), 'glow#5ae0a0*.9', b=0); [cyl(.01, .008, (-.03+i*.03, -.113, 1.17), 'gloss'+c, axis='y') for i, c in enumerate(('#3a9a4a', '#f0b030', '#d03030'))]


@asset('home', 'first-aid-kit-open', MD+' survival-crafting extraction-shooter', 'medical bandage health')
def _():
    r = 'plastic#c8262a'
    box(.36, .24, .01, m=r); [box(.36, .01, .09, (0, s*.115, 0), r, b=.003) for s in sides()]; [box(.01, .24, .09, (s*.175, 0, 0), r, b=.003) for s in sides()]
    with node('lid', 0, .12, .092, (-105, 0, 0)):
        box(.36, .24, .012, (0, -.12, .035), r, b=.004); [box(.36, .01, .036, (0, -.12+s*.115, 0), r, b=.003) for s in sides()]; [box(.01, .24, .036, (s*.175, -.12, 0), r, b=.003) for s in sides()]; box(.1, .03, .008, (0, -.12, .028), 'white', b=0); box(.03, .1, .009, (0, -.12, .0275), 'white', b=0)
    for i in range(3):
        with at(-.12, -.06+i*.06, .035):
            cyl(.026, .05, m='cloth#f4f0e8', axis='x', c=True); cyl(.01, .052, m='cloth#d8d0c0', axis='x', c=True)
    lathe([(0, 0), (.022, 0), (.022, .07), (.01, .08), (.01, .09), (0, .09)], (-.03, .06, .01), 'gem#a85a1a', 18); cyl(.012, .02, (-.03, .06, .098), 'white'); box(.07, .1, .035, (.04, -.05, .01), 'paper#f0f4f4', (0, 0, 8)); box(.04, .012, .036, (.04, -.05, .0105), 'paint#c8262a', (0, 0, 8), b=0); box(.012, .04, .0365, (.04, -.05, .0105), 'paint#c8262a', (0, 0, 8), b=0)
    with at(.12, 0, .05, (0, 0, 20)):
        cyl(.012, .1, m='gem#d8ecf4', axis='y'); cyl(.0095, .05, (0, .02, 0), 'liquid#4ac0e0', axis='y'); rod((0, -.05, 0), (0, -.09, 0), .0012, 'chrome'); rod((0, .05, 0), (0, .085, 0), .004, 'white'); cyl(.012, .004, (0, .087, 0), 'white', axis='y')
    with at(.03, .06, .03, (0, 0, 75)):
        [extr([(-.005, 0), (.005, 0), (.001, .06), (-.003, .06)], .002, (s*.002, 0, s*.0012), 'steel', 'xy', b=0, rot=(0, 0, s*8)) for s in sides()]; [torus(.013, .003, (s*.013, -.02, 0), 'steel', seg=16, seg2=6) for s in sides()]


@asset('home', 'ecg-monitor-cart', MD, 'medical heart screen hospital')
def _():
    w = 'plastic#dfe6e8'
    for x in sides():
        for y in sides():
            torus(.035, .015, (x*.2, y*.17, .05), 'rubber', axis='x', seg=16, seg2=7); rod((x*.2, y*.17, .06), (x*.2, y*.17, .95), .012, 'chrome')
    [box(.46, .4, .02, (0, 0, z), w) for z in (.18, .55, .94)]; box(.34, .28, .14, (0, 0, .57), 'plastic#8a9aa4', b=.015); [cyl(.018, .012, (-.1+i*.07, -.145, .64), 'black', axis='y') for i in range(4)]; box(.3, .26, .1, (0, 0, .2), 'plastic#3a5a7a', b=.01)
    with at(0, 0, .96, (-6, 0, 0)):
        box(.42, .2, .34, m=w, b=.03); box(.35, .01, .25, (0, -.1, .06), 'black', b=.003)
        Y = -.107
        q = [(-.16, .25)]
        for i in range(3):
            x = -.14+i*.1
            q += [(x, .25), (x+.012, .262), (x+.024, .25), (x+.032, .24), (x+.04, .298), (x+.05, .222), (x+.058, .25), (x+.075, .258), (x+.088, .25)]
        tube([(x, Y, z) for x, z in q], .0025, 'glow#4aff7a*1.8', 4, 0); tube([(-.16+.32*t, Y, .17+.016*math.sin(t*26)) for t in np.linspace(0, 1, 40)], .002, 'glow#4ac0ff*1.7', 4, 0); text('72', .05, (.11, Y, .08), 'glow#ffe04a*1.6', t=.003); [cyl(.012, .01, (-.14+i*.035, -.105, .035), 'gloss'+c, axis='y') for i, c in enumerate(('#d03030', '#3a9a4a', '#3a7ac0'))]
    tube([(.2, -.05, 1.05), (.32, -.1, .9), (.3, -.12, .6), (.4, -.15, .35)], .006, 'rubber', 6)


@asset('home', 'dentist-chair', MD+' survival-horror', 'medical clinic teeth')
def _():
    c, w = 'plastic#3a9a9a', 'plastic#e8eeee'
    lathe([(0, 0), (.3, 0), (.28, .05), (.1, .09), (.09, .4), (0, .4)], m=w, seg=30); box(.3, .5, .1, (0, 0, .38), w, b=.03)
    f = lambda a, b, wd: None
    for a, b, wd in (((.0, -.3, .52), (0, .28, .5), .5), ((0, .28, .52), (0, .82, 1.02), .46), ((0, -.3, .52), (0, -.85, .3), .42), ((0, .8, 1.04), (0, 1.0, 1.24), .26)):
        beam(a, b, wd, .11, c, (0, 0, 1))
    [tube([(s*.25, .15, .5), (s*.33, .15, .6), (s*.33, .1, .7)], .02, w, 8) for s in sides()]; [box(.08, .34, .05, (s*.33, 0, .7), c, b=.022) for s in sides()]
    tube([(.35, .5, 0), (.55, .5, .4), (.6, .5, 1.6), (.45, .2, 1.95), (.1, .1, 1.9)], .025, w, 9); lathe([(0, .06), (.09, .05), (.14, 0), (.12, .0), (0, .03)], (.05, .1, 1.82), w, 24, (12, 0, 0)); cyl(.09, .01, (.05, .1, 1.815), 'glow#fff8e8*1.7', rot=(12, 0, 0))
    tube([(-.35, .3, .3), (-.6, .2, .6), (-.55, -.1, .92)], .02, w, 8); box(.36, .26, .03, (-.5, -.15, .92), 'chrome', b=.01); [rod((-.62+i*.06, -.24, .955), (-.62+i*.06, -.07, .955), .005, 'chrome', .002) for i in range(5)]; cyl(.16, .02, (.45, .35, .7), 'gloss#ffffff')


@asset('home', 'x-ray-lightbox-wall', MD, 'medical bones screen hospital')
def _():
    box(1.1, .1, .7, m='plastic#dfe6e8', b=.02); box(1.0, .02, .58, (0, -.05, .06), 'glow#dff4ff*.9', b=0)
    for x in sides():
        with at(x*.24, -.065, .09):
            box(.42, .006, .52, m='gloss#1a2a3a', b=0); B = 'glow#c8e4f4*.9'
            if x < 0:
                ball(.09, (0, -.004, .38), B, s=(.85, .05, 1), seg=20, rows=12); [ball(.024, (s*.033, -.008, .37), 'gloss#1a2a3a', s=(1, .15, 1), seg=12, rows=8) for s in sides()]; ball(.055, (0, -.004, .29), B, s=(1, .06, .7), seg=16, rows=10); [box(.03, .008, .022, (0, -.004, .06+i*.029), B, b=.003) for i in range(6)]; [tube([(0, -.004, .19-.028*i), (s*.09, -.004, .2-.028*i), (s*.13, -.004, .16-.028*i)], .0055, B, 5, 4) for s in sides() for i in range(5)]
            else:
                [box(.022, .008, .16, (s*.022, -.004, .03), B, b=.003) for s in sides()]; [ball(.017, (-.045+i*.03, -.004, .215+.01*(i % 2)), B, s=(1, .2, 1), seg=10, rows=7) for i in range(4)]
                for i in range(5):
                    a = (i-2)*.23+(-.35 if i == 0 else 0); L = (.17, .235, .255, .235, .19)[i]
                    [rod((math.sin(a)*(.04+L*p), -.004, .22+math.cos(a)*(.0+L*p)), (math.sin(a)*(.04+L*q), -.004, .22+math.cos(a)*L*q), .008, B, .007, 7) for p, q in ((.05, .4), (.46, .7), (.75, .95))]
    [cyl(.012, .01, (.45+i*.03, -.053, .025), 'gloss'+c, axis='y') for i, c in enumerate(('#3a9a4a', '#d03030'))]


@asset('home', 'stethoscope-clipboard', MD, 'medical doctor tools')
def _():
    box(.23, .32, .006, m='wood#a87848', b=.002); box(.21, .28, .003, (0, -.01, .006), 'white', b=0); box(.1, .03, .012, (0, .145, .006), 'chrome', b=.004); [box(.16, .004, .001, (0, .08-i*.024, .009), 'black', b=0) for i in range(7)]; box(.03, .01, .0015, (-.075, .108, .009), 'paint#c8262a', b=0); box(.01, .03, .0016, (-.075, .108, .009), 'paint#c8262a', b=0)
    c = 'rubber#2a5a9a'
    tube([(-.06, .16, .02), (-.1, .06, .016), (-.06, -.04, .016), (.02, -.08, .016), (.08, -.04, .016), (.09, .04, .016), (.05, .08, .016)], .005, c, 8); [tube([(-.06, .16, .02), (-.06+s*.03, .22, .02), (-.06+s*.05, .29, .03), (-.06+s*.03, .34, .05)], .004, 'chrome', 7) for s in sides()]; [ball(.008, (-.06+s*.028, .345, .052), 'black', seg=10, rows=7) for s in sides()]
    lathe([(0, 0), (.021, 0), (.023, .005), (.01, .01), (.009, .018), (0, .02)], (.045, .085, .01), 'chrome', 26); rod((.15, -.1, .006), (.18, .06, .006), .005, 'gloss#1a4a8a')


@asset('home', 'medicine-bottles-pills', MD+' survival-crafting', 'pharmacy tablets health')
def _():
    for x, y, r, h, c, n in ((-.05, .02, .024, .07, 'gem#e0802a', 1), (.02, .035, .03, .09, 'gem#e0802a', 1), (.085, .015, .022, .06, 'plastic#f4f4f0', 0)):
        with at(x, y, 0):
            lathe([(0, .001), (r, .001), (r, h), (r*.85, h+.006), (0, h+.006)], m=c, seg=26); cyl(r*1.05, .018, (0, 0, h+.004), 'white', seg=26); cyl(r*1.012, h*.5, (0, 0, h*.22), 'paper#f8f8f4', seg=26); box(r*.9, .002, .006, (0, -r*1.02, h*.55), 'paint#3a7ac0', b=0)
    for i in range(9):
        a = i*2.4
        with at(-.02+.045*math.sqrt(i/9)*math.cos(a), -.05+.03*math.sqrt(i/9)*math.sin(a), .005, (0, 0, i*50)):
            if i % 3 == 0:
                cyl(.007, .004, (0, 0, -.004), 'gloss#f0c0d0', b=.0015)
            else:
                [(ball(.0042, (s*.005, 0, 0), m_, seg=10, rows=7), rod((0, 0, 0), (s*.005, 0, 0), .0042, m_)) for s, m_ in ((-1, 'gloss#c8302a' if i % 2 else 'gloss#3a8ad0'), (1, 'gloss#f8f4e8'))]
    with at(.08, -.05, 0, (0, 0, -20)):
        box(.06, .09, .0015, m='chrome', b=0); [ball(.007, ((i-.5)*.026, (j-1.5)*.02, .0015), 'gloss#f8f8f4', s=(1.2, .8, .5), seg=10, rows=6) for i in range(2) for j in range(4)]


@asset('vehicles', 'medical-gurney-stretcher', MD, 'hospital ambulance trolley')
def _():
    for x in sides():
        for y in sides():
            torus(.07, .022, (x*.25, y*.7, .092), 'rubber', axis='x', seg=20, seg2=8); cyl(.04, .03, (x*.25, y*.7, .092), 'steel', axis='x')
            rod((x*.25, y*.7, .12), (x*.25, -y*.6, .78), .018, 'paint#f0c020')
        rod((x*.3, -.98, .8), (x*.3, .98, .8), .02, 'paint#f0c020'); tube([(x*.31, -.3, .82), (x*.31, -.3, 1.0), (x*.31, .35, 1.0), (x*.31, .35, .82)], .012, 'chrome', 8, 2)
    [rod((-.3, y, .8), (.3, y, .8), .02, 'paint#f0c020') for y in (-.98, .98)]; [rod((-.25, y, .13), (.25, y, .13), .014, 'steel') for y in (-.7, .7)]
    box(.56, 1.25, .08, (0, -.28, .82), 'plastic#e07a2a', b=.03); beam((0, .33, .86), (0, .9, 1.08), .54, .08, 'plastic#e07a2a'); beam((0, .66, 1.04), (0, .88, 1.13), .36, .07, 'white'); [box(.6, .05, .012, (0, y, .895), 'black') for y in (-.65, -.1)]; [box(.07, .055, .018, (0, y, .895), 'chrome') for y in (-.65, -.1)]


@asset('home', 'operating-lamp-table', MD, 'surgery medical theatre')
def _():
    w = 'plastic#e4eaec'
    box(.6, .8, .08, m='steel', b=.02); box(.26, .3, .7, (0, 0, .08), 'steel', b=.02); box(.55, .7, .05, (0, 0, .78), 'chrome'); box(.52, 1.1, .08, (0, -.28, .83), 'plastic#2a6a6a', b=.03); box(.52, .66, .08, (0, .62, .83), 'plastic#2a6a6a', b=.03); box(.3, .28, .08, (0, 1.12, .84), 'plastic#2a6a6a', b=.03); [box(.12, .7, .05, (s*.6, .55, .84), 'plastic#2a6a6a', (0, 0, s*-28), b=.02) for s in sides()]
    rod((-.95, .4, 0), (-.95, .4, 2.3), .035, w); cyl(.28, .05, (-.95, .4, 0), w); tube([(-.95, .4, 2.28), (-.5, .3, 2.4), (-.1, .1, 2.3), (0, 0, 2.12)], .028, w, 9)
    with node('lamp', 0, 0, 2.05, (8, 0, 0)):
        lathe([(0, .1), (.1, .09), (.36, .02), (.38, -.02), (.36, -.03), (0, -.03)], m=w, seg=36); [cyl(.075, .012, (r*math.cos(a), r*math.sin(a), -.04), 'glow#fffbe8*1.8', seg=18) for r, a in [(0, 0)]+[(.23, i*TAU/6) for i in range(6)]]; rod((0, 0, -.03), (0, 0, -.12), .02, 'black'); torus(.39, .012, (0, 0, 0), 'chrome', seg=36, seg2=6)


# ---- neon city
CY = 'open-world-crime-sandbox stealth-action cover-shooter immersive-sim'


@asset('city', 'neon-sign-bar-arrow', CY, 'cyberpunk light retro')
def _():
    box(1.6, .12, .9, (0, 0, .5), 'black', b=.03); text('BAR', .46, (0, -.1, .72), 'glow#ff3a9a*2', t=.05, w=.055); tube([(-.72, -.09, .56), (.72, -.09, .56), (.72, -.09, 1.34), (-.72, -.09, 1.34)], .016, 'glow#3ad8ff*2', 8, 0, True)
    tube([(-.5, -.1, .36), (.5, -.1, .36)], .02, 'glow#ffe04a*2', 8, 0); tube([(.3, -.1, .5), (.52, -.1, .36), (.3, -.1, .22)], .02, 'glow#ffe04a*2', 8, 0); [box(.05, .05, 1.42, (s*.6, .06, 0), 'steel') for s in sides()]; box(1.4, .3, .05, m='gunmetal'); [cyl(.012, .06, (x, -.05, .56), 'glass', axis='y') for x in (-.4, .4)]; tube([(.8, .05, .6), (.95, .1, .4), (.9, .1, .03)], .015, 'rubber', 6)


@asset('buildings', 'cyberpunk-tower-neon', CY+' city-builder', 'skyscraper futuristic megacity')
def _():
    d = 'gloss#1a2430'
    box(4, 4, 6, m='gunmetal', b=.05); box(3.4, 3.4, 5, (.2, 0, 6), 'metal#2e3640', b=.05); box(2.4, 2.6, 4, (.4, 0, 11), 'gunmetal', b=.05)
    for W, z0, h, x0 in ((4, 0, 6, 0), (3.4, 6, 5, .2), (2.4, 11, 4, .4)):
        for q in range(4):
            with at(x0, 0, z0, (0, 0, q*90)):
                n = int(W/.4)
                for j in range(int(h/.5)-1):
                    for i in range(n):
                        if rand() < .55:
                            box(.26, .03, .3, ((i-(n-1)/2)*.38, -(W if q % 2 == 0 or W != 2.4 else 2.4)/2-(.1 if W == 2.4 and q % 2 == 0 else 0), .4+j*.5), pick('glow#ffd890*.9', 'glow#8ad8ff*.9', d, d, 'glow#ff8ac8*.8'), b=0)
    for x, y, z, h, c in ((-1.6, -2.12, 1.4, 3.2, '#ff3a9a'), (1.98, -1.2, 6.6, 3.4, '#3ad8ff')):
        box(.5, .25, h, (x, y, z), 'black', b=.02); [extr([[(-.14, 0), (.14, 0), (.14, .3), (-.14, .3)], [(-.14, 0), (0, .3), (.14, 0)], [(-.14, .2), (.14, .2), (0, 0)]][i % 3], .03, (x, y-.13, z+.2+i*.5), 'glow'+c+'*1.8', b=0) for i in range(int(h/.55))]
    box(1.9, .1, 1.3, (.5, -1.78, 8.6), 'black'); box(1.75, .04, 1.15, (.5, -1.84, 8.67), 'glow#5a2ad8*1.1', b=0); ball(.35, (.3, -1.87, 9.2), 'glow#ffb03a*1.5', s=(1, .05, 1), seg=22, rows=13); [box(.9-.2*i, .02, .07, (.75, -1.87, 8.85+.15*i), 'glow#3affe0*1.6', b=0) for i in range(3)]
    for z, W, x in ((5.95, 4.1, 0), (10.95, 3.5, .2), (14.95, 2.55, .4)):
        [box(W, .06, .1, (x, s*W/2, z), 'glow#ff3a9a*1.6', b=0) for s in sides()]; [box(.06, W, .1, (x+s*W/2, 0, z), 'glow#ff3a9a*1.6', b=0) for s in sides()]
    rod((.4, 0, 15), (.4, 0, 18), .06, 'steel', .02); ball(.12, (.4, 0, 18), 'glow#ff3020*2'); [box(.7, .6, .5, (-.3+i*1.1, .5, 15), 'steel') for i in range(2)]; [cyl(.25, .1, (-.3+i*1.1, .5, 15.5), 'black') for i in range(2)]; [tube([(-2.05, y, 0), (-2.1, y, 3), (-2.1, y+.2, 5.8), (-1.6, y+.2, 6.1)], .08, 'rust', 8) for y in (.6, .9)]; box(1.4, .12, 1.8, (.4, -2.03, 0), 'black'); box(1.6, .3, .1, (.4, -2.1, 1.85), 'glow#3ad8ff*1.6')


@asset('vehicles', 'hover-car-cyber', CY+' anti-gravity-racer', 'flying futuristic')
def _():
    c = 'metal#6a2ad0'
    loft([[(x*w, y, z0+z*h) for x, z in rrect(2, 2, .55, 4)] for y, w, h, z0 in ((-2.3, .55, .1, .62), (-2.0, .85, .2, .65), (-1.0, .98, .28, .7), (.6, 1.0, .32, .74), (1.8, .95, .3, .78), (2.2, .8, .22, .8))], c, soft=60)
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.8, -1.0, .95), (.55, -.2, 1.38), (.55, .7, 1.4), (.78, 1.7, 1.05), (.82, .3, 1.0))], 'gloss#10202c')
    for s in sides():
        box(.06, 3.2, .05, (s*.99, .1, .68), 'glow#3ad8ff*1.8', b=.01); extr([(-.35, 0), (.3, 0), (.2, .1), (-.3, .1)], .06, (s*.52, -2.12, .72), 'glow#e8faff*1.8', rot=(0, s*6, s*12))
        for y in (-1.35, 1.35):
            lathe([(0, .16), (.3, .14), (.42, 0), (.36, -.1), (.2, -.06), (0, -.04)], (s*.86, y, .48), 'gunmetal', 28); torus(.3, .035, (s*.86, y, .4), 'glow#ff3a9a*1.8', seg=28, seg2=7)
        cyl(.14, .2, (s*.45, 2.22, .82), 'gunmetal', axis='y'); cyl(.11, .03, (s*.45, 2.32, .82), 'glow#ff8a2a*2', axis='y'); extr([(1.5, 1.05), (2.2, 1.45), (2.4, 1.45), (2.15, 1.0)][::-1], .05, (s*.8, 0, 0), c, 'yz')
    box(1.75, .3, .04, (0, 2.25, 1.44), c, b=.012); box(1.3, .04, .05, (0, 2.24, .95), 'glow#ff2a2a*1.8', b=0); box(1.1, 2.6, .12, (0, 0, .36), 'black', b=.03)


@asset('vehicles', 'motorcycle-neon-cyber', CY+' arcade-racer', 'bike futuristic')
def _():
    r = 'gloss#c81e3a'
    for y, n in ((-.85, 'wheel_front'), (.85, 'wheel_back')):
        with node(n, 0, y, .36):
            torus(.29, .075, m='rubber', axis='x', seg=36, seg2=12); torus(.2, .018, m='glow#ff3a5a*2', axis='x', seg=36, seg2=7); cyl(.19, .05, m='gunmetal', axis='x', seg=30); cyl(.06, .14, m='steel', axis='x')
    loft([[(x*w, y, z0+z*h) for x, z in rrect(2, 2, .6, 4)] for y, w, h, z0 in ((-.75, .08, .06, .72), (-.5, .16, .14, .72), (-.1, .19, .2, .68), (.35, .15, .13, .64), (.8, .1, .07, .78), (1.1, .05, .03, .86))], r, soft=60)
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.14, -.4, .3), (.16, .3, .28), (.14, .4, .55), (.16, -.35, .6))], 'gunmetal', .01)
    for s in sides():
        rod((s*.11, -.85, .36), (s*.09, -.55, .85), .025, 'chrome'); rod((s*.11, .85, .36), (s*.1, .25, .45), .032, 'gunmetal'); rod((s*.07, -.55, .88), (s*.3, -.42, .9), .015, 'black'); rod((s*.2, -.46, .9), (s*.32, -.41, .9), .02, 'rubber'); box(.015, .9, .03, (s*.185, .0, .6), 'glow#ff3a5a*1.8', b=0); cyl(.05, .5, (s*.15, .75, .4), 'chrome', axis='y'); cyl(.035, .02, (s*.15, 1.0, .4), 'black', axis='y'); box(.1, .06, .02, (s*.2, .2, .3), 'steel')
    box(.24, .6, .07, (0, .42, .77), 'black', (6, 0, 0), b=.03); hull([(x*a, y, z) for x in sides() for a, y, z in ((.1, -.75, .8), (.12, -.55, .82), (.07, -.5, 1.08))], 'gem#ff8aa0'); box(.18, .03, .05, (0, -.8, .74), 'glow#e8faff*2'); box(.12, .02, .03, (0, 1.12, .87), 'glow#ff2a2a*2')


@asset('city', 'vending-machine-cyber', CY, 'futuristic neon drinks street')
def _():
    box(1.0, .8, 2.0, m='metal#2a3240', b=.04); box(.66, .04, 1.25, (-.12, -.39, .6), 'glow#2a5ad8*.7', b=.01)
    for j in range(4):
        box(.62, .1, .02, (-.12, -.42, .66+j*.3), 'chrome', b=0)
        for i in range(5):
            cyl(.043, .19, (-.36+i*.12, -.43, .68+j*.3), 'gloss'+('#ff3a6a', '#3ae0c0', '#f0d040', '#b05aff')[(i+j) % 4], seg=16); cyl(.0435, .03, (-.36+i*.12, -.43, .75+j*.3), 'glow#ffffff*.7', seg=16)
    box(.18, .03, .4, (.36, -.4, 1.2), 'black', b=.008); box(.14, .02, .16, (.36, -.415, 1.4), 'glow#3affc0*1.5', b=0); [box(.035, .02, .03, (.315+i*.045, -.415, 1.23+k*.04), 'steel', b=.003) for i in range(3) for k in range(4)]; box(.7, .05, .26, (-.12, -.39, .2), 'black', b=.01); [box(.03, .03, 1.95, (s*.49, -.4, .03), 'glow#ff3a9a*1.8', b=.005) for s in sides()]; box(1.04, .84, .16, (0, 0, 2.0), 'black', b=.03); text('COLD', .1, (0, -.425, 2.03), 'glow#3ad8ff*2', t=.012); [cyl(.15, .06, (s*.25, 0, 2.16), 'steel') for s in sides()]


@asset('city', 'street-terminal-hacker', CY, 'computer console data')
def _():
    hull([(x*.35, y, z) for x in sides() for y, z in ((-.25, 0), (.3, 0), (.3, .95), (-.25, .85))], 'gunmetal', .01)
    hull([(x*.33, y, z) for x in sides() for y, z in ((-.0, 1.0), (.29, .93), (.29, 1.8), (.16, 1.85))], 'metal#2e3640', .01)
    with at(0, .065, 1.42, (-10.6, 0, 0)):
        box(.56, .03, .66, (0, 0, -.34), 'black', b=.006); box(.5, .012, .6, (0, -.014, -.31), 'glow#0a3a2a*.9', b=0)
        for i in range(9):
            box(rand(.12, .4), .006, .024, (-.2+rand(.0, .06)+.06, -.022, .22-i*.055), 'glow#4aff8a*1.7', b=0)
    with at(0, -.12, .9, (10, 0, 0)):
        box(.6, .26, .03, m='black', b=.008); [box(.038, .038, .014, (-.24+i*.048, -.08+j*.048, .028), 'steel' if (i+j) % 5 else 'glow#ff3a9a*1.5', b=.003) for i in range(11) for j in range(4)]
    box(.12, .02, .16, (.2, -.262, .5), 'glow#3ad8ff*1.3', b=.003); box(.3, .02, .3, (-.1, -.262, .3), 'steel', b=.005); [box(.26, .025, .012, (-.1, -.264, .34+i*.05), 'black', b=0) for i in range(5)]; [tube([(s*.3, .3, .5), (s*.45, .4, .2), (s*.4, .5, .02), (s*.1, .7, .02)], .025, 'rubber', 7) for s in sides()]; rod((.25, .25, 1.8), (.25, .25, 2.3), .01, 'steel'); ball(.02, (.25, .25, 2.31), 'glow#ff3020*2')


@asset('characters', 'cyber-street-samurai', CY, 'human cyborg neon')
def _():
    c, r, l = person(1.8, top='#23262e', low='#1a1c22', shoe='#30343c', hair='#e03a8a', hs='spiky', eye='glow#3ad8ff*2', belt='plastic#30343c', sleeve='#23262e', arms=(((-.2, .0, .62), (-.22, -.15, .56)), ((.19, .0, .62), (.2, -.06, .46))))
    lathe([(.2, 0), (.24, -.3), (.27, -.75), (.26, -.75), (.23, -.3), (.18, 0)], (0, .02, 1.42), 'plastic#2a2030', 26, flute=(7, .03)); lathe([(.075, .06), (.11, .12), (.1, .12), (.06, .06)], (0, 0, 1.4), 'plastic#2a2030', 22)
    [tube([(s*.05, -.21, 1.3), (s*.06, -.27, .95), (s*.07, -.285, .7)], .008, 'glow#ff3a9a*2', 6, 3) for s in sides()]; box(.17, .03, .03, (0, c[1]-.108, c[2]+.003), 'glow#3ad8ff*1.8', b=.01)
    [torus(.052, .006, tuple(np.array(l)+[-.0, .03, .06+.04*i]), 'glow#3ad8ff*1.8', seg=16, seg2=5) for i in range(3)]; [box(.05, .02, .14, (s*.12, -.07, .42), 'metal#5a626c', b=.008) for s in sides()]
    with at(*r, rot=(70, 0, -10)):
        cyl(.015, .2, (0, 0, -.08), 'black'); box(.05, .06, .02, (0, 0, .11), 'steel'); loft([[(x*.004, y*w, z) for x, y in ((0, -1), (1, .3), (0, 1), (-1, .3))] for z, w in ((.13, .016), (.8, .016), (.9, .001))], 'steel', soft=20); box(.0095, .006, .66, (0, .013, .13), 'glow#ff3a9a*2', b=0)


@asset('scifi', 'cyber-implant-arm', CY+' space-exploration', 'prosthetic robotic hand')
def _():
    d, s_ = 'gunmetal', 'metal#8a94a0'
    lathe([(0, 0), (.11, 0), (.1, .02), (.03, .04), (.025, .12), (0, .12)], m='black', seg=28)
    lathe([(.04, .12), (.058, .16), (.062, .28), (.05, .4), (.038, .46), (0, .46)], m=s_, seg=24); [box(.03, .02, .2, (.06*math.cos(a), .06*math.sin(a), .19), d, (0, 0, math.degrees(a)+90), b=.006) for a in (0, 1.57, 3.14, 4.71)]; [torus(r, .004, (0, 0, z), 'glow#3ad8ff*2', seg=26, seg2=6) for r, z in ((.0625, .28), (.048, .42))]; ball(.034, (0, 0, .475), d)
    box(.085, .035, .1, (0, 0, .49), s_, b=.012); box(.05, .006, .05, (0, -.018, .52), 'glow#3ad8ff*1.5', b=.002)
    for i in range(4):
        x = -.032+i*.0215
        L = (.8, 1, 1.05, .92)[i]
        p = [np.array((x, 0, .59)), np.array((x*1.15, -.005, .59+.042*L)), np.array((x*1.25, -.018, .59+.078*L)), np.array((x*1.3, -.036, .59+.104*L))]
        [(rod(tuple(a), tuple(b), .0082, s_, .0072), ball(.0095, tuple(a), d, seg=10, rows=7)) for a, b in zip(p, p[1:])]
    p = [np.array(q) for q in ((.042, -.0, .52), (.068, -.012, .55), (.078, -.028, .585))]
    [(rod(tuple(a), tuple(b), .01, s_, .008), ball(.0115, tuple(a), d, seg=10, rows=7)) for a, b in zip(p, p[1:])]; [tube([(q*.03, .03, .14), (q*.05, .055, .3), (q*.025, .035, .47)], .005, 'gloss#c8302a' if q > 0 else 'gloss#f0c030', 6) for q in sides()]


@asset('city', 'air-duct-pipes-cluster', CY+' factory-automation', 'rooftop ventilation industrial')
def _():
    box(2.4, 1.6, .1, m='concrete'); box(1.0, .9, .8, (-.6, .1, .1), 'steel', b=.02); cyl(.36, .08, (-.6, .1, .9), 'black', seg=30); torus(.36, .025, (-.6, .1, .98), 'steel', seg=32, seg2=6)
    with node('fan', -.6, .1, .95):
        for i in ring(5, .17, 0):
            box(.28, .12, .012, m='gunmetal', rot=(24, 0, 0), c=True)
        cyl(.06, .06, m='gunmetal')
    [rod((-.95+i*.14, -.25, .99), (-.95+i*.14, .45, .99), .006, 'steel', seg=5) for i in range(6)]; [box(.8, .02, .04, (-.6, -.36, .25+i*.1), 'gunmetal', (25, 0, 0)) for i in range(5)]
    tube([(-.1, .3, .5), (.4, .3, .5), (.7, .3, .5), (.7, .3, 1.5), (.7, -.2, 1.6), (.7, -.35, 1.6)], .17, 'steel', 18, 0); [torus(.18, .02, p, 'steel', axis=a, seg=24, seg2=6) for p, a in (((.2, .3, .5), 'x'), ((.7, .3, .9), 'z'), ((.7, .3, 1.35), 'z'))]; cyl(.19, .06, (.7, -.36, 1.6), 'black', axis='y')
    [tube([(1.05, -.5+i*.16, .1), (1.05, -.5+i*.16, .6+.12*i), (.2, -.5+i*.16, .6+.12*i), (-.1, -.45+i*.16, .6+.12*i)], .04, ('paint#c8402a', 'copper', 'paint#e8b030')[i], 10, 0) for i in range(3)]; torus(.08, .014, (1.05, -.6, .45), 'gloss#c8302a', axis='y'); rod((1.05, -.6, .45), (1.05, -.5, .45), .014, 'steel')


@asset('city', 'holo-billboard-fish', CY, 'hologram advert futuristic')
def _():
    extr(circ(.8, 8), .25, m='gunmetal', plane='xy', b=.04); cyl(.55, .1, (0, 0, .24), 'black', seg=32); torus(.5, .03, (0, 0, .34), 'glow#3ad8ff*2', seg=36, seg2=7); None
    [box(.2, .3, .3, (.75*math.cos(a), .75*math.sin(a), 0), 'steel', (0, 0, math.degrees(a))) for a in np.arange(4)*TAU/4]
    with at(0, 0, 1.75, (0, 0, 60)):
        fish(1.7, [(.02, .03, 0, 0), (.14, .2, .2, 0), (.18, .3, .42, 0), (.1, .16, .75, 0), (.03, .07, 1, 0)], m='glow#3ad8ff*.8', fin='glow#ff3ab0*1.1', eye=.04, dorsal=(.3, .7, .25), tail=.4, pec=.25, anal=.15)
        [torus(r, .01, (0, y, 0), 'glow#e0faff*1.8', rot=(90, 0, 0), seg=30, seg2=5) for y, r in ((-.45, .265), (-.1, .31), (.25, .25))]
    [torus(.75+.1*i, .008, (0, 0, .75+i*.12), 'glow#3ad8ff*1.3', seg=40, seg2=5) for i in range(3)]; [box(.03, .03, .03, (.7*math.cos(i*2.4), .7*math.sin(i*2.4), .6+i*.09), 'glow#ff3ab0*2', b=0) for i in range(22)]


# ---- camping
CP = 'survival-crafting open-world-adventure walking-sim'


@asset('nature', 'tent-dome-camping', CP, 'outdoor shelter hiking')
def _():
    n = 40
    def f(k):
        return lambda u, v: ((1.15*math.cos(u*TAU)*(1+.0*k))*math.cos(v*math.pi/2)**.62*(abs(math.cos(u*TAU))**4+abs(math.sin(u*TAU))**4)**-.12, 1.15*math.sin(u*TAU)*math.cos(v*math.pi/2)**.62*(abs(math.cos(u*TAU))**4+abs(math.sin(u*TAU))**4)**-.12, .02+1.25*math.sin(v*math.pi/2))
    sheet(f(0), n, 10, 'cloth#e8742a', .02)
    for a in (45, 135):
        t = math.radians(a)
        tube([(1.32*math.cos(t)*math.cos(q), 1.32*math.sin(t)*math.cos(q), .0+1.3*math.sin(q)) if abs(math.cos(q)) > .3 else (1.3*math.cos(t)*math.cos(q), 1.3*math.sin(t)*math.cos(q), 1.3*math.sin(q)) for q in np.linspace(0, math.pi, 19)], .015, 'black', 7, 3)
    def door(k, w0, m):
        def g(u, v):
            w = w0*(1-.55*v**3)
            x, y, z = f(0)(.75+(u-.5)*w, v*.62)
            return x*k, y*k, .02+(z-.02)*k
        sheet(g, 12, 9, m, .008)
    door(1.022, .2, 'cloth#f4e8d0'); door(1.034, .17, 'cloth#3a3a44'); x, y, z = f(0)(.75, .2); rod((0, y*1.05, .06), (0, y*.93, .8), .008, 'cloth#f4e8d0')
    [(rod((1.15*math.cos(a), 1.15*math.sin(a), .1), (1.7*math.cos(a), 1.7*math.sin(a), 0), .005, 'white'), rod((1.7*math.cos(a), 1.7*math.sin(a), .06), (1.66*math.cos(a), 1.66*math.sin(a), -.05), .01, 'steel')) for a in np.radians((45, 135, 225, 315))]


@asset('tools', 'backpack-hiking-loaded', CP, 'camping gear bedroll')
def _():
    g = 'cloth#4a6a3a'
    loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .7, 4)] for z, w, d in ((.03, .16, .1), (.08, .18, .13), (.5, .18, .13), (.6, .16, .11), (.63, .12, .08))], g, sm=2); box(.36, .28, .05, (0, 0, .6), 'cloth#5a7a48', b=.022); box(.26, .08, .22, (0, -.14, .1), 'cloth#5a7a48', b=.03); [box(.08, .16, .26, (s*.2, 0, .1), 'cloth#5a7a48', b=.03) for s in sides()]; [box(.03, .02, .3, (s*.08, -.14, .35), 'leather#8a5a30', b=.004) for s in sides()]; [box(.045, .024, .03, (s*.08, -.142, .42), 'brass', b=.004) for s in sides()]
    with at(0, 0, .74):
        cyl(.085, .46, m='cloth#c8502a', axis='x', c=True, seg=26); [torus(.086, .009, (x, 0, 0), 'leather#8a5a30', axis='x', seg=26, seg2=6) for x in (-.12, .12)]; [cyl(.05, .464, m='cloth#a83c1e', axis='x', c=True, seg=20)]
    cyl(.04, .2, (.27, 0, .16), 'steel#8ab0c8', seg=20); cyl(.02, .03, (.27, 0, .36), 'black'); rope([(-.2, -.1, .55), (-.27, -.06, .45), (-.27, .02, .35), (-.2, -.02, .5)], .01); [tube([(s*.08, .13, .56), (s*.1, .22, .45), (s*.1, .21, .2), (s*.09, .13, .08)], .022, 'cloth#2f4426', 8, 4, flat=.4) for s in sides()]; cup(.04, .07, .003, (.0, -.21, .28), 'enamel#e8e4d8')


@asset('tools', 'camping-stove-pot', CP+' cooking-and-time-management', 'gas cooker outdoor')
def _():
    lathe([(0, 0), (.055, 0), (.058, .01), (.058, .07), (.04, .095), (.014, .1), (0, .1)], m='gloss#2a6ab0', seg=28); torus(.0585, .003, (0, 0, .035), 'gloss#f0c030', seg=28, seg2=5); cyl(.012, .05, (0, 0, .1), 'brass'); cyl(.03, .015, (0, 0, .15), 'steel'); rod((.01, 0, .125), (.05, 0, .125), .003, 'steel'); torus(.012, .003, (.06, 0, .125), 'steel', seg=12, seg2=5)
    [tube([(.02*math.cos(a), .02*math.sin(a), .14), (.07*math.cos(a), .07*math.sin(a), .16), (.08*math.cos(a), .08*math.sin(a), .19), (.05*math.cos(a), .05*math.sin(a), .19)], .0035, 'steel', 6, 0) for a in (.5, 2.6, 4.7)]; [lathe([(0, 0), (.005, .005), (0, .03)], (.022*math.cos(a), .022*math.sin(a), .163), 'glow#5ab0ff*1.8', 7) for a in np.arange(8)*TAU/8]
    lathe([(0, 0), (.08, 0), (.085, .008), (.085, .09), (.088, .093), (.083, .092), (.081, .01), (0, .006)], (0, 0, .195), 'steel#8a9298', 34); cyl(.081, .004, (0, 0, .255), 'liquid#c8702a', seg=30); [ball(.011, (.05*math.cos(i*2.4)*math.sqrt(i/7), .05*math.sin(i*2.4)*math.sqrt(i/7), .26), 'food'+('#e8a030', '#8ab04a', '#d8c090')[i % 3], seg=9, rows=6) for i in range(8)]; tube([(.085, 0, .27), (.15, .0, .275), (.2, 0, .27)], .006, 'black', 7); [rod((.02, .02, .2), (.07, .06, .34), .004, 'pine')]


@asset('nature', 'campfire-cooking-spit', CP, 'roasting tripod kettle')
def _():
    for i in ring(11, .42):
        rock(.19, .17, .14, (0, 0, 0), 'stone#7a7670', sub=2)
    [rod((.3*math.cos(a), .3*math.sin(a), .03), (.03*math.cos(a+3), .03*math.sin(a+3), .28), .04, 'bark#5a4030', .03) for a in np.arange(6)*TAU/6]; cyl(.36, .02, m='black', seg=22); flame(.45, .13, (0, 0, .06)); [flame(.28, .08, (.1*math.cos(a), .1*math.sin(a), .06), n=3) for a in (0, 2.1, 4.2)]
    for s in sides():
        [rod((s*.62+q*.1, -q*.06, 0), (s*.6-q*.05, q*.03, .92), .02, 'bark#7a5a3c', .014) for q in sides()]
    rod((-.78, 0, .86), (.78, 0, .86), .018, 'pine'); rod((.78, 0, .86), (.78, .0, .74), .012, 'pine')
    with node('roast', 0, 0, .86):
        sdf([((-.12, 0, 0), (.12, 0, 0), .08, .095, '#a8602a'), ((.13, .03, .03), (.22, .06, .1), .035, .02, '#a8602a'), ((.13, -.03, .03), (.22, -.06, .1), .035, .02, '#a8602a'), ((-.05, .08, 0), (-.13, .11, -.02), .03, .02, '#a8602a'), ((-.05, -.08, 0), (-.13, -.11, -.02), .03, .02, '#a8602a')], .02, 40, 'food#ffffff')
    with at(.95, -.45, .13, (0, 0, 20)):
        cyl(.14, .9, m='bark#7a5a3c', axis='x', seg=16); [cyl(.12, .905, m='pine', axis='x', seg=16)]


@asset('tools', 'lantern-camping-oil', CP+' survival-horror', 'hurricane lamp light')
def _():
    r = 'enamel#b83a2a'
    r = 'gloss#b83a2a'
    lathe([(0, 0), (.075, 0), (.08, .012), (.075, .045), (.04, .06), (.035, .075), (0, .075)], m=r, seg=32); lathe([(.034, .075), (.055, .11), (.058, .14), (.04, .2), (.034, .215)], m='glass', seg=30, sm=2); lathe([(.045, .215), (.055, .22), (.03, .26), (.035, .275), (0, .29)], m=r, seg=28); [tube([(s*.07, 0, .03), (s*.095, 0, .06), (s*.095, 0, .2), (s*.06, 0, .25), (s*.03, 0, .255)], .007, r, 8, 4) for s in sides()]
    flame(.05, .009, (0, 0, .09)); cyl(.01, .02, (0, 0, .073), 'brass'); tube([(-.095, 0, .2), (-.09, .02, .3), (0, .04, .36), (.09, .02, .3), (.095, 0, .2)], .003, 'steel', 6); [torus(.0585, .002, (0, 0, .135), 'steel', rot=(20*s, 0, 0), seg=28, seg2=4) for s in sides()]; cyl(.012, .012, (.055, -.02, .05), 'brass')


@asset('tools', 'survival-axe-hatchet-kit', CP, 'knife compass flint tools')
def _():
    sheet(lambda u, v: ((u-.5)*.6, (v-.5)*.42, .004+.003*math.sin(u*15)*math.sin(v*11)), 20, 14, 'cloth#5a6a48', .006)
    with at(-.12, 0, .025, (0, 0, 20)):
        tube([(0, -.17, 0), (.005, -.05, 0), (-.004, .08, 0), (0, .17, 0)], [.015, .012, .013, .014], 'wood#c89a5a', 10, 4, flat=.7); extr(spline([(-.025, .0), (-.03, .06), (.04, .055), (.095, .085), (.1, .02), (.09, -.045), (.035, .0)], 3, True)[::-1], .024, (0, .12, 0), 'steel', 'xy', b=.009); box(.03, .05, .026, (0, .15, -.013), 'gloss#c8402a', b=.004)
    with at(.1, .02, .016, (0, 0, -12)):
        loft([[(x-.0, y, z) for x, z in ((-w, 0), (0, .0025), (w, 0), (0, -.0025))] for y, w in ((-.02, .015), (.09, .016), (.14, .002))], 'steel', soft=10); cyl(.011, .11, (0, -.08, 0), 'plastic#2a2c2a', axis='y'); [torus(.0115, .002, (0, -.12+i*.02, 0), 'black', axis='y', seg=16, seg2=4) for i in range(5)]; box(.05, .01, .012, (0, -.022, -.006), 'steel')
    with at(.2, -.12, .008):
        cyl(.035, .014, m='brass', seg=30); cyl(.031, .002, (0, 0, .013), 'white', seg=28); [extr([(-.005, 0), (.005, 0), (0, .026)], .0015, (0, 0, .0165), m, 'xy', b=0, rot=(0, 0, a)) for m, a in (('gloss#d02a2a', 20), ('black', 200))]
    with at(.22, .12, .014):
        [torus(.036+.004*(i % 2), .005, (0, 0, i*.009), 'cloth#c87a2a', seg=26, seg2=6) for i in range(3)]
    rod((.02, -.15, .016), (.1, -.14, .016), .006, 'darksteel'); box(.05, .014, .004, (.06, -.17, .008), 'steel', (0, 0, 8))


@asset('nature', 'log-shelter-leanto', CP, 'bushcraft survival forest')
def _():
    [rod((s*1.1, -.7, 0), (s*1.08, -.68, 1.55), .06, 'bark#6a5038', .045) for s in sides()]; [rod((s*1.08, -.68, 1.4), (s*1.1-.0+q*.1, -.7, 1.62), .03, 'bark#6a5038', .02) for s in sides() for q in sides()]; rod((-1.35, -.68, 1.52), (1.35, -.68, 1.52), .055, 'bark#7a5a3c')
    for i in range(15):
        x = -1.2+i*.171
        rod((x, -.75, 1.6), (x+rand(-.03, .03), 1.2, 0), .045, 'bark'+pick('#6a5038', '#7a5a3c', '#5a4430'), .055, 8)
    for j in range(7):
        for i in range(13):
            t = (j+rand(.0, .6))/7
            leaf(.5, .22, (-1.2+i*.2+rand(-.06, .06), -.62+1.75*t, 1.62-1.55*t), 'leaf', (rand(-10, 10), -36+rand(-8, 8), 90+rand(-14, 14)), droop=.2, t=0, tint=('#3f6a30', '#7a9a4a'))
    [leaf(.4, .12, (rand(-.9, .9), rand(-.3, .5), .04), 'leaf#a88a4a', (0, rand(-10, 5), rand(0, 360)), t=0) for i in range(34)]; box(1.5, .6, .05, (0, .15, .05), 'cloth#6a7a8a', (0, 0, 3), b=.02)


@asset('tools', 'cooler-box-drinks', CP+' fishing', 'ice chest picnic')
def _():
    b, w = 'plastic#2a72b8', 'plastic#f0f0ec'
    box(.6, .36, .02, m=b); [box(.6, .035, .34, (0, s*.163, 0), b, b=.01) for s in sides()]; [box(.035, .36, .34, (s*.283, 0, 0), b, b=.01) for s in sides()]; box(.53, .29, .2, (0, 0, .02), 'snow', b=.02)
    with node('lid', 0, .18, .345, (-70, 0, 0)):
        box(.62, .38, .05, (0, -.18, 0), w, b=.015)
    for i in range(24):
        box(.045, .045, .045, (-.23+(i % 8)*.066, -.11+(i//8)*.11, .22+rand(-.01, .02)), 'gem#d8f0fa', (rand(0, 80), rand(0, 80), 0), b=.006)
    for i, (x, y, c) in enumerate(((-.18, -.04, '#d8302a'), (-.05, .04, '#3a9a4a'), (.08, -.05, '#f0a020'))):
        with at(x, y, .2, (rand(-12, 12), rand(-12, 12), 0)):
            cyl(.032, .12, m='gloss'+c, seg=22); cyl(.029, .006, (0, 0, .119), 'chrome', seg=22)
    with at(.2, .03, .2, (10, 14, 0)):
        lathe([(0, 0), (.032, 0), (.033, .1), (.013, .15), (.013, .19), (0, .19)], m='gem#5a3a1a', seg=20); cyl(.015, .01, (0, 0, .187), 'gold')
    [tube([(s*.3, -.1, .24), (s*.35, -.08, .2), (s*.35, .08, .2), (s*.3, .1, .24)], .012, w, 8) for s in sides()]


@asset('vehicles', 'camper-van-retro', CP+' driving-and-truck-sim life-sim', 'holiday bus road trip')
def _():
    c, w = 'paint#3a9a9a', 'paint#f8f2e4'
    P = spline([(-2.1, .45), (2.1, .45), (2.15, 1.0), (2.05, 1.9), (1.6, 2.05), (-1.35, 2.05), (-1.75, 1.75), (-2.12, 1.15)], 4, True)
    fy = lambda z: min(p[0] for p in split(split(P, z-.001, 1), z+.001, -1))
    extr(split(P, 1.1, 1), 1.75, m=w, plane='yz', b=.06); extr(split(P, 1.12, -1)*[1.004, 1], 1.765, m=c, plane='yz', b=.05); box(1.78, 4.28, .05, (0, 0, 1.12), 'chrome')
    for s in sides():
        for y in (-1.25, 1.25):
            wheel(.34, .2, (s*.8, y, .34), rim='chrome', spokes=0, side=s); None
        [box(.03, .72, .48, (s*.876, y, 1.3), 'gloss#22384a', b=.01) for y in (-1.05, -.2, .65, 1.48)]; cyl(.14, .06, (s*.6, fy(.88)-.03, .88), 'glow#fff8dc*1.2', axis='y', seg=24); torus(.145, .018, (s*.6, fy(.88)-.06, .88), 'chrome', axis='y', seg=26, seg2=6); box(.2, .05, .08, (s*.62, 2.16, .8), 'gloss#c8202a')
        beam((s*.38, fy(1.2)-.045, 1.2), (s*.38, fy(1.72)-.045, 1.72), .7, .03, 'gloss#22384a')
    box(1.2, .04, .45, (0, 2.12, 1.35), 'gloss#22384a', (6, 0, 0)); [box(1.8, .12, .12, (0, y, .45), 'chrome', b=.04) for y in (-2.2, 2.2)]; extr(circ(.16, 26), .05, (0, fy(.88)-.01, .88), 'chrome'); extr(star(4, .1, .04), .07, (0, fy(.88)-.01, .88), w)
    [rod((x, -.8, 2.05), (x, -.8, 2.16), .012, 'chrome') for x in (-.7, .7)]; [rod((x, 1.0, 2.05), (x, 1.0, 2.16), .012, 'chrome') for x in (-.7, .7)]; [rod((-.75, y, 2.16), (.75, y, 2.16), .012, 'chrome') for y in (-.8, -.2, .4, 1.0)]
    extr(spline([(0, -1.2), (.24, -.5), (.24, .6), (0, 1.2), (-.24, .6), (-.24, -.5)], 4, True), .05, (.35, .1, 2.17), 'gloss#f0a030', 'xy', b=.02); extr(spline([(0, -1.0), (.05, -.5), (.05, .6), (0, 1.0), (-.05, .6), (-.05, -.5)], 4, True), .06, (.35, .1, 2.165), w, 'xy', b=.01); box(.6, .5, .25, (-.35, -.3, 2.17), 'leather#8a5a30', b=.02); box(.5, .4, .2, (-.35, .45, 2.17), 'cloth#c8502a', b=.04)


@asset('tools', 'binoculars-field', CP+' military-fps stealth-action', 'spy optics bird watching')
def _():
    k = 'rubber#2a2e2a'
    for s in sides():
        with at(s*.036, 0, .03, (0, 0, s*0)):
            cyl(.03, .05, (0, -.07, 0), k, axis='y', seg=28); cyl(.026, .06, (0, -.02, 0), k, axis='y', seg=26); lathe([(.026, 0), (.024, .03), (.018, .05), (.018, .07), (.021, .075), (.021, .095), (0, .095)], (0, .01, 0), k, 26, (-90, 0, 0)); torus(.0285, .0035, (0, -.095, 0), 'black', axis='y', seg=28, seg2=6); lathe([(0, .006), (.018, .003), (.026, 0)], (0, -.093, 0), 'gem#6a3ad0', 24, (90, 0, 0)); cyl(.0155, .004, (0, .106, 0), 'gem#8ab0d0', axis='y', seg=20); [torus(.0265, .0018, (0, -.05+i*.012, 0), 'black', axis='y', seg=26, seg2=4) for i in range(4)]
    box(.03, .07, .014, (0, -.02, .024), k, b=.004); cyl(.012, .03, (0, .02, .04), 'gunmetal', axis='y'); tube([(-.066, .02, .03), (-.12, .06, .006), (-.06, .16, .004), (.06, .16, .004), (.12, .06, .006), (.066, .02, .03)], .004, 'cloth#5a4a30', 6, flat=2)


# ---- sport and gym
GY = 'team-sports-sim life-sim tycoon'


@asset('play', 'dumbbell-rack-gym', GY, 'weights fitness')
def _():
    for s in sides():
        box(.07, .5, .07, (s*.75, 0, 0), 'black'); beam((s*.75, .12, .05), (s*.75, .02, 1.0), .06, .06, 'black', (1, 0, 0))
    for k, z in enumerate((.35, .68, .98)):
        [beam((-.77, y, z+(y+.1)*-.25), (.77, y, z+(y+.1)*-.25), .03, .04, 'gunmetal') for y in (-.16, .0)]
        for i in range(5):
            r = (.075, .062, .05)[k]*(1+.035*i)
            with at(-.6+i*.3, -.08, z+.045+r):
                cyl(.014, .2, m='chrome', axis='y', c=True); [extr(circ(r, 6), .07, (0, s*.09, 0), 'rubber#26282c', b=.008) for s in sides()]; [cyl(r*.5, .072, (0, s*.09, 0), ('paint#c8302a', 'paint#e8b030', 'paint#3a8ad0')[k], axis='y', c=True, seg=16) for s in sides()]


@asset('play', 'bench-press-barbell', GY, 'weights gym fitness')
def _():
    b = 'plastic#1f2226'
    box(.3, 1.2, .08, (0, -.15, .42), b, b=.03); [beam((-.25, y, .03), (.25, y, .03), .06, .06, 'paint#c8302a') for y in (-.65, .35)]; [rod((0, y, .04), (0, y, .42), .035, 'paint#c8302a') for y in (-.65, .35)]
    for s in sides():
        box(.06, .06, 1.1, (s*.5, .4, 0), 'paint#c8302a'); box(.06, .6, .06, (s*.5, .4, 0), 'paint#c8302a'); tube([(s*.5, .37, 1.06), (s*.5, .3, 1.04), (s*.5, .28, 1.12)], .014, 'chrome', 7)
    beam((-.5, .43, .7), (.5, .43, .7), .05, .05, 'paint#c8302a')
    with node('barbell', 0, .32, 1.09):
        cyl(.014, 2.0, m='chrome', axis='x', c=True)
        for s in sides():
            cyl(.024, .32, (s*.84, 0, 0), 'chrome', axis='x', c=True); [(cyl(r, w, (s*x, 0, 0), m, axis='x', c=True, seg=32, b=.01), cyl(r*.35, w+.006, (s*x, 0, 0), 'steel', axis='x', c=True)) for x, r, w, m in ((.73, .22, .045, 'rubber#a82020'), (.79, .22, .045, 'rubber#2050a8'), (.845, .16, .04, 'rubber#d8a820'))]; cyl(.032, .03, (s*.89, 0, 0), 'black', axis='x', c=True)


@asset('play', 'treadmill-running', GY, 'gym cardio machine')
def _():
    g = 'plastic#30343a'
    box(.75, 1.7, .12, (0, 0, .06), g, b=.03); box(.52, 1.55, .02, (0, .03, .17), 'rubber'); [box(.1, 1.6, .03, (s*.32, .02, .17), 'plastic#5a6068', b=.008) for s in sides()]; box(.72, .4, .14, (0, -.62, .12), g, b=.05); [cyl(.05, .05, (s*.34, y, .05), 'rubber', axis='x') for s in sides() for y in (-.7, .7)]
    for s in sides():
        tube([(s*.36, -.55, .15), (s*.36, -.68, 1.1), (s*.36, -.62, 1.2)], .035, 'paint#c8ccd0', 10, 3); tube([(s*.36, -.64, 1.05), (s*.36, -.2, .98), (s*.36, -.05, .95)], .025, 'rubber', 9)
    with at(0, -.66, 1.18, (-24, 0, 0)):
        box(.8, .06, .4, m=g, b=.02); box(.42, .01, .24, (0, .033, .12), 'glow#3a9ae0*.8', b=0); text('5.0', .08, (0, .042, .2), 'glow#ffffff*1.4', rot=(0, 0, 180), t=.006); [cyl(.022, .012, (x, .035, .06), 'gloss'+c, axis='y') for x, c in ((-.1, '#d03030'), (0, '#f0b030'), (.1, '#3a9a4a'))]; [cyl(.05, .02, (s*.31, .0, .4), 'black') for s in sides()]


@asset('play', 'punching-bag-stand', GY+' boxing-and-combat-sports', 'gym training')
def _():
    beam((-.6, .5, .04), (.6, .5, .04), .08, .08, 'black'); [beam((s*.55, .5, .04), (s*.4, -.7, .04), .08, .08, 'black') for s in sides()]; box(.1, .1, 2.3, (0, .5, 0), 'black'); beam((0, .55, 2.28), (0, -.25, 2.28), .1, .1, 'black'); beam((0, .5, 1.85), (0, .1, 2.24), .07, .07, 'black')
    with node('bag', 0, -.15, 2.2):
        [chain((0, 0, 0), (.13*math.cos(a), .13*math.sin(a), -.34), .05, .007) for a in np.arange(4)*TAU/4+.4]; lathe([(0, -1.42), (.15, -1.42), (.18, -1.38), (.185, -.9), (.18, -.4), (.16, -.35), (0, -.35)], m='gloss#b8242a', seg=30, sm=1); [torus(.185, .012, (0, 0, z), 'black', seg=30, seg2=6) for z in (-.5, -1.25)]; text('BOX', .14, (0, -.186, -.95), 'white', t=.01)
    [cyl(.2, .06, (s*.3, .5, .08+.0*s), 'rubber', seg=24) for s in sides()]


@asset('play', 'soccer-goal-net', 'football-soccer team-sports-sim car-soccer', 'pitch sport football')
def _():
    w, W, H, D = 'white', 1.83*1.5, 2.0, 1.0
    [cyl(.06, H, (s*W, 0, 0), w) for s in sides()]; rod((-W-.06, 0, H), (W+.06, 0, H), .06, w, seg=14); [rod((s*W, 0, .03), (s*W, D*1.4, .03), .035, w) for s in sides()]; rod((-W, D*1.4, .03), (W, D*1.4, .03), .035, w); [tube([(s*W, 0, H), (s*W, .5, H-.02), (s*W, D*1.4, .05)], .025, w, 7, 0) for s in sides()]
    N = 26
    f = lambda x, t: (x, .5*t*2 if t < .5 else .5+(D*1.4-.5)*(t-.5)*2-.0, H-.02*t*2-.03*math.sin(x*3) if t < .5 else (H-.02)*(1-(t-.5)*2)+.04)
    [tube([f(-W+2*W*i/N, t) for t in (0, .25, .5, .62, .75, .88, 1)], .005, 'white', 4, 0) for i in range(N+1)]; [tube([f(x, t) for x in np.linspace(-W, W, 7)], .005, 'white', 4, 0) for t in np.linspace(.08, 1, 13)]
    for s in sides():
        [rod((s*W, y, .04), (s*W, y, H-.02-(0 if y < .5 else (y-.5)/(D*1.4-.5)*(H-.08))), .005, 'white', seg=4) for y in np.linspace(.15, 1.3, 9)]; [rod((s*W, 0, z), (s*W, .5+(D*1.4-.5)*(1-z/H), z), .005, 'white', seg=4) for z in np.linspace(.2, 1.85, 10)]
    ball(.11, (.6, -.7, .11), 'white', seg=20, rows=13); [extr(circ(.035, 5), .012, tuple(np.array((.6, -.7, .11))+np.array(d)*.105), 'black', b=0, rot=r) for d, r in (((0, -1, 0), (0, 0, 0)), ((1, 0, 0), (0, 0, 90)), ((-1, 0, 0), (0, 0, 90)), ((0, 0, 1), (90, 0, 0)))]


@asset('play', 'archery-target-stand', 'golf-and-mini-golf life-sim open-world-adventure', 'bow arrows sport range')
def _():
    [beam((s*.5, -.05, 0), (s*.28, .05, 1.6), .07, .05, 'pine', (0, 1, 0)) for s in sides()]; beam((0, .8, 0), (0, .08, 1.5), .07, .05, 'pine', (1, 0, 0)); beam((-.45, -.08, .5), (.45, -.08, .5), .1, .05, 'pine', (0, 1, 0))
    with at(0, -.14, 1.1, (-6, 0, 0)):
        cyl(.6, .16, m='straw', axis='y', seg=40, b=.02)
        for i, c in enumerate(('#f4f4f0', '#22252c', '#3a8ad0', '#d8302a', '#f0c820')):
            cyl(.54-.108*i, .012+.004*i, (0, -.082, 0), 'paint'+c, axis='y', seg=40)
        for x, z, a in ((.05, .06, 3), (-.16, -.1, -4), (.28, .2, 2)):
            with at(x, -.1, z, (a, 0, a)):
                rod((0, .05, 0), (0, -.55, 0), .007, 'pine'); [box(.002, .12, .05, (0, -.47, 0), 'cloth#d8302a' if k else 'cloth#f0c820', (0, k*120, 0), b=0) for k in range(3)]


@asset('play', 'skate-ramp-halfpipe', 'skate-and-extreme-sports physics-driving', 'park skateboard bmx')
def _():
    R = 1.6
    p = [(-2.4-.0, R)]+[(-2.0+1.0+0-R*0+(-1.0+1.0)*0-R*math.cos(t)*1.0+.0, R-R*math.sin(t)) for t in np.linspace(0, math.pi/2, 12)]
    p = [(-1.0-R*math.cos(t), R-R*math.sin(t)+.1) for t in np.linspace(0.05, math.pi/2, 12)]+[(1.0+R*math.sin(t), R-R*math.cos(t)+.1) for t in np.linspace(0, math.pi/2-.05, 12)]
    prof = [(-3.4, 0), (3.4, 0), (3.4, R+.05)]+p[::-1]+[(-3.4, R+.05)]
    extr(np.array(prof), 3.0, m='wood#a88058', b=.01); P = np.array(p); sheet(lambda u, v: (P[min(len(P)-1, int(round(u*(len(P)-1))))][0], (v-.5)*2.98, P[min(len(P)-1, int(round(u*(len(P)-1))))][1]+.012), len(P)-1, 1, 'wood#c8a478', .015)
    for s in sides():
        rod((s*2.6, -1.5, R+.05), (s*2.6, 1.5, R+.05), .03, 'steel'); rail([(s*3.36, -1.45, R+.05), (s*3.36, 1.45, R+.05)], .025, 4, 1.0)
        [extr(star(5, .3, .13), .03, (s*2.2, q*1.51, .8), 'paint#e8402a' if s > 0 else 'paint#3a8ad0') for q in sides()]


@asset('play', 'swimming-pool-lane-block', GY, 'olympic diving water sport')
def _():
    pass
    box(4.4, 1.2, .9, (0, 2.6, 0), 'concrete#c8ccca', b=.02); [box(.2, 4.4, .9, (s*2.1, -.2, 0), 'concrete#c8ccca') for s in sides()]; box(4.4, .2, .9, (0, -2.4, 0), 'concrete#c8ccca'); box(4.0, 4.4, .06, (0, -.2, .02), 'tile#a8dce8'); sheet(lambda u, v: ((u-.5)*4.0, -.2+(v-.5)*4.4, .74+.012*math.sin(u*31+v*9)+.012*math.sin(v*27-u*13)), 34, 38, 'gem#4ab8d8', .01)
    [box(.2, 4.2, .02, (x, -.2, .075), 'paint#1a3a7a', b=0) for x in (-1.0, 1.0)]
    for x in (0,):
        [cyl(.055, .1, (x, -2.2+i*.125, .77), 'gloss'+('#d8302a' if i//4 % 2 else '#f4f4f0'), axis='y', c=True, seg=14) for i in range(34)]
    for i, x in enumerate((-1.0, 1.0)):
        with at(x, 2.35, .9):
            hull([(a*w, y, z) for a in sides() for w, y, z in ((.3, .3, 0), (.3, -.2, 0), (.28, -.32, .42), (.28, .3, .52))], 'white'); beam((0, .28, .54), (0, -.33, .44), .56, .04, 'rubber#2a6ab0', (0, 0, 1)); text(str(i+1), .2, (0, -.29, .13), 'paint#d8302a', rot=(-14, 0, 0), t=.03)


@asset('play', 'baseball-bat-glove-base', 'team-sports-sim', 'sport field gear')
def _():
    with at(0, 0, .035, (0, 0, 35)):
        lathe([(0, 0), (.028, .003), (.028, .012), (.014, .025), (.014, .3), (.032, .6), (.034, .8), (.025, .84), (0, .845)], (0, -.45, 0), 'wood#c89a62', 26, (-90, 0, 0), sm=2); cyl(.0152, .24, (0, -.29, 0), 'rubber', axis='y')
    with at(.28, .22, .06, (0, 0, -20)):
        l = 'plastic#8a4a24'
        sdf([((0, 0, 0), None, (.11, .1, .035), 0, '#ffffff')]+[((x, .05, .0), (x*1.7, .2-.03*abs(x)*8, .045), .03, .024, '#ffffff') for x in (-.075, -.03, .015, .06)]+[((.09, -.02, .0), (.16, .08, .06), .034, .028, '#ffffff'), ((0, -.09, 0), (0, -.15, .01), .06, .055, '#ffffff')], .015, 54, l, cuts=[((.0, .03, .085), None, (.085, .09, .06), 0, '#ffffff')]); [rod((.075+i*.012, .06+i*.02, .035), (.13+i*.006, .04+i*.02, .05), .005, 'leather#c89a5a') for i in range(4)]; ball(.037, (0, .03, .055), 'white', seg=20, rows=13); [torus(.03, .0018, (s*.018, .03, .055), 'gloss#c8202a', rot=(0, 90, 0), seg=22, seg2=4) for s in sides()]
    with at(-.3, -.1, 0, (0, 0, 10)):
        box(.38, .38, .06, m='cloth#f4f0e4', b=.02)


@asset('play', 'yoga-mat-kettlebell', GY, 'fitness exercise home gym')
def _():
    box(.6, 1.5, .012, m='rubber#7a5ab0', b=.003); cyl(.05, .6, (0, .78, .05), 'rubber#7a5ab0', axis='x', seg=26); [cyl(.03, .604, (0, .78, .05), 'rubber#5a3a90', axis='x', seg=20)]
    for x, y, r, c in ((.5, -.3, .1, '#d8402a'), (.52, .0, .08, '#3a9a8a')):
        with at(x, y, 0):
            lathe([(0, 0), (r*.7, 0), (r, r*.7), (r*.95, r*1.3), (r*.5, r*1.75), (0, r*1.8)], m='rubber'+c, seg=30, sm=2); tube([(-r*.5, 0, r*1.55), (-r*.72, 0, r*2.3), (-r*.4, 0, r*2.85), (r*.4, 0, r*2.85), (r*.72, 0, r*2.3), (r*.5, 0, r*1.55)], r*.17, 'chrome', 12, 5); cyl(r*.45, .006, (0, -r*.93, r*.95), 'white', axis='y', c=True, seg=22)
    ball(.3, (-.65, .3, .3), 'gloss#3a9ad0', seg=34, rows=20); [torus(.3*math.cos(e), .004, (-.65, .3, .3+.3*math.sin(e)), 'gloss#3a9ad0', seg=34, seg2=5) for e in (-.5, -.25, 0, .25, .5)]; [box(.1, .22, .14, (-.45+i*.0, -.45-i*.0, 0), 'rubber#f0a040', b=.012)for i in range(1)]


# ---- pets
PT = 'virtual-pet life-sim'


@asset('creatures', 'cat-tabby-sitting', PT, 'kitten feline orange')
def _():
    c, b = '#d88a3a', '#f8ecd8'
    P = [((0, .06, .13), (0, -.02, .27), .105, .075, c), ((0, -.05, .22), None, (.055, .04, .08), 0, b), ((0, -.035, .37), None, (.075, .07, .065), 0, c), ((0, -.09, .35), None, (.035, .03, .025), 0, b), ((0, .15, .05), (.14, .12, .03), .03, .026, c), ((.14, .12, .03), (.15, -.06, .03), .026, .018, c)]
    for s in sides():
        P += [((s*.075, .02, .07), None, (.05, .08, .065), 0, c), ((s*.045, -.07, .2), (s*.045, -.095, .03), .03, .024, c), ((s*.045, -.1, .02), (s*.045, -.13, .018), .024, .02, b), ((s*.08, -.05, .02), (s*.085, -.09, .02), .024, .022, b)]
    V = sdf(P, .014, 80, 'fur#ffffff'); f = lambda x, z: front(V, x, z)
    for s in sides():
        lathe([(0, .07), (.012, .045), (.03, 0), (0, 0)], (s*.045, -.025, .41), 'fur'+c, 12, (0, s*14, 0)); ball(.017, (s*.032, f(s*.032, .385)+.003, .385), 'gem#8ac040', s=(1, .5, 1), seg=14, rows=9); ball(.008, (s*.032, f(s*.032, .385)-.0035, .385), 'black', s=(.5, .4, 1.4), seg=9, rows=7); [rod((s*.02, f(s*.02, .35), .35), (s*.11, f(s*.02, .35)-.005, .35+.012*(k-1)), .0008, 'white', seg=4) for k in range(3)]
        [tube([(s*.065, -.045+.03*k, .4-.02*k), (s*.075, -.03+.03*k, .37-.02*k)], .006, 'fur#a85a20', 5, 0) for k in range(2)]
    ball(.009, (0, f(0, .362)-.001, .362), 'skin#e88a8a', s=(1.2, .7, .8), seg=10, rows=7); [box(.012, .004, .035, (x, f(x, .425)-.001, .41), 'fur#a85a20', (-25, 0, 0), b=.001) for x in (-.018, 0, .018)]; torus(.06, .008, (0, -.03, .305), 'cloth#2a6ab0', rot=(14, 0, 0), seg=24, seg2=6); ball(.011, (0, -.092, .285), 'gold', seg=10, rows=7)
    for i in range(5):
        torus(.0285-.002*i, .003, (.147, .1-.03*i, .03), 'fur#a85a20', axis='y', seg=14, seg2=4)


@asset('creatures', 'puppy-golden-playful', PT, 'dog retriever cute')
def _():
    c, b = '#e0b060', '#f4e0b8'
    P = [((0, .16, .24), (0, -.1, .2), .085, .095, c), ((0, -.14, .28), (0, -.19, .34), .07, .06, c), ((0, -.22, .39), None, (.08, .08, .075), 0, c), ((0, -.28, .37), (0, -.33, .36), .042, .034, b), ((0, .22, .28), (0, .3, .4), .025, .02, c), ((0, .3, .4), (.02, .28, .48), .02, .008, b), ((0, .02, .17), None, (.06, .13, .06), 0, b)]
    for s in sides():
        P += [((s*.055, .16, .2), (s*.06, .18, .05), .045, .03, c), ((s*.06, .17, .025), (s*.06, .14, .022), .032, .028, b), ((s*.055, -.12, .16), (s*.06, -.24, .05), .036, .028, c), ((s*.06, -.25, .03), (s*.06, -.29, .025), .03, .027, b), ((s*.07, -.2, .43), (s*.1, -.21, .34), .028, .022, '#c08a3a')]
    V = sdf(P, .014, 80, 'fur#ffffff'); f = lambda x, z: front(V, x, z); ball(.014, (0, f(0, .373)-.003, .373), 'black', s=(1.2, .8, .9), seg=12, rows=8); eyes(.036, f(.036, .415), .415, .013); tube([(0, -.352, .345), (0, -.38, .325), (0, -.385, .3)], [.014, .016, .007], 'skin#e86a7a', 9, flat=.4); torus(.062, .009, (0, -.175, .325), 'cloth#d8302a', rot=(60, 0, 0), seg=22, seg2=6); cyl(.012, .003, (0, -.23, .288), 'gold', rot=(65, 0, 0)); ball(.035, (.05, -.42, .035), 'cloth#c8e040', seg=16, rows=11)


@asset('creatures', 'hamster-in-wheel', PT, 'rodent cage running')
def _():
    lathe([(0, 0), (.11, 0), (.1, .012), (0, .015)], m='plastic#5a9ad0', seg=28); [beam((s*.06, .055, .01), (0, .055, .16), .012, .008, 'plastic#5a9ad0', (0, 1, 0)) for s in sides()]
    with node('wheel', 0, 0, .16):
        [torus(.13, .004, (0, y, 0), 'plastic#f0c040', axis='y', seg=44, seg2=7) for y in (-.04, .04)]; [rod((.13*math.cos(a), -.04, .13*math.sin(a)), (.13*math.cos(a), .04, .13*math.sin(a)), .0025, 'plastic#f0c040', seg=5) for a in np.arange(40)*TAU/40]; [rod((0, .045, 0), (.13*math.cos(a), .042, .13*math.sin(a)), .003, 'plastic#f0c040', seg=6) for a in np.arange(3)*TAU/3]; cyl(.01, .02, (0, .05, 0), 'plastic#5a9ad0', axis='y')
    c, b = '#d8a060', '#f8f0e0'
    P = [((.02, 0, .072), (-.02, 0, .076), .034, .032, c), ((.0, 0, .058), None, (.036, .026, .022), 0, b), ((-.05, 0, .088), None, (.026, .026, .025), 0, c), ((-.07, 0, .082), None, (.012, .018, .012), 0, b), ((.055, 0, .066), None, (.008, .006, .006), 0, '#e8a0a0')]+[p for s in sides() for p in (((-.02, s*.02, .05), (-.035, s*.022, .037), .008, .005, '#e8a0a0'), ((.028, s*.024, .052), (.03, s*.026, .038), .01, .006, '#e8a0a0'), ((-.04, s*.02, .11), None, (.009, .006, .01), 0, '#c08a50'))]
    sdf(P, .004, 70, 'fur#ffffff'); [ball(.005, (-.073, s*.02, .096), 'black', seg=9, rows=6) for s in sides()]; ball(.003, (-.083, 0, .085), 'skin#e87a8a', seg=7, rows=5)


@asset('creatures', 'rabbit-white-carrot', PT+' farming-sim', 'bunny easter pet')
def _():
    c = '#f6f3ee'
    P = [((0, .08, .12), (0, -.05, .14), .1, .085, c), ((0, -.13, .22), None, (.065, .07, .065), 0, c), ((0, -.19, .205), None, (.035, .03, .028), 0, c), ((0, .19, .13), None, (.04, .04, .04), 0, '#ffffff')]
    for s in sides():
        P += [((s*.075, .09, .08), None, (.045, .075, .07), 0, c), ((s*.08, .08, .02), (s*.08, -.03, .018), .026, .022, c), ((s*.035, -.08, .1), (s*.035, -.13, .02), .03, .02, c), ((s*.03, -.1, .27), (s*.045, -.05, .36), .022, .026, c), ((s*.045, -.05, .36), (s*.05, -.03, .42), .024, .01, c)]
    V = sdf(P, .014, 76, 'fur#ffffff'); f = lambda x, z: front(V, x, z); eyes(.045, f(.045, .24), .24, .0125, 'gloss#3a1a1a'); ball(.008, (0, f(0, .214)-.001, .214), 'skin#f0a0a8', s=(1.2, .7, .8), seg=10, rows=7); [tube([(s*.037, -.107, .3), (s*.048, -.075, .36), (s*.052, -.058, .4)], [.008, .013, .004], 'skin#f4b8bc', 7, flat=.5) for s in sides()]
    with at(.1, -.22, .022, (0, 0, 40)):
        lathe([(0, 0), (.02, .01), (.018, .04), (.004, .14), (0, .15)], (0, .06, 0), 'gloss#f0802a', 18, (90, 0, 0)); [leaf(.09, .02, (0, .06, 0), 'leaf#4a9a3a', (0, -10+8*i, 90+(i-2)*20), t=.001) for i in range(5)]


@asset('creatures', 'parakeet-pair-perch', PT, 'budgie birds cage pet')
def _():
    lathe([(0, 0), (.1, 0), (.09, .015), (.012, .025), (.01, .2), (0, .2)], m='pine', seg=26); rod((-.16, 0, .2), (.16, 0, .2), .009, 'pine')
    for x, c, d, a in ((-.06, '#5ac040', '#f0e040', 12), (.07, '#4a9ae0', '#f4f8fc', -14)):
        with at(x, 0, .205, (0, 0, a)):
            V = sdf([((0, .01, .035), (0, -.005, .085), .024, .024, c), ((0, -.012, .115), None, (.022, .023, .021), 0, d), ((0, .02, .03), (0, .06, -.06), .014, .005, c)], .006, 52, 'fur#ffffff'); e = front(V, 0, .115); tube([(0, e+.003, .119), (0, e-.007, .115), (0, e-.007, .103)], [.008, .007, .001], 'gloss#f0b040', 7); eyes(.0145, front(V, .0145, .122), .122, .0036)
            for s in sides():
                leaf(.085, .028, (s*.022, -.005, .08), 'leaf'+c, (0, 62, 90-s*8), droop=.1, t=.003); [torus(.0225, .0012, (0, .0, .08+.007*k), 'black', rot=(-20, 0, 0), seg=16, seg2=4, arc_=180) for k in range(3)] if s > 0 else None; [rod((s*.01, -.012, .008), (s*.01+q*.004, -.02, -.004), .002, 'skin#c89a8a', seg=5) for q in sides()]
            [ball(.0025, (s*.009, front(V, .009, .1), .1), 'black', seg=6, rows=4) for s in sides()]
    lathe([(0, 0), (.018, 0), (.02, .02), (.018, .02), (.016, .003), (0, .003)], (.15, 0, .21), 'chrome', 18); cyl(.0165, .003, (.15, 0, .222), 'food#d8c070')


@asset('creatures', 'turtle-pet-terrarium', PT, 'aquarium tank reptile')
def _():
    W, D, H = .5, .3, .28
    [box(W, .006, H, (0, s*D/2, .01), 'glass', b=0) for s in sides()]; [box(.006, D, H, (s*W/2, 0, .01), 'glass', b=0) for s in sides()]; box(W+.02, D+.02, .02, m='black', b=.004); [box(W+.02, .014, .014, (0, s*D/2, H), 'black') for s in sides()]; [box(.014, D+.02, .014, (s*W/2, 0, H), 'black') for s in sides()]
    box(W-.012, D-.012, .03, (0, 0, .02), 'sand', b=0); rock(.2, .16, .1, (-.12, .03, .04), 'stone#8a8478', sub=2); extr(np.array(rrect(.24, D-.014, .03, 4))+[.12, 0], .008, (0, 0, .046), 'liquid#4aa8b8', 'xy', b=0)
    [tuft(8, .16, .014, .03, at_=(.2, .1-.05*i, .045)) for i in range(3)]; tube([(-.2, .1, .28), (-.2, .1, .4), (-.12, .04, .42)], .006, 'black', 7); lathe([(0, .05), (.02, .05), (.045, 0), (.04, 0), (0, .03)], (-.11, .03, .36), 'black', 20); ball(.02, (-.11, .03, .365), 'glow#ffd890*1.6', seg=12, rows=8)
    with at(-.12, .01, .095, (0, 0, 20)):
        lathe([(.045, 0), (.05, .006), (.035, .026), (0, .034)], m='scale#4a7a3a', seg=26, sm=1); ball(.04, (0, 0, .004), 'skin#c8b050', s=(1, 1, .25), seg=18, rows=8); [extr(circ(.013, 6), .004, (.0+.022*math.cos(a), .022*math.sin(a), .026), 'scale#6a9a4a', 'xy', b=.001, rot=(-30*math.sin(a), 30*math.cos(a), 0)) for a in np.arange(6)*TAU/6]
        sdf([((0, -.04, .008), (0, -.065, .018), .01, .012, '#7a9a4a')]+[((s*.03, y, .004), (s*.052, y*1.4, .0), .01, .008, '#7a9a4a') for s in sides() for y in (-.028, .028)], .006, 34, 'skin#ffffff'); eyes(.0095, -.07, .022, .0028)


@asset('home', 'dog-house-bowl', PT, 'kennel puppy wood')
def _():
    r = 'wood#b8442e'
    box(.9, 1.1, .06, m='driftwood'); [box(.04, 1.0, .6, (s*.4, 0, .06), r) for s in sides()]; box(.84, .04, .6, (0, .5, .06), r)
    o = [(-.42, .06), (.42, .06), (.42, .66), (0, 1.02), (-.42, .66)]; h = np.vstack([[(-.19, .08), (.19, .08)], [(.19*math.cos(t), .38+.19*math.sin(t)) for t in np.linspace(0, math.pi, 10)]])
    extr(o, .04, (0, -.5, 0), r, b=0, holes=[h]); hull([(x, y, z) for x, z in ((-.42, .66), (.42, .66), (0, 1.02)) for y in (.48, .52)], r); [hull([(s*x, y, z+t) for x, z in ((.0, 1.02), (.52, .57)) for y in (-.62, .62) for t in (0, .05)], 'slate') for s in sides()]
    box(.36, .02, .1, (0, -.525, .7), 'white', b=.004); text('REX', .065, (0, -.538, .718), 'black', t=.004)
    with at(.62, -.6, 0):
        lathe([(0, 0), (.13, 0), (.1, .06), (.09, .06), (.08, .02), (0, .02)], m='gloss#3a8ad0', seg=30); [ball(.014, (.05*math.sqrt(i/16)*math.cos(i*2.4)*1.4, .05*math.sqrt(i/16)*math.sin(i*2.4)*1.4, .045+.01*(i % 3)), 'food#8a5a30', s=(1, 1, .7), seg=8, rows=5) for i in range(16)]
    with at(-.6, -.7, .025, (0, 0, 30)):
        rod((-.06, 0, 0), (.06, 0, 0), .013, 'bone'); [ball(.02, (s*.07, q*.014, 0), 'bone', seg=10, rows=7) for s in sides() for q in sides()]


@asset('home', 'cat-tree-scratching-post', PT, 'pet tower toy')
def _():
    f = 'cloth#c8b498'
    box(.7, .5, .05, m=f, b=.015)
    for x, y, h in ((-.2, .1, 1.3), (.2, .1, .65), (.2, -.12, .3)):
        cyl(.045, h, (x, y, .05), 'rope', seg=18); [torus(.0455, .006, (x, y, .08+i*.035), 'rope', seg=16, seg2=4) for i in range(int(h/.035)-1)]
    box(.34, .34, .04, (.2, .05, .7), f, b=.015); box(.4, .36, .04, (-.2, .1, 1.35), f, b=.015); lathe([(.15, 0), (.19, .03), (.19, .1), (.17, .1), (.16, .04), (0, .03)], (-.2, .1, 1.38), f, 28); cyl(.155, .03, (-.2, .1, 1.41), 'cloth#e8d8c0', seg=26)
    with at(-.12, -.05, .05):
        box(.34, .3, .34, m=f, b=.02); cyl(.11, .02, (0, -.152, .17), 'black', axis='y', c=True, seg=28); torus(.112, .012, (0, -.155, .17), 'cloth#a08a6a', axis='y', seg=28, seg2=7)
    beam((.2, -.1, .72), (.05, -.38, .06), .16, .025, f); [box(.15, .02, .015, (.2-.03*i, -.13-.055*i, .69-.13*i), 'cloth#a08a6a', (-60, 0, -28), b=.003) for i in range(5)]; rod((.33, -.08, .7), (.33, -.08, .5), .002, 'rope', seg=4); ball(.028, (.33, -.08, .48), 'cloth#d8402a', seg=12, rows=8)


@asset('creatures', 'guinea-pig-hutch', PT, 'rodent cavy cute')
def _():
    lathe([(0, 0), (.3, 0), (.24, .02), (0, .03)], m='straw', seg=26); [rod((.25*math.cos(i*2.4)*math.sqrt(i/30), .25*math.sin(i*2.4)*math.sqrt(i/30), .02), (.25*math.cos(i*2.4)*math.sqrt(i/30)+rand(-.08, .08), .25*math.sin(i*2.4)*math.sqrt(i/30)+rand(-.08, .08), .035), .002, 'straw', seg=4) for i in range(30)]
    [box(.26, .012, .13, (0, .12+s*.09, .02), 'pine') for s in sides()]; [box(.012, .19, .13, (s*.124, .12, .02), 'pine') for s in sides()]; [hull([(x, .12+s*y, z+t) for x in (-.15, .15) for y, z in ((0, .21), (.13, .14)) for t in (0, .012)], 'wood#a87848') for s in sides()]; extr(np.vstack([[(-.05, 0), (.05, 0)], [(.05*math.cos(t), .05+.045*math.sin(t)) for t in np.linspace(0, math.pi, 9)]]), .012, (0, .022, .022), 'black')
    c, b, d = '#a85a2a', '#f4ece0', '#2a2220'
    V = sdf([((0, .03, .075), (0, -.03, .075), .055, .052, c), ((0, .0, .075), None, (.056, .03, .055), 0, b), ((0, -.09, .085), None, (.042, .05, .042), 0, d), ((0, -.13, .078), None, (.02, .02, .02), 0, b)]+[((s*.028, y, .035), (s*.03, y-.02, .026), .011, .009, '#e8a8a0') for s in sides() for y in (-.07, .05)], .009, 64, 'fur#ffffff', at_=(.08, -.12, 0), rot=(0, 0, 25))
    with at(.08, -.12, 0, (0, 0, 25)):
        eyes(.031, front(V, .031, .1), .1, .0085, 'gloss#5a1a14'); [leaf(.035, .03, (s*.036, -.075, .122), 'skin#6a4a44', (0, 30, 0 if s > 0 else 180), t=.002) for s in sides()]; ball(.006, (0, front(V, 0, .084)-.001, .084), 'skin#e88a8a', seg=8, rows=5)


@asset('creatures', 'pony-brown-saddled', PT+' farming-sim open-world-adventure', 'horse riding small')
def _():
    c, w = '#8a5530', '#f0e4d0'
    P = [((0, .32, .78), (0, -.28, .78), .2, .205, c), ((0, -.34, .88), (0, -.56, 1.15), .15, .1, c), ((0, -.58, 1.2), None, (.085, .1, .095), 0, c), ((0, -.62, 1.18), (0, -.79, 1.04), .075, .055, c), ((0, -.79, 1.04), None, (.052, .045, .045), 0, w)]
    for s in sides():
        for y in (.36, -.3):
            P += [((s*.12, y, .7), (s*.125, y+.02, .4), .1, .055, c), ((s*.125, y+.02, .4), (s*.125, y+.01, .12), .046, .04, c), ((s*.125, y+.01, .14), (s*.125, y, .05), .044, .052, w)]
    sdf(P, .018, 82, 'fur#ffffff'); eyes(.08, -.645, 1.215, .018); [leaf(.09, .05, (s*.045, -.55, 1.27), 'leaf'+c, (0, -75, 90), t=.01) for s in sides()]
    m = 'fur#e8d4a0'
    [tube([(0, -.6+.045*i, 1.3-.055*i), (.05, -.57+.045*i, 1.28-.055*i), (.12, -.55+.04*i, 1.12-.05*i), (.13, -.55+.04*i, 1.0-.045*i)], [.025, .035, .03, .004], m, 7) for i in range(7)]; tube([(0, -.62, 1.3), (0, -.7, 1.24), (0, -.71, 1.16)], [.035, .035, .005], m, 8); [tube([(.02*i, .5, .88), (.03*i, .62, .8), (.04*i, .64, .5), (.05*i, .6, .3)], [.03, .045, .045, .005], m, 8) for i in (-1, 0, 1)]
    sheet(lambda u, v: (.225*math.sin((u-.5)*3.6), .22-.42*v, .79+.215*math.cos((u-.5)*3.6)), 18, 5, 'cloth#2a5a9a', .015)
    loft([[(x*w_, y, z0+z*h+.05*abs(x)**2*-1) for x, z in rrect(2, 2, .8, 4)] for y, w_, h, z0 in ((-.14, .05, .05, 1.06), (-.1, .1, .025, 1.03), (.04, .13, .022, 1.025), (.15, .14, .03, 1.05), (.19, .1, .05, 1.08))], 'leather#5a2f1a'); [tube([(s*.17, -.03, .95), (s*.235, -.03, .8), (s*.235, -.03, .6)], .008, 'leather#5a2f1a', 6) for s in sides()]; [torus(.045, .008, (s*.235, -.03, .555), 'chrome', axis='y', seg=18, seg2=6) for s in sides()]; torus(.21, .012, (0, 0, .78), 'leather#5a2f1a', axis='y', seg=30, seg2=6)
    [tube([(s*.05, -.8, 1.06), (s*.1, -.62, 1.08), (s*.11, -.35, 1.1), (s*.04, -.14, 1.12)], .006, 'leather#5a2f1a', 6) for s in sides()]; torus(.065, .007, (0, -.755, 1.07), 'leather#5a2f1a', rot=(45, 0, 0), seg=20, seg2=5)
