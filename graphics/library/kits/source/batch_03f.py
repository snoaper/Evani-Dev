"""Batch 3: shops and birds."""
from batch_03_parts import *  # noqa: F401,F403


# ---- shops
SH = 'tycoon city-builder life-sim open-world-crime-sandbox'
for name, words, kw in (
    ('cafe-corner-coffee', 'coffee restaurant', dict(wall='brick#8a5a44', sign='enamel#3a2a20', awn=('cloth#3f6f5a', 'cloth#efe6d2'), front='enamel#2f4a40')),
    ('bookshop-old-town', 'books store', dict(wall='brick#9a6a50', floors=2, sign='enamel#5a2430', awn=None, front='mahogany', w=5.5)),
    ('flower-shop-pastel', 'florist plants store', dict(wall='plaster#f3d9dc', sign='enamel#7aa88a', awn=('cloth#f0a8b8', 'cloth#fdf6ee'), front='white')),
    ('toy-store-bright', 'toys store', dict(wall='plaster#f0c84a', floors=2, sign='enamel#d83a3a', awn=('cloth#2f7fd0', 'cloth#f6e04a'), front='enamel#2f9a9a')),
    ('barber-shop-pole', 'hair salon', dict(wall='brick#b0a59a', sign='enamel#24365a', awn=('cloth#c42a30', 'cloth#f4f1ea'), front='enamel#24365a', w=4.6)),
    ('pharmacy-green-cross', 'chemist medical store', dict(wall='plaster#e8efe9', sign='enamel#1f8a5a', awn=None, front='white', floors=2)),
    ('butcher-shop', 'meat store', dict(wall='marble#e8e4da', sign='enamel#8a2424', awn=('cloth#8a2424', 'cloth#f4efe6'), front='enamel#e8e4da')),
    ('ice-cream-parlour', 'gelato dessert store', dict(wall='plaster#a8ddd6', sign='enamel#ee7fa0', awn=('cloth#ee9ab4', 'cloth#fbf4e8'), front='white', w=5)),
    ('arcade-neon', 'games amusement', dict(wall='plaster#2f2848', sign='plastic#181522', awn=None, front='black', trim='plastic#3f3860', w=7, floors=2, up=3)),
    ('grocery-minimart', 'supermarket convenience store', dict(wall='concrete#d2d0c6', sign='enamel#e07a24', awn=('cloth#3f9a4a', 'cloth#f4f1e4'), front='steel', w=8, d=6, stripes=12))):
    def mk(name=name, kw=kw):
        t = shop(**kw)
        w, d = kw.get('w', 6), kw.get('d', 5)
        y = -d/2-.16
        word = dict(zip(('cafe', 'book', 'flow', 'toy-', 'barb', 'phar', 'butc', 'ice-', 'arca', 'groc'), ('CAFE', 'BOOKS', 'FLOWERS', 'TOYS', 'BARBER', 'PHARMACY', 'BUTCHER', 'GELATO', 'ARCADE', 'GROCERY')))[name[:4]]
        if name != 'arcade-neon':
            text(word, .3, (0, y+.02, 3.05), 'gold' if word in ('BOOKS', 'CAFE', 'BARBER') else 'white')
        if name == 'cafe-corner-coffee':
            for x in (-1.9, -.3):
                cyl(.03, .7, (x, y-1.6, 0), 'blackiron'); cyl(.22, .03, (x, y-1.6, 0), 'blackiron'); cyl(.36, .03, (x, y-1.6, .7), 'marble', seg=24)
                for s in sides():
                    with at(x+s*.62, y-1.6, 0):
                        cyl(.18, .04, (0, 0, .43), 'oak', seg=18)
                        for i in ring(4, .13, 45):
                            rod((0, 0, .43), (.05, 0, 0), .012, 'blackiron')
            with at(0, 0, t):
                lathe([(0, 0), (.45, 0), (.62, .9), (.58, .9), (.42, .06), (0, .06)], (0, -d/2+.9, .2), 'ceramic', 28)
                cyl(.55, .03, (0, -d/2+.9, .95), 'liquid#5a3520', seg=28)
                torus(.25, .07, (.68, -d/2+.9, .65), 'ceramic', axis='y', seg=20)
        elif name == 'bookshop-old-town':
            for i in range(14):
                box(.1, .3, rand(.3, .45), (-w*.42+i*.2, y+.0, .82), 'leather'+pick('#8a2f2a', '#2f5a4a', '#c8a04a', '#2f4a7a'))
            with at(w*.42, y-.35, 2.4):
                box(.05, .5, .05, (0, .2, .5), 'blackiron'); box(.06, .62, .42, m='mahogany'); box(.07, .5, .3, (0, 0, .06), 'paper')
        elif name == 'flower-shop-pastel':
            for i in range(6):
                x = -w*.42+i*.62
                cup(.17, .3, .02, (x, y-.75, 0), 'steel', r2=.2)
                foliage([((x, y-.75, .48), 0)], .2, 34, .13, .06)
                for k in range(9):
                    ball(.05, (x+rand(-.18, .18), y-.75+rand(-.18, .1), rand(.48, .7)), 'leaf'+('#e84a6a', '#f4d03a', '#f8f4ee', '#b06ad0', '#f08a3a', '#e84a6a')[i], s=(1, 1, .7), seg=8, rows=5)
        elif name == 'toy-store-bright':
            with at(0, 0, t):
                for x, z, c in ((-.6, .2, '#d83a3a'), (.1, .2, '#2f7fd0'), (-.25, .8, '#3fa84a')):
                    box(.6, .6, .6, (x, -1.6, z), 'gloss'+c, b=.05)
                ball(.45, (1.1, -1.6, .65), 'gloss#f0a820', seg=24)
                torus(.45, .03, (1.1, -1.6, .65), 'white', seg=28)
        elif name == 'barber-shop-pole':
            with at(-w*.46, y-.15, 1.2):
                cyl(.1, .08, m='chrome'); cyl(.1, .08, (0, 0, .98), 'chrome'); ball(.09, (0, 0, 1.12), 'gloss#f4f1ea')
                cyl(.075, .9, (0, 0, .08), 'gloss#f4f1ea')
                for k, c in enumerate(('#c42a30', '#24509a')):
                    tube([(.07*math.cos(a+k*math.pi), .07*math.sin(a+k*math.pi), .1+.86*a/12) for a in np.linspace(0, 12, 40)], .018, 'gloss'+c, 6, 0)
        elif name == 'pharmacy-green-cross':
            for q in ((.22, .7), (.7, .22)):
                box(q[0], .14, q[1], (w*.36, y-.0, 4.6-q[1]/2), 'glow#2fe07a*1.2' if q[0] < .5 else 'glow#2fe07b*1.2', b=.01) if q[0] < .5 else [box(.24, .14, .22, (w*.36+s*.23, y, 4.49), 'glow#2fe07a*1.2', b=.01) for s in sides()]
        elif name == 'butcher-shop':
            with at(0, 0, t):
                sdf([((-.6, 0, .8), (.45, 0, .85), .42, .36, '#e89a94'), ((.6, 0, 1.0), None, (.3, .26, .28), 0, '#e89a94'), ((.8, 0, .93), (.98, 0, .92), .13, .12, '#d87f7a')]+[((x, y_*.2, .5), (x, y_*.2, .1), .11, .08, '#e89a94') for x in (-.7, .35) for y_ in sides()], .06, 44, 'gloss', at_=(0, -1.8, .15))
        elif name == 'ice-cream-parlour':
            with at(0, -1.7, t):
                lathe([(0, 0), (.08, 0), (.5, 1.2), (0, 1.2)], (0, 0, .15), 'food#d8a45a', 24)
                blob(.55, (0, 0, 1.55), 'gloss#f6a8bc', (1, 1, .9), n=.06, freq=3)
                blob(.42, (0, 0, 2.15), 'gloss#fbf1d8', (1, 1, .9), n=.06, freq=3)
                ball(.12, (0, 0, 2.58), 'gloss#c8222a')
        elif name == 'arcade-neon':
            text(word, .32, (0, y+.02, 3.04), 'glow#ff4ac0*1.4')
            for z, c in ((3.75, '#3fe0ff'), (6.3, '#ff4ac0')):
                tube([(-w/2-.1, d/2, z), (-w/2-.1, y+.1, z), (w/2+.1, y+.1, z), (w/2+.1, d/2, z)], .04, f'glow{c}*1.4', 7, 0)
            with at(0, y+.02, 7.1):
                box(1.6, .2, .9, m='gloss#2fe08a', b=.05)
                for q in ((-.45, .5), (.45, .5)):
                    box(.22, .24, .22, (q[0], 0, q[1]), 'black')
                for k in range(4):
                    box(.22, .2, .3, (-.6+k*.4, 0, -.28), 'gloss#2fe08a')
                for s in sides():
                    box(.2, .2, .3, (s*.45, 0, .88), 'gloss#2fe08a')
        elif name == 'grocery-minimart':
            for i in range(5):
                x = -w*.43+i*.95
                box(.85, .55, .5, (x, y-.65, 0), 'pine')
                for k in range(12):
                    ball(.09, (x-.3+(k % 4)*.2, y-.82+(k//4)*.17, .52+rand(0, .05)), 'gloss'+('#d8322a', '#f0942a', '#6fae3a', '#f0d03a', '#8a3a7a')[i], seg=10, rows=7)
            box(1.6, 1.2, .9, (1.6, .8, t), 'gunmetal'); cyl(.4, .1, (1.6, .8, t+.9), 'black')
    asset('buildings', name, SH, 'shop storefront '+words)(mk)


# ---- birds
BD = 'open-world-adventure virtual-pet walking-sim'
for name, words, gen, kw in (
    ('rooster-farmyard', 'chicken farm', BD+' farming-sim', dict(L=.36, H=.3, body=.095, neck=(.05, .16), head=.042, beak=(.045, .014), coat='#b5532a', belly='#8a3a20', cap='#d8a03a', wing='#7a3420', tail=(.2, .1, 1.0), leg=(.1, .009), neck_r=.62, fan=6, spread=5, wing_m='cloth')),
    ('mallard-duck', 'water farm pond', BD+' farming-sim', dict(L=.4, H=.17, body=.09, neck=(.05, .13), head=.045, beak=(.06, .02), coat='#a59c8c', belly='#d8d2c6', cap='#1f6a45', wing='#6a5f52', tail=(.12, .08, .5), leg=(.1, .008), tilt=8, web=True, bm='gloss#d8b02a')),
    ('emperor-penguin', 'antarctic snow ice', BD+' endless-runner', dict(L=.75, H=.46, body=.2, neck=(.05, .22), head=.095, beak=(.12, .02), coat='#23272e', belly='#f6f1e2', cap='#1b1e24', wing='#23272e', tail=(.12, .08, -.1), leg=(.05, .018), lm='skin#3a3436', tilt=84, web=True, eye=.014, bm='gloss#3a3038', neck_r=.75, fan=3, wing_l=.62)),
    ('flamingo-pink', 'tropical lagoon', BD, dict(L=.42, H=.82, body=.12, neck=(.1, .02), head=.02, beak=(.02, .01), coat='#f08a9a', wing='#e8607a', tail=(.14, .1, 0), leg=(.1, .01), lm='skin#e88a8a', tilt=12, web=True, eye=0)),
    ('toucan-tropical', 'jungle rainforest', BD, dict(L=.36, H=.2, body=.08, neck=(.03, .09), head=.05, beak=(.03, .02), coat='#1d1f24', belly='#f4e8b0', wing='#1d1f24', tail=(.18, .06, -.1), leg=(.08, .008), lm='skin#4f7fa8', tilt=40, eye=.01)),
    ('bald-eagle-perched', 'raptor mountain', BD+' flight', dict(L=.6, H=.42, body=.13, neck=(.05, .16), head=.062, beak=(.07, .024), coat='#4a3324', cap='#f4f1ea', wing='#3a271b', tail=(.24, .12, -.1), leg=(.1, .018), tilt=52, hook=True, eye=.011, wing_l=1.05)),
    ('raven-black', 'crow gothic horror', BD+' survival-horror', dict(L=.42, H=.24, body=.085, neck=(.08, .08), head=.055, beak=(.1, .026), coat='#23242e', tail=(.2, .07, -.05), leg=(.1, .008), lm='skin#26262a', bm='gloss#1c1c20', tilt=28, eye=.008)),
    ('parrot-scarlet-macaw', 'jungle pirate tropical', BD, dict(L=.42, H=.34, body=.085, neck=(.03, .1), head=.055, beak=(.055, .024), coat='#d0261f', wing='#2458b8', tail=(.42, .06, -.55), leg=(.06, .01), lm='skin#5a5650', bm='gloss#ece4d0', tilt=62, hook=True, eye=.009, fan=5)),
    ('swan-white', 'lake water', BD, dict(L=.8, H=.2, body=.17, neck=(.1, .05), head=.03, beak=(.02, .01), coat='#f6f5f0', wing='#ffffff', tail=(.2, .14, .5), leg=(0, 0), tilt=6, eye=0)),
    ('peacock-displaying', 'garden royal', BD, dict(L=.5, H=.38, body=.11, neck=(.08, .26), head=.038, beak=(.04, .01), coat='#1f58b0', belly='#17407f', wing='#8a7a5a', tail=(.16, .1, 0), leg=(.1, .01), lm='skin#8a8078', tilt=26, neck_r=.42))):
    def animal(name=name, kw=kw):
        n, e = bird(**kw)
        if name == 'rooster-farmyard':
            for i in range(5):
                ball(.02, (0, n[1]-.03+i*.017, n[2]+.045+.012*math.sin(i*.8)), 'skin#d0201f', s=(.3, .8, 1.2), seg=8, rows=6)
            for s in sides():
                ball(.018, (s*.012, n[1]-.045, n[2]-.05), 'skin#d0201f', s=(.4, .7, 1.4), seg=8, rows=6)
            for i in range(7):
                q = (i-3)*.016
                tube([(q*.4, .13, .3), (q, .24, .46-abs(i-3)*.01), (q*1.6, .34, .42-.02*abs(i-3)), (q*2, .37, .3)], [.012, .02, .016, .003], 'cloth'+pick('#1f4a3f', '#23405a', '#2a2f3a'), 6, flat=.3)
        elif name == 'mallard-duck':
            torus(.036, .007, (0, n[1]+.022, n[2]-.055), 'fur#f4f1ea', rot=(20, 0, 0), seg=18, seg2=7)
        elif name == 'emperor-penguin':
            sdf([((0, -.062, .43), None, (.165, .17, .3), 0, '#f6f1e2')], .01, 30, 'fur')
            for s in sides():
                ball(.034, (s*.068, n[1]+.0, n[2]-.03), 'fur#f0b43a', s=(.5, .9, 1.4), seg=12, rows=8)
        elif name == 'flamingo-pink':
            q = [(0, -.13, .86), (0, -.26, .9), (0, -.27, 1.06), (0, -.15, 1.18), (0, -.17, 1.33), (0, -.27, 1.36)]
            tube(q, [.045, .034, .027, .024, .024, .03], 'fur#f08a9a', 12, 6)
            ball(.043, (0, -.28, 1.355), 'fur#f08a9a', s=(.8, 1.2, .9))
            tube([(0, -.31, 1.35), (0, -.36, 1.335), (0, -.385, 1.28)], [.022, .019, .004], 'gloss#f4e4d8', 9)
            tube([(0, -.366, 1.325), (0, -.386, 1.278)], [.016, .003], 'black', 9, 0)
            for s in sides():
                ball(.007, (s*.033, -.3, 1.365), 'gloss#f0d83a', seg=8, rows=6)
        elif name == 'toucan-tropical':
            b = n+[0, -.04, .0]
            tube([tuple(b), tuple(b+[0, -.07, .012]), tuple(b+[0, -.14, -.004]), tuple(b+[0, -.175, -.05])], [.032, .034, .025, .004], 'gloss#f0962a', 12, flat=1.45)
            tube([tuple(b+[0, -.13, .0]), tuple(b+[0, -.158, -.018]), tuple(b+[0, -.178, -.055])], [.0275, .02, .004], 'black', 12, 3, flat=1.45)
            for s in sides():
                ball(.019, (s*.034, n[1]-.02, n[2]+.012), 'skin#5fb0e0', s=(.5, 1, 1), seg=12, rows=8)
            rod((-.25, 0, .012), (.25, 0, .012), .02, 'bark')
        elif name == 'bald-eagle-perched':
            rod((-.4, 0, -.03), (.4, .02, -.03), .045, 'bark')
        elif name == 'parrot-scarlet-macaw':
            for s in sides():
                ball(.026, (s*.034, n[1]-.02, n[2]+.004), 'fur#f4ece0', s=(.6, 1, 1.1), seg=12, rows=8)
                for i in range(4):
                    leaf(.12, .035, (s*.083, -.0+.01*i, .4-i*.012), 'cloth#f0c42a', (0, 64, 90), t=.002)
            rod((-.2, 0, -.012), (.2, 0, -.012), .02, 'walnut')
        elif name == 'swan-white':
            q = [(0, -.22, .24), (0, -.4, .3), (0, -.42, .5), (0, -.3, .66), (0, -.33, .8), (0, -.43, .82)]
            tube(q, [.085, .055, .038, .032, .032, .036], 'fur#f6f5f0', 14, 6)
            ball(.046, (0, -.45, .815), 'fur#f6f5f0', s=(.85, 1.3, .9))
            rod((0, -.49, .81), (0, -.58, .78), .021, 'gloss#e8842a', .011)
            ball(.014, (0, -.505, .83), 'black')
            for s in sides():
                ball(.007, (s*.034, -.48, .825), 'black', seg=8, rows=6)
        elif name == 'peacock-displaying':
            for r, k in ((.95, 19), (.76, 15), (.57, 12), (.4, 8)):
                for i in range(k):
                    a = math.radians(-82+164*i/(k-1))
                    y = .2+.06*(1-r)
                    p = np.array([math.sin(a)*r, y, .34+math.cos(a)*r])
                    rod((math.sin(a)*.1, y-.02, .38), tuple(p), .004, 'leaf#6a8a3a', seg=4)
                    with at(*p, rot=(0, math.degrees(a), 0)):
                        ball(.062, (0, 0, 0), 'leaf#3f8a4a', s=(.75, .08, 1.15), seg=10, rows=7)
                        ball(.036, (0, -.004, .01), 'gloss#c8963a', s=(.8, .1, 1), seg=10, rows=6)
                        ball(.024, (0, -.006, .012), 'gloss#1f7fb8', s=(.8, .12, 1), seg=10, rows=6)
                        ball(.013, (0, -.0075, .014), 'gloss#1c2f6a', s=(.8, .14, 1), seg=8, rows=5)
            for i in range(5):
                q = (i-2)*.013
                rod((0, n[1], n[2]+.03), (q, n[1]+.01, n[2]+.09), .0015, 'leaf#2f6a9a', seg=4)
                ball(.007, (q, n[1]+.01, n[2]+.092), 'gloss#1f7fb8', seg=6, rows=5)
    asset('creatures', name, gen, 'bird '+words)(animal)
