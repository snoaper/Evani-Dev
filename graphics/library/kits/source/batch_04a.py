"""Batch 4: people and robots."""
from batch_04_lib import *  # noqa: F401,F403

NPC = RPG+' turn-based-jrpg life-sim'
UP = np.array([0, 0, 1.])


# ---- people
@asset('characters', 'villager-farmer', NPC+' farming-sim', 'npc human person man')
def _():
    rich(4.4)
    A = (((-.285, -.02, 1.13), (-.245, -.225, 1.10)), None)
    f = figure(1.76, 1.04, '#cf9468', top='#c8a35a', low='#4a5c78', shoe='#5a3a24', arms=A, grips=(UP, None), curl=(.86, .3), belt=None, collar='cloth#c8a35a', shaft=.12, cuffs='#4a3020', sleeve='long',
               hair='#7a5230', hs='buzz', hat=.075, eye='#4a6a7a', old=1., stubble='#a87c58', grin=.8)
    den = 'cloth#4a5c78'
    with at(s=f['h']):
        # dungaree bib, straps and buttons
        sheet(lambda u, v: ((u-.5)*(.235-.03*v), -.116-.006*math.cos((u-.5)*3)*0-.012*math.sin(math.pi*min(1, v*1.1))+.10*abs(u-.5)**2.2, .955+.335*v), 12, 10, den, .008)
        with at(0, -.133, 1.16):
            extr(rrect(.115, .095, .014, 3), .006, m=den, b=.002)
            stitches([(-.05, -.004, -.038), (.05, -.004, -.038), (.05, -.004, .038)], .007)
            stitches([(-.05, -.004, .034), (.05, -.004, .034)], .007)
        for s in sides():
            tube([(s*.088, -.118, 1.255), (s*.092, -.112, 1.33), (s*.088, -.070, 1.425), (s*.080, .02, 1.487), (s*.066, .085, 1.40), (s*.03, .118, 1.20), (s*.02, .125, 1.02)], .021, den, 8, 4, flat=.22)
            cyl(.0135, .008, (s*.088, -.128, 1.265), 'brass', axis='y', seg=18)
            box(.05, .012, .06, (s*.088, -.118, 1.225), den, b=.003)
            with at(s*.105, -.098, .80, (0, 0, s*18)):
                sheet(lambda u, v: ((u-.5)*.095, .0, .11*v-.012*math.sin(math.pi*u)*(1-v)), 6, 3, den, .006)
        tube([tuple(p) for p in np.c_[circ(1, 30)*[.160, .118]+[0, .008], np.full(30, .985)]], .017, den, 7, 0, True, flat=1.)
        # neckerchief
        tube([(-.075, .03, 1.485), (-.06, -.055, 1.462), (0, -.083, 1.44), (.06, -.055, 1.462), (.075, .03, 1.485), (0, .085, 1.50)], .017, 'cloth#a8382a', 9, 5, True)
        for s, l in ((-1, .07), (1, .09)):
            tube([(0, -.092, 1.435), (s*.018, -.108, 1.40), (s*.026, -.112, 1.44-l)], [.012, .018, .004], 'cloth#a8382a', 8, 4, flat=.35)
        ball(.015, (0, -.096, 1.437), 'cloth#a8382a', s=(1.1, .8, .9))
    # woven straw hat
    c = f['head']
    with at(c[0], c[1]+.012, c[2]+.062, (-7, 3, 0), 1.07):
        lathe([(.086, -.004), (.13, -.018), (.185, -.030), (.196, -.022), (.187, -.022), (.13, -.010), (.092, .004), (.090, .055), (.078, .088), (.05, .098), (0, .092), (0, .086), (.045, .090), (.072, .082), (.083, .053), (.086, -.004)], m='straw', seg=48, sm=2)
        for i in range(9):
            r = .098+.011*i
            torus(r, .0024, (0, 0, -.006-.0026*i), 'straw#b89550', seg=48, seg2=5)
        for i in range(7):
            torus(.0915-.0016*i-.0016*max(0, i-3)**2, .0024, (0, 0, .014+.011*i), 'straw#b89550', seg=40, seg2=5)
        lathe([(.0925, .006), (.0945, .008), (.0935, .028), (.0915, .030)], m='cloth#6a3a2a', seg=40)
        for i in range(12):
            t = i*2.4
            rod((.19*math.cos(t), .19*math.sin(t), -.024), (.204*math.cos(t+.05), .204*math.sin(t+.05), -.026+rand(-.008, .008)), .0014, 'straw', seg=4)
    r = f['r']
    # hay fork
    tube([(r[0], r[1], .015), (r[0]+.004, r[1], .8), (r[0], r[1], 1.55)], .0145, 'wood#a07a4c', 12, 4)
    lathe([(.0155, 0), (.018, .004), (.0165, .11), (.010, .13), (0, .13)], (r[0], r[1], 1.47), 'iron', 14)
    for i in (-1.5, -.5, .5, 1.5):
        tube([(r[0], r[1], 1.585), (r[0]+i*.03, r[1]-.004, 1.605), (r[0]+i*.052, r[1]+.004, 1.66), (r[0]+i*.050, r[1]-.02, 1.80), (r[0]+i*.047, r[1]-.052, 1.92)], [.008, .0075, .006, .005, .0012], 'iron', 8, 4)


@asset('characters', 'blacksmith-burly', NPC, 'npc human person smith')
def _():
    rich(3.3)
    sk = '#b87850'
    A = (((-.335, -.03, 1.16), (-.255, -.255, 1.12)), ((.36, .05, 1.17), (.335, -.10, .965)))
    f = figure(1.84, 1.22, sk, top='#8a7a62', low='#3f3a35', shoe='#2f241c', arms=A, grips=((0, -1, .12), None), curl=(.88, .62), sleeve='short', belly=.10, muscle=1., chest=.02, belt='#3a2618', shaft=.16, cuffs='#2a1c14',
               hair='#3a2418', hs=None, scalp='#a4694a', beard=('#4a2c1a', 1.5, 'full'), brow='#3a2418', jaw=1.12, old=1.2, eye='#3a4a5a')
    lea = 'leather#5a3a26'
    with at(s=f['h']):
        # scorched leather apron
        def ap(u, v):
            x = (u-.5)
            w = .33+.13*np.clip((.62-v)/.2, 0, 1)
            return x*w*(1+.06*(1-v)), -.168-.045*math.exp(-((v-.55)/.22)**2)+.42*abs(x)**2.3*(1 if v < .62 else .75)+.030*max(0, v-.8)/.2+.008*math.sin(x*19)*(1-v), .46+.90*v
        sheet(ap, 24, 26, lea, .009)
        P = [ap(u, .012) for u in np.linspace(.02, .98, 24)]
        for e in ([ap(u, .018) for u in np.linspace(.03, .97, 26)], [ap(.03, v) for v in np.linspace(.02, .98, 26)], [ap(.97, v) for v in np.linspace(.02, .98, 26)], [ap(u, .985) for u in np.linspace(.05, .95, 14)]):
            stitches([np.add(p, (0, -.0055, 0)) for p in e], .010, .0014, 'rope#c8a878')
        for s in sides():
            tube([ap(.5+s*.44, .975), (s*.115, -.09, 1.43), (s*.07, .02, 1.505), (0, .085, 1.49)], .016, lea, 7, 4, flat=.25)
            cyl(.010, .007, np.add(ap(.5+s*.43, .955), (0, -.008, 0)), 'brass', axis='y', seg=14)
            tube([ap(.5+s*.49, .60), (s*.20, .02, 1.02), (s*.10, .13, 1.01), (0, .145, 1.0)], .013, lea, 7, 4, flat=.3)
        # pocket with tongs
        q = np.array(ap(.5, .33))
        with at(*(q+[.055, -.010, 0]), rot=(4, 0, 0)):
            extr(rrect(.13, .12, .014, 3), .010, m='leather#4a2e1e', b=.003)
            stitches([(-.055, -.006, .05), (-.055, -.006, -.05), (.055, -.006, -.05), (.055, -.006, .05)], .009, .0013, 'rope#c8a878')
            for s in sides():
                tube([(s*.012, .004, -.02), (s*.016, .002, .09), (-s*.004, -.002, .15), (-s*.020, 0, .18), (-s*.006, 0, .215)], .0045, 'iron', 7, 4)
        # wrist guards
        for s, (e, w_) in zip(sides(), A):
            e, w_ = np.array(e), np.array(w_)
            d = w_-e
            with within(frame(e+d*.62, np.cross(d, (.1, .2, 1)), d)):
                lathe([(.046, 0), (.050, .004), (.043, .068), (.039, .070)], m='leather#3a2418', seg=22)
                for z in (.014, .054):
                    torus(.0495-.07*z, .0035, (0, 0, z), 'iron', seg=22, seg2=6)
    # hammer
    r = f['r']
    with at(*r, rot=(-7, 0, 0)):
        tube([(0, .17, 0), (0, .05, 0), (0, -.12, 0), (0, -.25, 0)], [.018, .015, .0135, .014], 'wood#8a5c34', 12, 4, flat=1.2)
        with at(0, -.262, 0):
            box(.048, .052, .058, (0, 0, 0), 'iron', b=.007, c=True)
            lathe([(0, .025), (.022, .025), (.030, .034), (.034, .050), (.034, .070), (.029, .077), (0, .079)], m='iron', seg=24)
            loft([[(x*a, y*b_, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for a, b_, z in ((.024, .024, -.025), (.022, .020, -.045), (.028, .010, -.072), (.029, .004, -.082))], 'iron')
            box(.018, .03, .064, m='wood#6a4424', c=True, b=.002)


@asset('characters', 'merchant-robed', NPC+' space-trading-sim', 'npc human person trader')
def _():
    rich(2.5)
    A = (((-.27, -.06, 1.13), (-.10, -.275, 1.105)), ((.285, -.03, 1.13), (.225, -.245, 1.14)))
    f = figure(1.70, 1.16, '#c08a60', top='#7a3a6e', robe='#7a3a6e', shoe='#3a2418', belly=.10, arms=A, grips=((-.6, .1, .9), (.9, -.35, .1)), curl=(.35, .30), belt='cloth#c89a34',
               hair='#4a4038', hs='buzz', hat=.07, beard=('#574a40', 1.0, 'full'), old=1.3, eye='#4a3018', grin=1.)
    tr = 'cloth#d8a83c'
    with at(s=f['h']):
        # stole with embroidered ends
        for s in sides():
            def st(u, v, s=s):
                z = .42+1.03*v
                y = -.150-.050*math.exp(-((z-1.09)/.13)**2)-.075*np.clip((.95-z)/.6, 0, 1)
                y = np.interp(z, [.42, .7, .95, 1.09, 1.25, 1.36, 1.43, 1.47], [-.235, -.215, -.190, -.215, -.165, -.128, -.085, -.045])
                return s*(.072+(u-.5)*.075-.010*np.clip((z-1.2)/.25, 0, 1)), y+.25*abs(u-.5)**3+.004*math.sin(z*34+u*3), z
            sheet(st, 6, 34, tr, .006)
            for v in (.03, .055, .115, .14):
                tube([np.add(st(u, v), (0, -.005, 0)) for u in np.linspace(.02, .98, 6)], .0034, 'cloth#7a2a34', 5, 0)
            for j in range(3):
                q = np.add(st(.5, .30+.17*j), (0, -.005, 0))
                extr([(0, -.022), (.016, 0), (0, .022), (-.016, 0)], .004, tuple(q), 'cloth#7a2a34', b=.001)
                ball(.0045, tuple(q+[0, -.003, 0]), 'gold', seg=10, rows=7)
            for k in range(9):
                q = np.array(st(.04+.115*k, .0))
                tube([q, q+[0, -.003, -.02], q+[rand(-.004, .004), -.002, -.045]], [.0030, .0026, .0030], tr, 5, 2)
        # amulet
        tube([(-.07, -.05, 1.455), (-.045, -.135, 1.33), (0, -.176, 1.255), (.045, -.135, 1.33), (.07, -.05, 1.455)], .0036, 'gold', 7, 6)
        with at(0, -.186, 1.24, (12, 0, 0)):
            lathe([(0, -.006), (.024, -.006), (.028, 0), (.024, .005), (.018, .003), (0, .003)], m='gold', seg=28, rot=(90, 0, 0))
            hull([(.014*math.cos(a), -.004, .014*math.sin(a)) for a in np.arange(8)*TAU/8]+[(.008*math.cos(a), -.011, .008*math.sin(a)) for a in np.arange(8)*TAU/8], 'gem#1f9a6a')
        # sash tail and ledger pouch
        for x, l in ((-.10, .30), (-.075, .24)):
            sheet(lambda u, v: (x+(u-.5)*.05*(1+.3*v), -.170-.05*v+.006*math.sin(v*13+x*50), .985-l*v), 5, 10, 'cloth#c89a34', .005)
        with at(.175, -.055, .82, (0, 0, 60)):
            sculpt([ell((0, 0, .05), (.055, .038, .062), '#6a4426'), cone((0, 0, .10), (0, 0, .135), .022, .030, '#6a4426')], .02, .007, 'leather', disp=lambda P: .003*np.sin(np.arctan2(P[..., 1], P[..., 0])*9)*np.clip((P[..., 2]-.04)/.05, 0, 1), tol=.0008)
            torus(.025, .0045, (0, 0, .116), 'rope', seg=18, seg2=6)
    # wrapped turban with jewel
    c = f['head']
    with at(c[0], c[1]+.012, c[2]+.066, (-8, 0, 0), 1.07):
        k = lambda P: .0045*np.sin(P[..., 2]*170+1.3*np.sin(np.arctan2(P[..., 0], P[..., 1])*2)*3)
        sculpt([ell((0, .008, .038), (.108, .122, .072), '#e0b040'), ell((0, .02, .080), (.066, .075, .046), '#e0b040')], .03, .0072, 'cloth', [ell((0, 0, -.07), (.077, .096, .085), k=.006)], k, tol=.0009)
        for s, a in ((1, 24), (-1, -24)):
            torus(.103, .021, (0, .006, .022), 'cloth#e8bd52', rot=(0, a*.35, 0), seg=40, seg2=10)
        lathe([(0, -.004), (.018, -.004), (.021, 0), (.016, .004), (0, .005)], (0, -.122, .042), 'gold', 24, (90, 0, 0))
        ball(.0125, (0, -.126, .042), 'gem#c0243a', s=(1, .7, 1.2), seg=16, rows=10)
        plume([(0, -.118, .055), (.004, -.122, .10), (.016, -.105, .145)], .030, 16, 'leaf', ('#f4f0e4', '#ffffff'), .005, .5, .2, (.0025, .001), 'gold')
    # coins in the open palm, scales in the other hand
    l, r = f['l'], f['r']
    for i in range(9):
        with at(r[0]+rand(-.018, .018), r[1]+rand(-.018, .018), r[2]+.006+i*.0032, (rand(-9, 9), rand(-9, 9), 0)):
            lathe([(0, 0), (.0125, 0), (.0135, .0008), (.0135, .0022), (.0125, .003), (.0105, .0024), (0, .0024)], m='gold', seg=20)
    q = l+[0, -.005, .012]
    lathe([(0, 0), (.030, .004), (.045, .028), (.040, .055), (.022, .068), (.030, .080), (.026, .081), (.018, .070), (0, .068)], tuple(q-[0, 0, .004]), 'leather#8a5a30', 24, sm=2, flute=(9, .035))
    torus(.022, .0035, tuple(q+[0, 0, .064]), 'rope', seg=18, seg2=6)
    for i in range(6):
        t = i*2.4
        with at(*(q+[.010*math.cos(t), .010*math.sin(t), .080+i*.0015]), rot=(rand(-30, 30), rand(-30, 30), 0)):
            cyl(.0115, .0028, m='gold', seg=18)


@asset('characters', 'mage-apprentice', NPC+' deckbuilder-roguelike', 'npc human person wizard')
def _():
    rich(3.3)
    A = (((-.25, -.03, 1.13), (-.225, -.235, 1.12)), ((.255, -.08, 1.16), (.215, -.27, 1.30)))
    f = figure(1.67, .92, '#e8bd9a', top='#2f4c8c', robe='#2f4c8c', trim='#d8ac44', shoe='#4a3020', fem=True, arms=A, grips=(UP, (.6, -.5, .6)), curl=(.86, .22), belt='#6a4526',
               hair='#a04a26', hs='long', eye='#3a7a4a', brow='#8a4020', jaw=.96, grin=.9)
    gold = 'cloth#d8ac44'
    with at(s=f['h']):
        # mantle over the shoulders with a pointed hem
        def cape(u, v):
            t = (u-.5)*TAU*.96+math.pi
            r = np.interp(v, [0, .25, .6, 1], [.072, .125, .215, .245])
            z = np.interp(v, [0, .25, .6, 1], [1.505, 1.462, 1.385, 1.235])-(.025*abs(math.sin(t*4.5)) if v > .85 else 0)*(v-.85)/.15
            return r*math.sin(t), -r*.66*math.cos(t)+.010, z+.006*math.sin(t*9)*v
        sheet(cape, 60, 14, 'cloth#22386c', .008)
        tube([np.multiply(cape(u, .985), (1.015, 1.015, 1)) for u in np.linspace(.004, .996, 100)], .005, gold, 6, 0)
        tube([cape(u, .02) for u in np.linspace(.006, .994, 40)], .0108, gold, 8, 0)
        with at(0, -.125, 1.425, (20, 0, 0)):
            lathe([(0, -.004), (.020, -.004), (.024, 0), (.019, .005), (0, .004)], m='brass', seg=24, rot=(90, 0, 0))
            ball(.012, (0, -.006, 0), 'gem#48c0f0', s=(1, .6, 1), seg=16, rows=10)
        # hood lying on the back
        sculpt([cone((-.085, .085, 1.47), (.085, .085, 1.47), .045, None, '#22386c'), cone((0, .115, 1.45), (0, .165, 1.28), .068, .014, '#22386c')], .04, .010, 'cloth', disp=wrinkles([((0, .13, 1.42), .12, (.3, .2, 1), .006, 22)]), tol=.001)
        # spell book on the belt
        with at(.150, -.045, .875, (6, 0, 62)):
            box(.115, .034, .150, m='leather#7a2a2a', c=True, b=.004)
            box(.104, .0252, .1424, (.007, 0, 0), 'cloth#ece2c8', c=True, b=.001)
            for x in sides():
                for z in sides():
                    box(.022, .037, .022, (x*.048, 0, z*.066), 'brass', c=True, b=.002)
            lathe([(.020, -.002), (.024, 0), (.020, .002)], (0, -.018, 0), 'brass', 24, (90, 0, 0))
            box(.018, .040, .016, (.052, 0, 0), 'brass', c=True, b=.003)
            tube([(-.03, 0, .075), (-.02, .012, .11), (.02, .012, .11), (.03, 0, .075)], .005, 'leather#4a3020', 6)
        for i, c_ in enumerate(('gem#d8304a', 'gem#58c04a')):
            with at(-.135-.028*i, -.075+.045*i, .89):
                lathe([(0, 0), (.013, 0), (.014, .004), (.014, .040), (.006, .050), (.006, .062), (0, .062)], m=c_, seg=16)
                cyl(.007, .014, (0, 0, .060), 'wood#b98a58', seg=12)
                torus(.015, .0028, (0, 0, .030), 'leather#4a3020', seg=16, seg2=6)
    r, l = f['r'], f['l']
    # gnarled staff gripping a crystal
    tube([(r[0]+.004, r[1], .01), (r[0]-.005, r[1]+.004, .45), (r[0]+.006, r[1]-.004, .85), (r[0], r[1], r[2]), (r[0]-.004, r[1]+.004, 1.42), (r[0], r[1], 1.60)], [.013, .0145, .0125, .0140, .0150, .021], 'wood#6a4a30', 12, 6)
    for k in range(5):
        with at(r[0], r[1], 0, (0, 0, k*72)):
            tube([(.010, 0, 1.57), (.040, .012, 1.64), (.052, .006, 1.71), (.030, -.012, 1.79), (.036, -.02, 1.83)], [.012, .011, .009, .006, .002], 'wood#6a4a30', 8, 5)
    crystal(.030, .165, (r[0], r[1], 1.635), 'gem#48c0f0')
    for i in range(3):
        with at(r[0], r[1], 1.655, (22*math.cos(i*2.1), 22*math.sin(i*2.1), i*50)):
            crystal(.012, .075, (.018, 0, 0), 'gem#8ae0ff')
    torus(.0165, .004, (r[0], r[1], 1.53), 'brass', seg=18, seg2=6)
    torus(.0165, .004, (r[0], r[1], 1.55), 'brass', seg=18, seg2=6)
    # flame cupped in the palm
    q = l+[-.012, -.012, .055]
    flame(.13, .034, tuple(q), 6)
    for i in range(7):
        t = i*2.4
        ball(.0028, tuple(q+[.05*math.cos(t), .05*math.sin(t), .03+.02*i]), 'glow#ffcf6a*1.3', seg=6, rows=4)


@asset('characters', 'ranger-huntress', NPC+' stealth-action', 'npc human person archer woman')
def _():
    rich(4.4)
    A = (((-.255, .03, 1.13), (-.275, -.055, .89)), ((.265, -.10, 1.23), (.275, -.345, 1.22)))
    L = [((-.115, -.02, .51), (-.14, .06, .095)), ((.12, -.05, .51), (.135, -.05, .095))]
    f = figure(1.73, .93, '#a06a48', top='#5a6a42', low='#5a4632', shoe='#3f2a1c', fem=True, arms=A, feet=L, grips=(None, UP), curl=(.4, .88), shaft=.30, cuffs='#2e1e14', hem=.10, belt='#3a2618',
               hair='#241814', hs='pony', eye='#5a4a20', grin=.2, lm='leather')
    lea = '#5a3a24'
    with at(s=f['h']):
        # laced leather jerkin
        G = [slab((0, .006, 1.285), (.150, .096, .115), .085, lea), slab((0, .002, 1.10), (.131, .100, .15), .09, lea)]+[ell((s*.060, -.076, 1.312), (.062, .056, .058), lea) for s in sides()]
        sculpt(G, .045, .0098, 'leather', [cone((0, -.12, 1.47), (0, .02, 1.50), .075, .06, k=.01), slab((0, 0, .90), (.4, .4, .12), .01, k=.004)]+[ell((s*.185, .012, 1.40), (.066, .10, .085), k=.01) for s in sides()], wrinkles([((0, -.09, 1.1), .11, (0, 0, 1), .003, 22)]), tol=.0009)
        for i in range(6):
            z = 1.06+.036*i
            y = -.106-.020*math.exp(-((z-1.10)/.2)**2)
            for s in sides():
                tube([(s*.020, y, z), (0, y-.008, z+.018), (-s*.020, y, z+.036)], .0024, 'rope#d8c8a0', 5, 3)
                ball(.0042, (s*.021, y, z), 'brass', seg=8, rows=5)
        # cloak: hood down, long fall behind
        def cl(u, v):
            t = (u-.5)*math.pi*1.12
            r = np.interp(v, [0, .10, .25, 1], [.085, .155, .205, .29])
            z = np.interp(v, [0, .10, .25, 1], [1.505, 1.46, 1.36, .40])
            k = np.clip((v-.1)/.9, 0, 1)
            return r*math.sin(t)*(1.0), r*.62*math.cos(t)+.045+.09*k*k+.022*k*math.sin(t*9+1.5*math.sin(v*4)), z+.018*k*math.sin(t*5)
        sheet(cl, 56, 30, 'cloth#33482f', .007)
        tube([cl(u, .995) for u in np.linspace(0, 1, 60)], .0055, 'cloth#263822', 6, 0)
        sculpt([cone((-.090, .05, 1.488), (.090, .05, 1.488), .040, None, '#33482f'), cone((-.085, -.035, 1.47), (-.085, .05, 1.488), .024, .04, '#33482f'), cone((.085, -.035, 1.47), (.085, .05, 1.488), .024, .04, '#33482f'), cone((0, .10, 1.46), (0, .16, 1.33), .065, .018, '#33482f')], .035, .0095, 'cloth', disp=wrinkles([((0, .1, 1.45), .14, (.4, .3, 1), .006, 22)]), tol=.001)
        with at(0, -.088, 1.445, (24, 0, 0)):
            leaf(.050, .030, (-.024, -.004, -.004), 'brass', (90, 0, 0), t=.004, droop=.05, fold=.2)
        # quiver across the back
        with at(.045, .165, .99, (6, 26, 0)):
            lathe([(0, 0), (.036, 0), (.040, .004), (.047, .40), (.052, .42), (.052, .45), (.047, .452), (.043, .43), (.038, .1), (0, .09)], m='leather#5a3a24', seg=26)
            for z in (.05, .24, .425):
                torus(.0405+.018*z, .004, (0, 0, z), 'leather#2e1e14', seg=26, seg2=6)
            for i in range(7):
                x, y = .024*math.cos(i*2.4)*(i > 0), .024*math.sin(i*2.4)*(i > 0)
                h_ = .60+rand(-.02, .02)
                rod((x, y, .2), (x*1.3, y*1.3, h_), .0032, 'birch', seg=7)
                for a in (0, 120, 240):
                    with at(x*1.3, y*1.3, h_-.085, (0, 0, a+i*30)):
                        extr([(.002, 0), (.013, .012), (.013, .058), (.002, .072)], .0010, m='cloth'+('#c8302a' if a == 0 else '#e8e0cc'), b=0)
        tube([(.16, .10, 1.30), (.118, -.030, 1.435), (.02, -.125, 1.30), (-.10, -.118, 1.12), (-.155, .0, 1.03)], .014, 'leather#3a2618', 7, 6, flat=.25)
        # bracer on the bow arm
        e, w_ = np.array(A[1][0]), np.array(A[1][1])
        d = w_-e
        with within(frame(e+d*.35, np.cross(d, (.1, .2, 1)), d)):
            lathe([(.047, 0), (.050, .003), (.041, .125), (.037, .128)], m='leather#3a2618', seg=22)
            for z in (.02, .06, .10):
                torus(.0495-.072*z, .003, (0, 0, z), 'leather#8a6238', seg=22, seg2=6)
        # hunting knife
        with at(-.160, .01, .98, (8, 0, -80)):
            extr([(-.018, 0), (.018, 0), (.016, -.13), (0, -.165), (-.016, -.13)], .016, m='leather#2e1e14', b=.004)
            grip(.010, .085, (0, 0, .008), 'leather#7a5230')
            box(.044, .014, .010, (0, 0, 0), 'brass', b=.003)
            ball(.013, (0, 0, .099), 'brass', seg=14, rows=9)
    l = f['l']
    # recurve bow
    H = [(0, .0, 0)]
    q = [(l[0], l[1]+y, l[2]+z) for y, z in ((-.045, -.70), (.035, -.655), (.075, -.52), (.045, -.30), (.004, -.10), (-.006, 0), (.004, .10), (.045, .30), (.075, .52), (.035, .655), (-.045, .70))]
    tube(q, [.005, .008, .0105, .013, .015, .0165, .015, .013, .0105, .008, .005], 'wood#6a3c22', 12, 5, flat=1.5)
    for s in sides():
        for z in (.075, .32, .50):
            k = np.interp(z, [.1, .3, .52], [.004, .045, .075])
            torus(.0165-.010*z, .0022, (l[0], l[1]+k, l[2]+s*z), 'cloth#c8a050', seg=14, seg2=6)
    grip(.0185, .13, (l[0], l[1]-.003, l[2]-.065), 'leather#3a2618', 9)
    rod((l[0], l[1]+.036, l[2]-.65), (l[0], l[1]+.036, l[2]+.65), .0016, 'rope', seg=6)


@asset('characters', 'monk-staff', NPC+' 2d-fighting 3d-fighting', 'npc human person martial arts')
def _():
    rich(5)
    A = (((-.285, -.08, 1.17), (-.150, -.285, 1.185)), ((.29, -.05, 1.12), (.225, -.265, 1.02)))
    L = [((-.21, -.09, .50), (-.27, .06, .095)), ((.20, -.13, .50), (.255, -.12, .095))]
    d = np.array([.375, .02, -.165])
    d /= np.linalg.norm(d)
    f = figure(1.72, 1.0, '#d0966a', top='#d07a24', low='#c06e20', shoe='#3a2c20', arms=A, feet=L, grips=(d, -d), curl=(.88, .88), belt='cloth#7a2f1a', hem=.12, laces=False,
               hair=None, brow='#2a1c14', scalp='#c08a62', old=.6, eye='#2a1a10', jaw=1.05)
    with at(s=f['h']):
        # crossed collar bands
        for s, o in ((-1, 0), (1, .007)):
            tube([(s*.055, .055, 1.505), (s*.070, -.02, 1.478), (s*.040, -.090-o, 1.395), (-s*.035, -.122-o, 1.25), (-s*.105, -.100-o, 1.08), (-s*.115, -.095, .995)], .019, 'cloth#8a4416', 9, 6, flat=.28)
        # sash over one shoulder
        def sa(u, v):
            p = spline([(.090, .118, 1.30), (.150, .06, 1.44), (.125, -.055, 1.425), (.055, -.128, 1.30), (-.05, -.135, 1.14), (-.140, -.075, 1.02), (-.150, .05, 1.00)], 8)
            k = v*(len(p)-1)
            i = min(int(k), len(p)-2)
            q = p[i]+(p[i+1]-p[i])*(k-i)
            return q[0]+(u-.5)*.055, q[1]-.004-.005*math.sin(u*math.pi*3), q[2]+(u-.5)*.072
        sheet(sa, 9, 30, 'cloth#a8402a', .007)
        # knotted belt ends
        for x, l in ((.05, .26), (.075, .20)):
            tube([(.04, -.135, .985), (x, -.150, .93), (x+.012, -.150, .985-l)], [.012, .019, .016], 'cloth#7a2f1a', 8, 5, flat=.3)
        ball(.024, (.04, -.142, .985), 'cloth#7a2f1a', s=(1.2, .8, .9))
        # prayer beads lying on the chest
        for i in range(27):
            t = i*TAU/27
            z = 1.44+.045*math.cos(t)-.12*max(0, -math.cos(t))**1.2
            p = (.092*math.sin(t), -.010-.0*z+(.088 if math.cos(t) > 0 else -.118)*abs(math.cos(t))**.7, z+(.045 if math.cos(t) > 0 else 0)*0)
            ball(.0118, p, 'wood#4a2a18', seg=12, rows=8)
        ball(.018, (0, -.137, 1.305), 'wood#8a3a20', seg=16, rows=10)
        for i in range(5):
            rod((0, -.137, 1.29), ((i-2)*.006, -.142, 1.235), .0018, 'cloth#a8302a', seg=5)
        # cloth wraps on wrists and shins
        for (e, w_) in A:
            e, w_ = np.array(e), np.array(w_)
            v = w_-e
            with within(frame(e+v*.55, np.cross(v, (.1, .2, 1)), v)):
                for i in range(6):
                    torus(.0405-.0012*i, .0068, (0, 0, i*.0125), 'cloth#e0d4b8', rot=(6*(-1)**i, 4, 0), seg=22, seg2=7)
        for (k, a) in L:
            k, a = np.array(k), np.array(a)
            v = k-a
            with within(frame(a+v*.05, np.cross(v, (.1, 1, .1)), v)):
                for i in range(11):
                    torus(.0535+.0011*i, .0088, (0, 0, i*.0185), 'cloth#e0d4b8', rot=(6*(-1)**i, 5, 0), seg=24, seg2=7)
        for i in range(6):  # ordination marks
            ball(.0036, ((i % 2-.5)*.022, -.012-.045+.018*(i//2), 1.633+.114-.002*(2-i//2)**2), 'skin#9a6040', s=(1, 1, .4), seg=8, rows=5)
    a, b = f['r'], f['l']
    v = (b-a)/np.linalg.norm(b-a)
    tube([a-v*.72, a, b, b+v*.70], .0150, 'wood#7a3b26', 14, 0)
    for p, q in ((a-v*.72, 1), (b+v*.70, -1)):
        with within(frame(p, np.cross(v, (0, 0, 1)), v*q)):
            lathe([(0, -.004), (.016, -.004), (.0185, 0), (.0185, .07), (.0165, .074), (.0165, .080), (.019, .084), (.019, .092), (.015, .096)], m='brass', seg=20)
    with within(frame((a+b)/2, np.cross(v, (0, 0, 1)), v)):
        for i in range(8):
            torus(.0158, .0028, (0, 0, -.028+i*.008), 'cloth#3a2418', seg=16, seg2=6)


@asset('characters', 'chef-cheerful', 'cooking-and-time-management tycoon life-sim', 'npc human person cook')
def _():
    rich(2.1)
    A = (((-.29, -.05, 1.14), (-.255, -.205, 1.31)), ((.345, .06, 1.17), (.215, -.08, 1.015)))
    f = figure(1.72, 1.12, '#e0ac84', top='#eceae4', low='#3a3c44', shoe='#1f1f22', arms=A, grips=(UP, None), curl=(.85, .55), belt=None, belly=.09, hem=.07, laces=False,
               hair='#5a3a22', hs='buzz', hat=.075, beard=('#5a3a22', 1., 'tache'), eye='#4a3018', grin=1.4, jaw=1.05)
    w = 'cloth#eceae4'
    with at(s=f['h']):
        # double-breasted front with piped edge and knotted buttons
        tube([(-.030, -.076, 1.45), (-.085, -.112, 1.36), (-.080, -.150, 1.22), (-.070, -.176, 1.08), (-.070, -.170, 1.0)], .0035, 'cloth#b8342a', 6, 6)
        for s in sides():
            for i in range(4):
                z = 1.36-.075*i
                y = np.interp(z, [1.08, 1.15, 1.25, 1.36], [-.186, -.180, -.155, -.122])
                x = s*(.058-.004*i)
                ball(.0095, (x, y, z), 'plastic#1d1f22', s=(1, .6, 1), seg=14, rows=9)
                torus(.0095, .0022, (x, y+.003, z), 'cloth#d8d4c8', axis='y', seg=16, seg2=6)
        # stand collar and neckerchief
        lathe([(.066, 0), (.070, .003), (.064, .038), (.060, .038)], (0, .010, 1.468), w, 30, (10, 0, 0))
        tube([(-.070, .02, 1.500), (-.055, -.050, 1.478), (0, -.074, 1.462), (.055, -.050, 1.478), (.070, .02, 1.500), (0, .075, 1.515)], .015, 'cloth#c8302a', 9, 5, True)
        ball(.015, (0, -.086, 1.455), 'cloth#c8302a', s=(1.1, .8, 1))
        for s, l in ((-1, .06), (1, .075)):
            tube([(0, -.088, 1.450), (s*.020, -.102, 1.425), (s*.030, -.108, 1.46-l)], [.009, .017, .003], 'cloth#c8302a', 8, 4, flat=.3)
        # waist apron, folded at the top, with ties
        def ap(u, v):
            t = (u-.5)*2.6
            z = .50+.50*v
            r = np.interp(v, [0, .6, 1], [.205, .185, .178])
            return r*math.sin(t)*1.0, -(r*np.interp(v, [0, 1], [.86, .94])+.028*math.exp(-((v-1)/.4)**2))*math.cos(t)+.010*math.sin(t*7+1)*(1-v)**.8, z
        sheet(ap, 40, 18, 'cloth#f6f4ee', .006)
        sheet(lambda u, v: np.multiply(ap(u, .90+.10*v), (1.035, 1.035, 1))-np.array([0, .003, 0]), 40, 3, 'cloth#f6f4ee', .007)
        tube([(-.17, -.05, .985), (-.175, .05, .985), (-.08, .125, .985), (.08, .125, .985), (.175, .05, .985), (.17, -.05, .985)], .008, 'cloth#f6f4ee', 7, 5, flat=.5)
        # towel over the apron
        sheet(lambda u, v: (.115+(u-.5)*.07, -.185-.012*math.sin(math.pi*u)*0-.006*math.sin(u*9)-.012*v, 1.01-.27*v), 8, 10, 'cloth#c8d4dc', .007)
        for v in (.80, .86, .92):
            tube([(.115+(u-.5)*.07, -.1905-.006*math.sin(u*9)-.012*v, 1.01-.27*v) for u in np.linspace(.02, .98, 9)], .0022, 'cloth#3a6a9a', 5, 0)
        # turned-back cuffs
        for (e, q) in A:
            e, q = np.array(e), np.array(q)
            d = q-e
            with within(frame(e+d*.72, np.cross(d, (.1, .2, 1)), d)):
                lathe([(.045, 0), (.049, .003), (.047, .050), (.043, .052)], m=w, seg=22)
    # pleated toque
    c = f['head']
    with at(c[0], c[1]+.010, c[2]+.058, (-7, 4, 0), 1.07):
        lathe([(.083, 0), (.089, .002), (.092, .070), (.088, .074)], m='cloth#f8f6f0', seg=44)
        n = 18
        sculpt([cone((0, 0, .075), (0, .004, .135), .086, .100, '#f8f6f0'), ell((.012, .006, .155), (.124, .122, .058), '#f8f6f0')], .04, .0085, 'cloth', [slab((0, 0, 0), (.2, .2, .070), .002, k=.004)], lambda P: .0055*np.sin(np.arctan2(P[..., 1], P[..., 0])*n)*np.clip(1.25-(P[..., 2]-.07)/.14, .25, 1), tol=.001)
    r = f['r']
    # ladle
    with at(*r, rot=(6, 0, 0)):
        tube([(0, 0, -.09), (0, 0, .0), (0, 0, .20)], [.0085, .0075, .0055], 'steel', 10, 0)
        torus(.011, .0032, (0, 0, -.101), 'steel', axis='y', seg=16, seg2=6)
        tube([(0, 0, .19), (0, .004, .235), (0, -.012, .262)], .0055, 'steel', 8)
        ball(.042, (0, -.050, .262), 'steel', s=(1, 1, .8), hi=0, seg=26, rows=16)
        torus(.0415, .0022, (0, -.050, .262), 'steel', seg=28, seg2=6)
        ball(.039, (0, -.050, .260), 'liquid#c8542a', s=(1, 1, .12), seg=22, rows=8)


@asset('characters', 'police-officer', 'open-world-crime-sandbox stealth-action life-sim', 'npc human person cop')
def _():
    rich(2.5)
    A = (((-.285, .02, 1.135), (-.300, -.055, .885)), ((.36, .06, 1.16), (.215, -.075, 1.010)))
    f = figure(1.82, 1.06, '#8a5a3c', top='#2f4468', low='#1f2738', shoe='#17171a', arms=A, curl=(.35, .6), belt='#17171a', collar='cloth#2a3d5e', 
               hair='#1a1412', hs='buzz', hat=.075, eye='#2a1a10', stubble='#6e4830', jaw=1.1, grin=.1)
    dk, blk = 'cloth#26385a', 'plastic#1d1f22'
    with at(s=f['h']):
        # vest with shoulder straps
        G = [slab((0, -.002, 1.265), (.166, .118, .135), .070, '#1c222c')]
        sculpt(G, .03, .0095, 'cloth', [ell((s*.20, .005, 1.395), (.075, .12, .10), k=.012) for s in sides()]+[cone((0, -.10, 1.48), (0, .10, 1.50), .092, .080, k=.012)], tol=.001)
        for s in sides():
            box(.052, .17, .014, (s*.098, .006, 1.462), 'cloth#1c222c', (0, s*16, 0), b=.004, c=True)
            for z in (1.17, 1.215):
                box(.030, .10, .016, (s*.156, .004, z), 'cloth#12161d', c=True, b=.003)
        box(.004, .006, .24, (0, -.118, 1.275), 'steel', c=True, b=.001)
        # pouches, radio, badge, name plate and body camera
        for x in (-.095, -.045):
            box(.042, .026, .070, (x, -.128, 1.175), 'cloth#161b23', b=.005)
            box(.044, .029, .026, (x, -.129, 1.222), 'cloth#1c222c', b=.004)
            cyl(.004, .003, (x, -.144, 1.232), 'brass', axis='y', seg=12)
        with at(-.098, -.132, 1.345):
            box(.040, .024, .072, m=blk, c=True, b=.005)
            for i in range(4):
                box(.024, .003, .003, (0, -.012, -.006-i*.007), 'plastic#050506', c=True, b=0)
            cyl(.005, .012, (.012, 0, .036), blk, seg=10)
            rod((-.012, 0, .03), (-.012, 0, .115), .0035, 'rubber', seg=8)
            hose((.010, .004, -.036), (-.015, .030, -.33), .0032, 'rubber', mid=(.035, -.012, -.17))
        with at(.085, -.128, 1.340):
            p = np.array([(0, -.036), (.020, -.026), (.028, -.004), (.024, .016), (.030, .030), (.012, .028), (0, .038), (-.012, .028), (-.030, .030), (-.024, .016), (-.028, -.004), (-.020, -.026)])
            extr(p, .006, m='gold', b=.002)
            extr(p*.72, .009, m='brass', b=.001)
            extr(star(5, .011, .0048), .013, m='gold', b=.001)
        box(.062, .005, .014, (.085, -.123, 1.268), 'brass', b=.001)
        text('P7', .008, (.085, -.1265, 1.271), blk, t=.001)
        with at(.0, -.128, 1.315):
            box(.040, .018, .055, m=blk, c=True, b=.005)
            cyl(.009, .008, (0, -.010, .012), 'gloss#101318', axis='y', seg=18)
            ball(.0025, (.012, -.010, -.014), 'glow#ff3a2a', seg=8, rows=5)
        extr([(-.055, 0), (.055, 0), (.055, .024), (-.055, .024)], .004, (0, .122, 1.33), 'white', rot=(0, 0, 0))
        text('POLICE', .026, (0, .124, 1.29), 'white', (0, 0, 180), t=.004)
        # duty belt: holster, cuffs, torch, magazines
        with at(-.178, .005, .975, (0, 0, -90)):
            extr(spline([(-.030, .035), (.036, .035), (.038, -.02), (.020, -.115), (-.012, -.118), (-.026, -.03)], 3, True), .040, m='leather#17171a', b=.007)
            box(.024, .030, .055, (.004, 0, .030), blk, (0, 12, 0), b=.005)
            box(.050, .024, .024, (-.005, 0, .035), 'gunmetal', b=.003)
            box(.016, .046, .040, (.004, 0, .025), 'leather#17171a', b=.003)
        for k, x in enumerate((.105, .140)):
            box(.030, .024, .062, (x, -.098+.030*k, .935), 'leather#17171a', (0, 0, 25+18*k), b=.004)
        for k in range(2):
            torus(.024, .0036, (-.105+.012*k, -.128+.010*k, .945-.012*k), 'steel', rot=(75, 0, 20), seg=24, seg2=7)
        with at(.178, .03, .90):
            cyl(.013, .13, m='gunmetal', seg=16)
            cyl(.019, .036, (0, 0, -.030), 'gunmetal', seg=18)
            torus(.017, .004, (0, 0, .085), 'leather#17171a', seg=16, seg2=6)
        # sleeve patches, chevrons and trouser stripe
        for s, (e, q) in zip(sides(), A):
            a = np.array([s*.197, .012, 1.398])
            p = a+(np.array(e)-a)*.33
            with at(p[0]+s*.056, p[1], p[2]+.010, (0, s*12, s*90)):
                q_ = [(0, -.034), (.026, -.018), (.028, .024), (-.028, .024), (-.026, -.018)]
                extr(q_, .006, m='cloth#d8b04a', b=.001)
                extr(np.multiply(q_, .84), .009, m='cloth#1c2a48', b=.001)
                extr(star(5, .011, .005), .012, m='cloth#d8b04a', b=0)
    # peaked cap
    c = f['head']
    with at(c[0], c[1]+.004, c[2]+.060, (6, 0, 0), 1.07):
        lathe([(.084, 0), (.0885, .002), (.0900, .030), (.112, .046), (.131, .066), (.128, .078), (.09, .092), (0, .098)], m=dk, seg=52, sm=2)
        lathe([(.0895, .003), (.0915, .004), (.0925, .028), (.0905, .030)], m='cloth#121824', seg=48)
        torus(.1305, .0028, (0, 0, .069), 'cloth#121824', seg=52, seg2=6)
        def vis(u, v):
            t = math.radians(-58+116*u)
            r = .086+.056*v*math.cos((u-.5)*2.3)
            return r*math.sin(t), -r*math.cos(t), .006-.030*v**1.4-.012*math.cos(t*1.2)*v+.010*abs(math.sin(t))*v
        sheet(vis, 26, 7, 'gloss#121316', .0035)
        tube([(.094*math.sin(t), -.094*math.cos(t), .010) for t in np.radians(np.linspace(-66, 66, 20))], .0032, 'gold', 7, 0)
        for s in sides():
            ball(.0055, (s*.088, -.036, .010), 'gold', seg=12, rows=8)
        with at(0, -.108, .046, (-32, 0, 0)):
            extr(star(8, .019, .013), .005, m='gold', b=.0015)
            cyl(.009, .009, m='brass', axis='y', seg=18)
            extr(star(5, .0065, .003), .011, m='gold', b=0)


@asset('characters', 'astronaut-suit', 'space-exploration survival-crafting colony-sim', 'npc human person space')
def _():
    rich(6)
    w, g, o = '#dfe2e4', '#9aa0a8', '#d8601f'
    A = [((s*.375, -.02, 1.17), (s*.360, -.215, .985)) for s in sides()]
    L = [((s*.150, -.045, .53), (s*.172, .01, .150)) for s in sides()]
    G = [slab((0, 0, 1.26), (.215, .150, .185), .11, w), ell((0, 0, .985), (.200, .155, .13), w), cone((-.09, .01, 1.43), (.09, .01, 1.43), .10, None, w)]
    F = [((0, -.13, 1.05), .16, (0, 0, 1), .009, 15), ((0, .13, 1.05), .16, (0, 0, 1), .009, 15)]
    for s, (e, q), (k, a) in zip(sides(), A, L):
        e, q, k, a = (np.array(x) for x in (e, q, k, a))
        sh, hp = np.array([s*.225, .01, 1.385]), np.array([s*.105, 0, .93])
        G += [ell(sh, (.095, .098, .098), w), cone(sh, e, .092, .080, w), cone(e, q, .080, .064, w), cone(hp, k, .122, .098, w), cone(k, a+[0, 0, .02], .096, .086, w)]
        F += [(e, .10, (sh-q), .009, 17), (sh+(e-sh)*.45, .08, e-sh, .007, 17), (k, .13, a-hp, .010, 15), (a+[0, 0, .1], .10, k-a, .009, 17), (hp+[0, 0, -.08], .10, k-hp, .008, 15)]
    sculpt(G, .055, .0118, 'cloth', (), wrinkles(F, .0012), tol=.0013, shade=mottled(.90, 1.04))
    for s, (e, q), (k, a) in zip(sides(), A, L):
        e, q, k, a = (np.array(x) for x in (e, q, k, a))
        sh = np.array([s*.225, .01, 1.385])
        d = (q-e)/np.linalg.norm(q-e)
        # wrist ring with locking tabs, glove
        with within(frame(q-d*.004, np.cross(d, (.1, .2, 1)), d)):
            lathe([(.060, -.004), (.071, 0), (.071, .010), (.066, .012), (.066, .018), (.071, .020), (.071, .030), (.058, .034)], m='steel', seg=32)
            for i in ring(3, .071):
                box(.010, .022, .016, (0, 0, .015), 'gunmetal', c=True, b=.002)
        hand(q+d*.045, d, (-s*.4, -1, .2), s, glove='#4d535c', curl=.42, s=1.24)
        for t, c_ in ((.34, o), (.42, o)):
            with within(frame(sh+(e-sh)*t, np.cross(e-sh, (0, 1, .1)), e-sh)):
                torus(.0885, .0068, m='cloth'+c_, seg=36, seg2=8)
        with within(frame(a+[0, 0, .035], (1, 0, 0), k-a)):
            lathe([(.080, -.004), (.093, 0), (.093, .012), (.087, .014), (.087, .020), (.093, .022), (.093, .032), (.078, .036)], m='steel', seg=36)
        for t in (.42, .52):
            hp = np.array([s*.105, 0, .93])
            with within(frame(hp+(k-hp)*t, (1, 0, 0), k-hp)):
                torus(.1155-.024*t, .0070, m='cloth'+o, seg=36, seg2=8)
        # knee pad and moon boot
        with at(k[0], k[1]-.092, k[2]+.0, (8, 0, s*8)):
            sculpt([slab((0, 0, 0), (.062, .020, .075), .018, g)], .01, .009, 'rubber', disp=lambda P: .004*np.sign(np.sin(P[..., 2]*210))*(P[..., 1] < -.012), tol=.001)
        with at(a[0], a[1], 0, (0, 0, s*8), 1.28):
            sculpt([ell((0, .035, .05), (.040, .046, .045), g), cone((0, .01, .062), (0, -.085, .046), .045, .037, g), ell((0, -.125, .040), (.048, .058, .034), g), cone((0, .012, .06), (0, .012, .115), .046, .054, g)], .02, .0078, 'rubber', [slab((0, -.04, -.05), (.2, .3, .064), .002, k=.003)], wrinkles([((0, -.03, .08), .05, (0, -.8, 1), .003, 38)]), tol=.001)
            q_ = spline([(0, .084), (.037, .066), (.038, .01), (.045, -.05), (.052, -.12), (.037, -.178), (0, -.196), (-.037, -.178), (-.052, -.12), (-.045, -.05), (-.038, .01), (-.037, .066)], 3, True)
            extr(q_, .018, (0, 0, .004), 'rubber#3a3e45', 'xy', b=.003)
            for i in range(9):
                box(.082-.012*abs(i-5)/4, .014, .008, (0, .062-i*.029, 0), 'rubber#3a3e45', b=.001)
            for y, z in ((-.045, .083), (-.085, .068)):
                tube([(-.044, y+.01, .045), (-.030, y, z), (.030, y, z), (.044, y+.01, .045)], .010, 'cloth#5a606a', 7, 4, flat=.3)
        # hand controllers of the pack
        beam((s*.215, .20, 1.08), (s*.265, -.05, 1.045), .028, .022, 'plastic#c4c9ce')
        box(.040, .090, .036, (s*.268, -.075, 1.045), 'plastic#4a5058', c=True, b=.006)
        rod((s*.268, -.095, 1.06), (s*.268, -.10, 1.105), .008, 'rubber', .010, 10)
        # hoses from the pack to the chest
        hose((s*.150, .17, 1.27), (s*.085, -.178, 1.165), .017, 'rubber#7d838b', mid=(s*.285, -.03, 1.245), rings=26, sm=10)
    # neck ring, helmet shell, gold visor and sun shade
    c = np.array([0, -.01, 1.655])
    lathe([(.150, 0), (.172, .004), (.176, .014), (.170, .020), (.170, .030), (.176, .036), (.172, .048), (.150, .052)], (0, 0, 1.487), 'steel', 56)
    for i in ring(8, .175, 22.5):
        box(.012, .034, .020, (0, 0, 1.502), 'gunmetal', b=.003)
    carve(lambda: ball(.186, tuple(c), 'gloss#e8eaec', s=(1, 1.04, 1.03), seg=56, rows=36), lambda: ball(.150, tuple(c+[0, -.135, .008]), 'gloss#e8eaec', s=(1.0, .9, .82), seg=40, rows=24))
    ball(.172, tuple(c+[0, -.010, .004]), 'chrome#d09a34', s=(.94, 1.03, .92), seg=48, rows=30)
    t = np.linspace(0, TAU, 48, endpoint=False)
    # visor rim
    R = []
    for a in t:
        x, z = .146*math.cos(a), .122*math.sin(a)+.008
        y = -math.sqrt(max(0, 1-(x/.186)**2-(z/(.186*1.03))**2))*.186*1.04
        R.append(c+[x, y-.001, z])
    tube(R, .0085, 'rubber#2a2d32', 8, 0, True)
    for s in sides():
        lathe([(0, -.014), (.030, -.014), (.034, -.008), (.034, .004), (.026, .010), (.010, .010), (.010, .014), (0, .014)], tuple(c+[s*.188, .004, .0]), 'gunmetal', 28, (0, s*90, 0))
        with at(*(c+[s*.150, -.050, .125]), rot=(0, s*28, 0)):
            box(.045, .080, .034, m='plastic#d5d9dc', c=True, b=.008)
            cyl(.013, .012, (0, -.040, 0), 'glow#eaf4ff*1.4', axis='y', seg=18)
            torus(.0145, .003, (0, -.043, 0), 'gunmetal', axis='y', seg=18, seg2=6)
    # chest pack
    with at(0, -.172, 1.165, (4, 0, 0)):
        box(.250, .075, .165, m='plastic#c9ced2', c=True, b=.014)
        box(.215, .012, .125, (0, -.038, .004), 'plastic#3a3f47', c=True, b=.004)
        box(.090, .006, .048, (-.050, -.045, .030), 'gloss#0c1418', c=True, b=.002)
        for i in range(5):
            box(.008, .003, .010+.006*((i*3) % 5), (-.082+i*.015, -.0485, .014), 'glow#4cff9a', b=0)
        for i, q in enumerate(('#ff4030', '#4cff7a', '#3fc8ff')):
            lathe([(.010, 0), (.011, .004), (.008, .008), (0, .009)], (.020+i*.030, -.044, .042), 'glow'+q, 18, (90, 0, 0))
            torus(.0112, .0022, (.020+i*.030, -.045, .042), 'steel', axis='y', seg=20, seg2=6)
        for i in range(2):
            with at(.030+i*.045, -.045, -.018, (90, 0, 0)):
                lathe([(0, 0), (.015, 0), (.015, .006), (.012, .016), (0, .017)], m='steel', seg=24, flute=(12, .03))
                box(.003, .011, .002, (0, .005, .016), 'paint#d8302a', b=0)
        for i in range(4):
            box(.012, .010, .020, (-.085+i*.022, -.046, -.032), 'steel', (0, 0, 0), c=True, b=.002)
        for x in sides():
            lathe([(0, 0), (.022, 0), (.024, .006), (.024, .016), (.019, .020), (0, .020)], (x*.085, .0, -.10), 'steel', 24)
    with at(-.135, -.158, 1.37, (8, 0, -14)):
        box(.080, .008, .050, m='cloth#24457e', c=True, b=.001)
        for i in range(3):
            box(.074, .010, .006, (0, 0, -.013+i*.013), 'cloth#f0f0ec', c=True, b=0)
    with at(.135, -.158, 1.37, (8, 0, 14)):
        cyl(.029, .008, m='cloth#1a2440', axis='y', seg=30)
        torus(.029, .0028, m='cloth'+o, axis='y', seg=30, seg2=6)
        ball(.012, (0, -.003, 0), 'cloth#c8d4e0', s=(1, .3, 1), seg=16, rows=8)
        tube([(-.023, -.005, -.010), (0, -.006, .012), (.023, -.005, .008)], .0022, 'cloth'+o, 6)
    # life support pack
    with at(0, .245, 1.215):
        box(.44, .185, .60, m='paint#d3d7da', c=True, b=.045)
        panel(.34, .24, .014, (0, .096, .115), 'paint#e3e6e8', (0, 0, 180), bolt=.006)
        panel(.34, .19, .014, (0, .096, -.130), 'paint#e3e6e8', (0, 0, 180), bolt=.006)
        vent(.20, .10, 6, (0, .106, -.130), rot=(0, 0, 180), d=.012)
        box(.12, .012, .016, (0, .106, .175), 'paint'+o, c=True, b=.002)
        for s in sides():
            lathe([(0, 0), (.052, .008), (.060, .04), (.060, .36), (.050, .40), (.022, .42), (.022, .44), (0, .44)], (s*.215, .015, -.20), 'paint#b9bfc4', 30)
            for z in (-.10, .10):
                torus(.061, .006, (s*.215, .015, z), 'steel', seg=30, seg2=7)
            for z in sides():
                lathe([(.010, 0), (.020, .026), (.017, .026), (.007, .002)], (s*.195, .070, z*.262), 'gunmetal', 18, (s*0, s*90, 0))
        rod((.16, 0, .30), (.16, 0, .56), .004, 'steel', .0025, 8)
        ball(.009, (.16, 0, .565), 'paint'+o, seg=12, rows=8)


@asset('characters', 'ninja-shadow', 'stealth-action 2d-fighting beat-em-up endless-runner', 'npc human person assassin')
def _():
    rich(4.4)
    A = (((-.315, -.02, 1.17), (-.330, -.235, 1.085)), ((.285, -.10, 1.20), (.150, -.300, 1.235)))
    L = [((-.215, -.10, .50), (-.290, .075, .095)), ((.205, -.150, .50), (.255, -.130, .095))]
    kd = np.array([-.05, -.62, .80])
    kd /= np.linalg.norm(kd)
    b = '#23252e'
    f = figure(1.72, .96, '#d9a880', top=b, low='#1d1f27', shoe='#17181d', arms=A, feet=L, grips=(kd, (-.3, -.1, 1)), curl=(.88, .15), belt='cloth#a8282a', laces=False, glove=None, hem=.09, headed=False, shaft=.10)
    red = 'cloth#a8282a'
    c = f['head']
    # face behind the mask, then the wrapped hood
    head(c, 1.05, '#d9a880', None, None, '#2a1a12', brow='#17120f', ears=False)
    with at(*c, s=1.05):
        cl = lambda P: .0024*np.sin(P[..., 2]*150+2.4*np.sin(np.arctan2(P[..., 0], P[..., 1])*1.5)+P[..., 0]*30)
        sculpt([ell((0, .012, .034), (.0835, .1045, .094), b), ell((0, -.040, -.050), (.077, .084, .094), b), cone((0, .016, -.07), (0, .026, -.155), .064, .078, b), ell((0, -.104, -.030), (.024, .025, .032), b, k=.02)], .02, .0062, 'cloth',
               [slab((0, -.10, .0085), (.060, .060, .0185), .015, k=.008)], cl, tol=.0008, shade=mottled(.82, 1.05, 20))
        # forehead plate on a tied band
        P = [(.0875*math.sin(t), .012-.1085*math.cos(t), .050+.004*math.cos(t)) for t in np.arange(40)*TAU/40]
        loft([[np.multiply(p, (k, k, 1))+[0, 0, z] for p in P] for k, z in ((.98, -.013), (1.02, -.012), (1.02, .012), (.98, .013))], red, caps=False)
        sheet(lambda u, v: (.092*math.sin((u-.5)*1.15), .012-.1135*math.cos((u-.5)*1.15), .041+.022*v), 16, 3, 'steel', .004)
        for s in sides():
            for z in (.046, .058):
                ball(.0022, (s*.047, -.0905, z), 'gunmetal', seg=8, rows=5)
        extr(star(4, .008, .003), .004, (0, -.1045, .052), 'darksteel', b=0)
        ball(.014, (0, .124, .046), red, s=(1.2, .8, .9))
        for s, l in ((-1, .30), (1, .25)):
            def tail(u, v, s=s, l=l):
                return s*(.010+.10*v+.02*math.sin(v*6))+(u-.5)*.030, .126+l*v, .044-.05*v+.028*math.sin(v*8+s)+.0*(u-.5)+(u-.5)*.018
            sheet(tail, 4, 18, red, .003)
    with at(s=f['h']):
        # crossed jacket edge, mail at the neck
        for s, o in ((-1, 0), (1, .006)):
            tube([(s*.060, .04, 1.492), (s*.062, -.03, 1.462), (s*.030, -.092-o, 1.385), (-s*.040, -.118-o, 1.24), (-s*.100, -.100-o, 1.06)], .013, 'cloth#33363f', 8, 6, flat=.3)
        # belt knot and tails
        for x, l in ((-.02, .24), (.03, .30)):
            tube([(0, -.128, .985), (x, -.146, .93), (x*1.8, -.146, .985-l)], [.012, .019, .017], red, 8, 5, flat=.28)
        ball(.022, (0, -.135, .985), red, s=(1.2, .8, .9))
        # forearm and shin guards with straps
        for (e, q) in A:
            e, q = np.array(e), np.array(q)
            d = q-e
            with within(frame(e+d*.30, np.cross(d, (.1, .2, 1)), d)):
                lathe([(.047, 0), (.051, .003), (.043, .125), (.039, .128)], m='leather#1a1b20', seg=24)
                for i in range(5):
                    box(.010, .013, .108, (.049*math.cos(i*.42-.85), .049*math.sin(i*.42-.85), .009), 'gunmetal', (0, -4, math.degrees(i*.42-.85)), b=.002)
                for z in (.022, .062, .102):
                    torus(.0500-.06*z, .0030, (0, 0, z), red, seg=24, seg2=6)
        for (k, a) in L:
            k, a = np.array(k), np.array(a)
            d = k-a
            with within(frame(a+d*.22, (1, 0, 0), d)):
                for i in range(9):
                    torus(.0555+.0010*i, .0085, (0, 0, i*.018), 'cloth#2f323c', rot=(6*(-1)**i, 5, 0), seg=26, seg2=7)
                sheet(lambda u, v: (.071*math.sin((u-.5)*1.9), -.071*math.cos((u-.5)*1.9), .02+.13*v-.02*abs(u-.5)), 10, 4, 'gunmetal', .005)
        # shoulder plates
        for s in sides():
            for i in range(3):
                with at(s*(.200+.016*i), .012, 1.432-.036*i, (0, s*(34+10*i), 0)):
                    sheet(lambda u, v: ((u-.5)*.085, (v-.5)*.13, .018*math.cos((v-.5)*2.6)), 5, 10, 'leather#1a1b20', .006)
                    for y in sides():
                        ball(.004, (.030, y*.040, .0185), 'brass', seg=8, rows=5)
        # throwing stars on the belt
        for i in range(3):
            with at(.105+.028*i, -.112+.032*i, .985, (0, 0, 30+16*i)):
                extr(star(4, .026, .008, 45), .004, (0, -.016-.0, 0), 'darksteel', holes=[circ(.0035, 10)], b=.001)
        # scabbard across the back
        with at(-.055, .150, 1.04, (0, 34, 0)):
            tube([(0, 0, -.20), (0, .0, .12), (0, 0, .45)], .0170, 'gloss#17171a', 12, 3, flat=1.5)
            for z in (-.20, .40, .45):
                torus(.0195, .0040, (0, 0, z), 'brass', seg=20, seg2=7)
            for i in range(5):
                torus(.0195, .0034, (0, 0, .24+i*.010), red, seg=18, seg2=6)
    # katana
    r = f['r']
    with within(frame(r, (-1, 0, 0), kd)):
        lathe([(0, -.115), (.012, -.113), (.0135, -.105), (.0125, .10), (0, .10)], m='rope#e0d8c4', seg=16)
        for i in range(11):
            for s in sides():
                tube([(s*.0135, .0, -.100+i*.0185), (0, -.0140, -.091+i*.0185), (-s*.0135, 0, -.082+i*.0185)], .0032, 'cloth#17171b', 6, 3)
                tube([(s*.0135, .0, -.100+i*.0185), (0, .0140, -.091+i*.0185), (-s*.0135, 0, -.082+i*.0185)], .0032, 'cloth#17171b', 6, 3)
        lathe([(0, -.125), (.013, -.122), (.0150, -.112), (.0145, -.100), (0, -.1)], m='gunmetal', seg=18)
        lathe([(0, .100), (.030, .100), (.0345, .102), (.0345, .106), (.030, .108), (0, .108)], m='blackiron', seg=36, flute=(4, .05))
        lathe([(0, .108), (.0125, .108), (.0110, .134), (0, .134)], m='brass', seg=16)
        n = 22
        R = []
        for i in range(n):
            t = i/(n-1)
            z, k = .13+.66*t, 1 if t < .93 else max(.04, 1-((t-.93)/.07)**1.4)
            y = -.035*t*t
            R.append([(-.0003, y-.016, z), (.0030, y-.002, z), (.0034, y+.007-.022*(1-k), z), (0, y+.0125-.028*(1-k), z), (-.0034, y+.007-.022*(1-k), z), (-.0030, y-.002, z)])
        loft(R, 'steel', soft=22)



# ---- robots
MECH = 'mech-combat arena-fps tower-defense'


@asset('scifi', 'mech-walker-heavy', MECH+' vehicular-combat', 'robot battle walker war')
def _():
    save(1.6)
    rich(2.5)
    g, g2, d = 'enamel#66724e', 'enamel#525d40', 'gunmetal'
    for s in sides():
        with node('leg_left' if s > 0 else 'leg_right', s*.85, 0, 2.6):
            joint(.36, .52, m=d, n=8)
            x = s*.16
            kn, an = (x, .78, -1.0), (x, -.05, -2.2)
            # thigh: inner frame with a plate each side and a front guard
            beam((x, 0, 0), kn, .26, .34, d, (0, 1, 0))
            for q in sides():
                with at(x+q*.19, .39, -.5, (-37.9, 0, 0)):
                    extr([(-.23, -.56), (.17, -.56), (.24, -.30), (.24, .40), (.10, .56), (-.18, .56), (-.26, .30), (-.26, -.35)], .09, m=g, plane='yz', b=.022, holes=[rrect(.16, .30, .06, 4, 0, -.05)])
                    bolts([(q*.045, y, z) for y, z in ((-.17, -.47), (.11, -.47), (-.13, .46), (.07, .46))], .020, n=(q, 0, 0))
            with at(x, .20, -.60, (-37.9, 0, 0)):
                panel(.40, .74, .07, (0, -.10, 0), g2, bolt=.018)
                decal(.30, .09, (0, -.139, -.25))
            piston((x, .42, -.18), (x, .98, -.86), .062)
            joint(.27, .56, kn, d, n=8)
            # shin: tapered armour over a frame, twin rams behind
            beam(kn, an, .22, .26, d, (0, 1, 0))
            with at(x, .33, -1.60, (34.6, 0, 0)):
                loft([[(a*w, y0, z), (a*w*.7, y0-.10, z), (-a*w*.7, y0-.10, z), (-a*w, y0, z), (-a*w, .14, z), (a*w, .14, z)] for a in (1,) for w, y0, z in ((.17, -.16, -.52), (.23, -.22, -.30), (.25, -.24, .10), (.21, -.20, .42), (.15, -.14, .50))], g, soft=25)
                panel(.24, .42, .03, (0, -.345, -.02), g2, (2, 0, 0), bolt=.014)
                for q in sides():
                    vent(.20, .26, 5, (q*.255, -.02, .02), rot=(0, 0, q*90), d=.03)
            for q in sides():
                piston((x+q*.11, .72, -1.28), (x+q*.11, .16, -2.05), .045)
            joint(.20, .48, an, d)
            # foot: ankle block, sole and three clawed toes with a heel
            box(.45, .46, .22, (x, -.04, -2.40), d, b=.03)
            piston((x, -.28, -2.14), (x, -.52, -2.36), .035, ends=False)
            for a, l in ((-26, .62), (0, .70), (26, .62), (180, .42)):
                with at(x, -.05, -2.6, (0, 0, a)):
                    joint(.10, .23, (0, -.24, .17), d, n=0)
                    extr([(-.24, .08), (-.24, .27), (-.42, .26), (-l+.10, .14), (-l, .02), (-l+.05, 0), (-.30, 0)], .20, m=g, plane='yz', b=.025)
                    extr([(-l+.14, .11), (-l+.02, .05), (-l-.10, .0), (-l+.12, 0)], .13, m='darksteel', plane='yz', b=.015)
                    box(.15, .22, .02, (0, -.42, -.005), 'rubber', b=.004)
            hose((x-s*.16, .20, -.30), (x-s*.13, .60, -1.12), .030, sag=(-s*.10, .10, 0), rings=14)
    # hips
    box(1.24, .74, .40, (0, 0, 2.42), d, b=.05)
    box(.70, .95, .28, (0, 0, 2.36), g2, b=.05)
    cyl(.46, .16, (0, 0, 2.80), 'darksteel', seg=36)
    for s in sides():
        panel(.34, .24, .05, (s*.40, -.39, 2.62), g, bolt=.014)
    with node('torso', 0, 0, 2.9):
        lathe([(0, 0), (.50, 0), (.54, .04), (.54, .10), (.46, .16), (0, .16)], m=d, seg=36)
        # hull with chamfered shoulders
        carve(lambda: hull([(x*1.0, y, z) for x in sides() for y, z in ((-1.3, .5), (.9, .2), (1.0, 1.1), (.2, 1.5))]+[(x*.6, -1.6, z) for x in sides() for z in (.45, .85)]+[(x*.7, -.5, .06) for x in sides()], g),
              lambda: box(2.4, .025, .05, (0, -.42, .16), g, b=0), *[lambda s=s: box(.022, 3, .05, (s*.62, -.6, .3), g, b=0) for s in sides()],
              *[lambda s=s: box(.10, .8, .26, (s*1.02, .55, .55), g, b=0) for s in sides()])
        # canopy: glass in a braced frame
        C = [(x*.5, y, z) for x in sides() for y, z in ((-1.46, 1.14), (-.6, 1.52), (-.5, .9), (-1.62, .76))]
        hull(C, 'glow#d8962a*.35')
        P = {(x, i): np.array((x*.505, y, z)) for x in sides() for i, (y, z) in enumerate(((-1.625, .76), (-1.465, 1.145), (-.60, 1.525)))}
        for a, b_ in (((-1, 0), (-1, 1)), ((-1, 1), (-1, 2)), ((1, 0), (1, 1)), ((1, 1), (1, 2)), ((-1, 0), (1, 0)), ((-1, 1), (1, 1)), ((-1, 2), (1, 2))):
            beam(P[a], P[b_], .075, .055, g2)
        beam((0, -1.46, 1.15), (0, -.60, 1.53), .05, .045, g2)
        # nose sensors
        box(.50, .20, .20, (0, -1.62, .50), d, b=.03)
        for i, (x, r) in enumerate(((-.14, .062), (.02, .045), (.15, .062))):
            lathe([(0, 0), (r*1.2, 0), (r*1.2, .05), (r*.95, .05), (r*.9, .025), (0, .03)], (x, -1.72, .60), 'darksteel', 24, (90, 0, 0))
            ball(r*.86, (x, -1.735, .60), 'glow#ff5a2a*1.3' if i == 1 else 'gloss#1a2c3c', s=(1, .45, 1))
        for s in sides():
            panel(.36, .30, .05, (s*.78, -1.42, .72), g2, (0, 0, s*24), bolt=.016)
            decal(.26, .06, (s*.80, -1.455, .60), (0, 0, s*24))
            vent(.60, .24, 6, (s*1.00, .55, .68), rot=(0, 0, s*90), d=.05)
            joint(.33, .42, (s*1.16, 0, .7), d, n=8)
            # gun arm
            x = s*1.62
            box(.52, .95, .52, (x, .12, .44), g, b=.05)
            box(.46, .62, .44, (x, -.62, .48), g2, b=.05)
            panel(.70, .34, .04, (x+s*.27, .12, .70), g2, (0, 0, s*90), bolt=.016)
            vent(.30, .22, 5, (x, .61, .70), rot=(0, 0, 180), d=.04)
            bolts([(x+q*.20, -.94, .48+k*.36+.03) for q in sides() for k in (0, 1)], .016, n=(0, -1, 0))
            box(.34, .42, .26, (x+s*.02, .10, .94), d, b=.03)
            for k in range(7):
                box(.05, .115, .07, (x-s*(.20+.045*k), .10-.03*k*0, 1.0-.012*k*k), 'brass', (0, s*(10+9*k), 0), b=.01)
            with node('barrels_l' if s > 0 else 'barrels_r', x, -.95, .70):
                cyl(.20, .10, (0, .02, 0), d, axis='y', seg=28)
                for k in range(3):
                    a = k*TAU/3+.3
                    p = (.105*math.cos(a), .105*math.sin(a))
                    lathe([(0, 0), (.062, 0), (.062, .30), (.050, .32), (.050, .86), (.066, .88), (.066, 1.02), (.040, 1.02), (.038, .92), (0, .92)], (p[0], -.02, p[1]), 'darksteel', 18, (90, 0, 0))
                for y in (-.36, -.74):
                    cyl(.185, .055, (0, y, 0), d, axis='y', seg=28)
            # missile pod
            with at(s*.76, .30, 1.42):
                box(.72, .84, .52, m=g, b=.045)
                box(.64, .05, .44, (0, -.42, .04), d, b=.012)
                for i in range(3):
                    for j in range(2):
                        with at((i-1)*.205, -.44, .155+j*.21, (90, 0, 0)):
                            lathe([(.076, .0), (.076, .05), (.092, .05), (.092, 0)][::-1], m='darksteel', seg=16)
                            cyl(.078, .01, m='black', seg=11)
                            lathe([(0, .10), (.030, .085), (.056, .04), (.058, 0), (0, 0)][::-1], m='gloss#b8382a', seg=11, soft=80)
                box(.62, .60, .04, (0, .05, .515), g2, b=.012)
                bolts([(a*.26, .05+b_*.24, .555) for a in sides() for b_ in sides()], .016)
                decal(.60, .07, (0, -.424, .505))
                box(.20, .5, .16, (0, 0, -.14), d, b=.02)
        # engine deck, exhausts and mast
        vent(1.0, .40, 7, (0, .990, .72), rot=(4, 0, 180), d=.05)
        for s in sides():
            tube([(s*.30, .70, 1.15), (s*.34, .95, 1.45), (s*.34, 1.10, 1.78)], .075, 'rust', 14, 5)
            pipe(.095, .066, .26, (s*.34, 1.08, 1.68), 'blackiron', 18, rot=(-24, 0, 0))
        rod((.12, .62, 1.3), (.12, .66, 2.55), .018, 'darksteel', .008, 8)
        cyl(.05, .10, (.12, .62, 1.28), d)
        rod((-.10, .66, 1.3), (-.10, .68, 1.95), .012, 'darksteel', .006, 8)
        for s in sides():
            tube([(s*.45, -.35, 1.44), (s*.45, -.35, 1.52), (s*.45, -.10, 1.55), (s*.45, -.10, 1.47)], .018, 'steel', 8, 2)


@asset('scifi', 'robot-companion-round', SCI+' virtual-pet first-person-puzzle', 'droid cute helper')
def _():
    rich(4.4)
    c, t, k = 'gloss#efe2be', 'gloss#2f8f8a', 'rubber#24282c'
    # egg-shaped body with a seam, belly hatch and glowing core
    lathe([(0, .125), (.09, .130), (.165, .175), (.206, .255), (.210, .335), (.186, .425), (.130, .500), (.07, .525), (0, .53)], m=c, seg=48, sm=5)
    torus(.2105, .0095, (0, 0, .305), t, seg=56, seg2=8)
    for z in (.288, .322):
        torus(.2095, .0022, (0, 0, z), 'black', seg=56, seg2=5)
    with at(0, -.186, .398, (-22, 0, 0)):
        lathe([(0, 0), (.056, 0), (.060, .004), (.060, .012), (.053, .017), (.046, .012), (.044, .006), (0, .006)], (0, .010, 0), t, 40, (90, 0, 0))
        ball(.034, (0, .002, 0), 'glow#ffb040*1.4', s=(1, .5, 1), seg=26)
        for i in ring(8, .0525, 0, 'y'):
            ball(.0038, (0, -.006, 0), 'steel', seg=8, rows=5)
    for s in sides():
        with at(s*.115, -.168, .250, (6, 0, s*36)):
            vent(.050, .040, 4, rot=(0, 0, 0), d=.008, m=t)
    # back pack with charge lights
    box(.19, .07, .19, (0, .185, .25), t, b=.022)
    for i in range(3):
        box(.10, .008, .016, (0, .222, .30+i*.036), 'glow#5ff0d0*1.4', b=.003)
    cyl(.062, .05, (0, 0, .515), k, seg=30)
    for z in (.525, .543):
        torus(.062, .006, (0, 0, z), k, seg=30, seg2=7)
    # rounded head with inset visor
    sculpt([slab((0, 0, .695), (.205, .150, .138), .088, '#efe2be')], .01, .0085, 'gloss', [slab((0, -.158, .695), (.166, .020, .098), .045, k=.004)], tol=.0004)
    sheet(lambda u, v: (.164*(2*u-1)*(1-.10*abs(2*v-1)**3), -.147+.012*abs(2*u-1)**3+.006*abs(2*v-1)**3, .695+.096*(2*v-1)*(1-.06*abs(2*u-1)**4)), 16, 12, 'gloss#0f1418', .004)
    q = np.array([(x*.168, -.150+.010*abs(x)**3, .695+z*.100) for x, z in rrect(2, 2, .55, 7)*1.0])
    tube(q, .0052, t, 8, 0, True)
    for s in sides():
        ball(.031, (s*.070, -.1495, .712), 'glow#5ff0d0*1.6', s=(.82, .22, 1.28), seg=26, rows=16)
        ball(.008, (s*.070+.009, -.1575, .728), 'glow#ffffff*1.4', s=(1, .3, 1), seg=12, rows=8)
        ball(.012, (s*.118, -.1435, .668), 'glow#ff8a9a*.8', s=(1.3, .25, .7), seg=14, rows=8)
        # ear pods with aerial fins
        lathe([(0, 0), (.058, 0), (.066, .008), (.066, .026), (.052, .040), (.030, .040), (.026, .034), (0, .034)], (s*.198, 0, .700), t, 36, (0, s*90, 0))
        ball(.022, (s*.234, 0, .700), 'glow#ffb040*1.2', s=(.3, 1, 1), seg=18)
        with at(s*.224, 0, .735, (0, s*9, 0)):
            loft([[(a*w*.32, b_*w, z) for a, b_ in circ(1, 12)] for w, z in ((.036, 0), (.044, .06), (.036, .13), (.016, .185), (.004, .200))], t, sm=3)
            sheet(lambda u, v: (s*(.0135-.004*v), (u-.5)*.030*(1-.6*v), .05+.10*v), 4, 6, c, .003)
        # arms: shoulder, ribbed sleeve, three-fingered hand
        ball(.040, (s*.196, 0, .425), t, seg=26)
        P = spline([(s*.205, 0, .42), (s*.262, -.012, .372), (s*.284, -.055, .290), (s*.274, -.085, .235)], 7)
        tube(P, .022, k, 14, 0)
        for p, p2 in zip(P[1::2], P[2::2]):
            with within(frame(p, np.cross(p2-p, (0, .3, 1)), p2-p)):
                torus(.0225, .0052, m=k, seg=18, seg2=7)
        with at(s*.271, -.094, .212, (18, s*6, 0)):
            lathe([(0, .030), (.030, .028), (.036, .014), (.040, -.012), (.030, -.030), (0, -.034)][::-1], m=t, seg=28)
            for a in (0, 130, 230):
                with at(rot=(0, 0, a+90)):
                    tube([(0, -.022, -.018), (0, -.036, -.040), (0, -.026, -.062)], [.0125, .0125, .0095], k, 12, 4)
        # legs
        cyl(.044, .10, (s*.090, 0, .075), k, seg=24)
        for z in (.095, .115, .135):
            torus(.0445, .006, (s*.090, 0, z), k, seg=26, seg2=7)
        sculpt([ell((s*.095, -.030, .030), (.072, .112, .055), '#2f8f8a')], .01, .0075, 'gloss', [slab((0, 0, -.05), (.5, .5, .058), .001, k=.003)], tol=.0005)
        extr(spline(circ(.069, 16, s*.095, -.030, .108), 2, True), .012, m=k, plane='xy', b=.003)
        tube([(s*.095+.052*math.sin(a), -.036-.092*math.cos(a), .046) for a in np.linspace(-1.1, 1.1, 12)], .004, c, 7, 2)
    tube([(-.034, -.1505, .650), (-.018, -.152, .641), (0, -.152, .638), (.018, -.152, .641), (.034, -.1505, .650)], .0046, 'glow#5ff0d0*1.6', 8)


@asset('scifi', 'android-sleek', SCI+' cinematic-choice-adventure immersive-sim', 'robot humanoid cyborg')
def _():
    rich(3.3)
    w, k, h = 'paint#e4e8ea', 'plastic#24272c', '#24272c'
    # dark inner body with muscle-like bundles
    G = [slab((0, .004, 1.30), (.115, .070, .12), .06, h), ell((0, 0, 1.08), (.082, .062, .16), h), ell((0, .004, .95), (.110, .080, .075), h), cone((0, .008, 1.42), (0, .004, 1.58), .062, .050, h), cone((-.10, .008, 1.42), (.10, .008, 1.42), .045, None, h)]
    rib = lambda P: .0022*np.sin(P[..., 2]*260)*np.exp(-((P[..., 2]-1.09)/.075)**2)+.0018*np.sin(P[..., 2]*330)*np.exp(-((P[..., 2]-1.50)/.035)**2)
    for s in sides():
        G += [cone((s*.075, 0, .93), (s*.098, -.006, .52), .066, .043, h), cone((s*.098, -.006, .52), (s*.108, .014, .09), .043, .031, h), cone((s*.165, .002, 1.395), (s*.232, .012, 1.13), .038, .032, h), cone((s*.232, .012, 1.13), (s*.252, -.060, .90), .032, .024, h)]
    sculpt(G, .025, .0088, 'plastic', disp=rib, tol=.0008)
    # chest shell, split down the middle, round a glowing core
    def shell(s):
        carve(lambda: sculpt([slab((0, -.012, 1.340), (.162, .092, .098), .070, '#e4e8ea'), ell((s*.075, -.055, 1.355), (.075, .058, .066), '#e4e8ea')], .03, .0085, 'paint', tol=.0006, base='#e4e8ea'),
              lambda: box(.4, .5, .5, (-s*.2025, 0, 1.1), w, b=0), lambda: cyl(.044, .20, (0, -.10, 1.352), w, axis='y', seg=36), lambda: box(.5, .3, .10, (0, .12, 1.42), w, b=0), m=w)
    for s in sides():
        shell(s)
    lathe([(.030, 0), (.040, .002), (.042, .010), (.036, .014), (.030, .010), (.030, 0)], (0, -.092, 1.352), 'steel', 44, (90, 0, 0))
    ball(.029, (0, -.094, 1.352), 'glow#3fd0ff*1.6', s=(1, .4, 1), seg=30)
    for s in sides():
        # abdominal plates and hip shell
        for i in range(3):
            z = 1.205-.055*i
            sheet(lambda u, v: (s*(.012+.062*u-.006*i*u), -.071+.036*u**2-.002*math.sin(math.pi*v), z-.021+.042*v+.010*u), 6, 4, w, .007)
        sculpt([slab((s*.060, -.004, .945), (.054, .086, .055), .035, '#e4e8ea')], .02, .0085, 'paint', [ell((s*.078, -.01, .86), (.060, .085, .055), k=.01)], tol=.0006)
        # shoulder cap with ring light
        ball(.071, (s*.186, .002, 1.408), w, s=(.95, 1, 1.02), seg=36, rows=22)
        with at(s*.250, .002, 1.408, (0, s*90, 0)):
            lathe([(0, 0), (.026, 0), (.030, .004), (.026, .008), (0, .006)], m='steel', seg=30)
            torus(.0205, .003, (0, 0, .008), 'glow#3fd0ff*1.6', seg=30, seg2=7)
    # limb shells: open at the joints so the dark body shows
    def shellpart(a, b, rs, cut=None, n=26, ox=1., front=0.):
        a, b = np.array(a, float), np.array(b, float)
        with within(frame(a, (1, 0, 0), b-a)):
            L = np.linalg.norm(b-a)
            z = np.linspace(0, L, len(rs))
            pr = np.array([(r, q) for r, q in zip(rs, z)])
            pr = spline(pr, 5)
            inner = pr[::-1]*[1, 1]-[.006, 0]
            lathe(np.vstack([pr, inner, pr[:1]]), m=w, seg=n, soft=50)
            for t in (.18, .82):
                r = np.interp(t*L, pr[:, 1], pr[:, 0])
                torus(r+.0005, .0014, (0, 0, t*L), 'black', seg=n, seg2=5)
    for s in sides():
        shellpart((s*.079, 0, .875), (s*.095, -.004, .585), (.066, .073, .072, .064, .054))
        shellpart((s*.100, -.004, .475), (s*.107, .012, .135), (.046, .057, .056, .047, .040))
        shellpart((s*.186, .004, 1.315), (s*.224, .010, 1.165), (.040, .046, .045, .038))
        shellpart((s*.235, .006, 1.095), (s*.250, -.050, .930), (.036, .042, .040, .031))
        # joints
        joint(.041, .094, (s*.098, -.006, .528), 'gunmetal', n=6)
        joint(.030, .068, (s*.232, .012, 1.130), 'gunmetal', n=5)
        with at(s*.098, -.052, .530):
            sculpt([ell((0, 0, 0), (.034, .016, .044), '#e4e8ea')], .01, .007, 'paint', tol=.0005)
        joint(.026, .060, (s*.109, .014, .092), 'gunmetal', n=0)
        # feet: heel, arch and toe plate
        sculpt([ell((s*.111, .034, .034), (.034, .040, .034), '#e4e8ea'), cone((s*.112, .01, .060), (s*.118, -.085, .036), .032, .028, '#e4e8ea')], .02, .0075, 'paint', [slab((0, 0, -.05), (.5, .5, .060), .001, k=.002), slab((s*.12, -.092, .05), (.1, .0035, .1), .001, k=.001)], tol=.0005)
        sculpt([ell((s*.121, -.120, .026), (.040, .040, .024), h)], .02, .0075, 'plastic', [slab((0, 0, -.05), (.5, .5, .055), .001, k=.002)], tol=.0005)
        # hands with segmented fingers
        d = np.array([s*.020, -.160, -.23])
        hand((s*.2555, -.074, .855), d/np.linalg.norm(d), (-s*.3, -1, .2), s, glove=h, curl=.32, s=.95)
        # calf and thigh light lines
        tube([(s*.128, -.052, .82), (s*.150, -.036, .74), (s*.146, -.034, .64)], .0026, 'glow#3fd0ff*1.4', 6, 4)
    # head: white shell over a glossy black face
    c = np.array([0, -.004, 1.660])
    carve(lambda: sculpt([ell(c+[0, .012, .020], (.082, .100, .100), '#e4e8ea'), ell(c+[0, -.012, -.050], (.060, .072, .066), '#e4e8ea')], .04, .0082, 'paint', tol=.0004, base='#e4e8ea'),
          lambda: sculpt([ell(c+[0, -.102, -.012], (.060, .055, .090))], .01, .009, 'paint', tol=.0006), m=w)
    sculpt([ell(c+[0, .010, .012], (.074, .092, .092), '#0e1114'), ell(c+[0, -.018, -.045], (.052, .069, .058), '#0e1114'), ell(c+[0, -.088, -.020], (.012, .012, .028), '#0e1114', k=.03)], .04, .0080, 'gloss', tol=.0004)
    for s in sides():
        P = [c+[s*.014, -.0935, .012], c+[s*.032, -.0885, .018], c+[s*.049, -.0755, .013]]
        tube(P, [.0025, .0055, .0025], 'glow#3fd0ff*1.8', 10, 5, flat=.6)
        lathe([(0, 0), (.027, 0), (.030, .004), (.030, .010), (.022, .014), (.012, .014), (.010, .010), (0, .010)], tuple(c+[s*.077, .012, .002]), 'steel', 30, (0, s*90, 0))
        torus(.017, .0022, tuple(c+[s*.0915, .012, .002]), 'glow#3fd0ff*1.6', axis='x', seg=26, seg2=6)
    tube([c+[-.058, -.012, .100], c+[0, -.050, .1125], c+[.058, -.012, .100]], .0018, 'black', 5, 6)
    # spine
    for i in range(12):
        z = 1.00+i*.036
        y = np.interp(z, [1.0, 1.10, 1.22, 1.40], [.082, .066, .078, .080])
        box(.030, .018, .024, (0, y, z), 'gunmetal', b=.004)
        for s in sides():
            ball(.005, (s*.022, y, z+.012), 'steel', seg=8, rows=6)


@asset('scifi', 'spider-bot-assault', MECH, 'robot enemy drone legs')
def _():
    save(1.6)
    rich(1.9)
    g, r, d = 'enamel#4a4f58', 'enamel#a83226', 'gunmetal'
    # thorax: lower tub, armoured carapace with panel cuts, red spine plate
    carve(lambda: ball(.34, (0, .02, .62), g, s=(1, 1.18, .56), seg=36, rows=20), lambda: box(1, .012, .3, (0, -.10, .66), g, b=0), lambda: box(1, .012, .3, (0, .18, .66), g, b=0),
          *[lambda s=s: box(.012, 1, .3, (s*.17, 0, .68), g, b=0) for s in sides()], lambda: box(1, 1, .3, (0, 0, .30), g, b=0))
    lathe([(0, 0), (.24, 0), (.30, .05), (.31, .09), (0, .10)], (0, .02, .455), d, 40)
    sculpt([ell((0, .04, .735), (.145, .270, .085), '#a83226'), cone((0, -.10, .80), (0, .24, .77), .040, .022, '#a83226')], .05, .0115, 'enamel', [slab((0, .04, .55), (.4, .5, .16), .01)], tol=.0008)
    bolts([(s*.115, y, .770) for s in sides() for y in (-.08, .16)], .011)
    # abdomen power pack
    sculpt([ell((0, .44, .66), (.165, .200, .130), '#4a4f58')], .02, .012, 'enamel', [slab((0, .44, .66), (.3, .008, .3), .002, k=.004), slab((0, .52, .66), (.3, .008, .3), .002, k=.004)], tol=.0008)
    for i in range(3):
        box(.10-.02*i, .035, .022, (0, .40+.08*i, .780-.018*i), 'glow#ff3a2a*1.2', (-12*i, 0, 0), b=.006)
    cyl(.09, .14, (0, .31, .63), d, axis='y', seg=26)
    # head with an eye cluster and mandibles
    sculpt([ell((0, -.40, .60), (.150, .120, .100), '#4a4f58'), cone((-.07, -.44, .645), (.07, -.44, .645), .045, None, '#4a4f58')], .03, .0100, 'enamel', tol=.0007)
    for x, z, q in ((0, .610, .046), (-.078, .632, .031), (.078, .632, .031), (-.052, .570, .021), (.052, .570, .021), (-.118, .600, .021), (.118, .600, .021)):
        y = -.40-.122*math.sqrt(max(0, 1-(x/.160)**2-((z-.60)/.125)**2))
        lathe([(0, 0), (q*1.18, 0), (q*1.25, .010), (q*1.05, .020), (0, .018)], (x, y+.006, z), d, 24, (90, 0, 0))
        ball(q*.95, (x, y-.010, z), 'glow#ff3a2a*1.6', s=(1, .5, 1), seg=20, rows=12)
    for s in sides():
        with node('mandible_l' if s > 0 else 'mandible_r', s*.075, -.485, .535):
            ball(.026, (0, 0, 0), d)
            tube([(0, 0, 0), (s*.045, -.07, -.03), (s*.030, -.135, -.055), (-s*.022, -.170, -.065)], [.022, .021, .015, .003], 'steel', 10, 5, flat=1.4)
        # twin guns under the chin
        with at(s*.165, -.16, .500):
            box(.085, .30, .095, m=d, c=True, b=.012)
            box(.092, .10, .060, (0, .05, .004), r, c=True, b=.010)
            lathe([(0, 0), (.028, 0), (.028, .10), (.020, .11), (.020, .30), (.027, .31), (.027, .37), (.013, .37), (.012, .32), (0, .32)], (0, -.14, .012), 'darksteel', 18, (90, 0, 0))
            for y in (-.20, -.235, -.27):
                torus(.0245, .005, (0, y, .012), d, axis='y', seg=18, seg2=6)
            hose((0, .14, .02), (-s*.04, .30, .09), .013, sag=(s*.04, .03, -.02), rings=9)
        for i, a in enumerate((-52, -17, 17, 52)):
            c, q = math.cos(math.radians(a)), math.sin(math.radians(a))
            with node(f"leg_{'r' if s < 0 else 'l'}{i+1}", s*.27*c, .03+.33*q, .59, (0, 0, s*a if s > 0 else 180-a)):
                joint(.075, .11, m=d, axis='z', n=6)
                # femur: twin rails, armour and ram
                for y in sides():
                    beam((.02, y*.030, .02), (.33, y*.030, .31), .016, .055, d)
                with at(.185, 0, .195, (0, -43, 0)):
                    extr([(-.150, -.012), (.150, -.012), (.135, .030), (.05, .050), (-.10, .046), (-.155, .022)], .092, m=g, b=.012)
                    box(.13, .040, .012, (-.01, 0, .042), r, b=.004)
                piston((.05, 0, -.045), (.30, 0, .205), .017)
                joint(.050, .105, (.33, 0, .31), r, axis='y', n=6)
                # tibia blade
                loft([[(x-w_*.55, 0, z), (x-w_*.15, -t, z), (x+w_*.45, -t*.6, z), (x+w_*.55, 0, z), (x+w_*.45, t*.6, z), (x-w_*.15, t, z)] for x, z, w_, t in ((.335, .345, .060, .028), (.390, .240, .105, .034), (.480, .05, .092, .030), (.565, -.18, .062, .022), (.625, -.42, .036, .013), (.655, -.585, .008, .004))], g, sm=3, soft=28)
                for z0, x0 in ((.18, .425), (.02, .50)):
                    with at(x0-.012, 0, z0, (0, 18, 0)):
                        box(.014, .072, .060, m='black', c=True, b=.003)
                tube([(.440, -.0, .245), (.545, 0, .03), (.612, 0, -.20)], [.008, .008, .004], 'glow#ff3a2a*.9', 6, 3)
                hose((.06, .045, .03), (.36, .045, .22), .010, sag=(.03, .03, -.06))
    rod((.10, .20, .78), (.13, .26, 1.02), .005, 'darksteel', .002, 7)
    rod((-.06, .24, .78), (-.07, .29, .93), .005, 'darksteel', .002, 7)


@asset('scifi', 'robot-guard-dog', MECH+' stealth-action', 'quadruped drone security')
def _():
    rich(2.9)
    y_, k, d = 'paint#d8a81e', 'plastic#1f2226', 'gunmetal'
    # body: rounded shell with dark spine and side recesses
    carve(lambda: sculpt([slab((0, 0, .60), (.140, .400, .100), .045, '#d8a81e')], .01, .012, 'paint', tol=.0005, base='#d8a81e'),
          lambda: box(.6, .20, .07, (0, .0, .575), y_, b=0), *[lambda y=y: box(.6, .006, .4, (0, y, .4), y_, b=0) for y in (-.19, .19)], m=y_)
    box(.262, .74, .150, (0, 0, .528), k, b=.02)
    for s in sides():
        vent(.17, .056, 4, (s*.134, 0, .610), rot=(0, 0, s*90), d=.012, m=k)
        text('K9', .055, (s*.141, .29, .585), k, (0, 0, s*90), t=.004)
        decal(.10, .022, (s*.141, -.30, .560), (0, 0, s*90))
    box(.190, .66, .034, (0, 0, .690), k, b=.010)
    for i in range(7):
        box(.150, .014, .010, (0, .02+.045*i, .722), d, b=.003)
    for s in sides():
        tube([(s*.080, -.30, .715), (s*.080, -.27, .752), (s*.080, -.05, .752), (s*.080, -.02, .715)], .008, 'steel', 9, 4)
    for s in sides():
        for y in sides():
            with node(f"leg_{'f' if y < 0 else 'b'}{'l' if s > 0 else 'r'}", s*.165, y*.32, .585):
                joint(.078, .085, m=d, n=8)
                with at(s*.050, 0, 0, (0, s*90, 0)):
                    lathe([(0, 0), (.058, 0), (.062, .006), (.058, .014), (.024, .016), (.020, .012), (0, .012)], m=y_, seg=34)
                # thigh shell
                a, b_ = np.array([s*.062, 0, 0]), np.array([s*.062, .145, -.265])
                with at(*(a+b_)/2, rot=(28.7, 0, 0)):
                    sculpt([cone((0, 0, .13), (0, .006, -.14), .058, .034, '#d8a81e'), ell((0, .012, .07), (.040, .070, .10), '#d8a81e')], .03, .0100, 'paint', [slab((s*.055, 0, .0), (.016, .03, .08), .01, k=.006)], tol=.0007)
                    box(.012, .040, .13, (s*.036, 0, 0), k, c=True, b=.003)
                joint(.040, .074, tuple(b_), d, n=6)
                # shank with a ram and a sprung foot
                tube([b_, b_+[0, -.030, -.09], (s*.062, .005, -.515)], [.027, .022, .0165], k, 14, 4, flat=1.3)
                piston((s*.062, .10, -.16), (s*.062, .055, -.36), .0105)
                torus(.0205, .005, (s*.062, .030, -.44), y_, rot=(-15, 0, 0), seg=20, seg2=7)
                lathe([(0, -.036), (.022, -.034), (.033, -.020), (.034, -.004), (.024, .016), (0, .020)], (s*.062, .003, -.549), 'rubber', 26)
                for i in range(3):
                    torus(.0315-.004*i, .0026, (s*.062, .003, -.566-.006*i), 'rubber', seg=22, seg2=6)
                hose((s*.030, .03, -.03), (s*.030, .135, -.24), .006, sag=(0, .05, .02))
    # face: camera bar and lamps
    sculpt([slab((0, -.425, .612), (.112, .050, .076), .030, '#1f2226')], .01, .0085, 'plastic', tol=.0004)
    for s in sides():
        lathe([(.026, 0), (.036, .002), (.036, .014), (.030, .018), (.026, .010)], (s*.056, -.470, .632), d, 32, (90, 0, 0))
        ball(.027, (s*.056, -.474, .632), 'glow#3fd0ff*1.3', s=(1, .35, 1), seg=26)
        ball(.012, (s*.020, -.474, .582), 'gloss#0a0d12', s=(1, .5, 1), seg=18)
        torus(.0125, .0025, (s*.020, -.476, .582), 'steel', axis='y', seg=20, seg2=6)
        box(.030, .006, .010, (s*.072, -.474, .578), 'glow#ffb040*1.3', b=.002)
    # lidar turret
    with node('sensor', 0, -.17, .724):
        lathe([(0, 0), (.062, 0), (.066, .006), (.066, .026), (.054, .034), (0, .034)], m=d, seg=36)
        for s in sides():
            box(.016, .050, .085, (s*.052, 0, .03), y_, b=.005)
            joint(.018, .022, (s*.052, 0, .092), 'steel', n=0)
        ball(.044, (0, 0, .092), 'gloss#15181c', seg=36, rows=24)
        lathe([(.018, 0), (.024, .003), (.022, .012), (.016, .010)], (0, -.036, .098), 'steel', 28, (90, 0, 0))
        ball(.0165, (0, -.040, .098), 'glow#ff4030*1.2', s=(1, .5, 1), seg=18)
    for s in sides():
        tube([(s*.05, .385, .665), (s*.055, .44, .73), (s*.055, .455, .86)], [.006, .005, .003], 'black', 8)
    panel(.18, .11, .012, (0, .402, .600), k, (0, 0, 180), bolt=.005)
    ball(.010, (.05, .410, .64), 'glow#4cff7a*1.3', seg=14)


@asset('scifi', 'mech-suit-pilot', MECH+' extraction-shooter', 'exosuit power armour')
def _():
    save(1.6)
    rich(4.4)
    r, r2, d = 'enamel#a83428', 'enamel#e0ddd2', 'gunmetal'
    R = '#a83428'
    # pelvis and waist
    joint(.17, .80, (0, 0, 1.25), d, n=8)
    box(.42, .42, .30, (0, .02, 1.13), d, b=.04)
    extr([(-.20, .16), (.20, .16), (.16, -.12), (.06, -.24), (-.06, -.24), (-.16, -.12)], .09, (0, -.24, 1.28), r, b=.018)
    decal(.20, .045, (0, -.288, 1.38))
    for i in range(3):
        torus(.235, .032, (0, .03, 1.42+.052*i), 'rubber', seg=36, seg2=9)
    # torso shell with a wide collar around the canopy
    G = [slab((0, .02, 1.86), (.46, .32, .30), .16, R), ell((0, -.26, 1.76), (.40, .26, .26), R), slab((0, .06, 2.12), (.36, .26, .12), .09, R)]
    carve(lambda: sculpt(G, .12, .024, 'enamel', tol=.0014, base=R), lambda: ball(.34, (0, -.24, 2.16), r, s=(.92, 1.0, .95), seg=44, rows=28), *[lambda s=s: box(.010, 2, 2, (s*.30, 0, 1.0), r, b=0) for s in sides()],
          lambda: box(2, .010, 2, (0, .10, 1.0), r, b=0), m=r)
    ball(.315, (0, -.23, 2.15), 'gloss#3f9ac0', s=(.92, 1.0, .95), seg=44, rows=28)
    a_ = np.linspace(-1.25, 1.25, 20)
    tube([(.30*math.sin(t), -.23-.322*math.cos(t), 2.10) for t in a_], .016, d, 10, 0)
    tube([(0, -.23-.330*math.cos(t), 2.15+.306*math.sin(t)) for t in np.linspace(-.35, 1.55, 14)], .014, d, 10, 0)
    # chest: headlamps, intake, number
    for s in sides():
        with at(s*.27, -.462, 1.80, (6, 0, s*22)):
            lathe([(0, 0), (.066, 0), (.070, .008), (.070, .030), (.058, .036), (.054, .018), (0, .014)], m=d, seg=32, rot=(90, 0, 0))
            ball(.052, (0, -.020, 0), 'glow#fff0c8*1.2', s=(1, .35, 1), seg=24)
        panel(.20, .17, .03, (s*.17, -.500, 1.62), r2, (-22, 0, s*14), bolt=.010)
    vent(.17, .15, 5, (0, -.525, 1.70), rot=(-8, 0, 0), d=.04)
    # backpack: tanks, thrusters, fins
    box(.62, .22, .62, (0, .40, 1.60), d, b=.05)
    panel(.40, .30, .04, (0, .52, 2.02), r, (0, 0, 180), bolt=.012)
    for s in sides():
        lathe([(0, -.16), (.07, -.155), (.095, -.12), (.095, .12), (.07, .155), (0, .16)], (s*.20, .46, 1.72), r2, 28)
        with at(s*.24, .50, 1.56, (-20, 0, 0)):
            lathe([(.060, .10), (.090, .06), (.100, 0), (.135, -.14), (.122, -.14), (.085, -.02), (.0, 0)][::-1], m='darksteel', seg=32)
            cyl(.084, .012, (0, 0, -.045), 'glow#ff8a30*1.3', seg=26)
        extr([(.0, 0), (.14, .06), (.22, .34), (.12, .34), (.0, .16)], .04, (s*.27, .44, 2.05), r, 'yz', b=.01)
    for s in sides():
        with node('leg_l' if s > 0 else 'leg_r', s*.32, 0, 1.25):
            ball(.17, (0, 0, 0), d, seg=34, rows=22)
            x = s*.045
            beam((x, 0, -.05), (x, .02, -.62), .15, .16, d, (0, 1, 0))
            sculpt([slab((x, -.012, -.33), (.150, .175, .235), .075, R)], .03, .017, 'enamel', [slab((x, .16, -.33), (.08, .10, .4), .03), slab((x, 0, -.27), (.4, .4, .005), .001, k=.003)], tol=.001)
            panel(.17, .28, .03, (x, -.195, -.34), r2, bolt=.010)
            for q in sides():
                piston((x+q*.062, .15, -.16), (x+q*.062, .13, -.58), .024)
            joint(.105, .30, (x, .01, -.64), d, n=8)
            sculpt([slab((x, -.085, -.64), (.085, .050, .100), .040, '#e0ddd2')], .02, .014, 'enamel', tol=.001)
            sculpt([slab((x, .015, -.90), (.155, .180, .200), .080, R), slab((x, .02, -1.04), (.175, .20, .06), .05, R)], .05, .017, 'enamel', [slab((x, .02, -.93), (.4, .4, .005), .001, k=.003)], tol=.001)
            vent(.13, .13, 4, (x+s*.158, .02, -.84), rot=(0, 0, s*90), d=.024)
            joint(.080, .24, (x, .02, -1.10), d, n=0)
            # boot: heel and split toe
            box(.30, .30, .13, (x, .08, -1.25), d, b=.03)
            for q in sides():
                extr([(-.05, 0), (-.05, .16), (-.16, .16), (-.36, .08), (-.40, .02), (-.38, 0)], .145, (x+q*.080, 0, -1.25), r, 'yz', b=.022)
            box(.32, .60, .02, (x, -.08, -1.258), 'rubber', b=.004)
        with node('arm_l' if s > 0 else 'arm_r', s*.66, 0, 2.0):
            joint(.13, .20, (-s*.05, 0, 0), d, n=6)
            # layered pauldron
            sculpt([ell((s*.10, 0, .03), (.235, .255, .235), R)], .02, .017, 'enamel', [slab((s*.10, 0, -.30), (.5, .5, .22), .02), ell((s*.04, 0, -.08), (.19, .20, .20))], tol=.001)
            sheet(lambda u, v: ((s*.10+.262*math.sin((v*1.15+.25))*s*math.cos((u-.5)*1.9)), .285*math.sin((u-.5)*1.9)*math.sin(v*.9+.7), .035+.258*math.cos(v*1.15+.25)), 16, 6, r2, .018)
            bolts([(s*.352, y, .06) for y in (-.09, .09)], .012, n=(s, 0, .2))
            tube([(s*.10, 0, -.08), (s*.14, .04, -.30), (s*.15, .05, -.46)], .070, d, 18, 4)
            for i in range(5):
                torus(.074, .012, (s*(.115+.007*i), .02+.006*i, -.19-.045*i), 'rubber', seg=20, seg2=6)
            joint(.092, .20, (s*.155, .05, -.50), d, n=6)
            with at(s*.16, .02, -.70, (-16, 0, 0)):
                sculpt([slab((0, 0, 0), (.130, .150, .205), .065, R)], .03, .017, 'enamel', [slab((0, 0, .06), (.4, .4, .005), .001, k=.003)], tol=.001)
                panel(.24, .15, .03, (s*.134, 0, -.03), r2, (0, 0, s*90), bolt=.010)
                if s > 0:
                    # rotary cannon
                    cyl(.105, .10, (0, 0, -.29), d, seg=30)
                    with node('cannon', 0, 0, -.33):
                        for k in range(6):
                            a = k*TAU/6
                            lathe([(0, 0), (.018, 0), (.018, -.40), (.011, -.40), (.010, -.36), (0, -.36)][::-1], (.055*math.cos(a), .055*math.sin(a), 0), 'darksteel', 12)
                        for z in (-.07, -.22, -.36):
                            lathe([(0, -.012), (.078, -.012), (.082, 0), (.078, .012), (0, .012)], (0, 0, z), d, 30)
                    hose((0, .12, -.22), (-.06, .30, .20), .028, 'brass', sag=(.0, .10, 0), rings=16)
                else:
                    # five-fingered steel fist
                    cyl(.080, .06, (0, 0, -.25), 'darksteel', seg=26)
                    box(.17, .10, .15, (0, 0, -.40), d, b=.025)
                    for i in range(4):
                        x = (i-1.5)*.044
                        for a, b_ in (((x, -.03, -.40), (x, -.05, -.49)), ((x, -.05, -.49), (x, -.11, -.53)), ((x, -.11, -.53), (x, -.14, -.48))):
                            beam(a, b_, .034, .040, 'darksteel')
                            joint(.021, .037, b_, d, n=0)
                    for a, b_ in (((.085, -.02, -.33), (.105, -.08, -.40)), ((.105, -.08, -.40), (.07, -.14, -.42))):
                        beam(a, b_, .034, .042, 'darksteel')
                        joint(.022, .038, b_, d, n=0)
    rod((.26, .42, 2.2), (.29, .50, 2.86), .009, 'darksteel', .004, 8)


@asset('scifi', 'maintenance-bot-wheel', SCI+' job-simulator factory-automation', 'robot worker utility')
def _():
    rich(1.9)
    o, k, d = 'enamel#e09a1e', 'plastic#24272c', 'gunmetal'
    with node('wheel', 0, 0, .22):
        lathe([(.135, -.055), (.185, -.068), (.206, -.056), (.218, -.03), (.221, 0), (.218, .03), (.206, .056), (.185, .068), (.135, .055), (.130, 0), (.135, -.055)], m='tyre', seg=48, axis='x', soft=40)
        for i in ring(30, .216, axis='x'):
            for s in sides():
                box(.046, .014, .014, (s*.026, s*.006, 0), 'tyre', (0, 0, s*24), c=True, b=.002)
        lathe([(.0, -.040), (.04, -.040), (.05, -.030), (.115, -.020), (.128, -.042), (.140, -.042), (.140, .042), (.128, .042), (.115, .020), (.05, .030), (.04, .040), (0, .040)], m='steel', seg=36, axis='x')
        for i in ring(5, .078, axis='x'):
            for s in sides():
                cyl(.017, .012, (s*.026, 0, 0), k, axis='x', seg=16)
    # fork with springs
    for s in sides():
        joint(.040, .035, (s*.105, 0, .22), 'steel', n=5)
        extr([(-.035, .20), (.035, .20), (.030, .30), (.055, .52), (-.055, .52), (-.030, .30)], .024, (s*.105, 0, 0), o, 'yz', b=.006)
        piston((s*.128, .030, .27), (s*.128, .030, .50), .013)
        q = [(s*.128+.019*math.cos(t), .030+.019*math.sin(t), .30+.0052*t) for t in np.linspace(0, 34, 90)]
        tube(q, .0036, 'steel', 6, 0)
    extr(np.array([(.250*math.cos(t), .24+.250*math.sin(t)) for t in np.linspace(.55, 2.4, 16)]+[(.236*math.cos(t), .24+.236*math.sin(t)) for t in np.linspace(2.4, .55, 16)]), .15, (0, 0, 0), k, 'yz', b=.004)
    # body: rounded housing with a door, screen and lamps
    G = [slab((0, 0, .765), (.170, .130, .200), .050, '#e09a1e')]
    sculpt(G, .01, .0115, 'enamel', [slab((0, 0, .665), (.4, .4, .0035), .001, k=.002)], tol=.0006)
    panel(.255, .235, .016, (0, -.132, .800), k, cut=.10, bolt=.005)
    box(.165, .008, .085, (0, -.142, .775), 'gloss#0c1a16', b=.003)
    for i in range(9):
        z = .012+.045*abs(math.sin(i*1.3))
        box(.009, .003, z, (-.064+i*.016, -.147, .785), 'glow#4cff9a*1.1', b=0)
    for i in range(3):
        c_ = ('#ff4030', '#ffd040', '#4cff7a')[i]
        lathe([(0, 0), (.015, 0), (.017, .004), (.013, .010), (0, .012)], (-.055+i*.055, -.139, .895), 'glow'+c_, 24, (90, 0, 0))
        torus(.0172, .0026, (-.055+i*.055, -.142, .895), 'steel', axis='y', seg=24, seg2=6)
    decal(.22, .026, (0, -.1325, .628))
    vent(.18, .12, 5, (0, .131, .80), rot=(0, 0, 180), d=.016)
    for s in sides():
        box(.05, .012, .06, (s*.10, .134, .64), 'glow#ff3a2a', b=.004)
        panel(.13, .15, .010, (s*.171, .03, .80), 'enamel#f0ead8', (0, 0, s*90), bolt=.004)
    cyl(.052, .11, (0, 0, .955), 'rubber', seg=28)
    for i in range(5):
        torus(.0535, .0075, (0, 0, .972+.018*i), 'rubber', seg=28, seg2=8)
    # head: binocular eyes with shutters
    with node('head', 0, 0, 1.06):
        sculpt([slab((0, .010, .088), (.138, .098, .088), .042, '#d5d9dc')], .01, .0090, 'paint', tol=.0005)
        for s in sides():
            lathe([(0, 0), (.054, 0), (.056, .006), (.056, .044), (.050, .050), (.045, .046), (.043, .030), (0, .028)], (s*.062, -.078, .100), k, 36, (90, 0, 0))
            ball(.036, (s*.062, -.104, .100), 'glow#ffd84a*1.2', s=(1, .4, 1), seg=26)
            ball(.013, (s*.062, -.117, .100), 'gloss#1a1206', s=(1, .5, 1), seg=16)
            extr(np.vstack([arc(.060, 20, 160, 14), arc(.054, 160, 20, 14)]), .060, (s*.062, -.112, .100), o, b=.002)
            lathe([(0, 0), (.028, 0), (.030, .006), (.022, .018), (0, .018)], (s*.136, .015, .090), d, 26, (0, s*90, 0))
        box(.090, .010, .016, (0, -.090, .022), k, b=.003)
        rod((.075, .04, .17), (.075, .05, .335), .0045, 'steel', .003, 8)
        ball(.0125, (.075, .05, .342), 'glow#ff4030*1.4', seg=18)
    # arms: gripper and power screwdriver
    for s in sides():
        joint(.046, .05, (s*.186, 0, .905), d, n=6)
        el, ha = np.array([s*.300, .035, .765]), np.array([s*.275, -.175, .705])
        beam((s*.200, 0, .905), el, .034, .042, o, (0, 1, 0))
        piston((s*.205, -.028, .870), (s*.275, -.005, .775), .011)
        joint(.034, .058, tuple(el), d, n=5, axis='x')
        tube([el, (el+ha)/2, ha], .021, 'steel', 16, 0)
        v = ha-el
        v /= np.linalg.norm(v)
        with within(frame(ha, (1, 0, 0), v)):
            lathe([(0, -.01), (.032, -.01), (.036, 0), (.036, .040), (.028, .050), (0, .050)], m=k, seg=28)
            torus(.036, .0035, (0, 0, .02), o, seg=28, seg2=7)
            if s > 0:
                for a in (0, 120, 240):
                    with at(rot=(0, 0, a)):
                        for p, q in (((0, .020, .045), (0, .052, .078)), ((0, .052, .078), (0, .034, .128))):
                            beam(p, q, .018, .014, 'steel', (0, 1, 0))
                        joint(.0105, .022, (0, .052, .078), d, n=0)
                        box(.020, .009, .026, (0, .027, .110), 'rubber', b=.002)
            else:
                lathe([(0, .05), (.020, .05), (.020, .075), (.012, .090), (.012, .100), (0, .100)], m='steel', seg=22)
                cyl(.0045, .075, (0, 0, .095), 'darksteel', seg=6)
                loft([[(a, b_, z) for a, b_ in ((-w, -t), (w, -t), (w, t), (-w, t))] for w, t, z in ((.0045, .0045, .165), (.0065, .0012, .182))], 'darksteel')
        hose((s*.172, .05, .86), tuple(el+[0, .03, -.01]), .0075, sag=(s*.03, .05, 0))
    # tool belt
    for i, x in enumerate((-.10, .10)):
        with at(x, .150, .60):
            box(.075, .035, .07, m='leather', b=.008)
            rod((-.012, 0, .05), (-.012, 0, .13), .007, 'steel', seg=8)
            rod((.016, 0, .05), (.016, 0, .115), .009, 'gloss#c8302a', seg=10)


@asset('scifi', 'turret-drone-floating', MECH+' space-dogfighting', 'robot enemy hover')
def _():
    rich(6)
    w, b, d = 'enamel#c9cfd4', 'enamel#35609c', 'gunmetal'
    with at(0, 0, .8):
        # split spherical shell over a dark core
        carve(lambda: ball(.30, m=w, seg=56, rows=36), lambda: ball(.265, m=w, seg=40, rows=24), lambda: box(1, 1, .055, (0, 0, -.0275), w, b=0),
              lambda: cyl(.150, .4, (0, -.25, .02), w, axis='y', seg=44), *[lambda a=a: box(.007, 1, 1, (0, 0, .03), w, (0, 0, a), b=0) for a in (45, -45)], lambda: cyl(.09, .4, (0, 0, .1), w, seg=36))
        ball(.258, m=d, seg=44, rows=28)
        lathe([(.29, -.024), (.330, -.030), (.345, -.018), (.345, .018), (.330, .030), (.29, .024), (.29, -.024)], m=d, seg=56)
        for i in ring(24, .345):
            box(.010, .022, .030, m='darksteel', c=True, b=.002)
        # eye: iris blades round a lens
        with at(0, -.245, .02, (90, 0, 0)):
            lathe([(.095, 0), (.148, 0), (.152, .008), (.146, .030), (.120, .046), (.100, .040), (.095, 0)], m='darksteel', seg=48)
            for i in ring(8, .080):
                extr([(-.036, -.030), (.030, -.030), (.030, .030), (-.028, .012)], .005, (0, 0, .018), d, 'xy', None, (0, 0, 18))
            ball(.060, (0, 0, .020), 'glow#ffb030*1.5', s=(1, 1, .6), seg=36, rows=20)
            ball(.020, (0, 0, .050), 'glow#fff2c8*1.6', s=(1, 1, .5), seg=20)
            for i in ring(6, .133, 30):
                ball(.007, (0, 0, .040), 'glow#ff4030*1.2', seg=12, rows=8)
        # four lift pods on arms
        for i in ring(4, .36, 45):
            beam((-.05, 0, 0), (.06, 0, -.01), .07, .06, d)
            joint(.036, .10, (.055, 0, -.01), d, axis='y', n=5)
            with at(.085, 0, -.06, (0, -8, 0)):
                sculpt([slab((0, 0, 0), (.055, .078, .125), .040, '#35609c')], .01, .0115, 'enamel', [slab((.05, 0, .03), (.015, .040, .05), .008, k=.004), slab((0, 0, -.068), (.2, .2, .004), .001, k=.002)], tol=.0008)
                vent(.066, .085, 4, (.045, 0, .03), rot=(0, 0, 90), d=.010)
                lathe([(.030, .01), (.046, 0), (.058, -.045), (.050, -.045), (.030, -.005)], (0, 0, -.118), 'darksteel', 32)
                cyl(.044, .008, (0, 0, -.146), 'glow#3fd0ff*1.5', seg=28)
        # guns on both sides
        for s in sides():
            joint(.055, .09, (s*.375, 0, 0), d, n=6)
            with node('gun_l' if s > 0 else 'gun_r', s*.455, -.03, -.01):
                box(.095, .30, .125, m=d, c=True, b=.014)
                panel(.20, .080, .012, (s*.049, .02, .008), b, (0, 0, s*90), bolt=.005)
                box(.060, .11, .11, (0, .05, -.115), 'plastic#24272c', c=True, b=.01)
                for z in (-.030, .034):
                    lathe([(0, 0), (.021, 0), (.021, .09), (.0145, .10), (.0145, .27), (.021, .28), (.021, .33), (.010, .33), (.009, .29), (0, .29)], (0, -.14, z), 'darksteel', 18, (90, 0, 0))
                    for q in range(4):
                        torus(.0165, .0040, (0, -.17-.018*q-.075, z), d, axis='y', seg=16, seg2=6)
                hose((0, .14, .03), (-s*.13, .16, .02), .012, sag=(0, .08, 0), rings=8)
        # sensor crown
        lathe([(0, .245), (.080, .245), (.086, .255), (.086, .275), (.060, .290), (.050, .310), (0, .312)], m=d, seg=36)
        for i, l in zip(ring(3, .055), (.30, .22, .26)):
            tube([(0, 0, .28), (.012, 0, .28+l*.4), (.05, 0, .28+l)], [.007, .005, .003], 'steel', 8, 4)
            ball(.008, (.05, 0, .28+l), 'glow#ff4030*1.3', seg=12, rows=8)
        ball(.034, (0, 0, .315), 'glow#3fd0ff*1.2', s=(1, 1, .6), seg=22)
        lathe([(0, -.33), (.05, -.325), (.075, -.30), (.09, -.27), (0, -.25)], m='darksteel', seg=32)
        ball(.022, (0, 0, -.33), 'glow#ff4030*1.2', seg=16)


@asset('scifi', 'mining-robot-drill', SCI+' factory-automation 2d-sandbox', 'machine tracked digger')
def _():
    rich(3.3)
    o, d, k = 'enamel#d08018', 'gunmetal', 'darksteel'
    # crawler tracks: linked shoes round sprockets, rollers and a frame
    e = spline([(-.75, .14), (-.62, .035), (.62, .035), (.78, .16), (.72, .40), (.32, .50), (-.45, .48), (-.74, .37)], 8, True)
    q = np.vstack([e, e[:1]])
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    n = 38
    for s in sides():
        for i in range(n):
            y, z = (np.interp(l[-1]*i/n, l, q[:, j]) for j in (0, 1))
            y2, z2 = (np.interp((l[-1]*i/n+.03) % l[-1], l, q[:, j]) for j in (0, 1))
            with at(s*.52, y, z, (math.degrees(math.atan2(z2-z, y2-y)), 0, 0)):
                box(.27, .098, .022, m=k, c=True, b=.004)
                box(.27, .016, .030, (0, 0, -.024), k, c=True, b=.004)
                box(.05, .090, .030, (0, 0, .020), 'blackiron', c=True, b=.003)
        for y, z, r in ((-.60, .235, .165), (.62, .265, .170)):
            with at(s*.52, y, z):
                extr(gear(14, r, .026, .5), .055, m='iron', plane='yz', b=.004, holes=[circ(.034, 14, r*.55*math.cos(a), r*.55*math.sin(a)) for a in np.arange(5)*TAU/5])
                joint(r*.36, .20, m=d, n=6)
        for y in (-.34, -.115, .115, .34):
            lathe([(0, -.085), (.05, -.085), (.098, -.075), (.104, -.03), (.080, -.015), (.080, .015), (.104, .03), (.098, .075), (.05, .085), (0, .085)], (s*.52, y, .150), d, 28, axis='x')
            bolts([(s*.607, y, .150)], .022, n=(s, 0, 0))
        extr([(-.52, .20), (.52, .20), (.48, .34), (-.45, .34)], .14, (s*.52, 0, 0), o, 'yz', b=.02)
        box(.30, 1.24, .035, (s*.52, .0, .525), o, b=.010)
        decal(.70, .030, (s*.671, 0, .5425), (0, 0, s*90))
        for y in (-.35, 0, .35):
            box(.05, .06, .18, (s*.42, y, .36), d, b=.01)
    # chassis and engine bay
    box(.72, 1.18, .42, (0, .05, .28), d, b=.04)
    G = [slab((0, .30, .86), (.385, .400, .230), .075, '#d08018'), slab((0, -.15, .68), (.385, .42, .130), .055, '#d08018')]
    sculpt(G, .06, .0200, 'enamel', [slab((0, .30, .80), (.6, .6, .005), .001, k=.003)], tol=.001)
    for s in sides():
        vent(.44, .20, 7, (s*.386, .36, .93), rot=(0, 0, s*90), d=.03)
        panel(.30, .15, .02, (s*.387, -.24, .70), o, (0, 0, s*90), bolt=.010)
    vent(.50, .26, 7, (0, .702, .92), rot=(0, 0, 180), d=.03)
    # cab: glazed with pillars and a guard
    with at(0, -.10, .80):
        hull([(x*a, y, z) for x in sides() for a, y, z in ((.30, -.27, 0), (.30, .22, 0), (.27, -.17, .33), (.27, .22, .33))], 'gloss#1e3a48')
        for s in sides():
            beam((s*.305, -.275, 0), (s*.275, -.175, .34), .040, .040, o)
            beam((s*.305, .22, 0), (s*.275, .22, .34), .040, .040, o)
        box(.62, .48, .045, (0, .02, .325), o, b=.014)
        beam((-.30, -.285, .01), (.30, -.285, .01), .045, .045, o)
        for i in range(5):
            beam(((i-2)*.10, -.292, .02), ((i-2)*.092, -.195, .33), .010, .010, 'blackiron')
        box(.32, .008, .05, (0, -.268, .09), 'glow#3fd0ff*1.0', (-17, 0, 0), b=.003)
        with at(0, .10, .37):
            lathe([(0, 0), (.055, 0), (.055, .02), (.045, .025), (.045, .075), (.03, .09), (0, .092)], m='glow#ffa020*1.1', seg=26)
            cyl(.060, .015, m=d, seg=26)
        for s in sides():
            with at(s*.24, -.20, .400):
                rod((0, .02, -.06), (0, .02, 0), .012, d)
                lathe([(0, 0), (.045, .004), (.062, .03), (.064, .06), (.056, .064), (.052, .05), (0, .046)], (0, .035, 0), k, 28, (90, 0, 0))
                ball(.050, (0, -.018, 0), 'glow#fff0c0*1.3', s=(1, .25, 1), seg=24)
    for s in sides():
        tube([(s*.20, .52, 1.05), (s*.20, .52, 1.32), (s*.20, .56, 1.42)], .042, 'rust', 16, 3)
        pipe(.056, .044, .13, (s*.20, .53, 1.14), 'blackiron', 22)
        for s2 in range(3):
            torus(.050, .007, (s*.20, .52, 1.10+.024*s2+.17), 'blackiron', seg=20, seg2=7)
    # boom mount, rams, hoses
    box(.46, .20, .34, (0, -.60, .42), d, b=.03)
    for s in sides():
        piston((s*.28, -.36, .62), (s*.20, -.68, .62), .036)
        hose((s*.12, -.52, .76), (s*.13, -.74, .68), .020, sag=(s*.05, -.02, .10), rings=10)
    with node('drill', 0, -.70, .58, (90, 0, 0)):
        lathe([(0, 0), (.20, 0), (.25, .03), (.265, .07), (.265, .13), (.23, .16), (0, .16)], m=d, seg=44)
        bolts([(.235*math.cos(t), .235*math.sin(t), .148) for t in np.arange(10)*TAU/10], .017)
        lathe([(0, .15), (.215, .16), (.190, .32), (.130, .55), (.065, .76), (.016, .885), (0, .90)], m='steel', seg=44)
        # cutting flights with carbide teeth
        for h in range(2):
            T = np.linspace(0, .94, 64)
            rr = lambda t: np.interp(.16+.72*t, [.16, .32, .55, .76, .885], [.215, .190, .130, .065, .016])
            ang = lambda t: t*15.5+h*math.pi
            loft([[((rr(t)+a)*math.cos(ang(t)), (rr(t)+a)*math.sin(ang(t)), .17+.72*t+z) for a, z in ((-.012, -.016), (.045*(1-.75*t), -.007), (.045*(1-.75*t), .005), (-.012, .014))] for t in T], k, soft=35)
            for t in np.linspace(.03, .82, 13):
                with at((rr(t)+.036*(1-.75*t))*math.cos(ang(t)), (rr(t)+.036*(1-.75*t))*math.sin(ang(t)), .17+.72*t, (0, 0, math.degrees(ang(t)))):
                    hull([(x*.022*(1-.5*t), y*.018*(1-.5*t), -.012) for x in sides() for y in sides()]+[(.026*(1-.5*t), .006, .034*(1-.4*t))], 'brass')


@asset('scifi', 'tin-soldier-robot-retro', SCI+' party-minigames virtual-pet', 'toy robot 1950s')
def _():
    rich(4.4)
    b, r, c = 'enamel#4f86a2', 'gloss#c8302a', 'chrome'
    # chest: pressed tin with rolled seams, printed panel and dials
    box(.42, .27, .45, (0, 0, .50), b, b=.024)
    for z in (.512, .938):
        for s in sides():
            box(.404, .012, .010, (0, s*.134, z-.005), c, b=.003)
            box(.012, .254, .010, (s*.209, 0, z-.005), c, b=.003)
    for s in sides():
        for z in (.55, .90):
            for y in sides():
                ball(.0075, (s*.185, y*.135, z), c, s=(1, .5, 1), seg=14, rows=8)
    box(.330, .012, .325, (0, -.135, .565), 'gloss#e6dcb8', b=.004)
    box(.312, .014, .307, (0, -.135, .574), 'gloss#c9b98a', b=.003)
    for i in range(3):
        x = -.095+i*.095
        torus(.036, .0055, (x, -.145, .828), c, axis='y', seg=34, seg2=9)
        ball(.034, (x, -.143, .828), 'gloss'+('#d8322a', '#f0c030', '#3fa84a')[i], s=(1, .42, 1), seg=28)
    with at(0, -.146, .655):
        lathe([(0, 0), (.066, 0), (.070, .005), (.066, .010), (.060, .007), (0, .006)], m=c, seg=44, rot=(90, 0, 0))
        cyl(.058, .004, (0, -.007, 0), 'gloss#f4eed8', axis='y', seg=40)
        for i in range(11):
            t = math.radians(-120+24*i)
            with at(.046*math.sin(t), -.0098, .046*math.cos(t), (0, math.degrees(t), 0)):
                box(.0028, .002, .012 if i % 5 else .017, m='black' if i < 8 else 'gloss#c8302a', c=True, b=0)
        with at(0, -.011, 0, (0, 48, 0)):
            box(.004, .002, .044, (0, 0, -.006), 'gloss#c8302a', b=0)
        cyl(.007, .006, (0, -.012, 0), c, axis='y', seg=16)
    for s in sides():
        for i in range(4):
            box(.030, .006, .009, (s*.115, -.146, .615+.022*i), 'black', b=.002)
    # wind-up key on the back
    with node('key', 0, .135, .72):
        cyl(.022, .05, (0, .022, 0), c, axis='y', seg=20)
        for s in sides():
            torus(.030, .0085, (s*.034, .066, 0), 'brass', axis='y', seg=28, seg2=9)
        box(.03, .014, .018, (0, .066, 0), 'brass', c=True, b=.004)
    lathe([(0, 0), (.085, 0), (.085, .012), (.066, .020), (.066, .050), (.080, .060), (0, .06)], (0, 0, .948), c, 36)
    # head
    box(.30, .235, .235, (0, 0, 1.005), b, b=.026)
    for s in sides():
        torus(.050, .0085, (s*.070, -.121, 1.160), c, axis='y', seg=36, seg2=10)
        ball(.045, (s*.070, -.117, 1.160), 'glow#ffe060*1.1', s=(1, .45, 1), seg=28)
        ball(.012, (s*.070, -.1375, 1.160), 'black', s=(1, .4, 1), seg=14)
        lathe([(0, 0), (.056, 0), (.060, .006), (.056, .020), (.036, .030), (.030, .044), (0, .046)], (s*.150, 0, 1.13), r, 34, (0, s*90, 0))
        q = [(s*.196, 0, 1.13), (s*.225, 0, 1.17), (s*.225, 0, 1.30)]
        tube(q, .0052, c, 10, 4)
        ball(.013, (s*.225, 0, 1.306), r, seg=18)
        for i in range(3):
            torus(.0095, .0028, (s*.225, 0, 1.215+.022*i), c, seg=16, seg2=6)
    box(.190, .010, .062, (0, -.1175, 1.040), 'black', b=.004)
    for i in range(8):
        box(.0125, .012, .050, (-.077+i*.022, -.121, 1.046), c, b=.003)
    extr([(-.016, 0), (.016, 0), (0, .034)], .018, (0, -.121, 1.106), r, b=.004)
    lathe([(0, 0), (.062, 0), (.062, .008), (.040, .014), (.022, .040), (.012, .075), (.012, .10), (0, .10)], (0, 0, 1.240), c, 32)
    ball(.027, (0, 0, 1.357), r, seg=28)
    # limbs
    for s in sides():
        lathe([(0, 0), (.066, 0), (.078, .010), (.078, .050), (.062, .066), (.050, .070), (0, .070)], (s*.205, 0, .862), c, 36, (0, s*90, 0))
        ball(.050, (s*.275, 0, .862), r, seg=26)
        P = spline([(s*.292, 0, .85), (s*.318, -.012, .78), (s*.322, -.045, .66), (s*.318, -.100, .555)], 8)
        tube(P, .033, 'steel', 16, 0)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        for t in np.linspace(0, L[-1], 13):
            p = np.array([np.interp(t, L, P[:, i]) for i in range(3)])
            p2 = np.array([np.interp(min(t+.01, L[-1]), L, P[:, i])-np.interp(min(t, L[-1]-.01), L, P[:, i]) for i in range(3)])
            with within(frame(p, np.cross(p2, (0, 1, .4)), p2)):
                torus(.0365, .0085, m=c, seg=28, seg2=9)
        with at(s*.317, -.118, .520, (30, 0, 0)):
            lathe([(0, .045), (.040, .042), (.052, .030), (.052, 0), (.044, -.010), (0, -.010)][::-1], m=r, seg=34)
            for a in sides():
                tube([(a*.030, 0, -.004), (a*.050, 0, -.040), (a*.036, 0, -.084), (a*.012, 0, -.096)], [.015, .016, .014, .009], r, 12, 5, flat=1.6)
        box(.140, .160, .36, (s*.108, 0, .142), b, b=.016)
        box(.150, .170, .030, (s*.108, 0, .300), c, b=.006)
        for q in sides():
            for z in (.19, .26, .37, .45):
                ball(.0062, (s*.108+q*.052, -.080, z), c, s=(1, .5, 1), seg=12, rows=7)
        sculpt([slab((s*.110, -.040, .075), (.092, .162, .068), .040, '#c8302a')], .01, .0098, 'gloss', [slab((0, 0, -.03), (.5, .5, .042), .001, k=.003)], tol=.0004)
        box(.186, .320, .022, (s*.110, -.040, 0), c, b=.006)
        for i in range(3):
            tube([(s*.110+x, -.198+.012*abs(x/.06)**2, .060+.018*i) for x in np.linspace(-.06, .06, 7)], .003, 'gloss#8a1c18', 7, 2)


