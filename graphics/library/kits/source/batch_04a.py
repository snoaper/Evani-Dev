"""Batch 4: people and robots."""
from batch_04_lib import *  # noqa: F401,F403

NPC = RPG+' turn-based-jrpg life-sim'
UP = np.array([0, 0, 1.])


# ---- people
@asset('characters', 'villager-farmer', NPC+' farming-sim', 'npc human person man')
def _():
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
        tube([np.multiply(cape(u, .985), (1.015, 1.015, 1)) for u in np.linspace(0, 1, 100)], .005, gold, 6, 0)
        tube([cape(u, .02) for u in np.linspace(0, 1, 40)], .009, gold, 7, 0)
        with at(0, -.125, 1.425, (20, 0, 0)):
            lathe([(0, -.004), (.020, -.004), (.024, 0), (.019, .005), (0, .004)], m='brass', seg=24, rot=(90, 0, 0))
            ball(.012, (0, -.006, 0), 'gem#48c0f0', s=(1, .6, 1), seg=16, rows=10)
        # hood lying on the back
        sculpt([cone((-.085, .085, 1.47), (.085, .085, 1.47), .045, None, '#22386c'), cone((0, .115, 1.45), (0, .165, 1.28), .068, .014, '#22386c')], .04, .010, 'cloth', disp=wrinkles([((0, .13, 1.42), .12, (.3, .2, 1), .006, 22)]), tol=.001)
        # spell book on the belt
        with at(.150, -.045, .875, (6, 0, 62)):
            box(.115, .034, .150, m='leather#7a2a2a', c=True, b=.004)
            box(.104, .027, .143, (.007, 0, 0), 'cloth#ece2c8', c=True, b=.001)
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
    g, d = 'paint#66724e', 'gunmetal'
    for s in sides():
        with node('leg_left' if s > 0 else 'leg_right', s*.85, 0, 2.6):
            cyl(.34, .5, m=d, axis='x')
            beam((0, 0, 0), (s*.15, .75, -1.0), .42, .5, g, (0, 1, 0))
            cyl(.24, .5, (s*.15, .75, -1.0), d, axis='x')
            beam((s*.15, .75, -1.0), (s*.15, -.05, -2.25), .34, .4, g, (0, 1, 0))
            rod((s*.15, .3, -.75), (s*.15, .2, -1.7), .08, 'steel')
            cyl(.18, .45, (s*.15, -.05, -2.25), d, axis='x')
            for y in (-.42, .0, .42):
                extr([(-.15, 0), (.15, 0), (.12, .2), (-.12, .3)], .24, (s*.15+(.18*(abs(y) < .1))*s, y-.05, -2.6), g, 'xz' if abs(y) < .1 else 'yz', b=.03)
            box(.5, 1.0, .16, (s*.15, -.05, -2.52), d, b=.04)
    box(1.3, .9, .5, (0, 0, 2.4), d, b=.06)
    with node('torso', 0, 0, 2.9):
        hull([(x*1.0, y, z) for x in sides() for y, z in ((-1.3, .5), (.9, .2), (1.0, 1.1), (.2, 1.5))]+[(x*.6, -1.6, z) for x in sides() for z in (.45, .85)]+[(x*.7, -.5, 0) for x in sides()], g)
        hull([(x*.5, y, z) for x in sides() for y, z in ((-1.5, 1.0), (-.6, 1.4), (-.5, .9), (-1.62, .72))], 'gloss#e0a030')
        for s in sides():
            cyl(.3, .4, (s*1.15, 0, .7), d, axis='x')
            box(.55, 1.5, .55, (s*1.55, -.2, .42), g, b=.06)
            for k in range(3):
                a = k*TAU/3
                cyl(.075, 1.2, (s*1.55+.11*math.cos(a), -1.4, .7+.11*math.sin(a)), 'darksteel', axis='y', seg=12)
            cyl(.2, .12, (s*1.55, -1.6, .7), d, axis='y')
            box(.7, .8, .5, (s*.75, .35, 1.35), g, b=.05)
            for i in range(3):
                for j in range(2):
                    cyl(.085, .1, (s*.75+(i-1)*.21, -.06, 1.49+j*.22), 'black', axis='y', seg=14)
                    cyl(.05, .14, (s*.75+(i-1)*.21, -.06, 1.49+j*.22), 'paint#c8402a', axis='y', seg=10)
        rod((.3, .8, 1.2), (.3, .9, 2.4), .02, 'darksteel')


@asset('scifi', 'robot-companion-round', SCI+' virtual-pet first-person-puzzle', 'droid cute helper')
def _():
    c, t = 'gloss#f2e6c4', 'gloss#2f8f8a'
    sdf([((0, 0, .34), None, (.21, .18, .22), 0, '#f2e6c4')], .02, 36, 'gloss')
    torus(.207, .014, (0, 0, .3), t, seg=40, seg2=7)
    cyl(.055, .02, (0, -.178, .4), t, axis='y', seg=22)
    ball(.025, (0, -.19, .4), 'glow#ffb040*1.4', seg=12, rows=8)
    box(.4, .3, .27, (0, 0, .56), c, b=.09)
    box(.32, .03, .19, (0, -.142, .6), 'gloss#15181c', b=.03)
    for s in sides():
        ball(.03, (s*.075, -.156, .71), 'glow#5ff0d0*1.5', s=(.8, .4, 1.3), seg=14, rows=10)
        cyl(.06, .05, (s*.215, 0, .69), t, axis='x', seg=22)
        extr([(-.03, 0), (.03, 0), (.05, .15), (.0, .19)], .02, (s*.23, 0, .73), t, 'yz')
        tube([(s*.19, 0, .42), (s*.29, -.02, .34), (s*.29, -.08, .25)], .026, 'rubber', 9)
        ball(.045, (s*.29, -.1, .22), t, seg=14, rows=10)
        cyl(.04, .1, (s*.09, 0, .07), 'rubber', seg=14)
        box(.13, .22, .08, (s*.095, -.03, 0), t, b=.03)
    tube([(-.05, -.158, .635), (0, -.16, .62), (.05, -.158, .635)], .006, 'glow#5ff0d0*1.5', 6)


@asset('scifi', 'android-sleek', SCI+' cinematic-choice-adventure immersive-sim', 'robot humanoid cyborg')
def _():
    w, k = 'paint#e4e8ea', 'plastic#2a2d33'
    sdf([((0, 0, .98), (0, 0, 1.2), .09, .08, '#2a2d33'), ((0, 0, 1.45), (0, 0, 1.55), .035, .035, '#2a2d33')]+[q for s in sides() for q in (((s*.07, 0, .92), (s*.1, 0, .5), .055, .045, '#2a2d33'), ((s*.1, 0, .5), (s*.11, .015, .08), .045, .035, '#2a2d33'), ((s*.19, 0, 1.4), (s*.27, .01, 1.12), .042, .036, '#2a2d33'), ((s*.27, .01, 1.12), (s*.28, -.08, .88), .035, .028, '#2a2d33'))], .02, 56, 'plastic')
    ball(.16, (0, -.01, 1.36), w, s=(1.1, .72, .82), seg=28, rows=16)
    torus(.034, .006, (0, -.121, 1.37), 'glow#3fd0ff*1.6', axis='y', seg=24, seg2=6)
    ball(.12, (0, 0, .94), w, s=(1.15, .85, .62), seg=24, rows=14)
    for s in sides():
        ball(.068, (s*.195, 0, 1.42), w, seg=18, rows=12)
        lathe([(0, 0), (.05, 0), (.062, .12), (.066, .26), (.04, .31), (0, .31)], (s*.087, -.005, .57), w, 20)
        lathe([(0, 0), (.038, 0), (.052, .22), (.044, .32), (0, .33)], (s*.108, .008, .13), w, 20)
        lathe([(0, 0), (.032, 0), (.042, .16), (.03, .19), (0, .19)], (s*.28, -.075, .9), w, 18, (-20, s*2, 0))
        ball(.034, (s*.282, -.1, .84), k, s=(.7, 1, 1.4), seg=12, rows=9)
        sdf([((s*.112, .02, .045), (s*.12, -.12, .035), .045, .035, '#e4e8ea')], .01, 22, 'paint')
    ball(.105, (0, 0, 1.68), w, s=(.88, 1.02, 1.16), seg=28, rows=18)
    ball(.098, (0, -.022, 1.675), 'gloss#15181c', s=(.8, 1, .95), seg=26, rows=16)
    for s in sides():
        ball(.012, (s*.034, -.113, 1.69), 'glow#3fd0ff*1.8', s=(1.3, .5, .8), seg=10, rows=7)
        cyl(.03, .02, (s*.093, 0, 1.68), k, axis='x', seg=18)


@asset('scifi', 'spider-bot-assault', MECH, 'robot enemy drone legs')
def _():
    ball(.32, (0, 0, .62), 'paint#4a4f58', s=(1, 1.15, .6), seg=28, rows=14)
    ball(.2, (0, 0, .75), 'paint#b8382a', s=(1, 1.2, .5), seg=24, rows=10)
    ball(.1, (0, -.34, .62), 'glow#ff3a2a*1.4', s=(1.3, .6, .7), seg=18, rows=10)
    for s in sides():
        for i, a in enumerate((-50, -16, 18, 52)):
            with node(f"leg_{'r' if s < 0 else 'l'}{i+1}", s*.27*math.cos(math.radians(a)), .33*math.sin(math.radians(a)), .6, (0, 0, s*a if s > 0 else 180-a)):
                ball(.075, (0, 0, 0), 'gunmetal', seg=14, rows=10)
                tube([(0, 0, 0), (.32, 0, .3)], [.05, .035], 'gunmetal', 8, 0)
                ball(.05, (.32, 0, .3), 'paint#b8382a', seg=12, rows=8)
                loft([[(.32+x, y, z) for x, y, z in ((-.045, -.03, .32), (.045, -.03, .28), (.045, .03, .28), (-.045, .03, .32))], [(.55+x, y, z) for x, y, z in ((-.04, -.03, -.05), (.03, -.03, -.05), (.03, .03, -.05), (-.04, .03, -.05))], [(.66+x, y, -.58) for x, y in ((-.008, -.005), (.008, -.005), (.008, .005), (-.008, .005))]], 'paint#4a4f58')
        cyl(.03, .45, (s*.15, -.38, .5), 'darksteel', axis='y', seg=12)
        box(.09, .22, .09, (s*.15, -.2, .455), 'gunmetal')


@asset('scifi', 'robot-guard-dog', MECH+' stealth-action', 'quadruped drone security')
def _():
    box(.28, .8, .2, (0, 0, .5), 'paint#d8b02a', b=.04)
    box(.2, .6, .05, (0, 0, .69), 'black', b=.015)
    for s in sides():
        for y in sides():
            with node(f"leg_{'f' if y < 0 else 'b'}{'l' if s > 0 else 'r'}", s*.18, y*.32, .58):
                cyl(.075, .09, m='gunmetal', axis='x', seg=18)
                beam((s*.02, 0, 0), (s*.03, .14, -.27), .05, .07, 'paint#d8b02a', (0, 1, 0))
                cyl(.035, .07, (s*.03, .14, -.27), 'gunmetal', axis='x', seg=14)
                tube([(s*.03, .14, -.27), (s*.03, 0, -.55)], [.024, .018], 'black', 9, 0)
                ball(.03, (s*.03, 0, -.553), 'rubber', seg=12, rows=8)
    box(.2, .1, .13, (0, -.43, .55), 'black', b=.03)
    for s in sides():
        cyl(.03, .02, (s*.05, -.485, .62), 'glow#3fd0ff*1.2', axis='y', seg=16)
    cyl(.05, .06, (0, -.15, .74), 'gunmetal')
    ball(.06, (0, -.15, .83), 'gloss#15181c')
    tube([(0, .4, .66), (0, .5, .74), (0, .52, .84)], .008, 'black', 6)


@asset('scifi', 'mech-suit-pilot', MECH+' extraction-shooter', 'exosuit power armour')
def _():
    r, d = 'paint#b03a2a', 'gunmetal'
    box(.9, .55, .3, (0, 0, 1.15), d, b=.05)
    hull([(x*.6, y, z) for x in sides() for y, z in ((-.35, 1.5), (.4, 1.45), (.42, 2.1), (-.2, 2.25))]+[(x*.35, -.62, 1.75) for x in sides()], r)
    hull([(x*.27, y, z) for x in sides() for y, z in ((-.62, 1.86), (-.2, 2.42), (.15, 2.36), (.1, 1.95))], 'gloss#4fb0d8')
    for s in sides():
        for i in range(2):
            cyl(.12, .28, (s*.32, .5, 1.5+i*.32), d, axis='y', seg=16)
        with node('leg_l' if s > 0 else 'leg_r', s*.32, 0, 1.25):
            ball(.19, (0, 0, 0), d)
            box(.28, .34, .48, (s*.03, 0, -.6), r, b=.05)
            cyl(.11, .3, (s*.03, 0, -.63), d, axis='x')
            box(.32, .4, .42, (s*.03, .02, -1.1), r, b=.05, taper=.85)
            box(.36, .66, .15, (s*.03, -.06, -1.25), d, b=.04)
        with node('arm_l' if s > 0 else 'arm_r', s*.68, 0, 2.0):
            ball(.27, (s*.05, 0, 0), r, s=(1, 1, .95), seg=22, rows=14)
            tube([(s*.1, 0, -.1), (s*.16, .06, -.5)], .1, d, 12, 0)
            box(.27, .32, .55, (s*.17, -.05, -1.0), r, b=.05, rot=(-14, 0, 0))
            if s > 0:
                cyl(.06, .6, (s*.17, -.35, -.98), 'darksteel', axis='z', rot=(70, 0, 0)); cyl(.09, .1, (s*.17, -.9, -.78), d, axis='z', rot=(70, 0, 0))
            else:
                for i in range(3):
                    tube([((i-1)*.07-.17, -.12, -1.02), ((i-1)*.09-.17, -.22, -1.18), ((i-1)*.08-.17, -.14, -1.3)], [.035, .035, .02], d, 8, 2)


@asset('scifi', 'maintenance-bot-wheel', SCI+' job-simulator factory-automation', 'robot worker utility')
def _():
    with node('wheel', 0, 0, .22):
        lathe([(.12, -.05), (.2, -.07), (.22, 0), (.2, .07), (.12, .05), (.12, -.05)], m='tyre', seg=32, axis='x')
        cyl(.13, .06, m='chrome', axis='x', seg=24)
    for s in sides():
        beam((s*.1, 0, .22), (s*.09, 0, .58), .03, .08, 'paint#e8a020', (0, 1, 0))
    box(.34, .26, .42, (0, 0, .56), 'paint#e8a020', b=.05)
    box(.24, .02, .2, (0, -.13, .68), 'plastic#2a2d33', b=.01)
    for i in range(3):
        cyl(.018, .02, (-.06+i*.06, -.145, .82), 'glow'+('#ff4030', '#ffd040', '#4cff7a')[i], axis='y', seg=12)
    cyl(.05, .1, (0, 0, .97), 'rubber')
    box(.26, .2, .18, (0, -.01, 1.06), 'paint#d5d9dc', b=.05)
    for s in sides():
        cyl(.045, .04, (s*.06, -.115, 1.16), 'black', axis='y', seg=18)
        cyl(.03, .05, (s*.06, -.117, 1.16), 'glow#ffd84a', axis='y', seg=16)
        tube([(s*.17, 0, .88), (s*.3, .02, .78), (s*.3, -.14, .68), (s*.27, -.25, .7)], .022, 'steel', 9)
    with at(.27, -.28, .7, (90, 0, 0)):
        extr([(-.012, 0), (.012, 0), (.012, .08), (.04, .11), (.035, .15), (.012, .13), (-.012, .13), (-.035, .15), (-.04, .11), (-.012, .08)], .012, m='chrome')
    with at(-.27, -.28, .7):
        cyl(.03, .1, m='black', axis='y'); cyl(.012, .14, (0, -.1, 0), 'steel', axis='y')
    rod((.08, .03, 1.24), (.08, .03, 1.38), .005, 'steel'); ball(.015, (.08, .03, 1.39), 'glow#ff4030')


@asset('scifi', 'turret-drone-floating', MECH+' space-dogfighting', 'robot enemy hover')
def _():
    with at(0, 0, .8):
        ball(.3, m='paint#c9cfd4', seg=32, rows=20)
        torus(.31, .05, m='gunmetal', seg=36, seg2=10)
        ball(.14, (0, -.22, .02), 'gloss#15181c', seg=22, rows=14)
        ball(.07, (0, -.33, .02), 'glow#ffb030*1.5', seg=14, rows=10)
        for i in ring(4, .36, 45):
            box(.18, .06, .34, (.02, 0, -.17), 'paint#3f6fb0', b=.02, taper=.7)
            cyl(.05, .04, (.02, 0, -.2), 'glow#3fd0ff*1.4', seg=14)
        for s in sides():
            box(.1, .3, .12, (s*.44, -.1, -.06), 'gunmetal')
            for z in (-.025, .03):
                cyl(.016, .3, (s*.44, -.36, z), 'darksteel', axis='y', seg=10)
        for i in ring(3, .1):
            rod((0, 0, .26), (.05, 0, .52), .006, 'steel')


@asset('scifi', 'mining-robot-drill', SCI+' factory-automation 2d-sandbox', 'machine tracked digger')
def _():
    o = 'paint#d88a20'
    for s in sides():
        e = spline([(-.75, .12), (-.6, .0), (.6, .0), (.78, .15), (.7, .4), (.3, .48), (-.45, .46), (-.72, .36)], 4, True)
        extr(e, .26, (s*.5, 0, 0), 'rubber', 'yz')
        for y in (-.5, -.17, .17, .5):
            cyl(.13, .3, (s*.5, y, .2), 'gunmetal', axis='x')
        q = np.vstack([e, e[:1]])
        l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
        for i in range(26):
            t = l[-1]*i/26
            y, z = np.interp(t, l, q[:, 0]), np.interp(t, l, q[:, 1])
            y2, z2 = np.interp((t+.02) % l[-1], l, q[:, 0]), np.interp((t+.02) % l[-1], l, q[:, 1])
            box(.28, .05, .03, (s*.5, y, z), 'darksteel', (math.degrees(math.atan2(z2-z, y2-y)), 0, 0), c=True)
    box(.78, 1.2, .5, (0, .05, .36), o, b=.06)
    box(.6, .6, .35, (0, .25, .86), o, b=.05)
    box(.5, .02, .18, (0, -.062, .95), 'glow#3fd0ff*.8')
    for s in sides():
        cyl(.07, .06, (s*.28, -.05, 1.24), 'glow#fff0c0*1.3', axis='y')
        rod((s*.28, .05, 1.1), (s*.28, -.03, 1.24), .02, 'gunmetal')
        cyl(.05, .3, (s*.22, .5, 1.1), 'blackiron')
    with node('drill', 0, -.6, .55, (90, 0, 0)):
        cyl(.26, .16, m='gunmetal', seg=28)
        cyl(.24, .7, (0, 0, .15), 'steel', r2=.015, seg=28)
        tube([((.245-.23*t)*math.cos(t*22), (.245-.23*t)*math.sin(t*22), .16+.7*t) for t in np.linspace(0, .97, 70)], [.03, .022, .006], 'darksteel', 5, 0)


@asset('scifi', 'tin-soldier-robot-retro', SCI+' party-minigames virtual-pet', 'toy robot 1950s')
def _():
    b = 'metal#5f8fa8'
    box(.42, .28, .46, (0, 0, .5), b, b=.02)
    for i in range(3):
        cyl(.045, .02, (-.1+i*.1, -.145, .84), 'gloss'+('#d8322a', '#f0c030', '#3fa84a')[i], axis='y', seg=18)
    box(.24, .02, .14, (0, -.145, .58), 'gloss#e8e0c0'); box(.006, .01, .09, (0, -.158, .6), 'gloss#c8302a', (0, 25, 0), b=0)
    cyl(.07, .06, (0, 0, .96), 'chrome')
    box(.3, .24, .24, (0, 0, 1.02), b, b=.02)
    for s in sides():
        cyl(.045, .03, (s*.07, -.125, 1.17), 'glow#ffe060*1.2', axis='y', seg=18)
        torus(.047, .009, (s*.07, -.13, 1.17), 'chrome', axis='y', seg=20, seg2=6)
        cyl(.05, .05, (s*.17, 0, 1.14), 'gloss#d8322a', axis='x', seg=18)
        rod((s*.19, 0, 1.14), (s*.24, 0, 1.3), .006, 'chrome')
        cyl(.08, .08, (s*.25, 0, .87), 'chrome', axis='x')
        q = [(s*.31, -.02*i, .84-i*.05) for i in range(7)]
        tube(q, .038, 'chrome', 12, 0)
        for p in q:
            torus(.042, .009, p, 'steel', seg=16, seg2=6)
        box(.09, .1, .1, (s*.31, -.13, .42), 'gloss#d8322a', b=.03)
        cyl(.08, .36, (s*.11, 0, .13), b)
        box(.17, .3, .13, (s*.11, -.04, 0), 'gloss#d8322a', b=.03)
    for i in range(6):
        box(.02, .02, .05, (-.075+i*.03, -.122, 1.05), 'chrome')
    lathe([(0, 0), (.05, 0), (.02, .06), (.01, .14), (0, .14)], (0, 0, 1.26), 'chrome', 16)
    ball(.025, (0, 0, 1.41), 'gloss#d8322a')


# ---- aircraft
AIR = 'flight open-world-adventure driving-and-truck-sim'


def prop(r, n=2, at_=(0, 0, 0), m='walnut', hub='chrome', name='propeller', w=.09):
    with node(name, *at_):
        lathe([(0, -.02), (r*.11, 0), (r*.09, r*.12), (0, r*.2)], m=hub, seg=18, rot=(90, 0, 0))
        for i in range(n):
            with at(rot=(0, 360*i/n, 0)):
                loft([[(q, -t/2, r*z) for q, t in ((-w*r*k, .02), (0, -.03), (w*r*k, -.02), (0, .03))] for z, k in ((.05, .5), (.35, 1.2), (.7, 1.1), (.97, .5))], m)


@asset('vehicles', 'biplane-red', AIR+' space-dogfighting', 'plane aircraft vintage propeller')
def _():
    r = 'paint#c4302a'
    with at(0, 0, 1.35):
        ship([(.42, .42, -2.2, 0), (.5, .52, -1.7, 0), (.5, .58, -.4, 0), (.42, .5, .6, .02), (.2, .26, 2.2, .1), (.05, .16, 2.9, .12)], r, sq=1.4)
        cyl(.44, .25, (0, -2.25, 0), 'gunmetal', axis='y')
        for i in ring(7, .3, 0, 'y'):
            cyl(.07, .14, (0, -2.33, 0), 'steel', axis='y', seg=10)
        prop(1.05, 2, (0, -2.4, 0))
        for z, y in ((-.42, -.9), (1.05, -1.15)):
            wing((y, y+1.1), (y+.05, y+1.02), 3.6, .16, (0, 0, z), r, dihedral=.12, tt=.13)
        for s in sides():
            for x in (1.1, 2.7):
                for y in (-.7, -.1):
                    rod((s*x, y, -.38), (s*x, y-.2, 1.1), .025, 'walnut', seg=6)
            rod((s*1.1, -.7, -.38), (s*2.7, -.9, 1.1), .008, 'steel', seg=4); rod((s*1.1, -.9, 1.08), (s*2.7, -.7, -.32), .008, 'steel', seg=4)
            rod((s*.35, -.9, .4), (s*.5, -.9, 1.06), .025, 'walnut', seg=6)
            with node('wheel_l' if s > 0 else 'wheel_r', s*.62, -1.2, -1.05):
                lathe([(.2, -.05), (.27, -.05), (.3, 0), (.27, .05), (.2, .05), (.2, -.05)], m='tyre', seg=24, axis='x'); cyl(.21, .05, m=r, axis='x')
            rod((s*.62, -1.2, -1.05), (s*.32, -1.3, -.4), .03, 'gunmetal'); rod((s*.62, -1.2, -1.05), (s*.32, -.7, -.45), .03, 'gunmetal')
        wing((2.1, 2.85), (2.35, 2.9), 1.15, .08, (0, 0, .2), r)
        extr(spline([(2.1, .28), (2.35, .95), (2.75, 1.05), (3.05, .7), (3.05, .1), (2.8, .05)], 4), .06, m='white', plane='yz')
        ball(.3, (0, .35, .5), 'black', s=(.9, 1.2, .3)); hull([(x*.26, y, z) for x in sides() for y, z in ((-.05, .5), (.08, .82), (.12, .5))], 'glass')
        rod((-.62, -1.2, -1.05), (.62, -1.2, -1.05), .025, 'gunmetal')
        for s in sides():
            cyl(.42, .015, (s*2.6, -.62, 1.3), 'white', seg=28)
            cyl(.25, .02, (s*2.6, -.62, 1.305), 'paint#24509a', seg=28)


@asset('vehicles', 'light-aircraft-white', AIR, 'plane propeller small cessna style')
def _():
    w = 'paint#eef0ef'
    with at(0, 0, 1.25):
        ship([(.3, .3, -2.5, -.05), (.5, .48, -2.1, 0), (.62, .62, -1.0, .05), (.62, .75, -.1, .16), (.4, .45, 1.2, .2), (.14, .18, 3.2, .28)], w, sq=1.6)
        hull([(x*a, y, z) for x in sides() for a, y, z in ((.5, -1.15, .52), (.45, -.55, .98), (.45, .5, .95), (.36, 1.0, .55))], 'gloss#2f4a5a')
        wing((-.85, .55), (-.65, .35), 4.9, .2, (0, 0, .98), w, dihedral=.15, tt=.12)
        for s in sides():
            beam((s*.55, -.2, -.3), (s*2.4, -.2, 1.0), .05, .12, w, (0, 1, 0))
            tube([(s*.51, -2.05, .02), (s*.635, -1.0, .05), (s*.635, -.1, .1), (s*.42, 1.2, .2), (s*.17, 3.0, .27)], .03, 'paint#2a5fb0', 6, 3, flat=.4)
            with node('wheel_l' if s > 0 else 'wheel_r', s*1.05, .1, -1.02):
                cyl(.23, .16, m='tyre', axis='x'); cyl(.12, .18, m='steel', axis='x')
            tube([(s*.4, 0, -.45), (s*.85, .05, -.8), (s*1.0, .1, -1.02)], .04, w, 7)
        with node('nose_wheel', 0, -1.95, -1.05):
            cyl(.2, .13, m='tyre', axis='x'); cyl(.1, .15, m='steel', axis='x')
        rod((0, -1.95, -1.0), (0, -1.9, -.3), .04, 'steel')
        prop(.95, 2, (0, -2.55, -.05), 'black')
        wing((2.7, 3.45), (2.9, 3.4), 1.6, .08, (0, 0, .3), w)
        extr([(2.2, .4), (3.0, 1.55), (3.5, 1.55), (3.4, .2), (2.9, .2)], .08, m='paint#2a5fb0', plane='yz')


@asset('vehicles', 'airliner-jumbo', AIR+' tycoon', 'plane passenger jet airport')
def _():
    w = 'paint#f1f3f4'
    with at(0, 0, 3.4):
        ship([(.15, .15, -17, -.5), (1.1, 1.0, -16, -.3), (1.75, 1.75, -14, 0), (1.95, 1.95, -11, 0), (1.95, 1.95, 7, 0), (1.3, 1.35, 13, .55), (.3, .4, 17.5, 1.1)], w, n=24, sm=5)
        wing((-4, 3.5), (4.5, 6.2), 15, .9, (0, 0, -.9), w, dihedral=1.5, x0=1.2, tt=.25)
        wing((13, 16), (16, 17.3), 5.2, .35, (0, 0, .9), w, dihedral=.4)
        extr([(10.8, 1.8), (15.8, 7.2), (17.6, 7.2), (16.8, 1.4)], .32, m='paint#1f6a9a', plane='yz', b=.08)
        for s in sides():
            for x, y in ((5.2, -2.6), (9.6, .2)):
                engine(.85, 3.2, (s*x, y+.4, -2.0+x*.09), 'paint#1f6a9a', 'gunmetal')
                torus(.9, .1, (s*x, y-1.1, -2.0+x*.09), 'steel', axis='y', seg=28, seg2=8)
                cyl(.82, .05, (s*x, y-1.05, -2.0+x*.09), 'black', axis='y')
                box(.2, 2.0, .9, (s*x, y+.7, -1.5+x*.09), w)
            for k in range(44):
                box(.03, .2, .3, (s*1.93, -12.2+k*.52, .3), 'gloss#22303c', b=0)
            tube([(s*1.96, -13, -.35), (s*1.99, -10, -.35), (s*1.99, 6, -.35), (s*1.5, 12, .3)], .1, 'paint#1f6a9a', 6, 3, flat=.4)
            for y in (0, 1.5):
                for q in sides():
                    cyl(.6, .35, (s*2.2+q*.3, y+1.2, -2.8), 'tyre', axis='x')
            rod((s*2.2, 1.9, -2.8), (s*2.0, 1.9, -1.2), .15, 'steel')
        hull([(x*a, y, z) for x in sides() for a, y, z in ((.9, -15.6, .55), (1.25, -14.9, .95), (1.1, -14.6, 1.35), (.7, -15.2, 1.0))], 'gloss#22303c')
        for q in sides():
            cyl(.45, .25, (q*.25, -13, -2.95), 'tyre', axis='x')
        rod((0, -13, -2.9), (0, -13, -1.6), .12, 'steel')


@asset('vehicles', 'hot-air-balloon', AIR+' walking-sim endless-runner', 'aircraft balloon travel')
def _():
    C = ('#d8402f', '#f0b030', '#e8e0cc', '#2f7f9a')
    pr = spline([(.75, 4.0), (1.6, 5.2), (3.2, 7.2), (4.0, 9.6), (3.4, 12.0), (1.8, 13.4), (.0, 13.8)], 4)
    for g in range(24):
        a0, a1 = g*TAU/24, (g+1)*TAU/24
        am = (a0+a1)/2
        sheet(lambda u, v: (lambda r, z: ((r*(1+.025*math.sin(math.pi*u)))*math.cos(a0+(a1-a0)*u), (r*(1+.025*math.sin(math.pi*u)))*math.sin(a0+(a1-a0)*u), z))(*[np.interp(v, np.linspace(0, 1, len(pr)), pr[:, i]) for i in (0, 1)]), 3, 18, 'canvas'+C[g % 4], 0)
    torus(.75, .05, (0, 0, 4.0), 'leather', seg=24, seg2=6)
    for x in sides():
        for y in sides():
            rod((x*.55, y*.55, 1.2), (x*.53, y*.53, 4.0), .012, 'rope', seg=5)
            rod((x*.55, y*.55, 1.2), (x*.3, y*.3, 2.3), .02, 'steel', seg=6)
    for s in sides():
        for a in (0, 90):
            with at(rot=(0, 0, a)):
                box(1.3, .08, 1.15, (0, s*.61, .04), 'straw#a8743a', b=.03)
    box(1.25, 1.25, .1, m='straw#a8743a')
    tube([(-.62, -.62, 1.21), (.62, -.62, 1.21), (.62, .62, 1.21), (-.62, .62, 1.21)], .07, 'leather', 8, 0, True)
    box(.65, .65, .04, (0, 0, 2.3), 'steel')
    for s in sides():
        cyl(.12, .3, (s*.17, 0, 2.34), 'steel'); cyl(.1, .5, (s*.4, .4, .14), 'gunmetal')
    flame(1.0, .2, (0, 0, 2.6))
    for x in sides():
        ball(.13, (x*.72, -.3, .8), 'canvas#b89a6a', s=(.8, 1, 1.4))


@asset('vehicles', 'helicopter-rescue', AIR+' military-fps', 'aircraft chopper')
def _():
    r = 'paint#d8302a'
    with at(0, 0, 1.35):
        ship([(.2, .2, -2.5, -.25), (.75, .65, -2.0, -.1), (.95, .95, -1.1, .05), (.95, 1.0, .5, .1), (.5, .55, 1.6, .4), (.2, .24, 2.6, .55), (.13, .16, 5.2, .75)], r, sq=1.3)
        hull([(x*a, y, z) for x in sides() for a, y, z in ((.62, -2.18, .12), (.6, -1.45, .88), (.82, -1.0, .8), (.88, -1.05, .12), (.5, -2.35, -.1))], 'gloss#22384a')
        for s in sides():
            box(.04, .95, .75, (s*.95, -.15, .1), 'gloss#22384a', b=.02)
            box(.03, 2.2, .14, (s*.97, -.2, -.35), 'white', b=.01)
            tube([(s*.95, -1.9, -1.02), (s*.95, -1.6, -1.2), (s*.95, 1.3, -1.2)], .05, 'gunmetal', 8, 3)
            for y in (-1.0, .7):
                tube([(s*.5, y, -.7), (s*.8, y, -.8), (s*.95, y, -1.2)], .04, 'gunmetal', 7)
        box(.8, 1.7, .4, (0, .1, .95), r, b=.12)
        cyl(.12, .45, (0, 0, 1.3), 'steel')
        with node('main_rotor', 0, 0, 1.75):
            cyl(.2, .12, m='gunmetal')
            for i in ring(4):
                box(4.3, .28, .035, (2.3, 0, .04), 'plastic#2a2d30', (3, 0, 0))
                box(.3, .29, .045, (4.32, 0, .035), 'paint#f0c030', (3, 0, 0))
        extr([(4.6, .8), (5.2, 1.9), (5.6, 1.9), (5.4, .7), (5.5, .1), (5.2, .1)], .1, m=r, plane='yz')
        wing((4.3, 4.7), (4.4, 4.7), .8, .08, (0, 0, .7), 'white')
        with node('tail_rotor', .16, 5.3, 1.45):
            cyl(.07, .1, m='steel', axis='x')
            for i in ring(3, 0, 0, 'x'):
                box(.02, .13, .75, (.05, 0, .02), 'plastic#2a2d30')
        for s in sides():
            box(.02, .5, .14, (s*.975, .75, .33), 'white'); box(.021, .14, .5, (s*.975, .75, .15), 'white')


@asset('vehicles', 'glider-sailplane', AIR, 'plane aircraft soaring')
def _():
    w = 'gloss#f2f3f2'
    with at(0, 0, .75):
        ship([(.05, .05, -3.2, -.05), (.24, .28, -2.6, 0), (.32, .42, -1.6, .03), (.3, .42, -.6, .05), (.13, .17, .8, .1), (.07, .09, 3.6, .15)], w, sm=5)
        wing((-1.0, -.15), (-.75, -.35), 7.4, .14, (0, 0, .28), w, dihedral=.55, tt=.05)
        ball(.4, (0, -1.6, .22), 'gloss#2f4a5a', s=(.68, 2.0, .62), seg=26, rows=14)
        extr([(3.0, .2), (3.4, 1.25), (3.85, 1.25), (3.85, .1)], .05, m='gloss#d8302a', plane='yz')
        wing((3.3, 3.75), (3.45, 3.75), 1.4, .05, (0, 0, 1.25), w)
        cyl(.18, .1, (0, -.7, -.5), 'tyre', axis='x')
        for s in sides():
            rod((s*7.38, -.78, .83), (s*7.38, -.3, .83), .03, 'gloss#d8302a')


@asset('vehicles', 'airship-steampunk', AIR+' open-world-rpg', 'zeppelin dirigible fantasy')
def _():
    with at(0, 0, 7):
        lathe([(0, -9), (1.4, -8), (2.7, -5), (3.1, -1), (2.9, 3), (1.7, 7), (.5, 8.8), (0, 9)], m='canvas#b89a6a', seg=28, rot=(90, 0, 0), sm=4, flute=(14, .012))
        for y, r in ((-6, 2.35), (-3, 3.02), (0, 3.1), (3, 2.86), (6, 2.13)):
            torus(r*1.005, .07, (0, y*-1, 0), 'brass', axis='y', seg=40, seg2=6)
        lathe([(0, 0), (.5, 0), (.25, .5), (0, .9)], (0, -8.85, 0), 'brass', 20, (90, 0, 0))
        for i in range(4):
            with at(0, 6.3, 0, (0, 45+90*i, 0)):
                extr([(-.8, 1.4), (.6, 3.6), (2.4, 3.6), (2.0, .6)], .1, m='canvas#8a3a2a', plane='yz')
    wf, top = hullboat(6.4, 1.9, 1.1, 'mahogany', deck=.55, sheer=.5, z=1.2, wall=.05, gunwale='brass')
    box(1.2, 1.6, 1.1, (0, 1.6, 1.85), 'walnut')
    gable(1.6, 1.2, .5, (0, 1.6, 2.95), 'copper', 'walnut', .12, .05, (0, 0, 90))
    for s in sides():
        for y in (-2, 0, 2.2):
            rod((s*wf((y+3.2)/6.4), y, 2.35), (s*1.5, y*1.3, 4.4), .025, 'rope', seg=5)
        with at(s*1.4, 1.8, 2.0):
            cyl(.28, .8, m='brass', axis='y'); beam((0, 0, 0), (-s*.6, 0, 0), .15, .15, 'blackiron')
            prop(.75, 4, (0, .6, 0), 'copper', 'brass', 'propeller_l' if s > 0 else 'propeller_r', .16)
        for y in (1.2, 2.0):
            cyl(.18, .02, (s*.6, y, 2.45), 'glow#ffcf7a*.7', axis='x', seg=18)
            torus(.18, .025, (s*.61, y, 2.45), 'brass', axis='x', seg=18, seg2=6)
    cartwheel(.35, .05, (0, .5, 2.25))


@asset('vehicles', 'jet-fighter-grey', AIR+' space-dogfighting shoot-em-up', 'plane aircraft military')
def _():
    g = 'paint#8b949c'
    with at(0, 0, 1.6):
        ship([(.03, .03, -7.5, -.1), (.35, .32, -5.8, 0), (.6, .6, -3.8, .1), (.95, .6, -1, .05), (1.05, .55, 3, 0), (.95, .5, 5.6, 0)], g, sq=1.5, sm=5)
        ball(.5, (0, -3.9, .58), 'gloss#c8902a', s=(.85, 2.6, .85), seg=24, rows=14)
        wing((-1.4, 3.6), (2.0, 3.3), 3.6, .28, (0, 0, .02), g, x0=.7, tt=.08)
        wing((3.9, 6.2), (5.4, 6.5), 1.9, .15, (0, 0, 0), g, x0=.8)
        for s in sides():
            extr([(2.6, .3), (4.6, 2.4), (5.6, 2.4), (5.5, .2)], .1, (s*.85, 0, .1), g, 'yz', rot=(0, s*14, 0))
            engine(.45, 2.2, (s*.48, 5.2, 0), 'gunmetal', 'glow#ff8a30*1.2')
            box(.4, 2.4, .7, (s*.95, -1.8, -.42), g, b=.08); box(.34, .04, .56, (s*.95, -3.0, -.35), 'black')
            for x, y in ((2.2, 1.6), (3.2, 2.4)):
                box(.08, .9, .25, (s*x, y, -.25), g)
                lathe([(0, -1.1), (.09, -.8), (.1, .9), (0, .92)], (s*x, y, -.33), 'white', 12, (90, 0, 0))
            cyl(.32, .2, (s*1.0, 1.6, -1.28), 'tyre', axis='x'); rod((s*1.0, 1.6, -1.28), (s*.8, 1.6, -.3), .07, 'steel')
        cyl(.25, .16, (0, -4.4, -1.35), 'tyre', axis='x'); rod((0, -4.4, -1.35), (0, -4.3, -.3), .06, 'steel')


@asset('vehicles', 'hang-glider-orange', AIR+' skate-and-extreme-sports', 'aircraft sport wing')
def _():
    with at(0, 0, 1.9):
        def f(sg):
            return lambda u, v: (sg*u*4.4, -1.4+u*1.9+v*(2.2-1.85*u), .55-.22*u+.22*math.sin(math.pi*v)*(1-u*.6)+.05*u*u)
        for s, c in ((1, 'cloth#e87a24'), (-1, 'cloth#e87a24')):
            sheet(f(s), 14, 6, c, .02)
            tube([f(s)(u, 0) for u in np.linspace(0, 1, 8)], .04, 'steel', 8, 0)
            for k in (.3, .6):
                tube([np.array(f(s)(k, v))+[0, 0, .03] for v in np.linspace(0, 1, 6)], .02, 'cloth#2f3f6a', 5, 0)
            rod((0, -.2, .5), (s*2.4, .1, .42), .025, 'steel')
            rod((0, -.2, .45), (s*.75, -.35, -1.2), .025, 'steel')
            rod((s*.75, -.35, -1.2), f(s)(.55, .25), .006, 'steel', seg=4)
        rod((0, -1.45, .55), (0, 1.0, .5), .03, 'steel')
        rod((-.75, -.35, -1.2), (.75, -.35, -1.2), .025, 'steel')
        for s in sides():
            tube([(0, .05, .45), (s*.18, .1, -.6), (s*.15, .3, -.9)], .01, 'rope', 5)
        sdf([((0, -.3, -.95), (0, .9, -.9), .17, .13, '#2f3f6a')], .02, 24, 'cloth')


@asset('vehicles', 'cargo-plane-propeller', AIR+' battle-royale military-fps', 'transport aircraft military')
def _():
    g = 'paint#7a8468'
    with at(0, 0, 2.7):
        ship([(.3, .3, -10, -.6), (1.4, 1.3, -9, -.2), (2.0, 2.0, -7, 0), (2.0, 2.05, 3, 0), (1.3, 1.2, 8, .9), (.4, .5, 12, 1.7)], g, n=20, sq=1.35)
        wing((-2.2, 1.8), (-1.0, .9), 14, .7, (0, 0, 2.0), g, dihedral=.3, tt=.25)
        extr([(8.2, 1.9), (10.5, 6.6), (12.6, 6.6), (12.2, 1.6)], .3, m=g, plane='yz')
        wing((9.6, 12.2), (10.6, 12.0), 5.0, .3, (0, 0, 2.0), g)
        hull([(x*a, y, z) for x in sides() for a, y, z in ((1.0, -9.15, .7), (1.2, -8.3, 1.55), (1.5, -7.9, 1.2), (1.45, -8.4, .6))], 'gloss#22303c')
        n = 0
        for s in sides():
            for x in (4.6, 8.8):
                loft([[(s*x+r*math.cos(a), y, 2.02+r*math.sin(a)) for a in np.arange(14)*TAU/14] for r, y in ((.36, -4.1), (.58, -3.4), (.52, -1.2), (.1, .6))], g, sm=3)
                n += 1
                prop(1.9, 4, (s*x, -4.25, 2.02), 'black', 'steel', f'propeller_{n}', .08)
            box(.7, 4.5, 1.0, (s*2.0, .2, -2.0), g, b=.3)
            for y in (-1.0, .8):
                cyl(.6, .4, (s*2.1, y+.3, -2.1), 'tyre', axis='x')
            for k in range(7):
                cyl(.2, .05, (s*1.98, -5+k*1.3, .7), 'gloss#22303c', axis='x', seg=16)
        for q in sides():
            cyl(.42, .24, (q*.22, -7.4, -2.28), 'tyre', axis='x')
        rod((0, -7.4, -2.2), (0, -7.4, -1.5), .12, 'steel')


# ---- boats
SEA = 'fishing naval-combat open-world-adventure'


@asset('vehicles', 'rowing-boat', SEA+' survival-crafting', 'boat dinghy oars')
def _():
    wf, top = hullboat(3.2, 1.25, .5, 'wood#8a5a34', deck=.22, sheer=.14)
    for y in (-.55, .25, 1.0):
        w = wf((y+1.6)/3.2)
        box(2*w-.08, .24, .035, (0, y, .4), 'pine')
    for s in sides():
        x = s*wf((-.05+1.6)/3.2)
        torus(.04, .008, (x, -.05, .58), 'iron', axis='x', seg=16, seg2=6)
        with node('oar_l' if s > 0 else 'oar_r', x, -.05, .58, (0, s*13, s*-12)):
            rod((-s*.75, 0, 0), (s*1.15, 0, 0), .022, 'pine')
            box(.5, .15, .018, (s*1.35, 0, 0), 'pine', c=True, b=.006)


@asset('vehicles', 'sailboat-day', SEA, 'boat yacht sail')
def _():
    wf, top = hullboat(6, 2.0, .9, 'gloss#f2f3f2', deck=.72, sheer=.2, inner='gloss#e0e2e0', gunwale='mahogany', dm='pine')
    box(1.1, 1.7, .42, (0, -.7, .66), 'gloss#f2f3f2', b=.12)
    for s in sides():
        box(.02, 1.0, .14, (s*.55, -.7, .85), 'gloss#22303c')
    cyl(.05, 7.4, (0, -.6, .7), 'steel', r2=.03)
    with node('boom', 0, -.6, 1.6):
        rod((0, 0, 0), (0, 2.8, 0), .04, 'steel')
    sheet(lambda u, v: (.22*math.sin(math.pi*u)*(1-v)*1.0, -.53+2.7*u*(1-v)**.9, 1.7+6.1*v), 10, 14, 'canvas#f4f1e8', .008)
    sheet(lambda u, v: (.25*math.sin(math.pi*u)*(1-v), -2.95+2.25*v+(1.95*u)*(1-v), 1.25+.0*u+5.6*v), 8, 12, 'canvas#d8402f', .008)
    rod((0, -2.97, 1.2), (0, -.6, 7.6), .008, 'steel', seg=4); rod((0, 2.95, 1.0), (0, -.6, 8.1), .008, 'steel', seg=4)
    extr([(2.9, .8), (3.15, .8), (3.15, -.4), (2.95, -.4)], .05, m='mahogany', plane='yz')
    extr([(-.4, .02), (.5, .02), (.4, -.8), (-.1, -.8)], .1, m='gunmetal', plane='yz')
    tube([(0, 2.95, .95), (0, 2.5, 1.15), (0, 2.1, 1.2)], .025, 'mahogany', 7)


@asset('vehicles', 'pirate-galleon', SEA+' 3d-action-adventure', 'ship sailing pirates')
def _():
    wf, top = hullboat(20, 5.6, 3.6, 'wood#6b4226', deck=.8, sheer=1.6, bow=.4, stern=.72, inner='wood#7a5230', wall=.14, gunwale='wood#3a2418')
    box(4.2, 4.6, 1.8, (0, 7.6, 3.0), 'wood#7a4a2a'); box(4.5, 4.9, .16, (0, 7.6, 4.8), 'walnut')
    box(3.7, 2.4, 1.3, (0, 8.6, 4.96), 'wood#7a4a2a'); box(4.0, 2.7, .14, (0, 8.6, 6.26), 'walnut')
    for i in range(4):
        window(.6, .8, (-1.2+i*.8, 9.9, 3.5), (0, 0, 180), 'gold', lit='glow#ffcf7a*.7')
        window(.5, .6, (-1.1+i*.73, 9.82, 5.25), (0, 0, 180), 'gold', lit='glow#ffcf7a*.7')
    for s in sides():
        for i in range(7):
            y = -4.6+i*1.5
            x = s*wf((y+10)/20)
            box(.12, .62, .6, (x*.985, y, 1.95), 'black')
            cyl(.15, 1.0, (x*1.0, y, 2.25), 'blackiron', axis='x', seg=14)
        for z in (1.6, 2.9):
            tube([(s*wf(q)*1.0, -10+20*q, z+.7*(2*q-1)**2) for q in np.linspace(.06, .99, 16)], .09, 'paint#c8a04a', 6, 0)
        for y in (6, 7.4, 8.8):
            rod((s*2.15, y, 4.9), (s*2.15, y, 5.6), .05, 'gold')
    for y, h, w in ((-5.4, 12, 6.4), (0, 14.5, 7.6), (5.6, 11, 5.4)):
        cyl(.24, h, (0, y, 2.6), 'walnut', r2=.12)
        lathe([(.2, 0), (.6, .1), (.7, .8), (.62, .8), (.2, .15)], (0, y, 2.6+h*.68), 'walnut', 16)
        for k, (z0, wd, hh) in enumerate(((.62, 1, .36), (.95, .72, .24))):
            z = 2.6+h*z0
            rod((-w/2*wd, y-.3, z), (w/2*wd, y-.3, z), .1, 'walnut')
            sail(w*wd*.94, w*wd, h*hh, (0, y-.36, z-.08), 'canvas#d8cba8' if y else 'canvas#2a2a2e', belly=1.0)
        for s in sides():
            for q in (-.7, 0, .7):
                rod((s*wf((y+10)/20), y+q, 4.0), (0, y, 2.6+h*.68), .03, 'rope', seg=4)
    with at(0, 0, 15.0):
        sheet(lambda u, v: (.12*math.sin(u*7), .1+1.8*u, 1.4+1.0*v), 12, 2, 'cloth#17171a', .02)
    rod((0, 0, 16.9), (0, 0, 17.6), .05, 'walnut')
    rod((0, -9.6, 5.0), (0, -14, 7.0), .2, 'walnut', .1)
    sheet(lambda u, v: (.3*math.sin(math.pi*u)*(1-v), -13.6+7.8*v+3.6*u*(1-v), 6.8+.0*u-1.0*u*(1-v)+6.2*v), 8, 10, 'canvas#d8cba8', .02)
    for s in sides():
        lathe([(0, 0), (.16, .05), (.2, .5), (0, .75)], (s*1.6, 9.9, 6.6), 'glow#ffcf7a', 8)


@asset('vehicles', 'fishing-trawler', SEA+' job-simulator', 'boat harbour ship')
def _():
    wf, top = hullboat(10, 3.4, 1.9, 'paint#2a5a8a', deck=.72, sheer=.75, bow=.4, stern=.85, inner='paint#d8dcd8', wall=.07, gunwale='white', dm='wood#8a6a4a')
    box(2.2, 2.4, 2.1, (0, -1.4, 1.4), 'white', b=.05)
    box(2.5, 2.8, .12, (0, -1.4, 3.5), 'paint#d8402f')
    for i in range(3):
        box(.58, .04, .62, (-.68+i*.68, -2.6, 2.6), 'gloss#22384a')
    for s in sides():
        for y in (-2.0, -1.0):
            box(.04, .7, .62, (s*1.1, y, 2.6), 'gloss#22384a')
        torus(.3, .07, (s*1.14, -.5, 2.1), 'paint#e8602a', axis='x', seg=24, seg2=8)
        for y in np.linspace(-1.2, 3.6, 5):
            torus(.24, .09, (s*(wf((y+5)/10)+.08), y, 1.5), 'tyre', axis='x', seg=18, seg2=8)
    cyl(.09, 4.4, (0, .6, 1.4), 'paint#e0a020')
    for s in sides():
        rod((0, .6, 2.6), (s*.7, 4.4, 5.0), .06, 'paint#e0a020')
        rod((0, .6, 5.7), (s*.7, 4.4, 5.0), .015, 'steel', seg=4)
        rod((s*1.25, 4.6, 1.5), (s*1.25, 4.6, 3.3), .07, 'paint#e0a020')
    rod((-1.3, 4.6, 3.3), (1.3, 4.6, 3.3), .07, 'paint#e0a020')
    sheet(lambda u, v: ((u-.5)*1.9+.1*math.sin(v*9), 4.62+.2*math.sin(u*8+v*4), 3.25-1.7*v), 14, 10, 'rope#3f8a7a', .03)
    cyl(.4, 1.4, (0, 2.0, 1.85), 'gunmetal', axis='x')
    for i in range(3):
        box(.7, .5, .35, (-.8+i*.8, 3.4, 1.42), pick('paint#e8842a', 'paint#3f8ab0'))
    cyl(.14, .8, (.6, -.8, 3.6), 'gunmetal'); rod((-.5, -1.2, 3.6), (-.5, -1.2, 5.2), .03, 'steel'); ball(.08, (-.5, -1.2, 5.25), 'glow#ff5040')


@asset('vehicles', 'speedboat-racing', SEA+' arcade-racer vehicular-combat', 'boat motorboat')
def _():
    r = 'gloss#e8602a'
    loft([[(w, y, z0), (w*1.0, y, z1), (w*.8, y, z1+.06), (-w*.8, y, z1+.06), (-w, y, z1), (-w, y, z0), (0, y, zk)] for w, y, z0, z1, zk in ((.02, -3.1, .78, .84, .74), (.55, -2.3, .5, .92, .28), (.95, -1.0, .36, .92, .05), (1.08, .8, .32, .86, 0), (1.05, 2.4, .32, .8, 0))], r, sm=4, soft=35)
    box(1.35, 2.0, .1, (0, 1.05, .85), 'black', b=.03)
    for x in (-.38, .38):
        box(.5, .5, .14, (x, .5, .92), 'leather#f0ece4', b=.05); box(.5, .14, .5, (x, .78, .95), 'leather#f0ece4', (-10, 0, 0), b=.05)
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.72, -.55, .92), (.6, -.1, 1.35), (.62, -.05, 1.3), (.76, -.4, .9))], 'glass')
    torus(.16, .02, (-.38, .1, 1.16), 'black', axis='y', rot=(-20, 0, 0), seg=22, seg2=6)
    for s in sides():
        with node('engine_l' if s > 0 else 'engine_r', s*.4, 2.5, .8):
            box(.36, .5, .5, (0, .1, .05), 'gloss#1d1f24', b=.08); box(.14, .24, .75, (0, .12, -.7), 'gunmetal')
            cyl(.13, .05, (0, .3, -.6), 'steel', axis='y')
        tube([(s*.6, -2.2, .84), (s*.98, -1.0, .74), (s*1.1, .8, .68), (s*1.07, 2.35, .64)], .05, 'gloss#f4f1ea', 6, 4, flat=.5)
    text('7', .5, (0, -1.35, 1.0), 'gloss#f4f1ea', (-90, 0, 0))


@asset('vehicles', 'canoe-birchbark', SEA+' survival-crafting walking-sim', 'boat paddle river')
def _():
    def f(o):
        def g(u, v):
            y = (2*v-1)
            w = (.42-o)*(1-abs(y)**2.6)**.8+.003
            a = math.pi*u
            top = .36+.26*abs(y)**4
            b = o+.12*abs(y)**6
            return w*math.cos(a), y*2.2*(1-.0*o), top-(top-b)*math.sin(a)**.75
        return g
    sheet(f(0), 12, 30, 'bark#d8c49a', 0); sheet(lambda u, v: f(.02)(1-u, v), 12, 30, 'wood#a8783f', 0)
    for s in (0, 1):
        tube([np.add(f(0)(s, v), (0, 0, .006)) for v in np.linspace(0, 1, 24)], .021, 'walnut', 7, 0)
    for v in (.25, .5, .75):
        rod(f(.03)(0, v), f(.03)(1, v), .018, 'walnut')
    for v in np.linspace(.1, .9, 15):
        tube([f(.024)(u, v) for u in np.linspace(.04, .96, 9)], .009, 'pine', 5, 0)
    with at(.12, .2, .37, (3, 4, 8)):
        rod((0, -.8, 0), (0, .5, 0), .014, 'pine'); ball(.09, (0, .72, 0), 'pine', s=(.85, 2.6, .14), seg=16, rows=8); rod((-.05, -.8, 0), (.05, -.8, 0), .016, 'pine')


@asset('vehicles', 'tugboat-harbour', SEA+' tycoon', 'boat ship tug')
def _():
    wf, top = hullboat(8.5, 3.6, 1.9, 'paint#b8302a', deck=.7, sheer=.6, bow=.38, stern=.8, inner='paint#e0d8c0', wall=.09, gunwale='black', dm='wood#8a6a4a')
    box(2.3, 3.6, 1.3, (0, -.2, 1.35), 'white', b=.06); box(2.6, 3.9, .1, (0, -.2, 2.65), 'paint#2f6a5a')
    box(1.9, 1.9, 1.4, (0, -.8, 2.75), 'white', b=.05); box(2.2, 2.2, .1, (0, -.8, 4.15), 'paint#2f6a5a')
    for f in range(4):
        with at(0, -.8, 0, (0, 0, f*90)):
            for x in (-.45, .45):
                box(.7, .04, .6, (x, -.95, 3.4), 'gloss#22384a')
    for s in sides():
        for y in (-1.3, -.2, .9):
            cyl(.2, .05, (s*1.15, y, 2.1), 'gloss#22384a', axis='x', seg=20); torus(.2, .03, (s*1.16, y, 2.1), 'brass', axis='x', seg=20, seg2=6)
        for q in np.linspace(.12, .95, 8):
            torus(.26, .1, (s*(wf(q)+.09), -4.25+8.5*q, 1.7+.5*(2*q-1)**2), 'tyre', axis='x', seg=18, seg2=8, rot=(0, 0, 0))
    lathe([(0, 0), (.42, 0), (.38, 1.7), (.32, 1.7), (.3, 1.5), (0, 1.5)], (0, 1.0, 2.7), 'paint#e0a020', 24); cyl(.41, .3, (0, 1.0, 3.75), 'black', seg=24)
    torus(.5, .2, (0, -4.1, 2.1), 'tyre', axis='x', seg=22, seg2=10)
    cyl(.2, .6, (0, 2.6, 1.33), 'blackiron'); cyl(.26, .08, (0, 2.6, 1.93), 'blackiron')


@asset('vehicles', 'submarine-yellow', SEA+' survival-crafting 3d-action-adventure', 'underwater vessel')
def _():
    y_ = 'gloss#f0b820'
    with at(0, 0, 1.5):
        ship([(.3, .3, -3.6, 0), (.95, .95, -2.9, 0), (1.2, 1.2, -1.2, 0), (1.2, 1.2, .9, 0), (.7, .7, 2.7, 0), (.2, .2, 3.8, .05)], y_, n=24, sm=5)
        ball(.7, (0, -3.0, .05), 'gloss#5fb0c8', s=(1, 1.1, 1), seg=26, rows=16); torus(.78, .09, (0, -3.12, .05), 'brass', axis='y', seg=36, seg2=8)
        box(.8, 1.7, .9, (0, -.2, .95), y_, b=.25)
        tube([(0, .1, 1.7), (0, .1, 2.6), (0, -.1, 2.7), (0, -.25, 2.7)], .07, 'brass', 10, 3)
        for s in sides():
            for i in range(3):
                cyl(.27, .08, (s*1.17, -1.2+i*.95, .15), 'gloss#22485a', axis='x', seg=22); torus(.28, .05, (s*1.18, -1.2+i*.95, .15), 'brass', axis='x', seg=26, seg2=7)
            wing((2.4, 3.3), (2.7, 3.3), 1.1, .12, (0, 0, 0), 'gloss#d8402f', both=False) if s > 0 else None
            wing((-1.8, -1.0), (-1.6, -1.1), .8, .1, (0, 0, -.5), 'gloss#d8402f', x0=.9) if s > 0 else None
        extr([(2.4, 0), (2.7, -1.1), (3.3, -1.1), (3.3, 0)], .1, (0, 0, 0), 'gloss#d8402f', 'yz')
        extr([(2.4, .1), (2.8, 1.3), (3.4, 1.3), (3.4, 0)], .1, m='gloss#d8402f', plane='yz')
        extr([(2.4, 0), (3.3, 0), (3.3, -.08), (2.4, -.08)], 2.2, m='gloss#d8402f', plane='yz', b=.03)
        with node('propeller', 0, 3.9, .05):
            ball(.14, m='brass')
            for i in ring(4, 0, 0, 'y'):
                ball(.26, (0, .02, .33), 'brass', s=(.62, .12, 1.1), rot=(0, 0, 25), seg=14, rows=9)
        for s in sides():
            rod((s*.7, -2.4, -.9), (s*.7, 1.6, -.95), .08, 'gunmetal'); rod((s*.7, -1.6, -.92), (s*.6, -1.6, -.6), .06, 'gunmetal'); rod((s*.7, .9, -.94), (s*.6, .9, -.6), .06, 'gunmetal')
            cyl(.16, .14, (s*.62, -3.1, .85), 'glow#fff0c0*1.2', axis='y')


@asset('vehicles', 'inflatable-dinghy', SEA+' military-fps battle-royale', 'boat raft zodiac')
def _():
    p = [(-.75, 1.7, .32), (-.78, .3, .32), (-.75, -.9, .36), (-.45, -1.65, .52), (0, -1.9, .6), (.45, -1.65, .52), (.75, -.9, .36), (.78, .3, .32), (.75, 1.7, .32)]
    tube(p, .24, 'rubber#4a5058', 16, 4)
    for s in sides():
        lathe([(.24, 0), (.12, .2), (0, .25)], (s*.75, 1.7, .32), 'rubber#4a5058', 16, (-90, 0, 0))
        tube([(s*1.0, y, .42+(.03 if i % 2 else 0)) for i, y in enumerate(np.linspace(1.5, -.8, 11))], .012, 'rope#d8d0b8', 5, 2)
    box(1.15, 2.9, .06, (0, .15, .18), 'wood#8a6a4a'); box(1.2, .25, .05, (0, .1, .46), 'wood#8a6a4a'); box(1.1, .07, .5, (0, 1.6, .14), 'wood#8a6a4a')
    with node('motor', 0, 1.75, .7):
        box(.26, .4, .34, (0, .05, 0), 'gloss#1d1f24', b=.07); box(.1, .16, .75, (0, .08, -.75), 'gunmetal'); cyl(.13, .05, (0, .2, -.65), 'steel', axis='y'); tube([(0, -.1, .1), (0, -.55, .16)], .02, 'black', 8, 0)


@asset('vehicles', 'viking-longship', SEA+' 4x-strategy grand-strategy', 'ship norse dragon sail')
def _():
    wf, top = hullboat(15, 3.0, 1.3, 'wood#7a4f2c', deck=.4, sheer=1.1, bow=.5, stern=.12, wall=.07, inner='wood#8a5f38', n=24)
    for s in sides():
        for i in range(12):
            y = -4.6+i*.82
            x = s*(wf((y+7.5)/15)+.06)
            with at(x, y, 1.42+.3*(2*(y+7.5)/15-1)**2, (0, s*90, 0)):
                cyl(.36, .05, m='paint'+('#c8402a', '#e0b040', '#3f6a8a', '#e8e0cc')[i % 4], seg=20); ball(.08, (0, 0, .05), 'iron', s=(1, 1, .6), seg=10, rows=6); torus(.36, .025, (0, 0, .025), 'iron', seg=20, seg2=5)
            if i % 2 == 0:
                rod((s*.9, y+.4, 1.5), (s*3.6, y+.4, .05), .035, 'pine', seg=6)
    rod((0, .2, .5), (0, .2, 8.2), .14, 'walnut', .08); rod((-2.9, 0, 7.4), (2.9, 0, 7.4), .08, 'walnut')
    for i in range(6):
        sheet(lambda u, v: ((-2.7+i*.9+.9*u), -1.0*math.sin(math.pi*(i+u)/6)**.7*math.sin(math.pi*(v*.8+.12)), 7.3-4.6*v), 4, 10, 'canvas#c8402a' if i % 2 else 'canvas#efe6d0', .012)
    for s, y in ((-1, -7.4), (1, 7.4)):
        q = [(0, y, 2.2), (0, y+s*.6, 3.0), (0, y+s*.5, 3.9), (0, y+s*.9 if s < 0 else y-.1, 4.4 if s < 0 else 4.3)]
        tube(q, [.13, .16, .13, .14] if s < 0 else [.12, .12, .09, .02], 'walnut', 10)
    sdf([((0, -8.2, 4.4), (0, -8.9, 4.25), .22, .13, '#5a3a25')], .03, 22, 'wood')
    for s in sides():
        ball(.05, (s*.17, -8.35, 4.5), 'gold'); tube([(s*.1, -8.1, 4.55), (s*.2, -7.8, 4.8), (s*.15, -7.6, 4.75)], [.06, .04, .005], 'walnut', 7)
        for y in (-1.5, 1.8):
            rod((s*1.4, y, 1.45), (0, .2, 7.7), .02, 'rope', seg=4)


# ---- hand tools
TL = 'survival-crafting job-simulator farming-sim 2d-sandbox'


@asset('tools', 'claw-hammer', TL, 'tool carpenter')
def _():
    tube([(0, 0, 0), (0, 0, .12), (0, 0, .3)], [.017, .014, .012], 'oak', 12, flat=1.3); grip(.018, .11, (0, 0, .01), 'rubber#c8402a')
    box(.026, .04, .03, (0, 0, .285), 'steel'); cyl(.0125, .04, (0, -.035, .3), 'steel', axis='y'); cyl(.016, .018, (0, -.062, .3), 'steel', axis='y')
    for s in sides():
        tube([(s*.004, .018, .3), (s*.007, .055, .3), (s*.011, .095, .28)], [.011, .008, .003], 'steel', 8, flat=.7)


@asset('tools', 'pickaxe-miner', TL, 'tool mining stone')
def _():
    haft(.85, .017, 'oak', None, None)
    p = [(-.3, -.075), (-.18, -.02), (0, .025), (.18, -.02), (.3, -.075), (.18, -.055), (0, -.02), (-.18, -.055)]
    extr(spline(p, 2, True), .034, (0, 0, .82), 'iron', b=.008); box(.05, .05, .075, (0, 0, .785), 'darksteel')


@asset('tools', 'shovel-garden', TL, 'tool digging spade')
def _():
    tube([(0, 0, .28), (0, 0, 1.0)], .016, 'oak', 10, 0); tube([(-.055, 0, 1.12), (-.05, 0, 1.03), (0, 0, .99), (.05, 0, 1.03), (.055, 0, 1.12)], .012, 'oak', 8); rod((-.06, 0, 1.12), (.06, 0, 1.12), .016, 'oak')
    sheet(lambda u, v: ((u-.5)*.21*min(1, (v*4+.05)**.6), -.02*math.sin(math.pi*u)+.012, .3*v), 10, 10, 'steel', .005); cyl(.02, .16, (0, .0, .24), 'steel', r2=.018)


@asset('tools', 'hand-saw', TL, 'tool carpenter wood')
def _():
    n = 40
    e = [(-.02, .03)]+[(-.02+.52*(i+.5*(j))/n, .03-.0055*(j)-.0) for i in range(n) for j in (0, 1)]+[(.5, .03), (.5, .075), (0, .13)]
    extr(e[::-1] if area2(np.array(e)) < 0 else e, .0016, m='steel', b=0)
    o = spline([(-.13, .02), (-.02, .02), (.02, .05), (.03, .1), (.0, .14), (-.06, .15), (-.13, .15), (-.15, .09)], 4, True)
    extr(o, .024, m='mahogany', holes=[spline([(-.11, .055), (-.055, .05), (-.04, .085), (-.055, .12), (-.11, .12), (-.12, .09)], 4, True)], b=.005)
    for x, z in ((-.015, .05), (.005, .09), (-.015, .125)):
        cyl(.005, .027, (x, 0, z), 'brass', axis='y', seg=12)


@asset('tools', 'wrench-adjustable', TL+' factory-automation', 'tool spanner mechanic')
def _():
    extr(spline([(-.013, 0), (.013, 0), (.011, .1), (.015, .2), (-.015, .2), (-.011, .1)], 3, True), .009, m='chrome', b=.003, holes=[circ(.006, 12, 0, .015)])
    extr([(-.016, .19), (.016, .19), (.035, .215), (.034, .235), (.01, .235), (.006, .235), (-.004, .24), (-.008, .275), (-.032, .28), (-.034, .23)], .014, m='chrome', b=.003)
    with node('jaw', 0, 0, .24):
        extr([(.012, -.012), (.032, -.012), (.03, .034), (.012, .03)], .012, m='chrome', b=.002)
    with node('screw', .012, 0, .218):
        cyl(.007, .02, m='steel', axis='x', seg=14)
        for i in range(5):
            torus(.007, .001, (-.008+i*.004, 0, 0), 'darksteel', axis='x', seg=14, seg2=4)


@asset('tools', 'power-drill-cordless', TL, 'tool electric builder')
def _():
    c = 'plastic#e0a81e'
    with at(0, 0, .22):
        lathe([(0, -.1), (.028, -.1), (.034, -.08), (.034, .06), (.026, .08), (0, .08)], m=c, seg=22, rot=(90, 0, 0)); box(.072, .1, .02, (0, .02, -.01), 'black', b=.006)
        lathe([(0, 0), (.022, 0), (.022, .02), (.018, .045), (.009, .055), (0, .055)], (0, -.08, 0), 'black', 20, (90, 0, 0)); cyl(.004, .07, (0, -.165, 0), 'steel', axis='y', seg=10)
        tube([(.0035*math.cos(t*5), -.14-.055*t/3, .0035*math.sin(t*5)) for t in np.linspace(0, 3, 24)], .0015, 'darksteel', 4, 0)
    extr(spline([(.0, .19), (.055, .2), (.075, .06), (.03, .05), (.022, .13)], 3, True), .036, m=c, plane='yz', b=.01); extr([(.018, .13), (.03, .13), (.024, .18), (.008, .18)], .02, m='black', plane='yz')
    box(.075, .13, .045, (0, .03, .005), 'black', b=.01); box(.08, .1, .02, (0, .035, .045), c, b=.006)
    for i in range(3):
        box(.008, .003, .005, (-.012+i*.012, -.036, .025), 'glow#4cff7a', b=0)


@asset('tools', 'toolbox-red-open', TL, 'tool chest mechanic')
def _():
    r = 'paint#c4302a'
    for s in sides():
        box(.46, .008, .16, (0, s*.1, 0), r, b=.002); box(.008, .2, .16, (s*.226, 0, 0), r, b=.002)
    box(.45, .2, .008, m=r)
    with node('lid', 0, .104, .16, (-65, 0, 0)):
        extr([(-.208, 0), (0, 0), (0, .02), (-.05, .06), (-.158, .06), (-.208, .02)], .46, m=r, plane='yz', b=.004); box(.03, .012, .04, (0, -.212, -.01), 'chrome')
    box(.43, .16, .006, (0, 0, .1), 'black')
    with at(-.08, -.02, .118, (0, 0, 8)):
        rod((-.12, 0, 0), (.0, 0, 0), .011, 'gloss#e0a81e'); rod((0, 0, 0), (.13, 0, 0), .004, 'steel')
    with at(.02, .045, .112, (0, 0, -6)):
        extr([(-.15, -.008), (.1, -.008), (.12, -.02), (.145, -.012), (.125, 0), (.145, .012), (.12, .02), (.1, .008), (-.15, .008)], .008, m='chrome', plane='xy', b=.002)
    with at(.1, -.05, .115, (0, 0, 14)):
        for s in sides():
            tube([(-.09, s*.018, 0), (-.02, s*.013, 0), (.0, 0, 0)], .007, 'gloss#2f6fb0', 8)
        for s in sides():
            box(.05, .009, .01, (.025, s*.005, -.005), 'steel')


@asset('tools', 'watering-can-green', TL, 'garden plants')
def _():
    c = 'gloss#3f8a5a'
    lathe([(0, 0), (.11, 0), (.115, .01), (.105, .2), (.1, .2), (.105, .015), (0, .012)], m=c, seg=30); cyl(.103, .004, (0, 0, .15), 'liquid#7ab8d0', seg=28)
    for z in (.02, .19):
        torus(.112-.04*z, .005, (0, 0, z), c, seg=30, seg2=6)
    tube([(0, -.1, .05), (0, -.2, .12), (0, -.31, .27)], [.024, .018, .014], c, 12, 3); lathe([(.014, 0), (.045, .04), (.047, .05), (0, .058)], (0, -.3, .255), 'brass', 22, (50, 0, 0))
    tube([(0, -.09, .2), (0, -.04, .3), (0, .1, .29), (0, .17, .17), (0, .1, .06)], .009, c, 9, flat=1.4); rod((0, -.1, .17), (0, -.24, .185), .005, c)


@asset('tools', 'fishing-rod-reel', TL+' fishing', 'angling')
def _():
    with at(0, 0, .1, (-62, 0, 0)):
        tube([(0, 0, -.1), (0, 0, .24)], .012, 'wood#c79a63', 12, 0); tube([(0, 0, .24), (0, 0, 1.0), (0, -.03, 1.9)], [.007, .005, .0015], 'gloss#2a3a5a', 8, 4); cyl(.014, .04, (0, 0, .13), 'chrome')
        for z, r in ((.4, .014), (.75, .011), (1.1, .008), (1.5, .006), (1.88, .004)):
            torus(r, .0015, (0, -.007-r-.02*(z/1.9)**2, z), 'chrome', seg=14, seg2=5)
        with at(0, -.05, .15):
            cyl(.028, .04, m='chrome', seg=22); cyl(.024, .02, (0, 0, .04), 'white', seg=22); cyl(.028, .006, (0, 0, .06), 'gloss#c8302a', seg=22); rod((0, .02, .0), (0, .045, 0), .006, 'black')
            tube([(.02, 0, .01), (.05, 0, .01), (.05, 0, -.035)], .003, 'chrome', 6, 0); ball(.009, (.06, 0, -.035), 'black')
        tube([(0, -.05, .2), (0, -.03, .75), (0, -.055, 1.88)], .0006, 'white', 4, 3)
    rod((0, 1.66, 1.02), (0, 1.67, .55), .0008, 'white', seg=4); ball(.016, (0, 1.67, .54), 'gloss#d8302a', seg=14, rows=10, lo=0); ball(.016, (0, 1.67, .54), 'gloss#f4f1ea', seg=14, rows=10, hi=0); rod((0, 1.67, .525), (0, 1.67, .4), .0006, 'white', seg=4)
    tube([(0, 1.67, .4), (0, 1.67, .37), (0, 1.678, .36), (0, 1.685, .372)], .0014, 'steel', 5)


@asset('tools', 'axe-woodcutter-stump', TL, 'tool chopping lumber')
def _():
    lathe([(0, 0), (.32, 0), (.28, .06), (.25, .2), (.255, .38), (0, .385)], m='bark', seg=20, flute=(9, .03)); cyl(.245, .012, (0, 0, .378), 'pine', seg=26)
    for r in (.05, .1, .15, .2):
        torus(r, .0025, (0, 0, .39), 'walnut', seg=26, seg2=4)
    with at(.02, 0, .4, (0, -58, 0)):
        tube([(-.0, 0, .03), (0, 0, .35), (.02, 0, .7)], [.015, .014, .019], 'oak', 10, flat=1.4)
    with at(.02, 0, .39, (0, 32, 0)):
        extr(spline([(-.035, .1), (.035, .1), (.04, .02), (.065, -.06), (-.065, -.06), (-.04, .02)], 3, True), .03, m='steel', b=.012)
    for i in range(3):
        with at(-.42+i*.05, -.25+i*.22, .055, (0, 0, i*35)):
            extr(np.vstack([[(0, 0)], arc(.13, 20, 110, 8)]), .4, (0, 0, -.05), 'pine', 'yz')
