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
    save(1.6)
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



# ---- aircraft
AIR = 'flight open-world-adventure driving-and-truck-sim'


@asset('vehicles', 'biplane-red', AIR+' space-dogfighting', 'plane aircraft vintage propeller')
def _():
    r, w, wd = 'paint#b8302a', 'paint#ece6d6', 'walnut'
    save(1.3)
    with at(0, 0, 1.35):
        b = Body([(.44, .45, -2.02, 0), (.49, .52, -1.6, 0), (.49, .58, -.5, .01), (.43, .50, .6, .03), (.24, .32, 1.9, .09), (.05, .17, 2.9, .13)], r, sq=1.35)
        # aluminium cowl, nine-cylinder radial, exhaust collector
        lathe([(.36, -.02), (.47, -.02), (.505, .06), (.50, .28), (.45, .36), (.40, .36), (.43, .26), (.42, .06), (.36, -.02)], (0, -1.98, 0), 'steel', 52, (90, 0, 0), sm=2)
        cyl(.40, .04, (0, -2.02, 0), 'black', axis='y', seg=36)
        for i in ring(9, .245, 10, 'y'):
            for k in range(5):
                lathe([(0, 0), (.066-.003*k, 0), (.066-.003*k, .010), (0, .010)], (-.10+.030*k, -2.16, 0), 'gunmetal', 14, axis='z', rot=(0, 90, 0))
            cyl(.045, .216, (0, -2.16, 0), 'steel', axis='x', seg=10)
            box(.05, .084, .084, (.122, -2.16, 0), 'steel', c=True, b=.012)
            rod((-.13, -2.235, .02), (.09, -2.215, .02), .008, 'chrome', seg=7)
        lathe([(0, 0), (.15, 0), (.13, .10), (.06, .16), (0, .16)], (0, -2.08, 0), 'gunmetal', 32, (90, 0, 0))
        airscrew(1.12, 2, (0, -2.40, 0), 'wood#6a3c22', 'chrome', w=.075, spin=.12, tip='brass')
        for s in sides():
            tube([(s*.36, -1.72, -.40), (s*.44, -1.45, -.48), (s*.42, -.80, -.52), (s*.45, -.55, -.54)], .040, 'rust', 14, 4)
        for y in (-1.62, -1.28):
            b.seam(y, .006)
        for s in sides():
            for i in range(5):
                b_ = b.frame(-1.45, (90-s*90)+s*(-14+i*12), .0)
                with within(b_):
                    box(.14, .028, .014, m='black', c=True, b=.003)
        # fabric over ribs on the rear body
        for a in (18, 46, 134, 162, -20, 200):
            b.line(.65, 2.8, a, .0075, r)
        # wings: fabric ribs, ailerons, roundels
        W = {}
        for z, y0, dih, tag in ((-.42, -.82, .14, 'low'), (1.05, -1.12, .10, 'up')):
            for s in sides():
                g = Wing((y0, y0+1.12), (y0+.02, y0+1.06), 3.55, r, (0, 0, z), s, dih, x0=.30 if tag == 'low' else 0, t=.095, t2=.085, round_=.16)
                W[tag, s] = g
                for u in np.linspace(.07, .90, 10):
                    g.rib(u, .0065, r, .04, .97, 6)
                g.flap(.55, .88, .76, .0075)
                if tag == 'up':
                    g.disc(.74, .42, ((.36, w), (.27, 'paint#24509a'), (.13, 'paint#d8a82a')), .006)
                else:
                    g.disc(.74, .42, ((.36, w), (.27, 'paint#24509a'), (.13, 'paint#d8a82a')), .006, (True,))
        box(.62, .95, .09, (0, -.62, 1.03), r, b=.03)
        P = lambda tag, s, u, v, low: W[tag, s].top(u, v, 0, low)
        for s in sides():
            for ul, uu in ((.33, .37), (.80, .81)):
                for v in (.20, .72):
                    a, c = P('low', s, ul, v, False), P('up', s, uu, v, True)
                    tube([a, (a+c)/2, c], [.022, .030, .022], wd, 10, 2, flat=2.0)
                    for q in (a, c):
                        box(.07, .09, .025, tuple(q), 'steel', c=True, b=.006)
            for v in (.20, .72):
                for d in (-.02, .02):
                    rod(P('low', s, .33, v, False)+[0, d, 0], P('up', s, .81, v, True)+[0, d, 0], .0045, 'steel', seg=5)
                    rod(P('low', s, .80, v, False)+[0, d, 0], P('up', s, .37, v, True)+[0, d, 0], .0045, 'steel', seg=5)
            for y, y2 in ((-.95, -.98), (-.30, -.40)):
                tube([b.at(y, 90-s*42), (s*.36, (y+y2)/2, .80), (s*.30, y2, 1.01)], [.020, .027, .020], wd, 10, 2, flat=1.8)
            # undercarriage with bungee-sprung axle
            hub = np.array([s*.66, -1.18, -1.05])
            tyre(.30, .11, tuple(hub), r, name='wheel_l' if s > 0 else 'wheel_r', holes=0, rim=.74)
            for y in (-1.38, -.70):
                tube([b.at(y, -90+s*38), hub+[-s*.10, .0, .03]], .028, 'gunmetal', 10, 0, flat=1.7)
            for k in range(5):
                torus(.036, .010, tuple(hub+[-s*(.085+.0*k), 0, -.02+.016*k]), 'black', seg=12, seg2=6)
            rod(b.at(-1.38, -90+s*38), (-s*.55, -1.18, -1.02), .005, 'steel', seg=5)
        rod((-.72, -1.18, -1.05), (.72, -1.18, -1.05), .024, 'steel')
        # tail
        for s in sides():
            h = Wing((2.12, 2.92), (2.34, 2.86), 1.18, r, (0, 0, .20), s, 0, t=.07, round_=.5)
            h.flap(.06, .93, .58, .005)
            for u in (.25, .45, .65):
                h.rib(u, .005, r, .05, .95, 6)
            rod((s*.62, 2.62, .21), (0, 2.62, .74), .0045, 'steel', seg=5)
        v = Wing((2.12, 3.02), (2.62, 3.08), .92, w, (0, 0, .20), 0, t=.07, round_=.7)
        v.flap(.05, .92, .52, .005)
        tube([(0, 2.7, -.02), (0, 2.92, -.22), (0, 3.08, -.30)], [.030, .024, .020], wd, 10)
        box(.05, .09, .03, (0, 3.08, -.33), 'iron', b=.006)
        # cockpit: padded rim, seat, windscreen, dials and stick
        q = [(.27*math.cos(t), .26+.42*math.sin(t), .565-.045*math.sin(t)) for t in np.arange(30)*TAU/30]
        sculpt([ell((0, .26, .52), (.25, .40, .07))], .01, .03, 'black', tol=.003)
        tube(q, .030, 'black', 12, 0, True)
        box(.34, .09, .30, (0, .56, .46), 'black', (-12, 0, 0), b=.03)
        sculpt([cone((0, .74, .50), (0, 1.55, .36), .17, .06, '#b8302a')], .02, .035, 'paint', tol=.002)
        for x0, x1 in ((-.24, -.08), (-.08, .08), (.08, .24)):
            def pane(u, k, x0=x0, x1=x1):
                x = x0+(x1-x0)*u
                return x*(1-.12*k), -.20+.9*x*x+.10*k, .55+.25*k
            sheet(pane, 2, 2, 'glass', 0)
            tube([pane(0, 0), pane(0, 1), pane(1, 1), pane(1, 0)], .009, 'steel', 6, 0)
        for x in (-.10, 0, .10):
            cyl(.038, .02, (x, -.075, .545), 'steel', axis='y', seg=18)
            cyl(.031, .022, (x, -.074, .545), 'gloss#101214', axis='y', seg=18)
        # name and number
        for s in sides():
            b.sign(s, 1.25, '27', .24, w, 0, .012, .012)


@asset('vehicles', 'light-aircraft-white', AIR, 'plane propeller small cessna style')
def _():
    w, bl, gl = 'paint#eef0ef', 'paint#2a5fb0', 'gloss#2f4a5a'
    with at(0, 0, 1.25):
        b = Body([(.12, .13, -2.60, -.04), (.40, .36, -2.42, -.04), (.50, .48, -2.05, 0), (.58, .60, -1.2, .05), (.62, .68, -.4, .12), (.56, .62, .5, .17), (.33, .38, 1.5, .21), (.14, .18, 3.2, .28), (.04, .10, 3.45, .29)], w, sq=1.5)
        # cabin: raised glasshouse with pillars
        K = [(.50, -1.42, .36), (.50, -.62, .985), (.50, .55, .975), (.40, 1.18, .60)]
        hull([(x*a*.985, y, z) for x in sides() for a, y, z in K]+[(x*.58, y, .35) for x in sides() for y in (-1.05, .8)], gl)
        for s in sides():
            for a, c in (((.505, -1.43, .35), (.51, -.63, .985)), ((.585, -.28, .36), (.505, -.28, .985)), ((.585, .40, .36), (.505, .40, .985)), ((.51, .56, .98), (.41, 1.19, .60))):
                beam((s*a[0], a[1], a[2]), (s*c[0], c[1], c[2]), .05, .07, w, (0, 1, 0))
            beam((s*.505, -.66, .97), (s*.505, .58, .965), .07, .06, w)
            for y in (-.28, .40):
                tube([b.at(y, 90-s*90+s*a) for a in np.linspace(-46, 32, 9)], .0045, 'black', 4, 0)
            tube([b.at(y, 90-s*(90+46)) for y in np.linspace(-.28, .40, 6)], .0045, 'black', 4, 0)
            with within(b.frame(.27, 90-s*90, .0)):
                box(.12, .035, .025, m='chrome', c=True, b=.006)
        beam((0, -1.42, .40), (0, -.63, .99), .035, .05, w)
        box(1.02, 1.25, .05, (0, -.04, .955), w, b=.02)
        # cheat lines
        for a, c, k in ((4, bl, .055), (-5, 'paint#d8a82a', .020)):
            for s in sides():
                b.patch(-2.35, 3.0, 90-s*(90-a)-k*70, 90-s*(90-a)+k*70, c, .010, 40, 2)
        # cowling: seam, intakes, exhaust, landing light, steps
        b.seam(-1.32, .005)
        b.line(-2.4, -1.32, 8, .004)
        b.line(-2.4, -1.32, 172, .004)
        for s in sides():
            with at(s*.215, -2.475, .0, (0, 0, s*18)):
                sculpt([slab((0, 0, 0), (.130, .05, .072), .045)], .01, .016, 'black', tol=.001)
                q = rrect(.27, .155, .07, 6)
                tube([(x, -.045, z) for x, z in q], .012, w, 8, 0, True)
        ball(.055, (0, -2.52, -.22), 'glow#fff4d8*1.1', s=(1.3, .5, 1))
        tube([(.18, -1.9, -.40), (.18, -1.8, -.56), (.18, -1.62, -.60)], .032, 'rust', 14)
        airscrew(.96, 2, (0, -2.66, -.04), 'plastic#1d1f22', 'chrome', w=.06, spin=.17, tip='paint#e8c83a')
        # high wing with flaps, ailerons, struts, lights
        for s in sides():
            g = Wing((-.82, .72), (-.62, .46), 4.95, w, (0, 0, .985), s, .16, x0=0, t=.13, t2=.11, round_=.06)
            g.flap(.08, .46, .72, .005)
            g.flap(.49, .94, .76, .005)
            for u in (.26, .48, .72):
                g.rib(u, .003, 'plastic#9a9fa4', .03, .72, 7)
            g.spar(.30, .003, 'plastic#9a9fa4')
            g.patch(.965, .995, .03, .97, bl, .004, 3, 14, (False, True))
            ball(.045, tuple(g.p(.985, .30)), 'glow'+('#4cff7a' if s > 0 else '#ff4030'), s=(1, 1.7, .8))
            a, c = b.at(-.10, 90-s*142), g.top(.47, .34, 0, True)
            tube([a, (a+c)/2, c], [.055, .062, .050], w, 16, 3, flat=.38)
            with at(*c):
                sculpt([ell((0, 0, -.01), (.05, .13, .05), '#eef0ef')], .01, .02, 'paint', tol=.002)
            for u in (.15, .40, .55, .88):
                box(.022, .16, .05, tuple(g.top(u, .76, .0, True)), w, c=True, b=.008)
            # main gear leg, brake and fairing
            hub = np.array([s*1.12, .16, -1.02])
            tube([b.at(.12, 90-s*150), (s*.85, .14, -.78), hub-[s*.10, 0, 0]], [.060, .045, .034], w, 14, 5, flat=.45)
            tyre(.225, .15, tuple(hub), 'steel', name='wheel_l' if s > 0 else 'wheel_r')
            cyl(.085, .025, tuple(hub-[s*.085, 0, 0]), 'darksteel', axis='x')
        # nose leg with scissor link
        tyre(.20, .13, (0, -2.02, -1.045), 'steel', name='nose_wheel')
        rod((0, -1.98, -.35), (0, -2.0, -.72), .042, w)
        rod((0, -2.0, -.72), (0, -2.02, -.86), .026, 'chrome')
        for s in sides():
            beam((s*.095, -2.02, -1.04), (s*.095, -2.02, -.86), .02, .05, 'steel', (0, 1, 0))
        box(.22, .06, .035, (0, -2.02, -.87), 'steel', b=.008)
        tube([(0, -1.95, -.70), (0, -1.87, -.79), (0, -1.96, -.88)], .012, 'steel', 8, 0)
        # tail
        for s in sides():
            h = Wing((2.72, 3.48), (2.92, 3.44), 1.62, w, (0, 0, .30), s, .02, t=.09, round_=.10)
            h.flap(.06, .93, .62, .0045)
            h.patch(.955, .99, .04, .96, bl, .004, 3, 10, (False, True))
        v = Wing((2.45, 3.40), (3.16, 3.66), 1.28, bl, (0, 0, .36), 0, t=.09, round_=.06)
        v.flap(.03, .90, .66, .0045)
        hull([(x*.02, y, z) for x in sides() for y, z in ((1.55, .56), (2.62, .44), (2.72, .82))], bl)
        ball(.035, tuple(v.p(1.0, .6)+[0, 0, .02]), 'glow#ff4030', seg=14)
        for s in sides():
            b.sign(s, 1.75, 'L4 EX', .22, bl, 0, .008, .006)
        rod((0, .2, 1.05), (.0, .42, 1.42), .006, 'steel', .003, 7)
        tube([(0, 1.0, .80), (0, 1.05, .92), (0, 1.35, .92)], .010, w, 8)


@asset('vehicles', 'airliner-jumbo', AIR+' tycoon', 'plane passenger jet airport')
def _():
    w, c, gl, gy = 'paint#f1f3f4', 'paint#1f6a9a', 'gloss#22303c', 'paint#b9bfc4'
    save(1.4)
    with at(0, 0, 3.4):
        b = Body([(.10, .10, -17.1, -.62), (.72, .62, -16.6, -.52), (1.25, 1.12, -15.8, -.32), (1.72, 1.68, -14.3, -.06), (1.95, 1.95, -12, 0), (1.95, 1.95, -4, 0), (1.95, 1.95, 7, 0), (1.62, 1.66, 11.2, .30), (.95, 1.05, 14.8, .78), (.28, .38, 17.6, 1.16)], w, n=44, sm=7)
        # windows, doors, belly and cheat line
        for s in sides():
            a0 = 90-s*90
            b.patch(-14.6, 13.2, a0-s*13.5, a0-s*9.0, c, .018, 44, 2)
            b.patch(-14.6, 12.6, a0-s*16.2, a0-s*15.0, 'paint#d8a82a', .018, 44, 1)
            for y in np.arange(-12.5, 10.7, .48):
                if min(abs(y-d) for d in (-13.2, -5.3, 2.6, 10.4)) < .62:
                    continue
                with within(b.frame(y, a0+s*9.5, 0)):
                    extr(rrect(.20, .30, .09, 2), .012, m=gl, plane='xy', b=0)
            for y in (-13.2, -5.3, 2.6, 10.4):
                q = [b.at(y+x, a0+s*(5+t*30), .004) for x, t in ((-.42, -1), (.42, -1), (.46, -.9), (.46, .9), (.42, 1), (-.42, 1), (-.46, .9), (-.46, -.9))]
                tube(q, .018, 'plastic#7d848b', 4, 0, True)
                with within(b.frame(y, a0+s*15, 0)):
                    extr(rrect(.16, .22, .06, 3), .016, m=gl, plane='xy', b=0)
        for y in (-14.6, -9.4, -1.2, 6.2, 12.2):
            b.seam(y, .009, 'plastic#8d949b')
        sculpt([ell((0, 1.0, -1.72), (1.72, 5.4, .62), '#dfe3e6')], .1, .20, 'paint', tol=.01)
        # cockpit glazing
        for s in sides():
            for i, (a0, a1, y0, y1) in enumerate(((60, 88, -15.85, -15.22), (33, 57, -15.72, -15.02), (14, 31, -15.45, -14.72))):
                A = [90-s*(90-a) for a in (a0, a1)]
                b.patch(y0, y1, A[0], A[1], gl, .012, 5, 5)
        lathe([(0, 0), (.03, 0), (.02, .5), (0, .55)], (0, -17.05, -.62), 'steel', 10, (90, 0, 0))
        n = 0
        for s in sides():
            g = Wing((-4.4, 4.0), (5.3, 7.0), 15.4, gy, (0, 0, -1.12), s, 1.75, x0=.9, t=.125, t2=.10, round_=.03, ns=9, bend=lambda u: u)
            g.flap(.12, .40, .74, .014)
            g.flap(.44, .70, .74, .014)
            g.flap(.76, .95, .76, .014)
            for u0, u1 in ((.14, .30), (.36, .60), (.66, .94)):
                g.patch(u0, u1, .005, .075, 'steel', .008, 8, 3)
            for u in (.2, .38, .56, .74):
                g.rib(u, .008, 'plastic#8d949b', .10, .72, 5, (False,))
                q = g.top(u, .72, .0, True)
                sculpt([ell(q+[0, .55, -.06], (.13, 1.1, .17), '#b9bfc4')], .02, .10, 'paint', tol=.008)
            # winglet
            t0, t1 = g.p(.985, .06), g.p(.985, .96)
            loft([[t0, (t0+t1)/2+[0, 0, .05], t1, (t0+t1)/2-[0, 0, .05]], [t0+[s*.30, .50, .55], (t0+t1)/2+[s*.32, .42, .55], t1+[s*.30, .36, .55], (t0+t1)/2+[s*.27, .42, .55]], [t0+[s*.45, 1.30, 1.75], t1+[s*.45, .28, 1.75]-(t1-t0)*.25, t1+[s*.45, .62, 1.75], t1+[s*.43, .28, 1.75]-(t1-t0)*.25]], c, sm=4, soft=30)
            ball(.09, tuple(g.p(.98, .2)), 'glow'+('#4cff7a' if s > 0 else '#ff4030'), seg=12)
            # engines: lipped nacelle, fan, spinner, core and pylon
            for u, r_ in ((.32, .92), (.62, .88)):
                q = g.p(u, .0)
                x, y, z = q[0], q[1]+.35, q[2]-1.28*r_
                n += 1
                with at(x, y, z):
                    lathe([(r_*.82, 1.45), (r_*.80, 1.80), (r_*.90, 1.93), (r_*1.02, 1.80)], m='chrome', seg=32, rot=(90, 0, 0), sm=2)
                    lathe([(r_*1.02, 1.80), (r_*1.12, 1.1), (r_*1.12, .2), (r_*.94, -1.0), (r_*.90, -1.0), (r_*.98, .1), (r_*.80, 1.45), (r_*.82, 1.80)][::-1], m=c, seg=36, rot=(90, 0, 0), sm=2)
                    torus(r_*1.122, .010, (0, -.55, 0), 'plastic#164a6c', axis='y', seg=36, seg2=4)
                    cyl(r_*.80, .04, (0, -1.30, 0), 'black', axis='y', seg=32)
                    with node(f'fan_{n}', 0, -1.42, 0):
                        for i in ring(18, 0, 0, 'y'):
                            loft([[(a*wd*math.cos(t)-b_*.012*math.sin(t), a*wd*math.sin(t)+b_*.012*math.cos(t), r_*z_) for a, b_ in ((-1, 0), (0, -1), (1, 0), (0, 1))] for z_, wd, t in ((.2, .06, .5), (.5, .085, .8), (.79, .10, 1.05))], 'darksteel', soft=30)
                        lathe([(0, 0), (r_*.24, 0), (r_*.20, .16), (r_*.10, .34), (0, .42)], (0, .06, 0), 'gunmetal', 26, (90, 0, 0), sm=2)
                        tube([(.0+r_*.14*math.cos(t*2)*(1-t/4), -.10-.07*t, r_*.14*math.sin(t*2)*(1-t/4)) for t in np.linspace(0, 2.6, 14)], .014, 'white', 5, 0)
                    lathe([(r_*.60, 1.0), (r_*.62, -.9), (r_*.48, -1.5), (r_*.44, -1.5), (r_*.40, -1.0), (0, -1.0)][::-1], m='gunmetal', seg=32, rot=(90, 0, 0))
                    lathe([(0, -2.05), (r_*.12, -1.75), (r_*.28, -1.2), (r_*.28, -.9), (0, -.9)], m='darksteel', seg=26, rot=(90, 0, 0))
                P = [(x, y-.9, z+r_*1.10), (x, y+.3, z+r_*1.12), (x, y+1.9, z+r_*.72)]
                T = [g.top(u, v, -.02, True) for v in (.02, .12, .42)]
                loft([[P[0]+np.array([-.02, 0, 0]), P[1]+np.array([-.14, 0, 0]), P[2]+np.array([-.05, 0, 0]), P[2]+np.array([.05, 0, 0]), P[1]+np.array([.14, 0, 0]), P[0]+np.array([.02, 0, 0])],
                      [T[0]+[-.02, 0, 0], T[1]+[-.14, 0, 0], T[2]+[-.05, 0, 0], T[2]+[.05, 0, 0], T[1]+[.14, 0, 0], T[0]+[.02, 0, 0]]], gy, soft=40)
            # main gear bogies
            for y in (.85, 2.35):
                for q in sides():
                    tyre(.60, .40, (s*2.45+q*.40, y, -2.80), gy, holes=6)
            beam((s*2.45, .70, -2.76), (s*2.45, 2.5, -2.76), .16, .18, 'steel')
            for y in (.85, 2.35):
                rod((s*2.05, y, -2.80), (s*2.85, y, -2.80), .07, 'steel')
            rod((s*2.45, 1.6, -2.72), (s*2.45, 1.6, -1.9), .10, 'chrome')
            rod((s*2.45, 1.6, -2.0), (s*2.30, 1.6, -.9), .15, 'steel')
            tube([(s*2.45, 1.45, -2.1), (s*2.45, 1.10, -2.35), (s*2.45, 1.45, -2.62)], .05, 'steel', 8, 0)
            rod((s*2.42, 1.6, -1.9), (s*1.4, 1.6, -1.3), .06, 'steel')
            box(.05, 1.7, .75, (s*2.72, 1.6, -1.75), w, (0, s*12, 0), b=.02)
            h = Wing((13.1, 16.2), (16.0, 17.5), 5.4, w, (0, 0, .95), s, .55, x0=.5, t=.10, round_=.05)
            h.flap(.10, .93, .70, .011)
        v = Wing((10.6, 16.4), (15.9, 18.0), 5.7, c, (0, 0, 1.55), 0, t=.105, round_=.03)
        v.flap(.06, .92, .70, .011)
        for s in (False, True):
            q = v.top(.62, .42, .045, s)
            sg = -1 if s else 1
            with at(*q, rot=(0, 0, sg*90)):
                lathe([(0, -.004), (.95, -.004), (.95, .004), (0, .004)], m='paint#f1f3f4', seg=44, rot=(90, 0, 0))
                extr([(-.72, -.25), (-.05, .12), (.75, .52), (.18, -.10), (.55, -.42), (-.05, -.18)], .02, (0, -.012, 0), 'paint#d8a82a', b=0)
        hull([(x*.13, y, z) for x in sides() for y, z in ((8.6, 1.72), (11.2, 1.4), (11.6, 2.6))], c)
        for q in sides():
            tyre(.45, .28, (q*.27, -13.3, -2.95), gy)
        rod((-.27, -13.3, -2.95), (.27, -13.3, -2.95), .06, 'steel')
        rod((0, -13.3, -2.9), (0, -13.25, -2.2), .08, 'chrome')
        rod((0, -13.25, -2.3), (0, -13.15, -1.5), .12, 'steel')
        rod((0, -13.2, -2.1), (0, -12.2, -1.6), .06, 'steel')
        for q in sides():
            box(.04, 1.3, .6, (q*.42, -13.1, -2.35), w, (0, q*10, 0), b=.015)
            ball(.09, (q*.14, -13.42, -2.35), 'glow#fff4d8*1.2', s=(1, .5, 1), seg=14)
        for y, z in ((-9.8, 1.95), (3.4, 1.95)):
            hull([(x*.03, y+a, z+k) for x in sides() for a, k in ((-.35, -.05), (.35, -.05), (.10, .42), (.35, .42))], w)
        ball(.12, (0, 1.0, 1.96), 'glow#ff4030*1.2', s=(1, 1.4, .8), seg=14)
        for s in sides():
            b.sign(s, -8.8, 'AURORA', .72, c, 38, .02, .012)


@asset('vehicles', 'hot-air-balloon', AIR+' walking-sim endless-runner', 'aircraft balloon travel')
def _():
    C = ('#d8402f', '#f0b030', '#e8e0cc', '#2f7f9a')
    pr = spline([(.78, 4.0), (1.15, 4.55), (2.1, 5.9), (3.3, 7.5), (4.0, 9.6), (3.75, 11.4), (2.6, 13.0), (1.2, 13.75), (.0, 13.95)], 5)
    s_ = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pr, axis=0), axis=1))]
    s_ /= s_[-1]
    P = lambda v: [np.interp(v, s_, pr[:, i]) for i in (0, 1)]
    n = 24
    # billowing gores: panels puff out between the load tapes and pull at every seam
    def gore(a0, a1, v0, v1):
        def f(u, v):
            q = v0+(v1-v0)*v
            r, z = P(q)
            r *= 1+.034*math.sin(math.pi*u)*min(1, q*6)*(1+.12*math.sin(q*TAU*9)*(1-abs(2*u-1)))
            a = a0+(a1-a0)*u
            return r*math.cos(a), r*math.sin(a), z
        return f
    for g in range(n):
        a0, a1 = g*TAU/n, (g+1)*TAU/n
        c = C[g % 4]
        sheet(gore(a0, a1, .045, .36), 5, 8, 'canvas'+c, 0)
        sheet(gore(a0, a1, .36, .47), 5, 3, 'canvas'+C[(g+2) % 4], 0)
        sheet(gore(a0, a1, .47, .95), 5, 12, 'canvas'+c, 0)
        sheet(gore(a0, a1, .95, 1.), 3, 2, 'canvas#d8402f', 0)
        tube([(P(v)[0]*1.001*math.cos(a0), P(v)[0]*1.001*math.sin(a0), P(v)[1]) for v in np.linspace(.03, .985, 20)], .022, 'canvas#3a2f28', 4, 0)
        sheet(gore(a0, a1, .0, .045), 3, 2, 'canvas#2a2624', 0)
    for v in (.045, .36, .47, .95):
        r, z = P(v)
        q = [(r*(1.002+.034*abs(math.sin(a*n/2))*min(1, v*6))*math.cos(a), r*(1.002+.034*abs(math.sin(a*n/2))*min(1, v*6))*math.sin(a), z) for a in np.arange(72)*TAU/72]
        tube(q, .018, 'canvas#3a2f28', 4, 0, True)
    torus(.785, .035, (0, 0, 4.0), 'steel', seg=40, seg2=8)
    # suspension: cables from tape to load frame, frame to basket
    for i in range(12):
        a = (i+.5)*TAU/12
        k = np.array([math.cos(a), math.sin(a)])
        f = k*.46/max(abs(k))*.82
        rod((.785*k[0], .785*k[1], 4.0), (f[0], f[1], 2.42), .0075, 'steel', seg=5)
        ball(.022, (.785*k[0], .785*k[1], 4.0), 'steel', seg=8, rows=6)
    for x in sides():
        for y in sides():
            tube([(x*.56, y*.56, 1.18), (x*.50, y*.50, 1.8), (x*.38, y*.38, 2.40)], .026, 'leather#6b4226', 12, 3)
            for z in (1.35, 1.75, 2.15):
                t = (z-1.18)/1.22
                torus(.029, .008, (x*(.56-.18*t), y*(.56-.18*t), z), 'brass', seg=10, seg2=4)
    tube([(-.40, -.40, 2.40), (.40, -.40, 2.40), (.40, .40, 2.40), (-.40, .40, 2.40)], .028, 'steel', 12, 0, True)
    for s in sides():
        rod((s*.16, -.40, 2.40), (s*.16, .40, 2.40), .018, 'steel')
        # twin burners with coils and hoses
        lathe([(0, 0), (.075, 0), (.10, .03), (.10, .07), (.085, .09), (.085, .12), (0, .12)], (s*.16, 0, 2.38), 'steel', 28)
        tube([(s*.16+.105*math.cos(t), .105*math.sin(t), 2.50+.012*t) for t in np.linspace(0, 25, 64)], .014, 'copper', 5, 0)
        torus(.105, .012, (s*.16, 0, 2.82), 'steel', seg=28, seg2=7)
        hose((s*.16, 0, 2.38), (s*.44, .42, 1.02), .013, 'leather#1c1a1a', mid=(s*.42, .36, 1.9))
        # gas bottles strapped in the corners
        with at(s*.43, .43, .10):
            lathe([(0, 0), (.115, .01), (.125, .05), (.125, .62), (.10, .70), (.05, .73), (.05, .76), (.075, .77), (.075, .84), (0, .84)], m='steel', seg=22)
            for z in (.18, .52):
                torus(.128, .010, (0, 0, z), 'leather#3a2618', seg=28, seg2=6)
            cyl(.03, .04, (0, 0, .84), 'brass', seg=14)
    flame(1.25, .20, (.0, 0, 2.62), 7)
    # basket: woven wicker over stakes, leather rim, skids
    for f in range(4):
        with at(rot=(0, 0, 90*f)):
            nx, nz = 19, 15
            for j in range(nz):
                z = .09+1.06*j/(nz-1)
                bow = .025*math.sin(math.pi*j/(nz-1))
                tube([((2*i/(nx-1)-1)*.60, -(.60+bow+.015*(1 if (i+j) % 2 else -1)), z) for i in range(nx)], .027, 'straw#a8743a', 4, 0, flat=1.3)
            for i in range(0, nx, 2):
                x = (2*i/(nx-1)-1)*.60
                rod((x, -.612, .06), (x, -.612, 1.17), .014, 'straw#a8743a', seg=5)
            for x in (-.22, .22):
                box(.16, .03, .11, (x, -.632, .42), 'straw#6a4424', b=.008)
            tube([(-.40, -.655, .98), (-.3, -.675, .90), (.3, -.675, .90), (.40, -.655, .98)], .014, 'rope', 7, 4)
    for x in sides():
        for y in sides():
            tube([(x*.60, y*.60, .02), (x*.615, y*.615, .6), (x*.60, y*.60, 1.18)], .048, 'leather#5a3622', 12, 3)
    q = rrect(1.24, 1.24, .10, 4)
    tube(np.c_[q, np.full(len(q), 1.19)], .058, 'leather#6b4226', 14, 0, True)
    box(1.16, 1.16, .05, (0, 0, .05), 'leather#6b4226', b=.01)
    for x in (-.40, 0, .40):
        box(.09, 1.26, .06, (x, 0, 0), 'leather#5a3622', b=.012)
    # sandbags and mooring rope
    for f in range(4):
        with at(rot=(0, 0, 90*f)):
            for x in sides():
                with at(x*.36, -.70, .62):
                    sculpt([ell((0, 0, 0), (.095, .065, .14)), cone((0, 0, .12), (0, 0, .18), .026, .045)], .03, .030, 'canvas', disp=lambda P: .004*np.sin(np.arctan2(P[..., 1], P[..., 0])*7)*(P[..., 2] > .04), tol=.002, base='#b89a6a')
                    torus(.030, .008, (0, 0, .145), 'rope', seg=14, seg2=6)
                    rod((0, .02, .16), (0, .05, .52), .008, 'rope', seg=6)
    for i in range(2):
        torus(.12-.024*i, .015, (0, -.668-.006*i, .30), 'rope', axis='y', seg=26, seg2=7)


@asset('vehicles', 'helicopter-rescue', AIR+' military-fps', 'aircraft chopper')
def _():
    r, w, gl, d = 'paint#d0302a', 'paint#f0efe8', 'gloss#1c303e', 'gunmetal'
    with at(0, 0, 1.35):
        b = Body([(.08, .08, -2.68, -.36), (.45, .36, -2.48, -.33), (.78, .66, -1.95, -.18), (.94, .92, -1.1, .02), (.97, .98, -.1, .06), (.90, .90, .75, .12), (.56, .58, 1.7, .36), (.27, .30, 2.7, .54), (.17, .20, 4.2, .68), (.12, .16, 5.3, .78)], r, sq=1.3)
        # glazing: bubble nose, side windows, door
        for s in sides():
            q = lambda a: 90-s*(90-a)
            b.patch(-2.36, -1.22, q(36), q(86), gl, .010, 12, 10)
            b.patch(-2.42, -1.95, q(-34), q(16), gl, .010, 7, 7)
            b.patch(-1.62, -1.08, q(-6), q(30), gl, .010, 6, 7)
            b.patch(-.62, .30, q(2), q(36), gl, .022, 8, 8)
            # sliding door outline, rail and handle
            tube([b.at(y, q(a), .003) for y, a in ((-.82, 42), (.50, 42), (.50, -42), (-.82, -42))]+[b.at(-.82, q(42), .003)], .008, 'black', 5, 0)
            b.line(-.8, 1.35, q(-8), .017, 'steel')
            with within(b.frame(-.70, q(-3), 0)):
                box(.14, .04, .04, m='chrome', c=True, b=.01)
            # stripes and cross
            b.patch(-2.0, 4.9, q(-22), q(-15), w, .007, 44, 2)
            b.patch(-1.9, 4.9, q(-27), q(-24.5), 'paint#e8b02a', .007, 44, 1)
            with within(b.frame(.95, q(14), .010)):
                cyl(.215, .010, m=w, seg=32)
                for k in (0, 90):
                    box(.30, .10, .012, (0, 0, .006), r, (0, 0, k), b=.001)
            b.sign(s, 2.9, 'RESCUE', .20, w, 0, .010, .010)
            vent(.34, .20, 6, (s*.62, .80, 1.02), rot=(0, 0, s*90), d=.03)
            # exhaust stacks
            with at(s*.42, 1.25, 1.02, (-62, 0, s*22)):
                pipe(.135, .105, .42, m='rust', seg=28)
                cyl(.10, .02, (0, 0, .1), 'black', seg=20)
            # skids with cross tubes, steps
            tube([(s*1.02, -2.18, -1.00), (s*1.02, -2.02, -1.16), (s*1.02, -1.6, -1.23), (s*1.02, 1.45, -1.23)], .048, d, 14, 5)
            for y in (-1.15, .68):
                tube([(0, y, -.86), (s*.55, y, -.88), (s*.90, y, -1.02), (s*1.02, y, -1.21)], .042, d, 12, 5)
                box(.13, .16, .06, (s*1.02, y, -1.25), d, b=.012)
            box(.16, .85, .035, (s*1.02, -.18, -1.02), 'plastic#24272c', b=.008)
            for y in (-.50, .14):
                rod((s*1.02, y, -1.02), (s*1.02, y, -1.2), .018, d)
        beam((0, -2.40, .02), (0, -1.24, .985), .055, .05, r)
        for s in sides():
            rod((s*.05, -2.10, .30), (s*.34, -1.62, .66), .009, 'black', seg=6)
        # searchlight, tow hook, nose camera
        with at(0, -1.70, -.90):
            cyl(.05, .10, (0, 0, 0), d)
            ball(.13, (0, 0, -.06), d, seg=28)
            ball(.10, (0, -.055, -.075), 'glow#fff4d8*1.3', seg=24)
        ball(.10, (0, -2.52, -.62), 'gloss#101418', seg=26)
        torus(.10, .018, (0, -2.52, -.60), d, seg=26, seg2=7)
        # rescue hoist over the left door
        with at(1.02, -.35, .82):
            beam((-.20, 0, .02), (.36, 0, .05), .07, .08, w)
            cyl(.085, .20, (.20, 0, .02), d, axis='y', seg=24)
            rod((.30, 0, 0), (.30, 0, -.62), .007, 'steel', seg=6)
            torus(.045, .011, (.30, 0, -.67), 'steel', axis='y', seg=20, seg2=7)
        # engine housing and mast
        sculpt([slab((0, .10, 1.02), (.46, 1.02, .22), .16, '#d0302a'), ell((0, 1.15, .92), (.36, .5, .18), '#d0302a')], .14, .045, 'paint', tol=.003)
        for s in sides():
            sculpt([ell((s*.28, -.90, 1.06), (.13, .06, .11))], .01, .022, 'black', tol=.002)
            torus(.12, .020, (s*.28, -.915, 1.06), r, axis='y', seg=28, seg2=8)
        lathe([(.24, 0), (.20, .12), (.10, .20), (.075, .22), (.075, .60), (0, .60)], (0, 0, 1.20), 'steel', 28)
        torus(.20, .022, (0, 0, 1.50), d, seg=32, seg2=8)
        with node('main_rotor', 0, 0, 1.80):
            lathe([(0, -.07), (.17, -.07), (.22, -.03), (.22, .04), (.13, .09), (.10, .16), (0, .17)], m=d, seg=30)
            for i in ring(4):
                box(.42, .12, .07, (.36, 0, -.015), 'steel', b=.018)
                joint(.055, .13, (.24, 0, .02), d, axis='z', n=0)
                rod((.16, .13, -.27), (.34, .12, .0), .014, 'chrome')
                f = foil(.12, 6)
                loft([[(x, (q-.35)*.30, h*.30+.03-.055*((x-.5)/4)**2-(q-.35)*.02) for q, h in f] for x in (.50, .75, 2.2, 3.4, 4.2)], 'plastic#2a2d30', soft=40)
                loft([[(x, (q-.35)*k+dy, h*k+.03-.055*((x-.5)/4)**2-(q-.35)*.02) for q, h in f] for x, k, dy in ((4.2, .30, 0), (4.45, .30, .01), (4.55, .22, .05))], 'paint#f0c030', soft=40)
        # tail: fin, stabilisers, caged rotor
        v = Wing((4.72, 5.45), (5.42, 5.86), 1.22, r, (0, 0, .82), 0, t=.12, round_=.08)
        v.patch(.70, .82, .05, .95, w, .006, 4, 8)
        sheet(lambda a, q: v.top(.70+.12*a, .05+.9*q, .006, True), 4, 8, w, 0)
        hull([(x*.045, y, z) for x in sides() for y, z in ((4.8, .66), (5.4, .66), (5.5, .10), (5.72, .10))], r)
        for s in sides():
            h = Wing((4.05, 4.52), (4.18, 4.50), .95, w, (0, 0, .66), s, 0, t=.12, x0=.1)
            extr([(4.06, .42), (4.62, .42), (4.72, .98), (4.36, .98)], .035, (s*1.06, 0, 0), r, 'yz', b=.010)
        ball(.05, (0, 5.80, 2.08), 'glow#ff4030*1.3', seg=16)
        joint(.09, .22, (.14, 5.42, 1.52), d, n=0)
        with node('tail_rotor', .27, 5.42, 1.52):
            cyl(.055, .10, m='steel', axis='x', seg=20)
            for i in ring(4, 0, 0, 'x'):
                f = foil(.12, 5)
                loft([[(h*.13+(q-.4)*.05, (q-.4)*.13, z) for q, h in f] for z in (.05, .45, .60)], 'plastic#2a2d30')
                loft([[(h*.13+(q-.4)*.05, (q-.4)*.13, z) for q, h in f] for z in (.60, .72)], 'paint#d0302a')
        for y, z in ((1.7, .96), (.9, -.82)):
            hull([(x*.02, y+a, z+k*(1 if z > 0 else -1)) for x in sides() for a, k in ((-.12, 0), (.14, 0), (.06, .22), (.14, .22))], w)


@asset('vehicles', 'glider-sailplane', AIR, 'plane aircraft soaring')
def _():
    w, r, gl = 'gloss#f2f3f2', 'gloss#d0302a', 'gloss#2a4656'
    with at(0, 0, .75):
        b = Body([(.02, .02, -3.30, -.10), (.14, .16, -3.08, -.07), (.26, .30, -2.55, -.02), (.33, .42, -1.65, .04), (.32, .43, -.75, .07), (.21, .28, .15, .12), (.115, .15, 1.2, .15), (.075, .10, 3.7, .19)], w, sm=8, n=40)
        # flush canopy in a slim frame, with the panel and seats showing as tone
        def can(u, v):
            t = (2*v-1)
            y = -2.92+2.0*u
            k = math.sin(math.pi*min(1, max(0, u*.93+.035)))**.62
            p = b.at(y, 90-62*k*t, .012+.085*k*(1-t*t))
            return p
        sheet(can, 28, 14, gl, 0)
        E = [can(u, 0) for u in np.linspace(0, 1, 26)]+[can(u, 1) for u in np.linspace(1, 0, 26)]
        tube(E, .010, 'plastic#d8dad8', 7, 0, True)
        tube([can(.52, v) for v in np.linspace(0, 1, 14)], .010, 'plastic#d8dad8', 7, 0)
        b.patch(-3.24, -2.98, 0, 359.9, r, .004, 5, 32)
        for s in sides():
            b.patch(-2.7, 3.2, 90-s*98, 90-s*94, r, .003, 40, 1)
            b.patch(-2.7, 3.2, 90-s*103, 90-s*101, 'gloss#24509a', .003, 40, 1)
            b.sign(s, 1.75, 'LX7', .13, 'gloss#24509a', 8, .004, .006)
            # long wing with airbrake, ailerons and winglet
            g = Wing((-1.02, -.10), (-.66, -.34), 7.4, w, (0, 0, .34), s, .50, x0=.08, t=.125, t2=.11, round_=.02, ns=9, bend=lambda u: u**1.25)
            g.flap(.05, .52, .80, .0035)
            g.flap(.54, .97, .78, .0035)
            for v in (.50, .56):
                tube([g.top(u, v, .001) for u in np.linspace(.22, .36, 6)], .0035, 'black', 4, 0)
            box(1.02, .035, .035, tuple(g.top(.29, .53, .02)), 'steel', c=True, b=.004)
            g.patch(.90, .985, .03, .96, r, .003, 6, 10, (False, True))
            t0, t1 = g.p(.995, .04), g.p(.995, .96)
            m_ = (t0+t1)/2
            loft([[t0, m_+[0, 0, .012], t1, m_-[0, 0, .012]], [t0+[s*.10, .05, .08], m_+[s*.09, .05, .10], t1+[s*.10, .05, .08], m_+[s*.115, .05, .075]], [t0+[s*.17, .20, .42], m_+[s*.165, .15, .42], t1+[s*.17, .10, .42], m_+[s*.18, .15, .42]]], w, sm=4, soft=40)
        # tail: swept fin with a T tailplane
        v = Wing((3.02, 3.86), (3.42, 3.92), 1.10, w, (0, 0, .20), 0, t=.10, round_=.03)
        v.flap(.02, .96, .64, .0035)
        v.patch(.62, .95, .03, .97, r, .003, 5, 8)
        sheet(lambda a, q: v.top(.62+.33*a, .03+.94*q, .003, True), 5, 8, r, 0)
        for s in sides():
            h = Wing((3.40, 3.92), (3.56, 3.90), 1.42, w, (0, 0, 1.32), s, .03, t=.10, round_=.12)
            h.flap(.04, .93, .66, .003)
        sculpt([ell((0, 3.62, 1.32), (.055, .34, .055), '#f2f3f2')], .02, .018, 'gloss', tol=.001)
        # retractable wheel with doors, tail wheel, hooks
        tyre(.185, .11, (0, -.78, -.46), 'steel', name='wheel')
        for s in sides():
            sheet(lambda u, q: (s*(.075+.05*q), -1.02+.50*u, -.34-.20*q+.02*math.sin(math.pi*u)), 6, 3, w, .008)
            beam((s*.075, -.78, -.46), (s*.09, -.70, -.22), .015, .05, 'steel', (0, 1, 0))
        tyre(.065, .045, (0, 3.45, .03), 'steel', holes=0)
        hull([(x*.018, y, z) for x in sides() for y, z in ((3.25, .11), (3.6, .12), (3.45, .03))], w)
        for y in (-3.1,):
            rod((0, -3.29, -.10), (0, -3.42, -.10), .006, 'steel', .003, 7)
        rod((0, 2.98, .30), (0, 2.70, .52), .005, 'steel', .003, 7)


@asset('vehicles', 'airship-steampunk', AIR+' open-world-rpg', 'zeppelin dirigible fantasy')
def _():
    cv, br, wd = 'canvas#b89a6a', 'brass', 'mahogany'
    save(1.4)
    with at(0, 0, 7):
        prof = spline([(0.02, -9), (1.25, -8.2), (2.45, -6), (3.02, -3), (3.12, 0), (2.92, 3), (2.15, 6), (1.05, 8.2), (.45, 9)], 6)
        R = lambda y: float(np.interp(y, prof[:, 1], prof[:, 0]))
        n = 16
        Y = np.linspace(-8.7, 8.7, 34)
        # quilted envelope: cloth swells between ribs and girders
        def env(a0, a1, y0, y1):
            def f(u, v):
                y = y0+(y1-y0)*v
                r = R(y)*(1+.030*math.sin(math.pi*u)**.8*(.45+.55*math.sin(math.pi*v)**.6))
                a = a0+(a1-a0)*u
                return r*math.cos(a), y, r*math.sin(a)
            return f
        H = np.array([-8.6, -6.6, -4.4, -2.2, 0, 2.2, 4.4, 6.6, 8.6])
        g_ = np.random.default_rng(7)
        for i in range(n):
            for j in range(8):
                c = ('#b89a6a', '#b0905f', '#bfa273')[int(g_.integers(3))]
                sheet(env((i+1)*TAU/n, i*TAU/n, H[j], H[j+1]), 4, 4, 'canvas'+c, 0)
        for i in range(n):
            a = i*TAU/n
            tube([(R(y)*1.004*math.cos(a), y, R(y)*1.004*math.sin(a)) for y in np.linspace(-8.6, 8.6, 20)], .032, 'walnut', 5, 0)
        for j, y in enumerate(H):
            torus(R(y)*1.006, .062 if j not in (0, 8) else .09, (0, y, 0), br, axis='y', seg=34, seg2=4)
            if 0 < j < 8:
                for i in range(n):
                    a = i*TAU/n
                    with within(frame((R(y)*1.02*math.cos(a), y, R(y)*1.02*math.sin(a)), (0, 1, 0), (math.cos(a), 0, math.sin(a)))):
                        lathe([(.095, 0), (.08, .035), (0, .05)], m='bronze', seg=6)
        # brass nose cone with a mooring ring, tail boss
        lathe([(1.05, 0), (1.0, .12), (.72, .42), (.35, .72), (.16, .85), (.16, 1.0), (0, 1.0)], (0, -8.45, 0), br, 40, (90, 0, 0), sm=2)
        torus(.17, .045, (0, -9.55, 0), 'iron', axis='x', seg=22, seg2=8)
        lathe([(.62, 0), (.55, .25), (.25, .55), (0, .62)], (0, 8.5, 0), br, 32, (-90, 0, 0))
        # tail fins: ribbed cloth in brass frames, with rudders
        for i in range(4):
            with at(0, 0, 0, (0, 45+90*i, 0)):
                P = [(4.7, R(4.7)*.98), (6.5, 3.95), (8.6, 4.05), (8.9, R(8.5)*.9)]
                extr(P, .06, m='canvas#8a3a2a', plane='yz', b=.01)
                tube([(0, *P[0]), (0, *P[1]), (0, *P[2]), (0, *P[3])], .065, br, 10, 0)
                for k in (.25, .5, .75):
                    a, c = np.array(P[0])+(np.array(P[3])-P[0])*k, np.array(P[1])+(np.array(P[2])-P[1])*k
                    beam((0, *a), (0, *c), .10, .05, 'walnut', (1, 0, 0))
                extr([(8.70, 1.5), (8.66, 3.95), (9.6, 3.6), (9.7, 1.9)], .05, m='canvas#a84a34', plane='yz', b=.01)
                for z in (1.9, 3.5):
                    cyl(.06, .22, (0, 8.70, z), br, seg=12)
    # hull gondola
    wf, top = hullboat(6.6, 2.0, 1.15, wd, deck=.55, sheer=.5, z=1.2, wall=.05, gunwale=br, n=26)
    q = lambda y: wf((y+3.3)/6.6)
    for s in sides():
        for z in (1.62, 1.95):
            tube([(s*q(y)*np.interp(z, [1.2, 1.6, 2.3], [.75, .93, 1.0])*1.01, y, z+.45*(y/3.3)**2) for y in np.linspace(-3.0, 3.2, 20)], .026, br, 6, 0)
        for y in np.linspace(-2.4, 2.8, 8):
            ball(.035, (s*q(y)*.985, y, 1.80+.45*(y/3.3)**2), br, seg=8, rows=5)
        # railing
        for y in np.linspace(-2.5, 3.0, 9):
            z = 2.36+.42*(y/3.3)**2
            lathe([(.022, 0), (.034, .05), (.018, .10), (.030, .20), (.018, .28), (.022, .34)], (s*q(y)*.97, y, z), br, 8)
        tube([(s*q(y)*.97, y, 2.70+.42*(y/3.3)**2) for y in np.linspace(-2.5, 3.0, 16)], .030, 'walnut', 9, 0)
        # suspension ropes with turnbuckles
        for y in (-2.3, -1.1, .1, 1.3, 2.5):
            a, c = np.array([s*q(y)*.98, y, 2.36+.42*(y/3.3)**2]), np.array([s*1.75, y*1.45, 7-math.sqrt(max(.1, R(y*1.45)**2-1.75**2))+.05])
            rod(a, c, .024, 'rope', seg=7)
            m_ = a+(c-a)*.2
            with within(frame(m_, np.cross(c-a, (0, 1, 0)), c-a)):
                cyl(.045, .16, m=br, seg=10)
    # figurehead, ram and anchor
    tube([(0, -3.15, 2.5), (0, -3.6, 2.75), (0, -4.3, 2.95)], [.10, .085, .045], 'walnut', 12, 4)
    lathe([(0, 0), (.11, 0), (.09, .1), (.04, .30), (0, .36)], (0, -4.22, 2.93), br, 20, (76, 0, 0))
    with at(.82, -2.2, 1.45, (0, 12, 0)):
        rod((0, 0, 0), (0, 0, .62), .032, 'blackiron')
        tube([(0, -.24, .14), (0, -.14, -.02), (0, 0, -.05), (0, .14, -.02), (0, .24, .14)], .032, 'blackiron', 9)
        rod((-.15, 0, .55), (.15, 0, .55), .022, 'blackiron')
        torus(.055, .014, (0, 0, .68), 'blackiron', axis='y', seg=16, seg2=6)
    # stern cabin with arched windows, copper roof and stovepipe
    with at(0, 1.75, 1.85):
        box(1.42, 1.85, 1.12, m='walnut', b=.03)
        for x in sides():
            for y in sides():
                box(.12, .12, 1.18, (x*.70, y*.91, -.02), wd, b=.02)
        for i in range(11):
            y0 = -.80+.16*i
            for s in sides():
                box(.022, .125, .30, (s*.712, y0, .02), wd, b=.006)
        carve(lambda: extr(np.vstack([[(-.92, 0), (.92, 0)], arc(.92, 12, 168, 18)*[1, .52]]), 2.3, (0, 0, 1.10), 'copper', 'xz', b=.02), lambda: box(4, 4, .02, (0, 0, 1.08), b=0))
        for y in np.linspace(-1.0, 1.0, 6):
            tube([(.935*math.cos(a), y, 1.10+.935*.52*math.sin(a)) for a in np.radians(np.linspace(8, 172, 14))], .022, 'bronze', 6, 0)
        for s in sides():
            for y in (-.45, .45):
                with at(s*.715, y, .62, (0, 0, s*90)):
                    P = np.vstack([[(-.17, -.24), (.17, -.24)], arc(.17, 0, 180, 9, 0, .06)])
                    extr(P, .03, m='glow#ffcf7a*.9', b=0)
                    tube([(x, -.015, z) for x, z in P], .024, br, 7, 0, True)
                    box(.016, .03, .46, (0, -.012, -.24), br, b=.003)
                    box(.33, .03, .016, (0, -.012, .02), br, b=.003)
        door(.52, .92, (0, -.925, .03), m=wd, frame='walnut', panels=2, t=.06)
        cyl(.075, .75, (.42, .55, 1.40), 'blackiron')
        lathe([(0, .10), (.14, 0), (.13, 0), (0, .07)], (.42, .55, 2.16), 'blackiron', 16)
        with at(0, -.98, 1.18):
            lathe([(0, 0), (.06, 0), (.075, .03), (.075, .14), (.05, .18), (0, .20)], (0, 0, -.16), 'glow#ffcf7a*1.1', 12)
            torus(.075, .012, (0, 0, -.13), br, seg=16, seg2=6)
    # boiler amidships feeding the engines
    with at(0, .28, 1.98):
        lathe([(0, -.44), (.20, -.42), (.27, -.34), (.27, .34), (.20, .42), (0, .44)], m='copper', seg=34, axis='x')
        for x in (-.26, 0, .26):
            torus(.274, .016, (x, 0, 0), br, axis='x', seg=34, seg2=7)
        cyl(.07, .03, (0, -.27, .04), br, axis='y', seg=22)
        cyl(.055, .035, (0, -.272, .04), 'gloss#f4eed8', axis='y', seg=22)
        for s in sides():
            box(.08, .5, .22, (s*.28, 0, -.36), 'blackiron', b=.015)
    for s in sides():
        tube([(s*.40, .28, 2.02), (s*.78, .40, 2.28), (s*1.10, .9, 2.42), (s*1.42, 1.35, 2.25)], .045, 'copper', 12, 5)
        with at(s*1.50, 1.75, 2.12):
            lathe([(0, -.52), (.16, -.50), (.26, -.40), (.29, -.15), (.29, .25), (.22, .42), (.10, .50), (0, .50)], m=br, seg=34, rot=(-90, 0, 0), sm=2)
            for y in (-.28, 0, .26):
                torus(.292, .018, (0, y, 0), 'bronze', axis='y', seg=28, seg2=5)
            for i in ring(6, .245, 0, 'y'):
                tube([(0, -.30, 0), (.10, -.20, 0), (.10, .12, 0), (.03, .20, 0)], .022, 'copper', 6, 3)
            beam((-s*.25, 0, .05), (-s*.72, 0, .08), .13, .13, 'blackiron')
            beam((-s*.20, .1, -.12), (-s*.70, .1, -.42), .06, .06, 'blackiron')
            with at(0, .72, 0, (0, 0, 180)):
                airscrew(.80, 4, (0, 0, 0), 'copper', br, 'propeller_l' if s > 0 else 'propeller_r', w=.13, spin=.14, tip=br)
    # helm
    with at(0, -.95, 1.92):
        lathe([(0, 0), (.13, 0), (.10, .06), (.06, .15), (.055, .55), (.08, .60), (0, .62)], m='walnut', seg=18)
        with node('helm', 0, -.09, .56):
            torus(.24, .022, axis='y', m=wd, seg=34, seg2=8)
            cyl(.055, .06, m=br, axis='y', seg=18)
            for i in ring(8, 0, 0, 'y'):
                lathe([(.012, .04), (.020, .14), (.012, .22), (.016, .27), (.020, .32), (0, .35)], m=wd, seg=9)
    for x, y in ((-.55, -1.5), (.45, -1.75)):
        box(.38, .34, .30, (x, y, 1.86), 'oak', (0, 0, x*30), b=.02)
    lathe([(0, 0), (.15, 0), (.19, .19), (.15, .38), (0, .38)], (-.50, -2.05, 1.88), 'oak', 20, sm=2)


@asset('vehicles', 'jet-fighter-grey', AIR+' space-dogfighting shoot-em-up', 'plane aircraft military')
def _():
    g, g2, d, ln = 'paint#8b949c', 'paint#6d767f', 'gunmetal', 'plastic#4a5056'
    with at(0, 0, 1.6):
        b = Body([(.015, .015, -7.9, -.16), (.16, .15, -7.0, -.12), (.36, .34, -5.8, -.02), (.52, .50, -4.4, .06), (.66, .60, -3.2, .10), (.86, .60, -1.2, .08), (1.04, .56, 1.2, .04), (1.06, .52, 3.6, .02), (.98, .47, 5.3, .02)], g, sq=1.35, sm=6)
        b.patch(-7.86, -6.55, 0, 359.9, g2, .004, 10, 30)
        rod((0, -7.85, -.16), (0, -8.55, -.17), .016, 'steel', .008, 9)
        # canopy: gold glass, bow frame, seat and headrest inside
        def can(u, v):
            t, y = 2*v-1, -5.55+3.0*u
            k = math.sin(math.pi*min(1, u*.90+.055))**.75
            z0 = b.at(y, 62)[2]
            wd = .43*k**.8
            return wd*math.sin(t*1.45)/math.sin(1.45), y, z0-.06+(.60*k)*math.cos(t*1.45)**.85+.0
        sheet(can, 30, 16, 'gloss#b8821e', 0)
        for u in (.40,):
            tube([can(u, v) for v in np.linspace(0, 1, 16)], .028, g2, 8, 0)
        tube([can(u, 0) for u in np.linspace(.0, 1, 24)]+[can(u, 1) for u in np.linspace(1, 0, 24)], .026, g2, 7, 0, True)
        sculpt([cone((0, -2.85, .52), (0, .8, .50), .36, .16, '#8b949c')], .05, .06, 'paint', tol=.004)
        # panel lines
        for y in (-6.5, -5.75, -2.4, -.6, 1.3, 3.2):
            b.seam(y, .0055, ln)
        for a in (36, 144, -36, 216):
            b.line(-5.7, 5.2, a, .0045, ln, 24)
        for s in sides():
            q = lambda a: 90-s*(90-a)
            # intakes with splitter plates and dark ducts
            loft([[(s*(x0+(x1-x0)*u), y, z0+(z1-z0)*v) for u, v in ((0, 0), (.12, -.0), (.85, 0), (1, .15), (1, .80), (.80, 1), (.12, 1), (0, .9))] for y, x0, x1, z0, z1 in ((-3.35, .72, 1.18, -.62, .26), (-2.6, .66, 1.20, -.64, .25), (-.6, .55, 1.16, -.58, .20), (1.6, .40, 1.02, -.50, .12))], g, soft=35, sm=3)
            loft([[(s*(x0+(x1-x0)*u), y, z0+(z1-z0)*v) for u, v in ((0, 0), (1, 0), (1, 1), (0, 1))] for y, x0, x1, z0, z1 in ((-3.365, .765, 1.135, -.565, .205), (-3.2, .765, 1.135, -.565, .205))], 'black')
            extr([(-3.75, -.55), (-3.2, -.62), (-3.0, .28), (-3.45, .24)], .025, (s*.70, 0, 0), g2, 'yz', b=.006)
            # leading-edge extension, wing, flaps
            hull([(s*x, y, z) for x, y in ((.60, -4.6), (.80, -3.0), (1.25, -1.1), (.75, 1.0)) for z in (.10, .16)], g)
            w = Wing((-1.9, 3.7), (2.05, 3.35), 3.75, g, (0, 0, .06), s, -.05, x0=.75, t=.055, t2=.045, round_=.02)
            w.flap(.05, .52, .80, .0065, ln)
            w.flap(.56, .96, .78, .0065, ln)
            w.spar(.12, .005, ln, .08, .95)
            for u in (.28, .54, .78):
                w.rib(u, .0045, ln, .12, .80, 5)
            w.patch(.0+.05, .97, .0+.004, .05, g2, .004, 10, 2)
            w.disc(.62, .45, ((.34, 'paint#5d666f'), (.27, g), (.12, 'paint#5d666f')), .0045)
            # wingtip missile on a rail
            def missile(x, y, z, L=2.6, r=.065, c='paint#e2e4e2'):
                with at(x, y, z):
                    lathe([(0, -L/2), (r*.85, -L/2), (r, -L/2+.05), (r, L/2-r*5), (r*.8, L/2-r*2.4), (r*.45, L/2-r*.7), (0, L/2)], m=c, seg=18, rot=(90, 0, 0))
                    for yy, k, l in ((L/2-.42, .15, .26), (-L/2+.18, .20, .30)):
                        for i in range(4):
                            with at(0, -yy, 0, (0, 45+90*i, 0)):
                                extr([(-l*.5, r*.9), (l*.5, r*.9), (l*.5, r+k), (l*.18, r+k)], .010, m=g2, plane='yz', b=0)
                    for yy in (.30, .36):
                        torus(r*1.01, .008, (0, -L/2+yy+.55, 0), 'paint#d8a82a', axis='y', seg=18, seg2=5)
            tp = w.p(1., .45)
            box(.09, 2.0, .10, (tp[0]+s*.02, tp[1], tp[2]-.05), g2, b=.02)
            missile(tp[0]+s*.12, tp[1]-.15, tp[2]-.01)
            for u, L in ((.34, 2.9), (.66, 2.7)):
                q_ = w.p(u, .30)
                loft([[(q_[0]+x*k, y, z) for x, y in ((-.045, y0+.25), (0, y0), (.045, y0+.25), (.03, y1), (-.03, y1))] for z, y0, y1, k in ((.05, q_[1]-.35, q_[1]+1.3, 1), (-.26, q_[1]-.15, q_[1]+1.05, 1))], g2, soft=40)
                missile(q_[0], q_[1]+.35, -.36, L, .085 if u < .5 else .075, 'paint#c9cdca')
            # tail surfaces
            h = Wing((3.9, 6.15), (5.75, 6.75), 2.0, g, (0, 0, .0), s, -.06, x0=.95, t=.05, round_=.03)
            h.rib(.5, .0045, ln, .05, .95, 5)
            h.patch(.05, .96, .004, .05, g2, .004, 8, 2)
            v = Wing((2.7, 5.1), (4.75, 5.85), 2.25, g, (s*.82, 0, .28), 0, t=.055, round_=.03, cant=s*18)
            v.flap(.08, .80, .74, .006, ln)
            for low in (False, True):
                sheet(lambda a, c_: v.top(.80+.17*a, .03+.94*c_, .004, low), 4, 8, 'paint#a83228', 0)
            ball(.035, tuple(v.p(.98, .85)), 'glow#ff4030*1.2', seg=12)
            # engines: petals, flame holder, glow
            with at(s*.50, 5.25, .02):
                lathe([(.47, -.35), (.49, .10), (.47, .35), (.44, .40), (.44, .15), (.40, -.3)], m=d, seg=36, rot=(-90, 0, 0))
                for i in ring(16, 0, 0, 'y'):
                    loft([[(a*w_, y, z+h_) for a, h_ in ((-1, 0), (1, 0), (1, .022), (-1, .022))] for w_, y, z in ((.088, .36, .445), (.080, .72, .395), (.068, 1.02, .325))], 'darksteel', soft=30)
                torus(.452, .022, (0, .38, 0), 'steel', axis='y', seg=36, seg2=7)
                cyl(.36, .02, (0, .42, 0), 'glow#ff8a30*1.3', axis='y', seg=32)
                for q_ in (.12, .24):
                    torus(q_, .014, (0, .44, 0), 'darksteel', axis='y', seg=28, seg2=6)
                for i in ring(6, 0, 0, 'y'):
                    box(.018, .02, .25, (0, .445, .11), 'darksteel', b=0)
            # main gear
            tyre(.32, .20, (s*1.12, 1.75, -1.28), 'steel', name='wheel_l' if s > 0 else 'wheel_r')
            rod((s*1.0, 1.75, -1.26), (s*.95, 1.7, -.75), .055, 'chrome')
            rod((s*.95, 1.7, -.85), (s*.82, 1.6, -.35), .080, 'paint#e8eaea')
            rod((s*1.13, 1.75, -1.28), (s*.97, 1.75, -1.28), .045, 'steel')
            rod((s*.95, 1.65, -.9), (s*.75, .75, -.38), .040, 'paint#e8eaea')
            extr([(1.2, -.42), (2.3, -.42), (2.15, -.98), (1.4, -.98)], .025, (s*1.24, 0, 0), g, 'yz', rot=(0, -s*10, 0), b=.006)
            b.sign(s, -4.0, '204', .24, 'paint#4a525a', 4, .008, .008)
        box(.10, 1.1, .16, (0, 3.6, .50), g2, b=.03)
        tyre(.25, .16, (0, -4.55, -1.35), 'steel', name='nose_wheel')
        rod((0, -4.5, -1.1), (0, -4.45, -.80), .042, 'chrome')
        rod((0, -4.45, -.88), (0, -4.35, -.35), .062, 'paint#e8eaea')
        for s in sides():
            beam((s*.105, -4.55, -1.35), (s*.105, -4.52, -1.10), .022, .05, 'steel', (0, 1, 0))
            extr([(-4.9, -.42), (-3.9, -.42), (-4.0, -.80), (-4.75, -.80)], .02, (s*.20, 0, 0), g, 'yz', b=.005)
        box(.24, .07, .05, (0, -4.52, -1.12), 'steel', b=.01)
        ball(.055, (0, -4.62, -.72), 'glow#fff4d8*1.2', s=(1, .6, 1), seg=16)
        # gun port and refuelling door
        b.patch(-4.95, -4.4, 150, 162, 'black', .006, 5, 3)


@asset('vehicles', 'hang-glider-orange', AIR+' skate-and-extreme-sports', 'aircraft sport wing')
def _():
    with at(0, 0, 1.9):
        def f(sg, off=0.):
            def g(u, v):
                bil = (.20*max(0, math.sin(math.pi*v))**.8)*(1-u*.72)*(1+.10*math.cos(u*TAU*4.0))
                return sg*u*4.5, -1.4+u*1.95+v*(2.25-1.88*u), .55-.24*u+bil+.06*u*u+off
            return g
        band = ((0, .14, '#e8e4d8'), (.14, .42, '#e87a24'), (.42, .60, '#e8e4d8'), (.60, .80, '#d8402a'), (.80, 1., '#2f3f6a'))
        for s in sides():
            for a, c, col in band:
                # cloth in panels, each side of the sail its own layer
                sheet(lambda u, v: f(s)(a+(c-a)*u, v), 6, 10, 'canvas'+col, .012)
            for k in (.14, .42, .60, .80):
                tube([f(s, .012)(k, v) for v in np.linspace(0, 1, 12)], .007, 'cloth#2a2a30', 5, 0)
            tube([f(s)(u, 0) for u in np.linspace(0, 1, 18)], [.036, .032, .026], 'steel', 14, 0)
            sheet(lambda u, v: np.add(f(s)(u, .10*v), (0, -.02, .020*(1-v)+.012)), 18, 3, 'canvas#2f3f6a', .006)
            for k in np.linspace(.08, .94, 9):
                tube([f(s, .010)(k, v) for v in np.linspace(.02, 1.03, 10)], .008, 'plastic#d8dad8', 6, 0)
                e = f(s)(k, 1.02)
                ball(.016, e, 'black', seg=8, rows=5)
            # crossbar, control frame, side wires
            tube([(0, -.22, .46), (s*1.3, -.08, .42), f(s, -.02)(.56, .06)], .026, 'steel', 12, 2)
            tube([(s*.02, -.20, .42), (s*.38, -.26, -.38), (s*.78, -.34, -1.17)], .024, 'steel', 12, 2, flat=.6)
            for t in ((.56, .05), ):
                rod((s*.78, -.34, -1.18), f(s, -.02)(*t), .0045, 'steel', seg=5)
                rod((0, -.2, 1.22), f(s, .02)(*t), .0035, 'steel', seg=5)
            for y, z in ((-1.42, .54), (1.0, .50)):
                rod((s*.78, -.34, -1.18), (0, y, z), .0045, 'steel', seg=5)
            for k in (.3, .5, .7):
                rod((0, -.2, 1.22), f(s, .012)(k, 1.), .003, 'steel', seg=4)
            for z in (-.55, -.95):
                t = (z-.42)/(-1.59)
                torus(.027, .010, (s*(.02+.76*t), -.2-.14*t, z), 'rubber', seg=14, seg2=6)
            tyre(.075, .04, (s*.82, -.34, -1.19), 'black', holes=0)
        tube([(0, -1.50, .55), (0, -.2, .56), (0, 1.12, .50)], .034, 'steel', 14, 3)
        ball(.045, (0, -1.50, .55), 'black', seg=18)
        rod((0, -.2, .55), (0, -.2, 1.22), .020, 'steel')
        ball(.026, (0, -.2, 1.22), 'black', seg=14)
        for y in (-1.45, 1.0):
            rod((0, -.2, 1.22), (0, y, .57), .0035, 'steel', seg=5)
        tube([(-.80, -.34, -1.18), (-.4, -.36, -1.18), (.4, -.36, -1.18), (.80, -.34, -1.18)], .022, 'rubber', 12, 2)
        # cocoon harness: quilted pod with straps, zip and carabiner
        q = lambda P: .010*np.sin(P[..., 1]*26)*np.clip(1-np.abs(P[..., 0])/.3, 0, 1)
        sculpt([cone((0, -.45, -.86), (0, .30, -.90), .20, .19, '#2f3f6a'), cone((0, .30, -.90), (0, 1.12, -.86), .19, .10, '#2f3f6a'), paint(slab((0, .3, -1.02), (.3, 1.2, .045), .01, '#e87a24', .02))], .05, .026, 'cloth', [ell((0, -.45, -.70), (.15, .30, .10), k=.03)], q, tol=.002)
        for s in sides():
            for y in (-.42, .15, .75):
                tube([(0, .02, .40), (s*.03, y*.45, -.15), (s*.165, y, -.80)], .011, 'cloth#e8e4d8', 7, 4, flat=.4)
        tube([(.10, -.5, -.72), (.12, .2, -.73), (.07, 1.05, -.77)], .007, 'steel', 6, 4)
        torus(.036, .009, (0, .02, .44), 'steel', axis='x', seg=22, seg2=7)
        box(.16, .20, .14, (.0, .62, -.66), 'cloth#e87a24', b=.04)


@asset('vehicles', 'cargo-plane-propeller', AIR+' battle-royale military-fps', 'transport aircraft military')
def _():
    g, g2, gl, ln = 'paint#7a8468', 'paint#5f6950', 'gloss#1c2a34', 'plastic#4c5342'
    save(1.4)
    with at(0, 0, 2.7):
        b = Body([(.10, .10, -10.3, -.78), (.80, .72, -9.85, -.68), (1.45, 1.36, -8.95, -.32), (1.88, 1.86, -7.6, -.04), (2.02, 2.04, -6, 0), (2.02, 2.06, 3.2, 0), (1.72, 1.66, 6.2, .42), (1.05, 1.0, 9.6, 1.12), (.35, .46, 12.4, 1.74)], g, n=44, sq=1.3, sm=7)
        # camouflage patches that follow the skin
        for i, (y0, y1, a0, a1) in enumerate(((-7.6, -4.4, 40, 115), (-2.8, .6, 75, 170), (2.4, 5.6, 25, 105), (5.8, 8.6, 95, 165), (-5.2, -2.6, 150, 205), (.8, 3.4, -25, 35))):
            def f(u, v, i=i, y0=y0, y1=y1, a0=a0, a1=a1):
                t, r = u*TAU, v
                k = 1+.18*math.sin(3*t+i)+.10*math.sin(5*t+2*i)
                return b.at((y0+y1)/2+(y1-y0)/2*r*k*math.cos(t), (a0+a1)/2+(a1-a0)/2*r*k*math.sin(t), .012)
            sheet(f, 26, 4, g2, 0)
        for y in (-8.4, -5.4, -2.2, 1.0, 4.2, 7.4):
            b.seam(y, .011, ln)
        for s in sides():
            q = lambda a: 90-s*(90-a)
            # cockpit glazing in panes
            for a0, a1, y0, y1 in ((58, 88, -9.10, -8.32), (30, 55, -8.98, -8.12), (8, 27, -8.80, -7.95), (-14, 4, -8.95, -8.45)):
                b.patch(y0, y1, q(a0), q(a1), gl, .014, 5, 5)
            for k in range(8):
                with within(b.frame(-5.4+k*1.15, q(18), 0)):
                    cyl(.20, .035, m='steel', seg=12)
                    cyl(.155, .045, m=gl, seg=12)
            for y, l in ((-6.7, .45), (3.6, .5)):
                tube([b.at(y+x*l, q(-4+t*34), .004) for x, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))], .016, 'black', 4, 0, True)
            with within(b.frame(5.4, q(8), .02)):
                cyl(.46, .02, m='paint#c9c4b0', seg=36)
                extr(star(5, .40, .16), .03, m='paint#3a4a6a', plane='xy', b=0)
            b.sign(s, -7.0, 'C4 118', .36, 'paint#c9c4b0', -22, .014, .012)
        # wing box, wings, flaps, engines
        sculpt([slab((0, -.2, 2.0), (1.35, 2.3, .34), .3, '#7a8468')], .1, .12, 'paint', tol=.008)
        n = 0
        for s in sides():
            w = Wing((-2.3, 1.9), (-1.25, .95), 14.2, g, (0, 0, 2.05), s, .35, x0=.4, t=.15, t2=.12, round_=.05, ns=9)
            w.flap(.08, .58, .72, .012, ln)
            w.flap(.62, .95, .74, .012, ln)
            for u in (.12, .30, .46, .62, .80):
                w.rib(u, .008, ln, .06, .72, 5, (False,))
            for u0, u1, v0, v1 in ((.18, .32, .08, .62), (.55, .74, .25, .95)):
                w.patch(u0, u1, v0, v1, g2, .010, 6, 6)
            w.patch(.03, .96, .003, .05, 'rubber', .008, 14, 2)
            w.disc(.86, .45, ((.62, 'paint#c9c4b0'), (.50, 'paint#3a4a6a'), (.20, 'paint#c9c4b0')), .012)
            ball(.10, tuple(w.p(.985, .4)), 'glow'+('#4cff7a' if s > 0 else '#ff4030'), seg=12)
            for u in (.295, .575):
                q_ = w.p(u, .10)
                x, z = q_[0], q_[2]-.12
                sculpt([cone((x, -4.0, z), (x, -2.2, z-.02), .48, .60, '#7a8468'), cone((x, -2.2, z-.02), (x, .9, z+.10), .60, .16, '#7a8468'), ell((x, -3.1, z-.46), (.34, 1.05, .30), '#7a8468')], .25, .085, 'paint', tol=.006)
                torus(.42, .045, (x, -4.42, z), 'steel', axis='y', seg=26, seg2=6)
                cyl(.40, .05, (x, -4.40, z), 'black', axis='y', seg=30)
                sculpt([ell((x, -4.02, z-.50), (.24, .10, .17))], .02, .05, 'black', tol=.004)
                for k in sides():
                    tube([(x+k*.45, -2.4, z+.18), (x+k*.58, -1.9, z+.22), (x+k*.60, -1.35, z+.30)], .11, 'rust', 10, 3)
                torus(.60, .010, (x, -2.6, z-.02), ln, axis='y', seg=36, seg2=5)
                n += 1
                airscrew(1.95, 4, (x, -4.62, z), 'plastic#1f2124', 'steel', f'propeller_{n}', w=.062, spin=.17, tip='paint#e0b82a')
            # sponson with paired main wheels
            sculpt([ell((s*2.05, .10, -1.72), (.62, 2.75, .62), '#7a8468')], .1, .12, 'paint', [slab((s*2.15, .15, -2.35), (.32, 1.60, .34), .05, k=.05)], tol=.008)
            for y in (-.75, .95):
                tyre(.62, .42, (s*2.15, y+.05, -2.08), g2, holes=6)
                rod((s*2.15, y+.05, -2.08), (s*2.10, y+.05, -1.35), .09, 'chrome')
            h = Wing((9.5, 12.3), (10.8, 12.2), 5.2, g, (0, 0, 2.05), s, .10, x0=.1, t=.11, round_=.08)
            h.flap(.06, .94, .66, .010, ln)
        v = Wing((7.9, 12.1), (10.7, 12.9), 4.9, g, (0, 0, 1.75), 0, t=.115, round_=.08)
        v.flap(.06, .92, .70, .010, ln)
        hull([(x*.06, y, z) for x in sides() for y, z in ((4.9, 2.0), (8.3, 1.7), (8.6, 2.7))], g)
        for low in (False, True):
            sheet(lambda a, c: v.top(.62+.10*a, .10+.55*c, .012, low), 4, 5, 'paint#c9c4b0', 0)
            sheet(lambda a, c: v.top(.645+.05*a, .10+.55*c, .022, low), 4, 5, 'paint#a83228', 0)
        # loading ramp seams under the tail
        for y in (4.4, 6.6, 8.2):
            b.seam(y, .014, 'black', 205, 335, 18)
        for a in (212, 328):
            b.line(4.4, 8.2, a, .014, 'black')
        for y in np.linspace(4.7, 7.9, 8):
            b.seam(y, .010, ln, 222, 318, 10)
        # nose gear, radome line, aerials
        for q_ in sides():
            tyre(.45, .28, (q_*.26, -7.7, -2.24), g2)
        rod((-.26, -7.7, -2.24), (.26, -7.7, -2.24), .06, 'steel')
        rod((0, -7.7, -2.2), (0, -7.6, -1.5), .09, 'chrome')
        tube([(0, -7.55, -1.75), (0, -7.25, -1.95), (0, -7.65, -2.15)], .04, 'steel', 8, 0)
        for q_ in sides():
            box(.04, 1.4, .55, (q_*.52, -7.6, -2.18), g, (0, q_*10, 0), b=.012)
            ball(.12, (q_*.30, -9.62, -1.12), 'glow#fff4d8*1.1', s=(1, .5, 1), seg=16)
        b.seam(-9.55, .012, 'black')
        b.patch(-10.28, -9.58, 0, 359.9, 'plastic#2c3028', .030, 12, 44)
        rod((0, -5.6, 2.02), (0, 10.6, 5.9), .010, 'steel', seg=5)
        for y in (-5.6, -1.9):
            hull([(x*.03, y+a, 2.0+k) for x in sides() for a, k in ((-.3, 0), (.3, 0), (.1, .42), (.3, .42))], g2)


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
