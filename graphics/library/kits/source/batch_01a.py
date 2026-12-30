"""Batch 1: fantasy and science fiction."""
from batch_01_kit import *  # noqa: F401,F403


# ---- fantasy
@asset('fantasy', 'knight-longsword', RPG, 'weapon melee blade')
def _():
    fuller_blade(.92, .052, .0075, at_=(0, 0, .262))
    # langets and a flared, waisted crossguard
    for s in sides():
        extr([(-.013, 0), (.013, 0), (.011, .045), (0, .062), (-.011, .045)], .0022, (0, s*.0046, .258), 'brass', 'xz', b=.0008)
        loft([[(s*x, .0095*k*math.cos(a), .247-.022*(x/.1)**2+.0115*k*math.sin(a)) for a in np.radians(np.arange(0, 360, 30))]
              for x, k in ((0, 1.25), (.014, 1.25), (.02, .95), (.05, .78), (.082, .82), (.094, 1.0))], 'brass', soft=40)
        lathe([(0, 0), (.009, .001), (.0125, .006), (.0135, .012), (.0105, .018), (.007, .021), (.0085, .024), (.005, .029), (0, .03)],
              (s*.093, 0, .228), 'brass', 24, (0, s*78, 0))
        for i in range(3):
            torus(.0088, .0011, (s*(.03+i*.006), 0, .246-.022*((.03+i*.006)/.1)**2), 'gold', axis='x', seg=20, seg2=6)
        ball(.0062, (0, s*.0125, .247), 'gem#8e1326', s=(1, .6, 1), seg=16)
        torus(.0066, .0013, (0, s*.0118, .247), 'gold', axis='y', seg=20, seg2=6)
    # leather over cord, with a twisted wire riser between two ferrules
    lathe([(0, 0), (.0118, 0), (.0135, .03), (.0145, .075), (.0132, .12), (.0122, .158), (0, .158)], (0, 0, .076), 'leather~.5#3d2417', 28, sm=4)
    z = np.linspace(0, 1, 150)
    for o, r, m in ((0, .0021, 'leather~.5#53321f'), (.5, .0008, 'gold')):
        a = (z*11+o)*TAU
        rr = np.interp(z, [0, .2, .5, .8, 1], [.0118, .0135, .0147, .0132, .0122])
        tube(np.c_[rr*np.cos(a), rr*np.sin(a), .078+z*.154], r, m, 6, 0)
    for q in (.072, .231):
        lathe([(0, 0), (.0135, 0), (.0152, .002), (.0135, .004), (.0152, .006), (.0135, .008), (0, .008)], (0, 0, q), 'brass', 28)
    # wheel pommel with a set stone on both faces and a peened tang
    lathe([(0, -.0125), (.0125, -.0125), (.0165, -.0095), (.024, -.0075), (.0285, -.003), (.0285, .003), (.024, .0075), (.0165, .0095), (.0125, .0125), (0, .0125)],
          (0, 0, .043), 'brass', 40, axis='y')
    for s in sides():
        torus(.0118, .0014, (0, s*.0125, .043), 'gold', axis='y', seg=28, seg2=6)
        ball(.0098, (0, s*.0115, .043), 'gem#8e1326', s=(1, .5, 1), seg=20)
    lathe([(0, 0), (.0085, 0), (.0095, .006), (.0115, .012), (0, .012)], (0, 0, .066), 'brass', 24)
    lathe([(0, 0), (.004, .0008), (.0055, .004), (.004, .008), (0, .008)], (0, 0, .0085), 'steel', 16)


@asset('fantasy', 'battle-axe-double', RPG, 'weapon melee two-handed')
def _():
    tube([(0, 0, 0), (0, 0, .5), (0, 0, 1.1)], [.017, .015, .018], 'walnut', 10)
    grip(.02, .22, (0, 0, .12), 'leather#3e2a1c', 11)
    cyl(.022, .05, (0, 0, 0), 'iron')
    for s in sides():
        o = np.array([(0, -.06), (.08, -.05), (.15, -.15), (.2, -.07), (.215, 0), (.2, .07), (.15, .15), (.08, .05), (0, .06)])
        extr(o*[s, 1], .014, (s*.012, 0, .93), 'steel', b=.005)
        extr(o*[s*.62, .5], .024, (s*.02, 0, .93), 'blackiron', b=.004)
    cyl(.031, .14, (0, 0, .86), 'blackiron', seg=12)
    blade([(.02, 0), (.014, .08), (0, .14)], .02, 'steel', (0, 0, 1.09))


@asset('fantasy', 'round-shield-viking', RPG, 'armour defence')
def _():
    with at(0, 0, .42, (90, 0, 0)):
        for i in range(7):
            x0, x1 = -.418+i*.1194, -.418+(i+1)*.1194-.004
            xs = np.linspace(x0, x1, 5)
            h = np.sqrt(np.maximum(.42**2-xs**2, .0004))
            extr(np.vstack([np.c_[xs, -h], np.c_[xs, h][::-1]]), .016, (0, 0, 0), 'wood#8f2f28' if i % 2 else 'wood#d2b27c', 'xy', grain='y')
        torus(.42, .014, (0, 0, .008), 'iron', seg=40, seg2=8)
        ball(.1, (0, 0, .01), 'steel', s=(1, 1, .8), lo=0, seg=24)
        pipe(.125, .095, .012, (0, 0, .014), 'iron')
        for i in ring(8, .112):
            ball(.008, (0, 0, .026), 'brass', seg=8, rows=5)
        for i in ring(14, .42):
            box(.05, .03, .012, (-.02, 0, .013), 'iron')
        box(.7, .05, .02, (0, 0, -.02), 'oak')
        tube([(0, -.06, -.02), (0, -.03, -.06), (0, .03, -.06), (0, .06, -.02)], .012, 'leather')


@asset('fantasy', 'recurve-bow', RPG+' 3d-action-adventure', 'weapon ranged archery')
def _():
    p = [(.12, 0, .02), (.05, 0, .1), (0, 0, .3), (.03, 0, .55), (.05, 0, .7), (.03, 0, .85), (0, 0, 1.1), (.05, 0, 1.3), (.12, 0, 1.38)]
    tube(p, [.006, .009, .014, .017, .02, .017, .014, .009, .006], 'walnut', 8, 6, flat=1.5)
    grip(.024, .16, (.047, 0, .62), 'leather#7a2f22', 8)
    rod((.115, 0, .03), (.115, 0, 1.37), .0018, 'paper', seg=6)
    for z in (.08, 1.32):
        torus(.011, .004, (.07, 0, z), 'gold', (0, 30 if z < 1 else -30, 0), 12, 6)
    for z in (.36, .42, .98, 1.04):
        cyl(.0185, .012, (.005, 0, z), 'gold', seg=12)


@asset('fantasy', 'wizard-staff-crystal', RPG+' mmorpg-lite', 'magic weapon caster')
def _():
    w = 'wood#5b4028'
    tube([(0, 0, 0), (.01, 0, .5), (-.012, .008, .9), (0, 0, 1.45)], [.016, .02, .018, .026], w, 9, 8)
    for i in ring(4, .018):
        tube([(0, 0, 1.42), (.07, .02, 1.5), (.075, .03, 1.62), (.015, .02, 1.73)], [.013, .011, .008, .002], w, 7)
    crystal(.042, .2, (0, 0, 1.47), 'glow#4fd2ff')
    crystal(.02, .1, (.03, 0, 1.45), 'gem#2f8fe0', (0, 28, 0))
    for z in (.62, .68, 1.38):
        torus(.024, .005, (0, 0, z), 'gold', seg=16, seg2=6)
    tube([(.02, -.022, 1.36), (.05, -.05, 1.25), (.045, -.05, 1.12)], .004, 'cloth#6a3aa0', 5)
    leaf(.12, .05, (.045, -.05, 1.14), 'cloth#6a3aa0', (0, 85, 20), t=.002)


@asset('fantasy', 'treasure-chest-ironbound', RPG+' action-roguelite', 'loot container opens')
def _():
    iron = 'iron#3a3c41'

    def plank(w, d, h, at_, grain):
        k = rand(.72, 1.08)
        n = len(S.parts)
        box(w, d, h, at_, 'oak', rot=(rand(-.35, .35), rand(-.25, .25), 0), b=.0045, grain=grain)
        S.parts[n].tint = np.full((len(S.parts[n].V), 3), k)*[1, rand(.95, 1), rand(.86, .98)]

    def nail(p, r, rot=(0, 0, 0)):
        with at(*p, rot=rot):
            lathe([(0, 0), (r*1.25, 0), (r*1.2, r*.2), (r*.95, r*.55), (r*.5, r*.85), (0, r*.95)], m='iron#5b5d63', seg=10, soft=60)
    box(.8, .44, .03, (0, 0, .045), 'walnut')
    for s in sides():
        for i in range(4):
            plank(.85, .028, .102, (0, s*.234, .045+i*.105), 'x')
            plank(.028, .44, .102, (s*.411, 0, .045+i*.105), 'y')
        for x in (-.28, .28):
            extr([(-.032, 0), (.032, 0), (.03, .375), (.018, .398), (0, .42), (-.018, .398), (-.03, .375)], .009, (x, s*.2525, .042), iron, 'xz', b=.002)
            for z in (.075, .155, .235, .315, .385):
                nail((x, s*.257, z), .0095, (-s*90, 0, 0))
        # corner irons that wrap both faces, with feet
        for y in sides():
            box(.075, .009, .44, (s*.392, y*.2525, .03), iron, b=.002)
            box(.009, .07, .44, (s*.4295, y*.2215, .03), iron, b=.002)
            for z in (.07, .19, .31, .43):
                nail((s*.385, y*.257, z), .0085, (-y*90, 0, 0))
                nail((s*.434, y*.212, z), .0085, (0, s*90, 0))
            lathe([(0, 0), (.026, 0), (.034, .012), (.034, .022), (.026, .034), (0, .034)], (s*.392, y*.215, 0), iron, 20)
        for z in (.05, .43):
            box(.86, .008, .036, (0, s*.2505, z), iron, b=.002)
            box(.008, .45, .036, (s*.4275, 0, z), iron, b=.002)
        # drop handles on cast plates
        extr(soften([(-.075, -.02), (-.05, .035), (0, .05), (.05, .035), (.075, -.02), (0, -.038)], .02), .009, (s*.4305, 0, .285), iron, 'yz', b=.002)
        for y in sides():
            pipe(.013, .0068, .014, (s*.444, y*.045, .29), iron, axis='y')
            nail((s*.435, y*.024, .30), .007, (0, s*90, 0))
        a = np.radians(np.linspace(0, 180, 13))
        tube([(s*(.446+.012*math.sin(t)), .045*math.cos(t)*1.0, .29-.075*math.sin(t)) for t in a], [.0062, .0068, .0095, .0068, .0062], 'iron#5b5d63', 12, 0)
    # lock: cast plate, keyhole, hasp staple
    extr(soften([(-.06, .115), (-.066, .03), (-.03, -.02), (0, -.045), (.03, -.02), (.066, .03), (.06, .115)], .014), .008, (0, -.2535, .315), 'brass', 'xz', b=.0025)
    extr(soften([(-.049, .104), (-.054, .034), (-.026, -.01), (0, -.03), (.026, -.01), (.054, .034), (.049, .104)], .012), .004, (0, -.2582, .315), 'bronze', 'xz', b=.001)
    lathe([(0, 0), (.021, 0), (.021, .003), (.016, .0065), (.0115, .0065), (.0105, .003), (0, .003)], (0, -.2595, .345), 'brass', 28, (90, 0, 0))
    cyl(.0052, .004, (0, -.2625, .348), 'black', axis='y', seg=16)
    extr([(-.0022, 0), (.0022, 0), (.0038, -.013), (-.0038, -.013)], .004, (0, -.2625, .348), 'black', 'xz', b=0)
    for x in sides():
        for z in (.33, .405):
            nail((x*.045, -.258, z+.01), .0055, (90, 0, 0))
    with node('lid', 0, .25, .468):
        with at(0, -.25, 0):
            def arch(k, n=33, a=0., b=180.):
                t = np.radians(np.linspace(a, b, n))
                return np.c_[(.247+k)*np.cos(t), (.185+k)*np.sin(t)]
            for i in range(9):
                a0, a1 = 20*i+.35, 20*i+19.65
                o = np.vstack([arch(0, 5, a0, a1), arch(-.028, 5, a1, a0)])
                k = rand(.74, 1.08)
                p = extr(o, .85+rand(-.004, .004), (0, 0, 0), 'oak', 'yz', b=.004, grain='x')
                p.tint = np.full((len(p.V), 3), k)*[1, rand(.95, 1), rand(.86, .98)]
            for x in sides():
                for j in range(3):
                    z0, z1 = j*.056, (j+1)*.056-.002
                    y0, y1 = .218*math.sqrt(max(1-(z0/.158)**2, 0)), .218*math.sqrt(max(1-(z1/.158)**2, .0))
                    if j == 2:
                        y1 = max(y1, .03)
                    extr([(-y0, z0), (y0, z0), (y1, min(z1, .155)), (-y1, min(z1, .155))], .026, (x*.404, 0, 0), 'oak', 'yz', b=.003, grain='y')
                extr(np.vstack([arch(.004, 33), arch(-.034, 33)[::-1]]), .010, (x*.4275, 0, 0), iron, 'yz', b=.002)
                for t in np.radians(np.linspace(14, 166, 8)):
                    nail((x*.4325, .232*math.cos(t), .170*math.sin(t)), .0075, (0, x*90, 0))
            for x in (-.392, -.28, .28, .392):
                w = .064 if abs(x) < .3 else .075
                extr(np.vstack([arch(.0085, 41), arch(-.001, 41)[::-1]]), w, (x, 0, 0), iron, 'yz', b=.002)
                for t in np.linspace(12, 168, 9):
                    q = math.radians(t)
                    nm = math.degrees(math.atan2(math.sin(q)/.193, math.cos(q)/.255))
                    nail((x, .255*math.cos(q), .193*math.sin(q)), .009, (nm-90, 0, 0))
            for s in sides():
                box(.86, .008, .034, (0, s*.2515, 0), iron, b=.002)
            # hasp over the lock
            extr(soften([(-.02, -.075), (-.024, .03), (.024, .03), (.02, -.075), (0, -.092)], .008), .007, (0, -.2665, .0), 'brass', 'xz', b=.002)
            for z in (.006, .021):
                nail((0, -.27, z), .006, (90, 0, 0))
    for x in (-.28, .28):
        cyl(.0105, .09, (x, .262, .468), 'iron#5b5d63', axis='x', seg=16)


@asset('fantasy', 'health-potion-round', RPG+' action-roguelite', 'consumable flask red')
def _():
    lathe([(0, 0), (.035, 0), (.058, .02), (.066, .05), (.055, .085), (.025, .108), (.018, .12), (.018, .145), (.024, .15), (.02, .155), (.014, .15)],
          m='glass#f2c9c9', seg=28, sm=4)
    lathe([(0, .004), (.032, .004), (.054, .022), (.0615, .05), (.054, .078), (0, .078)], m='liquid#d3202c', seg=24)
    cyl(.0145, .035, (0, 0, .137), 'wood#c49a68', r2=.017, seg=14)
    torus(.0205, .004, (0, 0, .122), 'rope', seg=18, seg2=6)
    extr([(-.018, -.014), (.018, -.014), (.018, .01), (0, .02), (-.018, .01)], .002, (.022, -.052, .1), 'paper', rot=(-30, 8, 10))
    for x, z, r in ((-.02, .05, .005), (.01, .035, .004), (.02, .06, .006)):
        ball(r, (x, -.045, z), 'glow#ff8d86', seg=8, rows=6)


@asset('fantasy', 'spellbook-lectern', RPG+' escape-room-and-hidden-object', 'open book magic tome stand')
def _():
    lathe([(0, 0), (.22, 0), (.22, .03), (.17, .05), (.09, .09), (.05, .14), (.045, .5), (.06, .56), (.045, .62), (.05, .85), (.09, .95), (0, .95)],
          m='walnut', seg=20)
    for i in ring(3, .2, 30):
        ball(.04, (0, 0, .02), 'walnut', seg=12, rows=8)
    with at(0, 0, 1.0, (35, 0, 0)):
        box(.62, .44, .025, (0, 0, 0), 'walnut')
        box(.62, .025, .04, (0, -.21, .02), 'walnut')
        box(.54, .36, .012, (0, .01, .025), 'leather#5a1f3c')

        def page(x):
            return .045+.035*math.sin(x/.245*2.6)*(1-.4*x/.245)
        for s in sides():
            sheet(lambda u, v: (s*(.005+.245*u), -.16+.34*v, page(.245*u)), 10, 1, 'paper', .022)
            for i in range(8):
                w = rand(.12, .19)
                y = .14-i*.036
                sheet(lambda u, v: (s*(.12-w/2+w*u), y+.007*v, page(.115-w/2+w*u)+.0118), 6, 1, 'cloth#3a2a22', 0)
        box(.015, .42, .003, (.01, -.05, .058), 'cloth#c02a3a')


@asset('fantasy', 'stone-rune-altar', RPG+' god-game', 'shrine ritual')
def _():
    for w, d, z in ((1.9, 1.2, 0), (1.6, .95, .14)):
        box(w, d, .14, (0, 0, z), 'stone', b=.025)
    for x in sides():
        box(.34, .62, .52, (x*.46, 0, .28), 'granite', b=.03, taper=.88)
        for z in (.36, .5, .64):
            box(.12, .01, .025, (x*.46, -.3+(z-.28)*.07, z), 'glow#38e0c0', b=.003)
            box(.025, .012, .1, (x*.46+rand(-.05, .05), -.296+(z-.28)*.07, z-.03), 'glow#38e0c0', b=.003)
    box(1.5, .82, .13, (0, 0, .8), 'stone#9c988e', b=.03)
    torus(.23, .012, (0, 0, .932), 'glow#38e0c0', seg=36, seg2=6)
    for i in ring(6, .23):
        box(.09, .014, .006, (-.06, 0, .93), 'glow#38e0c0', b=.002)
    cup(.13, .09, .02, (0, 0, .93), 'bronze', r2=.17)
    for x, y in ((-.62, .25), (-.55, -.24), (.63, -.2)):
        h = rand(.08, .16)
        cyl(.03, h, (x, y, .93), 'wax', seg=12, r2=.026)
        flame(.05, .012, (x, y, .93+h), 1)


@asset('fantasy', 'goblin-raider', RPG+' tower-defense', 'enemy creature character')
def _():
    g, d, l = '#5f8a38', '#3f6227', '#86a654'
    sk = 'skin'
    head = [((0, 0, .90), None, (.118, .118, .105), 0, g), ((0, -.055, .855), None, (.092, .085, .068), 0, g), ((0, .035, .90), None, (.105, .098, .1), 0, d),
            ((0, -.105, .800), None, (.060, .044, .026), 0, g), ((0, -.112, .845), None, (.056, .036, .018), 0, g), ((0, -.122, .915), (0, -.182, .868), .022, .02, g), ((0, -.182, .868), (0, -.206, .836), .021, .012, l),
            ((0, .005, .80), (0, .022, .70), .045, .056, g), ((0, -.078, .782), None, (.040, .034, .024), 0, g)]
    for s in sides():
        head += [((s*.012, -.118, .937), (s*.082, -.085, .957), .019, .015, d), ((s*.062, -.092, .872), None, (.032, .026, .024), 0, l),
                 ((s*.017, -.176, .855), None, (.0125, .014, .011), 0, g), ((s*.05, -.085, .822), (s*.02, -.128, .819), .018, .013, g),
                 ((s*.095, .012, .905), (s*.19, .045, .945), .030, .022, g), ((s*.19, .045, .945), (s*.335, .085, .985), .022, .005, d),
                 ((s*.10, .0, .88), (s*.2, .035, .915), .017, .009, l)]
    cut = [((s*.046, -.142, .913), None, (.027, .028, .0185)) for s in sides()]
    cut += [((0, -.150, .816), (s*.040, -.136, .820), .0085, .008) for s in sides()] + [((s*.040, -.136, .820), (s*.070, -.106, .840), .008, .004) for s in sides()]
    cut += [((s*.012, -.198, .846), None, (.0055, .008, .005)) for s in sides()]
    cut += [((s*.112, -.028, .905), (s*.245, .032, .956), .0135, .005) for s in sides()]
    sdf(head, .013, 68, sk, cuts=cut)
    for s in sides():
        ball(.0225, (s*.046, -.110, .913), 'gloss#e0b52c', seg=24, rows=16)
        ball(.0125, (s*.0445, -.1255, .913), 'gloss#7a3d0c', s=(1, .5, 1), seg=20)
        ball(.0072, (s*.044, -.1312, .913), 'gloss#060504', s=(.55, .4, 1.25), seg=16)
        ball(.0028, (s*.044+.006, -.1335, .92), 'glow#ffffff', seg=8, rows=6)
        for z, k in ((.931, 1), (.897, -1)):
            a = np.radians(np.linspace(20, 160, 9))
            tube([(s*.046+.0265*math.cos(t), -.112-.0195*math.sin(t), z-k*.004+.0045*k*math.sin(t)) for t in a], [.004, .0075, .0085, .0075, .004], 'skin'+d, 10, 0)
        torus(.0145, .0017, (s*.283, .07, .955), 'gold', (0, 20, 0), 20, 6, axis='x')
    for x, h, z in ((-.043, .034, .808), (-.026, .014, .806), (-.010, .017, .806), (.008, .014, .806), (.024, .018, .806), (.042, .029, .808)):
        lathe([(0, -.004), (.0052, 0), (.0046, h*.4), (.0022, h*.8), (0, h)], (x, -.1500+abs(x)*.42, z), 'bone#d9c99a', 12, (8, -x*200, 0))
    # torso, arms and legs with muscle and bone under the skin
    body = [((0, .0, .60), None, (.118, .086, .092), 0, g), ((0, -.012, .50), None, (.112, .094, .085), 0, l), ((0, .0, .405), None, (.105, .082, .062), 0, g),
            ((0, .02, .69), (0, .012, .74), .062, .05, g), ((0, .072, .66), (0, .068, .45), .022, .024, d)]
    for s in sides():
        body += [((s*.052, -.058, .63), None, (.056, .034, .042), 0, g), ((s*.035, -.082, .53), None, (.03, .02, .034), 0, l), ((s*.032, .05, .625), None, (.05, .034, .06), 0, d),
                 ((s*.05, -.068, .43), (s*.085, -.05, .44), .02, .02, g), ((s*.06, .02, .705), (s*.13, .01, .672), .034, .034, d), ((s*.150, .0, .655), None, (.046, .046, .046), 0, g)]
    arms = {-1: [(-.150, 0, .655), (-.215, .01, .53), (-.225, -.085, .435), (-.222, -.125, .405)], 1: [(.150, 0, .655), (.222, .012, .545), (.235, -.105, .515), (.235, -.152, .505)]}
    for s, (a, e, w, h) in arms.items():
        a, e, w, h = map(np.array, (a, e, w, h))
        body += [(a, e, .034, .027, g), (a*.55+e*.45+[s*.004, -.012, 0], None, (.027, .029, .036), 0, l), (a*.5+e*.5+[0, .018, 0], None, (.024, .024, .04), 0, d),
                 (e, e+[0, .012, 0], .024, .02, d), (e, w, .029, .019, g), (e*.7+w*.3+[s*.01, 0, .004], None, (.027, .032, .027), 0, g)]
        body.append((w, w+(h-w)*.5, .0185, .017, g))
    for s in sides():
        hp, k, f = np.array([s*.066, .0, .39]), np.array([s*.098, -.035, .235]), np.array([s*.094, .018, .072])
        body += [(hp, k, .06, .038, g), (hp*.6+k*.4+[s*.012, -.012, 0], None, (.042, .044, .062), 0, g), (k+[0, -.014, 0], None, (.027, .022, .028), 0, l), (k, f, .036, .021, g),
                 (k*.62+f*.38+[0, .02, 0], None, (.027, .03, .048), 0, d), (f, f+[0, .018, -.035], .021, .022, d), (f+[0, .01, -.04], f+[s*.012, -.085, -.052], .024, .019, g)]
        for i in range(3):
            o = f+[s*(.012+(i-1)*.021), -.088, -.053]
            body.append((o, o+[s*(i-1)*.010, -.040, -.004], .0125, .0105, g))
    sdf(body, .011, 84, sk)
    for s, (a, e, w, h) in arms.items():
        w, h = np.array(w), np.array(h)
        sdf([(w, w+(h-w)*.5, .0175, .017, g)]+digits(w+(h-w)*.45, h-w, 4, .072, .0094, .0215, .95 if s > 0 else .42, (0, 0, 1) if s > 0 else (s*1., -.3, .1), g, -s), .0035, 46, sk)
        for q in digits(w+(h-w)*.45, h-w, 4, .072, .0094, .0215, .95 if s > 0 else .42, (0, 0, 1) if s > 0 else (s*1., -.3, .1), g, -s)[5::3]:
            t = (q[1]-q[0])/np.linalg.norm(q[1]-q[0])
            tube([q[1]-t*.002, q[1]+t*.010, q[1]+t*.019], [.0062, .0048, .0008], 'bone#4a4030', 8, 2)
    for s in sides():
        f = np.array([s*.094, .018, .072])
        for i in range(3):
            o = f+[s*(.012+(i-1)*.021)+s*(i-1)*.011, -.137, -.055]
            lathe([(0, 0), (.0065, .001), (.005, .011), (0, .021)], o, 'bone#4a4030', 10, (100, 0, 0))
    # clothing: belt, ragged hide skirt, chest strap, shoulder guard, bracers and foot wraps
    r = np.random.default_rng(3)
    jag = np.interp(np.linspace(0, 1, 97), np.linspace(0, 1, 33), r.uniform(0, 1, 33))

    def skirt(u, v):
        a = TAU*u
        L = .125+.052*jag[int(round(u*96))]+.03*max(0, -math.sin(a))
        k = 1+.33*v**.8+.05*v*math.sin(a*9)+.025*v*math.sin(a*17+1)
        return .118*k*math.cos(a), .098*k*math.sin(a)-.004, .447-L*v
    sheet(skirt, 96, 9, 'leather~1.3#6b4a2c', .005)
    for z, R, m in ((.445, .0145, 'leather~.6#33200f'),):
        a = np.linspace(0, TAU, 49)[:-1]
        loft([[(q[0]*math.cos(t), q[0]*.83*math.sin(t)-.003, z+q[1]) for q in ((.112, -.019), (.125, -.019), (.128, 0), (.125, .019), (.112, .019))] for t in np.r_[a, a[:1]]], m, caps=False, soft=40)
    pipe(.024, .017, .008, (0, -.112, .445), 'brass', axis='y', seg=24)
    box(.005, .006, .032, (.004, -.118, .445), 'brass', c=True)
    with at(-.104, -.066, .405, (0, 0, -52)):
        sdf([((0, 0, 0), None, (.03, .019, .034)), ((0, 0, .012), None, (.031, .021, .02))], .008, 34, 'leather~.6#553518')
        extr(soften([(-.03, .0), (.03, 0), (.026, .036), (-.026, .036)], .008), .006, (0, -.021, -.004), 'leather~.6#3b2412', 'xz')
        ball(.0045, (0, -.0255, .004), 'brass', seg=12)
    p = [(.112, -.04, .705), (.08, -.093, .64), (.01, -.112, .545), (-.07, -.092, .462)]
    q = spline(p, 8)
    loft([[c+np.array([.7*o, -.0, .7*o])+np.array([0, -h, 0]) for o, h in ((-.013, 0), (-.012, .007), (.012, .007), (.013, 0))] for c in q], 'leather~.6#3b2412', soft=40)
    for c in q[5:-3:5]:
        ball(.0055, c+[0, -.0075, 0], 'brass', seg=12, rows=8)
    with at(.158, .0, .672, (0, 32, 0)):
        for i in range(3):
            ball(.066-.004*i, (0, 0, -.004-i*.017), 'iron#54565c', s=(1.02, 1.05, .74), lo=6, seg=32, rows=20)
            torus(.0665-.004*i, .0032, (0, 0, .001-i*.017), 'iron#7a7c82', seg=36, seg2=8)
        for a in (-50, 0, 50):
            with at(0, 0, .02, (0, 0, a)):
                lathe([(0, 0), (.0085, 0), (.0065, .014), (0, .034)], (.0, -.034 if a == 0 else -.03, .022), 'bone#d9c99a', 12, (38, 0, 0))
    for s, (a, e, w, h) in arms.items():
        e, w = np.array(e), np.array(w)
        wrap([e*.62+w*.38, e*.3+w*.7, e*.06+w*.94], [.0315, .0275, .0225], 5, .0165, 'leather~.6#4a2f1a', .003)
    for s in sides():
        wrap([(s*.0955, .002, .150), (s*.0945, .013, .105), (s*.094, .020, .066)], [.036, .029, .0265], 6, .0135, 'cloth#8b7a5c', .003)
    # notched seax in the right fist
    with at(.235, -.206, .493, (0, 0, 0)):
        with at(0, 0, 0, (62, 0, 8)):
            lathe([(0, -.062), (.010, -.060), (.0125, -.052), (.0095, -.042), (.0088, 0), (.0100, .040), (0, .040)], m='walnut', seg=20)
            wrap([(0, 0, -.036), (0, 0, 0), (0, 0, .034)], [.0092, .0088, .0096], 7, .0085, 'leather~.4#2a1a0f', .0018)
            extr(soften([(-.018, 0), (.026, 0), (.028, .010), (-.016, .010)], .004), .018, (0, 0, .038), 'iron#5b5d63', 'yz')
            o = [(-.013, 0), (.020, 0), (.0235, .06), (.0215, .066), (.0245, .072), (.027, .125), (.0245, .131), (.0275, .138), (.026, .185), (.006, .238), (-.011, .195), (-.0135, .10)]
            extr(o, .0052, (0, 0, .047), 'steel#9a9da1', 'yz', b=.0022, grain='z')


# ---- sci-fi
@asset('scifi', 'plasma-rifle', SCI+' cover-shooter', 'weapon energy gun')
def _():
    shell, dark, glow = 'paint#dfe3e6', 'gunmetal', 'glow#35dcff*1.6'
    with at(0, 0, .27):
        def body():
            o = [(-.235, -.022), (-.215, -.040), (-.05, -.046), (.10, -.050), (.235, -.040), (.262, -.018), (.262, .030), (.235, .052), (.09, .063), (-.10, .063), (-.185, .050), (-.235, .028)]
            loft([[(x*w, y, z*(1-.10*abs(x)**3)+.004*(1-abs(x))) for y, z in soften(o, .012, 4)] for x, w in
                  zip((-1, -.985, -.93, -.75, 0, .75, .93, .985, 1), (.0275, .0305, .0325, .0335, .034, .0335, .0325, .0305, .0275))], shell)
        def sd(poly, m, gap=.0022, both=True, r=.008):
            return [(slab(soften(poly, r), s*.018, s*.06), m, gap) for s in sides()]
        z = sd([(-.21, -.030), (-.10, -.036), (-.075, .004), (-.10, .030), (-.20, .022)], dark)
        z += sd([(-.055, -.034), (.075, -.038), (.095, -.012), (.075, .006), (-.04, .006)], None)
        z += sd([(.125, -.028), (.225, -.020), (.225, .032), (.125, .042)], dark)
        z += sd([(-.055, .018), (.095, .018), (.095, .026), (-.055, .026)], glow, .0015, r=.003)
        panels(body, shell, z)
        for s in sides():
            for i in range(6):
                box(.004, .010, .042, (s*.0335, .142+i*.0145, .006), 'black', (18, 0, 0), c=True, b=.0012)
            for y, q in ((-.197, -.018), (-.197, .012), (-.112, -.024), (-.112, .018), (.062, -.028), (-.043, -.024)):
                lathe([(0, 0), (.0042, 0), (.0042, .0014), (.0032, .0022), (.0014, .0022), (.0012, .001), (0, .001)], (s*.0328, y, q), 'steel', 14, (0, s*90, 0))
            box(.003, .05, .014, (s*.0345, .02, -.016), 'paint#e8712a', c=True, b=.001)
            for i in range(3):
                box(.0034, .006, .009, (s*.0349, .004+i*.012, -.016), 'black', c=True, b=0)
        # rail with cross slots, optic and backup sight
        box(.022, .30, .007, (0, -.01, .062), dark, b=.0015)
        for i in range(19):
            box(.027, .0085, .0062, (0, -.148+i*.0155, .068), dark, b=.0012)
        with at(0, .035, .0745):
            box(.032, .070, .009, (0, 0, 0), 'black', b=.002)
            for y in sides():
                pipe(.0245, .0195, .013, (0, y*.026, .0305), 'black', axis='y', seg=28)
                box(.012, .013, .012, (0, y*.026, .004), 'black', b=.002)
                cyl(.0036, .046, (0, y*.026, .009), 'steel', axis='x', seg=10)
            lathe([(.0125, -.092), (.0235, -.092), (.0245, -.088), (.0245, -.058), (.0195, -.046), (.0185, .040), (.0215, .052), (.0215, .078), (.0205, .082), (.0125, .082), (.0125, .078), (.0125, -.088), (.0125, -.092)],
                  (0, 0, .0305), 'black', 32, axis='y', rot=(180, 0, 0))
            for y, r, m in ((-.083, .0205, 'gloss#e8702a'), (.077, .0175, 'gloss#20384a')):
                ball(r, (0, y, .0305), m, s=(1, .22, 1), seg=28)
            cyl(.0105, .016, (0, .0, .049), 'black', seg=20)
            cyl(.0105, .016, (.024, 0, .0305), 'black', axis='x', seg=20)
            for i in ring(14, .0105):
                box(.0012, .0016, .012, (0, 0, .052), dark, b=0)
        # barrel: coil housing with glowing coils, heat shroud and muzzle brake
        cyl(.0125, .285, (0, -.37, .006), 'steel', axis='y', seg=24)
        cyl(.028, .020, (0, -.243, .006), dark, axis='y', seg=28)
        for i in range(6):
            torus(.0205, .0048, (0, -.268-i*.021, .006), glow, axis='y', seg=28, seg2=10)
            pipe(.0235, .012, .0065, (0, -.2785-i*.021, .006), 'copper', axis='y', seg=28)
        for a in (45, 135, 225, 315):
            with at(0, 0, .006, (0, a, 0)):
                extr(soften([(-.415, .023), (-.415, .030), (-.40, .0345), (-.25, .0345), (-.236, .030), (-.236, .023)], .004), .0095, (0, 0, 0), dark, 'yz', b=.0018)
                for i in range(5):
                    cyl(.0022, .011, (0, -.262-i*.032, .030), 'steel', axis='x', seg=8)
        cyl(.030, .014, (0, -.408, .006), dark, axis='y', seg=28)
        carve(lambda: lathe([(.0105, -.105), (.0255, -.105), (.0275, -.101), (.0275, -.02), (.022, 0), (.0105, 0), (.0105, -.105)], (0, -.415, .006), dark, 32, axis='y'),
              *[lambda y=y, a=a: box(.10, .012, .012, (0, y, .006), 'iron', (0, a, 0), c=True, b=.002) for y in (.0,) for a in ()])
        for i in range(3):
            for a in (0, 90, 45, 135):
                with at(0, -.452-i*.022, .006, (0, a, 0)):
                    box(.0562, .011, .007, (0, 0, 0), 'black', c=True, b=.001)
        cyl(.0100, .012, (0, -.514, .006), glow, axis='y', seg=20)
        # under barrel: angled foregrip with cell
        extr(soften([(-.36, -.012), (-.24, -.018), (-.235, -.042), (-.30, -.046), (-.365, -.030)], .008), .040, (0, 0, 0), shell, 'yz', b=.005)
        for i in range(5):
            box(.0425, .005, .016, (0, -.338+i*.018, -.030), 'black', c=True, b=.001)
        # energy cell magazine
        with at(0, -.105, -.045, (8, 0, 0)):
            box(.040, .082, .022, (0, 0, -.012), dark, b=.004)
            box(.034, .072, .112, (0, 0, -.122), 'black', b=.005)
            box(.038, .078, .018, (0, 0, -.136), shell, b=.005)
            for s in sides():
                box(.004, .040, .064, (s*.0165, -.004, -.102), glow, b=.0015)
                for i in range(4):
                    box(.0062, .046, .0042, (s*.0165, -.004, -.092+i*.0155), 'black', b=.001)
            for i in range(5):
                box(.028, .003, .006, (0, -.0365, -.108+i*.018), dark, b=.001)
        # grip, guard and trigger
        with at(0, .118, -.045, (-17, 0, 0)):
            loft([[(.0165*k*math.copysign(abs(math.cos(a))**.7, math.cos(a)), y+.0255*k2*math.copysign(abs(math.sin(a))**.8, math.sin(a)), z_) for a in np.radians(np.arange(0, 360, 15))]
                  for z_, k, k2, y in ((-.118, .9, .95, .006), (-.112, 1.08, 1.12, .006), (-.095, 1.04, 1.05, .004), (-.07, 1.02, 1.0, .001), (-.045, .98, .9, .002), (-.02, 1, .98, .001), (.012, 1.05, 1.2, -.002))][::1], 'black', sm=3, soft=60)
            for s in sides():
                for i in range(7):
                    box(.0022, .030, .0032, (s*.0166, .003, -.094+i*.0105), 'rubber', (12, 0, 0), c=True, b=.0008)
        tube([(0, .096, -.047), (0, .088, -.072), (0, .062, -.083), (0, .022, -.082), (0, .004, -.066), (0, .002, -.046)], .0042, dark, 12, 6, flat=2.)
        tube([(0, .062, -.044), (0, .056, -.056), (0, .060, -.068)], [.0045, .0038, .003], 'steel', 10, flat=1.5)
        # stock: skeleton arm, cheek rest and ridged pad
        with at(0, .262, 0):
            for q, r in ((.018, .0095), (-.012, .0095)):
                cyl(r, .11, (0, .052, q), 'steel', axis='y', seg=20)
            carve(lambda: extr(soften([(.035, .034), (.035, -.026), (.10, -.036), (.165, -.098), (.196, -.098), (.196, .040), (.17, .048), (.06, .046)], .012), .040, (0, 0, 0), shell, 'yz', b=.006),
                  lambda: extr(soften([(.105, -.016), (.165, -.066), (.172, .008), (.105, .012)], .008), .1, (0, 0, 0), shell, 'yz', b=0))
            box(.030, .10, .010, (0, .118, .046), 'rubber', b=.004)
            extr(soften([(.197, -.102), (.197, .044), (.214, .040), (.218, -.03), (.213, -.100)], .005), .042, (0, 0, 0), 'rubber', 'yz', b=.005)
            for i in range(10):
                box(.040, .004, .0045, (0, .2165, -.088+i*.0132), 'black', c=True, b=.001)
            torus(.0088, .0022, (0, .18, -.106), 'steel', axis='x', seg=20, seg2=8)


@asset('scifi', 'supply-crate-armoured', SCI, 'container loot')
def _():
    box(1.1, .72, .6, (0, 0, .06), 'enamel#5b6b78', b=.05)
    for x in sides():
        for y in sides():
            box(.16, .16, .2, (x*.5, y*.31, 0), 'gunmetal', b=.02)
            box(.16, .16, .16, (x*.5, y*.31, .55), 'gunmetal', b=.02)
        box(.03, .4, .3, (x*.555, 0, .2), 'gunmetal')
        tube([(x*.57, -.1, .36), (x*.61, -.09, .36), (x*.61, .09, .36), (x*.57, .1, .36)], .012, 'black', sm=0)
    box(.86, .03, .1, (0, -.355, .44), 'paint#f0a020')
    box(.6, .03, .22, (0, -.355, .16), 'gunmetal')
    for i in range(4):
        box(.1, .02, .16, (-.21+i*.14, -.372, .19), 'enamel#5b6b78')
    box(.2, .025, .08, (.22, -.372, .45), 'black')
    for i in range(3):
        box(.036, .01, .036, (.165+i*.055, -.386, .472), ('glow#35ff7a', 'glow#35ff7a', 'glow#ff4a3a')[i])
    for x in (-.28, 0, .28):
        box(.14, .66, .025, (x, 0, .655), 'gunmetal')


@asset('scifi', 'command-console', SCI+' social-deduction', 'terminal computer bridge')
def _():
    extr([(-.4, 0), (.3, 0), (.34, .7), (.1, .78), (-.36, .62)], 1.5, (0, 0, 0), 'paint#d5dae0', 'yz', b=.03)
    box(1.3, .4, .06, (0, -.46, .02), 'gunmetal')
    with at(0, -.14, .7, (19, 0, 0)):
        box(1.36, .42, .025, (0, .02, .0), 'black')
        for i in range(3):
            box(.36, .2, .012, (-.44+i*.44, .1, .02), 'screen#37b8ff' if i != 1 else 'screen#5affb0')
        for r in range(2):
            for c in range(14):
                box(.05, .045, .016, (-.59+c*.09, -.06-r*.065, .02), pick('plastic#5a6068', 'plastic#5a6068', 'glow#ffb23a', 'glow#ff5545', 'glow#46e0ff'), b=.005)
    box(.14, .08, .34, (0, .24, .7), 'gunmetal')
    with at(0, -.7, .92):
        for r, w, z, h, m, t in ((1.0, 38, 0, .5, 'black', .045), (.968, 35, .035, .43, 'screen#1f7fd0', .01)):
            sheet(lambda u, v: (r*math.sin(math.radians(-w+2*w*u)), r*math.cos(math.radians(-w+2*w*u)), z+h*v), 12, 1, m, t)
        for i in range(5):
            sheet(lambda u, v: (.96*math.sin(math.radians(-28+i*13+9*u)), .96*math.cos(math.radians(-28+i*13+9*u)), .1+(.12+.05*(i % 3))*v), 2, 1, 'glow#8fe6ff', .002)
    for s in sides():
        box(.05, .56, .1, (s*.735, -.02, .1), 'glow#37b8ff', b=.01)


@asset('scifi', 'cryo-pod', SCI+' survival-horror', 'sleep chamber capsule')
def _():
    lathe([(0, 0), (.62, 0), (.64, .05), (.6, .2), (.5, .26), (0, .26)], m='gunmetal', seg=32)
    lathe([(0, 2.1), (.5, 2.1), (.58, 2.16), (.52, 2.34), (.3, 2.42), (0, 2.42)], m='paint#dfe5ea', seg=32)

    def band(r, r2, a0, a1, n=18):
        return np.vstack([arc(r, a0, a1, n), arc(r2, a1, a0, n)])
    extr(band(.5, .42, -20, 200), 1.86, (0, .05, .25), 'paint#dfe5ea', 'xy', b=.02)
    with node('door', -.47, -.13, .28):
        with at(.47, .18, 0):
            extr(band(.5, .47, 203, 337, 14), 1.79, (0, 0, .005), 'glass#8fe6ff', 'xy', b=0)
            for z in (0, 1.74):
                extr(band(.515, .46, 202, 338, 14), .07, (0, 0, z), 'gunmetal', 'xy')
    box(.44, .1, 1.5, (0, .36, .42), 'cloth#3b4a58', b=.04)
    ball(.12, (0, .28, 1.75), 'cloth#526577', s=(1.3, .5, .8))
    for s in sides():
        tube([(s*.5, .25, .2), (s*.62, .32, .5), (s*.6, .34, 1.6), (s*.45, .3, 2.2)], .035, 'rubber')
        box(.03, .05, 1.7, (s*.485, -.08, .33), 'glow#5fdcff')
    box(.3, .05, .12, (0, -.6, .1), 'black', (-15, 0, 0))
    box(.24, .01, .07, (0, -.633, .125), 'screen#5affb0', (-15, 0, 0))


@asset('scifi', 'hover-drone-scout', SCI+' rail-shooter', 'robot flying camera')
def _():
    ball(.17, (0, 0, 0), 'paint#e6e9ec', s=(1, 1.1, .8), seg=28, rows=18)
    torus(.172, .016, (0, 0, 0), 'gunmetal', seg=32, seg2=8)
    cyl(.085, .05, (0, -.165, .01), 'black', axis='y')
    ball(.066, (0, -.18, .01), 'glow#ff4a30', s=(1, .5, 1))
    torus(.075, .008, (0, -.19, .01), 'steel', axis='y', seg=24, seg2=6)
    for s in sides():
        box(.16, .05, .03, (s*.23, .03, .0), 'gunmetal', (0, -s*12, 0))
        with at(s*.38, .03, .04, (0, -s*12, 0)):
            pipe(.12, .1, .06, (0, 0, -.03), 'paint#e6e9ec', 28)
            for i in ring(5):
                box(.1, .028, .006, (.05, 0, 0), 'black', (25, 0, 0))
            cyl(.022, .05, (0, 0, -.025), 'gunmetal')
            torus(.11, .005, (0, 0, -.034), 'glow#4ad8ff', seg=28, seg2=6)
    rod((.05, .08, .1), (.07, .12, .26), .004, 'black')
    ball(.009, (.07, .12, .26), 'glow#ff4a30', seg=8, rows=6)
    box(.09, .16, .05, (0, 0, -.18), 'gunmetal')
    for s in sides():
        cyl(.012, .13, (s*.03, -.09, -.155), 'black', axis='y')


@asset('scifi', 'starfighter-delta', 'space-dogfighting shoot-em-up space-exploration', 'spaceship vehicle')
def _():
    c = 'paint#d9dee4'
    R = [(.03, .03, -3.4, 0), (.28, .2, -2.5, .02), (.45, .38, -1.2, .06), (.62, .5, .2, .08), (.6, .45, 1.6, .05), (.42, .34, 2.2, .04)]
    q = circ(1, 16)
    loft([np.c_[q[:, 0]*w, np.full(16, y), q[:, 1]*h+z+1.0] for w, h, y, z in R], c, sm=4)
    ball(.36, (0, -.75, 1.3), 'gloss#1d3c58', s=(.8, 2.2, .75), seg=20, rows=14)
    box(.05, 1.5, .05, (0, -.75, 1.545), 'gunmetal')
    for s in sides():
        extr([(s*.45, -.9), (s*2.6, 1.5), (s*2.7, 2.1), (s*.5, 1.9)], .11, (0, 0, .95), c, 'xy', b=.05)
        extr([(s*.9, 1.0), (s*2.2, 1.62), (s*2.2, 1.85), (s*.9, 1.75)], .02, (0, 0, 1.055), 'paint#d0392b', 'xy')
        extr([(1.1, 0), (2.1, 0), (2.4, .9), (2.0, .9)], .07, (s*.95, 0, 1.04), 'paint#d0392b', 'yz', b=.03)
        cyl(.3, 1.6, (s*.62, 1.5, 1.05), 'gunmetal', axis='y', seg=24)
        pipe(.33, .25, .35, (s*.62, 2.4, 1.05), 'darksteel', axis='y')
        cyl(.24, .2, (s*.62, 2.36, 1.05), 'glow#4fc3ff', axis='y')
        cyl(.07, 1.8, (s*2.65, .9, 1.0), 'gunmetal', axis='y')
        cyl(.035, 1.0, (s*2.65, -.4, 1.0), 'darksteel', axis='y')
        box(.3, .7, .3, (s*.62, .5, .92), 'black', b=.08)
    for x, y in ((0, -1.8), (.7, 1.2), (-.7, 1.2)):
        rod((x, y, .8), (x, y, .12), .04, 'steel')
        box(.2, .34, .06, (x, y, .06), 'gunmetal')


@asset('scifi', 'planet-rover', 'space-exploration colony-sim physics-driving', 'vehicle exploration wheels')
def _():
    box(1.1, 1.9, .22, (0, 0, .55), 'paint#eceef0', b=.06)
    box(.9, 1.2, .2, (0, .2, .77), 'gold', b=.04)
    box(1.5, .95, .03, (0, .45, 1.08), 'gloss#16264a', (-6, 0, 0))
    for i in range(5):
        box(.012, .95, .012, (-.5+i*.25, .45, 1.108), 'steel', (-6, 0, 0), b=0)
    for s in sides():
        beam((s*.56, -.1, .66), (s*.72, -.78, .5), .06, .08, 'steel')
        beam((s*.56, -.1, .66), (s*.72, .4, .5), .06, .08, 'steel')
        beam((s*.72, .0, .32), (s*.72, .8, .34), .05, .07, 'steel')
        rod((s*.72, .4, .5), (s*.72, .4, .32), .035, 'steel')
        for i, y in enumerate((-.78, .0, .8)):
            with node(f"wheel_{'l' if s > 0 else 'r'}{i}", s*.86, y, .28):
                wheel(.28, .22, rim='gunmetal', tyre='darksteel', spokes=6, hub=.7, lugs=14, side=s)
        rod((s*.72, -.78, .5), (s*.72, -.78, .28), .03, 'steel')
    tube([(.3, -.75, .75), (.3, -.75, 1.45), (.3, -.8, 1.55)], .035, 'steel')
    box(.36, .16, .16, (.3, -.82, 1.5), 'paint#eceef0')
    for x in (.2, .4):
        cyl(.05, .06, (x, -.91, 1.58), 'gloss#101820', axis='y')
    with at(-.35, .75, 1.0, (-35, 0, 20)):
        lathe([(0, 0), (.1, .01), (.28, .1), (.3, .12), (.27, .12), (.1, .03), (0, .025)], m='paint#eceef0', seg=24)
        rod((0, 0, 0), (0, 0, .2), .01)
    beam((-.35, -.95, .65), (-.45, -1.4, .85), .05, .05, 'steel')
    beam((-.45, -1.4, .85), (-.4, -1.65, .45), .05, .05, 'steel')
    cyl(.08, .16, (-.4, -1.65, .32), 'gunmetal')


@asset('scifi', 'energy-core-reactor', SCI+' factory-automation', 'power generator')
def _():
    lathe([(0, 0), (1.0, 0), (1.05, .06), (1.0, .22), (.72, .3), (.6, .44), (0, .44)], m='gunmetal', seg=40)
    lathe([(0, 2.5), (.6, 2.5), (.72, 2.64), (.95, 2.72), (.95, 2.88), (.6, 3.0), (0, 3.0)], m='gunmetal', seg=40)
    cyl(.42, 2.06, (0, 0, .44), 'glass#a5efff', seg=32, b=0)
    tube([(0, 0, .44), (.04, .02, 1.0), (-.04, 0, 1.6), (0, 0, 2.5)], [.12, .16, .14, .12], 'glow#4fe0ff', 12)
    for z in (.95, 1.47, 1.99):
        torus(.46, .05, (0, 0, z), 'copper', seg=36, seg2=8)
    for i in ring(4, .82, 45):
        box(.2, .24, 2.36, (0, 0, .22), 'paint#d7a32a', b=.03)
        box(.02, .1, 1.6, (-.105, 0, .6), 'glow#4fe0ff')
    for i in ring(8, .97):
        box(.1, .22, .12, (0, 0, .05), 'black')
    for i in ring(3):
        tube([(.6, 0, 2.85), (.5, 0, 3.3), (.15, 0, 3.4), (0, 0, 3.0)], .05, 'rubber')


@asset('scifi', 'laser-turret-sentry', 'tower-defense base-building-rts extraction-shooter', 'defence gun')
def _():
    lathe([(0, 0), (.5, 0), (.52, .05), (.4, .16), (.24, .22), (.2, .5), (0, .5)], m='gunmetal', seg=28)
    for i in ring(4, .45, 45):
        box(.3, .18, .07, (.05, 0, 0), 'paint#d8dde2')
    with node('head', 0, 0, .5):
        cyl(.24, .08, m='darksteel', seg=28)
        extr([(-.3, .0), (.32, .0), (.38, .2), (.2, .36), (-.2, .34), (-.36, .16)], .36, (0, 0, .08), 'paint#d8dde2', 'yz', b=.04)
        cyl(.045, .05, (0, -.3, .4), 'glow#ff3b30', axis='y')
        for s in sides():
            box(.05, .34, .2, (s*.2, .04, .12), 'paint#c4412e', b=.015)
        rod((.12, .2, .4), (.14, .24, .75), .008, 'black')
    with node('barrels', 0, -.2, .76):
        for s in sides():
            cyl(.055, .7, (s*.11, -.3, 0), 'gunmetal', axis='y')
            for i in range(4):
                torus(.06, .01, (s*.11, -.25-i*.08, 0), 'glow#ff3b30', axis='y', seg=18, seg2=6)
            pipe(.075, .04, .1, (s*.11, -.66, 0), 'darksteel', axis='y')
        box(.34, .2, .14, (0, 0, -.07), 'black', b=.03)


@asset('scifi', 'service-robot-tracked', 'space-trading-sim job-simulator 3d-platformer', 'character android helper')
def _():
    for s in sides():
        extr(rrect(.7, .26, .13, 6), .14, (s*.24, 0, .14), 'rubber', 'yz', b=.02)
        for y in (-.2, 0, .2):
            cyl(.075, .16, (s*.243, y, .14), 'steel', axis='x', seg=16)
        for i in range(8):
            for z in (.0, .255):
                box(.15, .03, .025, (s*.24, -.24+i*.07, z), 'rubber')
    box(.36, .46, .2, (0, 0, .13), 'gunmetal', b=.03)
    y = 'paint#f0b429'
    with node('torso', 0, 0, .32):
        cyl(.07, .1, m='black')
        lathe([(0, 0), (.16, 0), (.23, .06), (.25, .28), (.2, .42), (.08, .46), (0, .46)], (0, 0, .08), y, 28)
        box(.22, .06, .15, (0, -.225, .24), 'black')
        box(.18, .01, .1, (0, -.257, .265), 'screen#59ffb0')
    with node('head', 0, 0, .87):
        cyl(.05, .07, m='black')
        box(.36, .28, .24, (0, 0, .06), y, b=.06)
        box(.29, .02, .13, (0, -.14, .11), 'black')
        for s in sides():
            cyl(.036, .02, (s*.075, -.152, .175), 'glow#7fe9ff', axis='y')
            cyl(.04, .04, (s*.19, 0, .18), 'gunmetal', axis='x')
        rod((0, .05, .3), (0, .06, .42), .008)
        ball(.022, (0, .06, .43), 'glow#ff5a48', seg=12, rows=8)
    for s in sides():
        with node(f"arm_{'l' if s > 0 else 'r'}", s*.26, 0, .74):
            ball(.07, (0, 0, 0), 'gunmetal', seg=16)
            tube([(s*.03, 0, -.02), (s*.12, -.02, -.18), (s*.1, -.2, -.26)], .032, 'rubber')
            ball(.045, (s*.1, -.22, -.265), 'gunmetal', seg=14)
            for k in sides():
                tube([(s*.1, -.24, -.265+k*.02), (s*.1, -.3, -.265+k*.06), (s*.1, -.36, -.265+k*.02)], .014, 'steel', sm=0)
