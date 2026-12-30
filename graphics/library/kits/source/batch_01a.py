"""Batch 1: fantasy and science fiction."""
from batch_01_kit import *  # noqa: F401,F403
import batch_04_lib as M4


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
    # ash haft, oval in section, with a swell at the grip, ferrule and spike
    def haft(z):
        return .0155+.0022*math.exp(-((z-.2)/.12)**2)+.002*math.exp(-((z-1.0)/.12)**2)+.004*math.exp(-(z/.03)**2)
    zs = np.linspace(0, 1.06, 40)
    loft([[(haft(z)*.82*math.cos(a), haft(z)*1.18*math.sin(a), z) for a in np.radians(np.arange(0, 360, 20))] for z in zs], 'walnut', grain='z', soft=60)
    wrap([(0, 0, .08), (0, 0, .2), (0, 0, .36)], [.0178, .0188, .0168], 14, .0185, 'leather~.6#3e2413', .0028)
    for z in (.075, .365):
        lathe([(0, -.006), (.0185, -.006), (.0205, -.003), (.0205, .003), (.0185, .006), (0, .006)], (0, 0, z), 'brass', 24)
    lathe([(0, 0), (.012, 0), (.021, .008), (.0225, .02), (.0205, .042), (.0175, .05), (0, .05)], (0, 0, -.012), 'iron#54565b', 24)
    lathe([(0, -.03), (.006, -.022), (.013, -.01), (0, -.01)], (0, 0, -.004), 'iron#54565b', 16)
    # forged socket with collars, langets and rivets
    loft([[(k*.028*math.cos(a), k*.036*math.sin(a), z) for a in np.radians(np.arange(0, 360, 15))] for z, k in
          ((.845, .82), (.85, .95), (.865, .95), (.87, .84), (.885, 1), (.93, 1.12), (.975, 1), (.99, .84), (.995, .95), (1.01, .95), (1.015, .82))], 'iron#4a4c51', soft=35)
    for s in sides():
        extr(soften([(-.011, .62), (.011, .62), (.013, .86), (-.013, .86)], .008), .0035, (0, s*.0195, 0), 'iron#54565b', 'xz', b=.001)
        for z in (.65, .72, .79):
            rivet((0, s*.021, z), .0048, (-s*90, 0, 0))

        # bearded blade: thick cheek, hollow face, then a honed bevel
        def edge(q):
            return np.array([.205-.03*(1-math.cos(q*1.35))+.012*abs(q)**3, .172*math.sin(q*1.12)/math.sin(1.12)])
        q = np.linspace(-1, 1, 29)
        rows = []
        for u, th in ((0, .017), (.12, .0155), (.3, .010), (.52, .0066), (.74, .0052), (.88, .0046), (.93, .0042), (1, .0002)):
            r_ = []
            for t in q:
                e = edge(t)
                neck = .034+.018*abs(t)**2
                root = np.array([.022, t*.047])
                mid = np.array([.095, t*neck*1.25])
                p = (1-u)**2*root+2*u*(1-u)*mid+u*u*e if u < .88 else e-(1-u)*np.array([.55, .55*t*.35])*.22
                r_.append((p[0], p[1], th*(1-.25*abs(t)**6)))
            rows.append(r_)
        for lo, hi, m in ((0, 7, 'iron#6b6e74'), (6, 8, 'silver#c9ced2')):
            G = np.array(rows)[lo:hi]
            A = np.concatenate([G, (G*[1, 1, -1])[:, ::-1]], 1)
            loft([[(s*x, y_, .93+z_) for x, z_, y_ in r_] for r_ in A], m, soft=22, grain='z')
        # engraved panel on both cheeks
        for f in sides():
            for i, r_ in enumerate((.018, .011)):
                torus(r_, .0012, (s*.066, f*(.0138-.0008*i), .93), 'brass', axis='y', seg=24, seg2=6)
            for t in (-1, 1):
                tube([(s*.085, f*.0118, .93+t*.004), (s*.11, f*.0098, .93+t*.028), (s*.135, f*.0082, .93+t*.045), (s*.128, f*.0084, .93+t*.028), (s*.118, f*.009, .93+t*.032)], .0014, 'brass', 6, 5)
    lathe([(0, 0), (.0235, 0), (.0255, .006), (.021, .014), (.0165, .02), (0, .02)], (0, 0, 1.015), 'iron#54565b', 28)
    loft([[(k*math.cos(a), k*math.sin(a), z) for a in np.radians((0, 45, 90, 135, 180, 225, 270, 315))] for z, k in ((1.03, .013), (1.045, .0165), (1.06, .014), (1.15, .005), (1.175, .0004))], 'silver#c9ced2', soft=12)


@asset('fantasy', 'round-shield-viking', RPG, 'armour defence')
def _():
    R = .42

    def dish(r):
        return .034*(1-(r/R)**2)
    with at(0, 0, .425, (90, 0, 0)):
        xs0 = np.array([-.42, -.31, -.215, -.10, .015, .118, .23, .325, .42])
        for i in range(8):
            x0, x1 = xs0[i]+.0015, xs0[i+1]-.0015
            c = 'wood#8a2a22' if i % 2 else 'wood#cdb184'
            nx, ny = 5, 26
            rows = []
            for x in np.linspace(x0, x1, nx):
                h = math.sqrt(max(R*R-x*x, .0009))
                y = np.linspace(-h, h, ny)
                rows.append(np.c_[np.full(ny, x), y, dish(np.hypot(x, y))+.0008*math.cos((x-x0)/(x1-x0)*math.pi*2)])
            G = np.array(rows)

            def plank(G=G, c=c):
                T = G+[0, 0, .006]
                T[0, :, 2] -= .0022
                T[-1, :, 2] -= .0022
                loft([np.vstack([a, b[::-1]]) for a, b in zip(T, G-[0, 0, .005])], c, soft=30, grain='y')
            tinted(plank, .72, 1.1)
        # rawhide rim, stitched, with iron clamps
        a = np.linspace(0, TAU, 97)[:-1]
        tube(np.c_[R*np.cos(a), R*np.sin(a), np.full(96, .0005)+.0012*np.sin(a*23)], .0115+0*a, 'leather~.7#6a4a2c', 12, 0, True)
        for t in np.arange(72)*TAU/72:
            tube([((R-.013)*math.cos(t), (R-.013)*math.sin(t), .0095+dish(R-.013)), ((R-.001)*math.cos(t+.012), (R-.001)*math.sin(t+.012), .0128), ((R+.0115)*math.cos(t+.02), (R+.0115)*math.sin(t+.02), .002)], .0012, 'rope#c9b283', 5, 2)
        for i in ring(8, 0, 22.5):
            p = [(R-.058, dish(R-.058)+.0058), (R-.02, dish(R-.02)+.0085), (R+.004, .0132), (R+.0145, .001), (R+.004, -.0125), (R-.045, dish(R-.045)-.0085)]
            q = spline(p, 4)
            loft([[(x, y, z) if o == 0 else (x+(.0025 if z < 0 and x > R else 0), y, z+(.0032 if z > -.002 else -.0032)) for y, o in ((-.018, 0), (-.0165, 1), (.0165, 1), (.018, 0))] for x, z in q], 'iron#55575d', soft=30)
            rivet((R-.043, 0, dish(R-.043)+.0092), .0058)
        # domed boss on a hammered flange
        z0 = dish(.09)+.006
        lathe([(.088, z0), (.128, z0-.0035), (.1295, z0-.001), (.128, z0+.0015), (.098, z0+.0045), (.0905, z0+.0065), (.0885, z0+.016), (.081, z0+.036), (.062, z0+.057), (.036, z0+.069), (.012, z0+.0725), (.009, z0+.079), (0, z0+.081)],
              m='iron#8e9196', seg=48)
        for i in ring(8, .1115):
            rivet((0, 0, z0+.0022), .0062, m='brass')
        for r_ in (.0835,):
            torus(r_, .0016, (0, 0, z0+.031), 'brass', seg=48, seg2=6)
        for i in ring(4, 0, 45):
            for k in (-1, 1):
                tube([(.145, k*.004, dish(.145)+.0066), (.20, k*.022, dish(.2)+.0066), (.265, k*.012, dish(.265)+.0066), (.31, 0, dish(.31)+.0066)], .0021, 'iron#6d7076', 8, 6, flat=.7)
            rivet((.31, 0, dish(.31)+.006), .0066)
        # back: battens, grip through the boss, arm strap
        box(.075, .74, .018, (0, 0, -.021), 'oak', b=.004, grain='y')
        for y in sides():
            box(.56, .042, .012, (0, y*.21, -.014), 'oak', b=.003, grain='x')
            for x in (-.2, -.07, .07, .2):
                rivet((x, y*.21, -.014), .005, (180, 0, 0))
            tube([(-.13, y*.03+.02, -.022), (-.135, y*.03+.02, -.05), (-.10, y*.03+.02, -.072), (-.065, y*.03+.02, -.05), (-.07, y*.03+.02, -.022)], .007, 'leather~.6#4a2d18', 8, 5, flat=2.)
        wrap([(0, -.055, -.018), (0, 0, -.018), (0, .055, -.018)], [.0215, .0225, .0215], 8, .015, 'leather~.6#3b2414', .003)


@asset('fantasy', 'recurve-bow', RPG+' 3d-action-adventure', 'weapon ranged archery')
def _():
    # laminated limbs: flat, wide and thin toward the recurved tips, deep at the riser
    P = spline([(.150, 0, .018), (.118, 0, .030), (.062, 0, .085), (.010, 0, .20), (-.004, 0, .33), (.022, 0, .48), (.052, 0, .60), (.056, 0, .70), (.052, 0, .80), (.022, 0, .92), (-.004, 0, 1.07), (.010, 0, 1.20), (.062, 0, 1.315), (.118, 0, 1.37), (.150, 0, 1.382)], 7)
    n = len(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    u = np.abs(np.linspace(-1, 1, n))
    wid = np.interp(u, [0, .1, .2, .3, .6, .85, .95, 1], [.0125, .013, .0165, .0205, .0185, .0115, .008, .0062])
    dep = np.interp(u, [0, .1, .2, .3, .6, .85, .95, 1], [.0185, .0175, .0115, .0072, .0056, .0048, .0052, .0044])
    N = np.c_[T[:, 2], 0*u, -T[:, 0]]

    def layer(a, b, m, grow_=0.):
        R = []
        for i in range(n):
            w, d = wid[i]+grow_, dep[i]
            R.append([P[i]+N[i]*d*k+np.array([0, y*w, 0]) for y, k in ((-1, a+.12*(b-a)), (-.9, a), (.9, a), (1, a+.12*(b-a)), (1, b-.12*(b-a)), (.9, b), (-.9, b), (-1, b-.12*(b-a)))])
        loft(R, m, soft=35, grain='z')
    layer(-1, -.42, 'walnut')
    layer(-.42, .38, 'wood#b98b52', -.0002)
    layer(.38, 1, 'bone#4a3a2c')
    # riser grip, horn tips, nocks, sinew bindings and gold bands
    wrap([(.0525, 0, .625), (.0565, 0, .70), (.0525, 0, .775)], [.0195, .0205, .0195], 9, .0195, 'leather~.6#6b2a1c', .0025)
    for z, x in ((.612, .0545), (.788, .0545)):
        lathe([(.0165, -.005), (.0205, -.005), (.0222, 0), (.0205, .005), (.0165, .005), (.0165, -.005)], (x, 0, z), 'gold', 28)
        ball(.0045, (x-.021, 0, z), 'gem#1e7f5a', seg=12)
    for s, z in ((-1, .018), (1, 1.382)):
        with at(.150, 0, z, (0, 0, 0)):
            tube([(-.012, 0, -s*.003), (.004, 0, s*.0005), (.016, 0, s*.008), (.021, 0, s*.021)], [.0072, .0066, .0048, .0012], 'bone#e2d5b6', 14)
            for i in range(5):
                torus(.0078, .0011, (-.018+i*.0022, 0, -s*(.0062-i*.0007)), 'rope#d8c79c', (0, 78, 0), 16, 6)
    for z0 in (.33, 1.07):
        for i in range(9):
            k = int(np.argmin(np.abs(P[:, 2]-(z0+(i-4)*.0034))))
            c, t = P[k], T[k]
            q = np.array([[wid[k]*1.05*math.cos(a)*np.array([0, 1, 0])+dep[k]*1.2*math.sin(a)*N[k]] for a in np.linspace(0, TAU, 21)[:-1]])[:, 0]
            tube(c+q+[0, 0, (i-4)*.0034-(P[k, 2]-z0)], .0018, 'cloth~.4#7d2430', 6, 0, True)
    # served string with nocking points
    s0, s1 = np.array([.152, 0, .031]), np.array([.152, 0, 1.369])
    rod(s0, s1, .0014, 'paper#e9dfc6', seg=8)
    rod(s0+[0, 0, .58], s0+[0, 0, .76], .0024, 'cloth~.3#7d2430', seg=10)
    for z in (.03, 1.37):
        torus(.0085, .0014, (.151, 0, z), 'paper#e9dfc6', (0, 0, 0), 18, 6, axis='x')
    for q in (.70, .71):
        cyl(.0031, .004, (.152, 0, q), 'brass', seg=12)


@asset('fantasy', 'wizard-staff-crystal', RPG+' mmorpg-lite', 'magic weapon caster')
def _():
    w = 'wood#4b3222'
    # gnarled shaft made of twisted roots that open into a cage
    zs = np.linspace(0, 1.40, 60)
    for i in range(3):
        a = i*TAU/3+zs*5.2+.35*np.sin(zs*9+i)
        r = .0085+.0035*np.sin(zs*7+i*2)**2+.004*zs
        tube(np.c_[r*np.cos(a)+.010*np.sin(zs*4.2), r*np.sin(a)+.006*np.sin(zs*6), zs], .0088+.0045*zs/1.4+.0022*np.sin(zs*17+i*1.7), w, 12, 0)
    for z, a, k in ((.33, 1.2, 1), (.74, 3.9, 1.2), (1.05, .4, .9)):
        tube([(.010*math.sin(z*4.2)+.012*math.cos(a), .012*math.sin(a), z), (.034*k*math.cos(a), .034*k*math.sin(a), z+.03), (.046*k*math.cos(a+.3), .046*k*math.sin(a+.3), z+.062)], [.0085, .0055, .0012], w, 10)
    for i in ring(5):
        k = rand(.92, 1.08)
        tube([(.008, 0, 1.36), (.040, .012, 1.42), (.074*k, .030, 1.52), (.072*k, .040, 1.62), (.040, .034, 1.715), (.020, .022, 1.765+rand(0, .03))], [.0135, .0125, .0105, .0085, .0055, .001], w, 12, 6)
        tube([(.070*k, .032, 1.54), (.088*k, .044, 1.565), (.094*k, .052, 1.60)], [.0048, .003, .0006], w, 8)
    # faceted crystal cluster, floating shards
    def gem(r, h, at_, m, rot=(0, 0, 0), n=6):
        p = circ(1, n, start=rand(0, 60))
        q = circ(1, n, start=rand(0, 60)+30)
        hull(np.vstack([np.c_[p*r*.45, np.zeros(n)], np.c_[q*r*.92, np.full(n, h*.22)], np.c_[p*r, np.full(n, h*.62)], np.c_[q*r*.55, np.full(n, h*.85)], [[r*.08, r*.05, h]]]), m, at_, rot)
    gem(.034, .20, (0, 0, 1.445), 'glow#46c8ff*1.4')
    for i in range(6):
        a = i*1.05
        gem(rand(.009, .014), rand(.06, .10), (.022*math.cos(a), .022*math.sin(a), 1.44), 'gem#1f7fe0' if i % 2 else 'glow#46c8ff', (-math.degrees(math.sin(a))*.45, math.degrees(math.cos(a))*.45, 0))
    for a, z, r in ((.5, 1.70, .007), (2.4, 1.74, .0055), (4.3, 1.68, .006)):
        gem(r, r*5, (.03*math.cos(a), .03*math.sin(a), z), 'glow#9be6ff*1.3', (rand(-30, 30), rand(-30, 30), 0))
    # gold collars with set stones, foot ferrule, runes burned into the shaft
    for z, r in ((1.345, .0305), (.60, .0245), (.665, .0245)):
        lathe([(r*.7, -.007), (r, -.007), (r*1.1, -.0045), (r*1.02, 0), (r*1.1, .0045), (r, .007), (r*.7, .007), (r*.7, -.007)], (.010*math.sin(z*4.2), 0, z), 'gold', 32)
        for i in ring(6, r*1.04):
            ball(.0032, (.010*math.sin(z*4.2)*0, 0, z), 'gem#1f7fe0', seg=10, rows=6)
    lathe([(0, -.03), (.006, -.024), (.012, -.01), (.0215, -.006), (.0235, .02), (.0215, .055), (.0235, .058), (.0235, .066), (.020, .07), (0, .07)], (0, 0, 0), 'gold', 28)
    for i in range(5):
        rune(i, .024, (.010*math.sin((.8+i*.045)*4.2), -.0235, .80+i*.045), 'glow#46c8ff', t=.001)
    # knotted cord with feathers and beads
    tube([(.024, -.020, 1.345), (.046, -.036, 1.30), (.050, -.040, 1.235), (.046, -.040, 1.18)], .0024, 'rope~.4#b79c66', 7)
    for z, m in ((1.232, 'gem#a03a2a'), (1.216, 'bone'), (1.200, 'gem#1f7fe0')):
        ball(.0068, (.048, -.040, z), m, s=(1, 1, .8), seg=14)
    for k, (a, L) in enumerate(((-14, .15), (4, .17), (20, .13))):
        with at(.046, -.040, 1.186, (0, 90+a, 12*k)):
            def vane(u, v):
                h = .017*math.sin(min(u*1.25+.12, 1)*math.pi)**.6*(1-.3*u)
                y = (2*v-1)*h
                return L*u, y, -.10*L*u*u+.25*abs(y)+.0008*math.sin(u*70+abs(y)*300)
            sheet(vane, 26, 6, 'cloth~.3#4c2f7d' if k != 1 else 'cloth~.3#d9cfb8', .0006)
            tube([(0, 0, 0), (L*.5, 0, -.025*L), (L, 0, -.10*L)], [.0011, .0008, .0002], 'bone', 6)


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
    # blown flask with a real wall thickness, foot ring and rolled lip
    outer = spline([(.0, .004), (.022, .003), (.034, .0015), (.046, .006), (.060, .024), (.0665, .050), (.0615, .074), (.046, .094), (.027, .107), (.0195, .117), (.0185, .130), (.0190, .143), (.0235, .147), (.0250, .151), (.0230, .155), (.0185, .156)], 4)
    inner = spline([(.0160, .154), (.0155, .130), (.0165, .117), (.024, .1045), (.0435, .0905), (.0585, .0725), (.0632, .050), (.057, .0265), (.044, .0095), (.022, .0072), (0, .0072)], 4)
    lathe(np.vstack([outer, inner]), m='glass#4a2a2e', seg=48, soft=70)
    k = inner[inner[:, 1] < .0785]
    top = float(np.interp(.0785, inner[::-1, 1], inner[::-1, 0]))
    p = np.vstack([k[::-1]*[.985, 1]+[0, .0004], [(top*.985, .0785), (top*.93, .0772), (top*.5, .0768), (0, .0768)]])
    n = len(S.parts)
    lathe(p, m='gloss', seg=72, sm=2, soft=60)

    def brew(V):  # light pools low in the flask, bright threads curl through it
        th = np.arctan2(V[:, 1], V[:, 0])
        t = np.sin(th*2+V[:, 2]*95+1.4*np.sin(V[:, 2]*70+th))*.5+.5
        c = blend(np.clip(.9-V[:, 2]/.085+.25*waves(V/.05, 3, 5), 0, 1), '#5a020c', '#b00a1c', '#e8283a')
        k = (t**9*np.clip(V[:, 2]/.02, 0, 1)*np.clip((.0765-V[:, 2])/.01, 0, 1))[:, None]*.75
        return c*(1-k)+lin('#ff8a6a')*k
    paint(S.parts[n], brew)
    # glowing motes, bubbles on the surface
    for i in range(16):
        a, r_, z = rand(0, TAU), rand(.02, .052), rand(.022, .068)
        ball(rand(.0011, .0034), (r_*math.cos(a), r_*math.sin(a), z), 'glow#ff7a62', seg=8, rows=6)
    for i in range(12):
        a, r_ = rand(0, TAU), rand(.3, .95)*top
        ball(rand(.0014, .0032), (r_*math.cos(a), r_*math.sin(a), .0775), 'glass#ffb0a8', lo=0, seg=10, rows=8)
    # cork with chamfered crown, wax seal drips
    lathe([(0, 0), (.0142, 0), (.0152, .003), (.0168, .034), (.0160, .0375), (.0145, .039), (0, .0395)], (0, 0, .133), 'wood~.5#b98a58', 32)
    lathe([(.0172, .0), (.0182, .006), (.0180, .013), (.0160, .0165), (.0080, .0178), (0, .0175)], (0, 0, .1585), 'wax#7d1420', 32, sm=2, flute=(7, .02))
    for i in ring(7, .0172, 12):
        L = rand(.006, .018)
        tube([(0, 0, .163), (.0016, 0, .158), (.0012, 0, .160-L)], [.0024, .0024, .0034], 'wax#7d1420', 10, 3)
    # cord, hanging label with writing, stamped seal
    for z, r_ in ((.1165, .0205), (.1205, .0202), (.1245, .0198)):
        t = np.linspace(0, TAU, 61)[:-1]
        tube(np.c_[(r_+.0006*np.cos(t*18))*np.cos(t), (r_+.0006*np.cos(t*18))*np.sin(t), z+.0004*np.sin(t*18)], .0021, 'rope~.4', 8, 0, True)
    tube([(.010, -.0195, .1215), (.020, -.030, .117), (.030, -.0455, .104)], .0009, 'rope~.4', 6)
    with at(.0335, -.0545, .078, (-14, 8, 32)):
        carve(lambda: extr(soften([(-.0165, -.026), (.0165, -.026), (.0165, .018), (.010, .026), (-.010, .026), (-.0165, .018)], .0015), .0012, (0, 0, 0), 'paper#d9c79c', 'xz', b=.0002),
              lambda: cyl(.0024, .01, (0, 0, .0205), axis='y', seg=16))
        extr([(0, -.0060), (.0068, .002), (.0066, .0060), (.0036, .0078), (0, .0052), (-.0036, .0078), (-.0066, .0060), (-.0068, .002)], .0009, (0, -.0008, -.001), 'cloth~.2#8c1520', 'xz', b=0)
        for i in range(4):
            box(rand(.014, .024), .0005, .0011, (0, -.0008, -.0125-i*.0032), 'black', c=True, b=0)
        torus(.0031, .0006, (0, -.0006, .0205), 'brass', axis='y', seg=16, seg2=6)


@asset('fantasy', 'spellbook-lectern', RPG+' escape-room-and-hidden-object', 'open book magic tome stand')
def _():
    # turned post on a claw base
    lathe([(0, .10), (.052, .10), (.064, .115), (.070, .135), (.060, .155), (.042, .165), (.047, .175), (.047, .185), (.036, .20), (.033, .26), (.040, .36), (.049, .45), (.052, .52), (.046, .575), (.036, .60), (.050, .612), (.052, .625), (.038, .64), (.032, .67),
           (.030, .78), (.036, .84), (.056, .87), (.058, .885), (.044, .90), (.060, .925), (.060, .95), (0, .95)], m='walnut', seg=28, sm=1, soft=40)
    for i in ring(8, 0):
        tube([(.0365, 0, .27), (.0435, 0, .36), (.052, 0, .45), (.0545, 0, .52), (.049, 0, .565)], [.002, .0055, .0065, .006, .002], 'walnut', 8, 5)
    for i in ring(3, 0, 30):
        rows = []
        for u in np.linspace(0, 1, 18):
            x, z = .035+.215*u, .145+.035*math.sin(u*3.0)-.125*u**1.6
            w, h = .026-.006*u, .030-.012*u
            rows.append([(x+h*.3*math.sin(a), w*math.cos(a), z+h*math.sin(a)) for a in np.radians(np.arange(0, 360, 20))])
        loft(rows, 'walnut', soft=60, grain='x')
        sdf([((.262, 0, .036), None, (.034, .031, .030))]+[((.270, y, .034), (.303, y*1.6, .017), .0125, .009) for y in (-.022, 0, .022)], .006, 34, 'walnut')
        for y in (-.022, 0, .022):
            lathe([(0, 0), (.0068, .001), (.005, .011), (0, .019)], (.303, y*1.6, .016), 'brass', 10, (0, 112, 0))
        tube([(.052, .018, .172), (.10, .026, .176), (.115, .018, .150), (.095, .010, .148), (.092, .016, .160)], [.006, .006, .005, .004, .002], 'walnut', 8)
    with at(0, 0, 1.0, (35, 0, 0)):
        # framed desk with moulded edge, carved apron, page ledge, candle arms
        box(.60, .42, .018, (0, 0, .0), 'oak', b=.003, grain='x')
        for s in sides():
            box(.66, .040, .034, (0, s*.215, -.008), 'walnut', b=.009, grain='x')
            box(.040, .47, .034, (s*.315, 0, -.008), 'walnut', b=.009, grain='y')
            for y in sides():
                rivet((s*.315, y*.215, .026), .0085, m='brass')
        box(.60, .022, .030, (0, -.196, .022), 'walnut', b=.007, grain='x')
        # tome: tooled boards, corner mounts, page block and curled leaves
        lea = 'leather~.8#4b1a2c'
        for s in sides():
            box(.268, .372, .009, (s*.139, .012, .0195), lea, (0, -s*2, 0), b=.003)
            for y in sides():
                with at(s*.254, .012+y*.166, .0165, (0, 0, 0)):
                    extr(soften(np.array([(s*.022, y*.022), (s*.022, y*-.030), (s*.004, y*-.012), (s*-.012, y*.004), (s*-.030, y*.022)]), .004), .0135, (0, 0, 0), 'brass', 'xy', b=.0015)

        def page(x, k=1.):
            t = x/.245
            return .0295+k*(.030*math.sin(t*2.75)*(1-.42*t)+.006*(1-t))
        for s in sides():
            for j in range(7):
                k = 1-.11*j
                sheet(lambda u, v: (s*(.0025+(.243-.0011*j)*u), -.158+.0006*j+(.338-.001*j)*v, page(.243*u, k)-.0004*j), 20, 2, 'paper#e6d8b4' if j else 'paper#efe4c6', .0021)
            tube([(s*.004, -.158, .0265), (s*.12, -.158, .0275), (s*.246, -.158, .0262)], .0024, 'paper#c9b88c', 6, 3)
        sheet(lambda u, v: (.0025+.236*math.sin(u*1.15), -.156+.334*v, page(.0, 1)+.105*(1-math.cos(u*1.25))+.016*math.sin(v*2.5+u*2)*u), 18, 8, 'paper#f1e7cb', .0012)
        # writing: lines broken into words, a drop capital and a drawn sigil
        for s in (-1, 1):
            for i in range(12):
                x = .026 if not (s < 0 and i < 3) else .026
                y = .150-i*.0225
                while x < .215:
                    L = rand(.012, .036)
                    if s > 0 and i > 3 and i < 10 and .055 < x+L/2 < .20 or s < 0 and i < 3 and x > .165:
                        x += L+.006
                        continue
                    x1 = min(x+L, .222)
                    sheet(lambda u, v: (s*(x+(x1-x)*u), y+.0050*v, page(x+(x1-x)*u)+.0028), 3, 1, 'cloth~.2#2e211b', 0)
                    x += L+.006
        with at(-.19, .128, page(.19)+.0022):
            box(.036, .038, .0006, (0, 0, -.0006), 'cloth~.2#9c2430', b=0)
            box(.0055, .030, .0008, (-.009, 0, 0), 'gold', b=0)
            box(.022, .0055, .0008, (.001, .012, 0), 'gold', b=0)
            box(.017, .0055, .0008, (-.001, 0, 0), 'gold', b=0)
        for r_, m in ((.052, 'cloth~.2#2b4a8c'), (.044, 'cloth~.2#2b4a8c'), (.018, 'gold')):
            t = np.linspace(0, TAU, 49)[:-1]
            x = .128+r_*np.cos(t)
            tube(np.c_[x, -.012+r_*np.sin(t), [page(q)+.0018 for q in x]], .0010, m, 5, 0, True)
        for i in range(5):
            a, b = math.pi/2+i*TAU*2/5, math.pi/2+(i+1)*TAU*2/5
            q = [(.128+.044*((1-f)*math.cos(a)+f*math.cos(b)), -.012+.044*((1-f)*math.sin(a)+f*math.sin(b))) for f in np.linspace(0, 1, 7)]
            tube([(x, y, page(x)+.0018) for x, y in q], .0010, 'gold', 5, 0)
        sheet(lambda u, v: (.0035+.013*(u-.5), -.186-.055*v+.36*(1-v)*(1-v), .0335+.004*math.sin(v*6)-.06*max(v-.72, 0)), 2, 16, 'cloth~.4#a31c2c', .0009)
    for s in sides():
        tube([(s*.33, .08, 1.03), (s*.40, .06, 1.02), (s*.44, .05, 1.06), (s*.44, .05, 1.11)], [.009, .008, .007, .008], 'brass', 12)
        lathe([(0, 0), (.012, 0), (.030, .008), (.037, .015), (.034, .015), (.019, .008), (.019, .024), (0, .024)], (s*.44, .05, 1.105), 'brass', 28)
        candle(.085 if s > 0 else .062, .0155, (s*.44, .05, 1.122))


@asset('fantasy', 'stone-rune-altar', RPG+' god-game', 'shrine ritual')
def _():
    st, gl = 'stone#8b887f', 'glow#38e0c0*1.4'
    # stepped base from separate worn flagstones
    for z, W, D, h, nx, ny in ((0, 2.0, 1.3, .13, 5, 3), (.13, 1.66, 1.0, .13, 4, 3)):
        xs = np.linspace(-W/2, W/2, nx+1)
        ys = np.linspace(-D/2, D/2, ny+1)
        for i in range(nx):
            for j in range(ny):
                if 0 < i < nx-1 and 0 < j < ny-1 and z == 0:
                    continue
                w, d = xs[i+1]-xs[i], ys[j+1]-ys[j]
                tinted(lambda: slabstone(w-.008, d-.008, h, ((xs[i]+xs[i+1])/2, (ys[j]+ys[j+1])/2, z+rand(-.006, .003)), st, (rand(-.5, .5), rand(-.5, .5), 0), .008, 7, chips=2), .78, 1.08)
    box(1.5, .7, .11, (0, 0, .02), 'soil', b=0)
    # carved supports with glowing runes
    for x in sides():
        tinted(lambda: slabstone(.40, .68, .10, (x*.47, 0, .255), 'granite', (0, 0, 0), .010, 9), .85, 1.)
        tinted(lambda: slabstone(.32, .58, .40, (x*.47, 0, .352), 'granite', (0, 0, 0), .012, 11, .93), .85, 1.)
        tinted(lambda: slabstone(.40, .68, .085, (x*.47, 0, .748), 'granite', (0, 0, 0), .010, 9), .85, 1.)
        for f in sides():
            with at(x*.47, f*.285, .39, (0, 0, 0 if f < 0 else 180)):
                for k in range(2):
                    rune(k*3+(1 if x > 0 else 4), .13, ((-.07, .055)[k], .010, .10), gl, (2, 0, 0))
                for q in (.055, .27):
                    tube([(-.12, .006, q), (0, .004, q), (.12, .006, q)], .0045, gl, 6, 2)
    # table slab: cracked, with a carved border and ritual circle
    tinted(lambda: slabstone(1.02, .92, .13, (-.315, 0, .832), 'stone#9c988e', (0, 0, 0), .013, 15), .95, 1.)
    tinted(lambda: slabstone(.62, .92, .13, (.512, .004, .830), 'stone#9c988e', (0, .8, .5), .013, 13), .92, 1.)
    z = .9665
    for r_, t in ((.285, .0055), (.235, .0035)):
        torus(r_, t, (-.02, 0, z), gl, seg=56, seg2=6)
    for i in ring(12, .26):
        with at(0, 0, z, (90, 0, 90)):
            rune(i*5, .036, (0, 0, -.018), gl)
    for i in range(3):
        a = np.radians([90+i*120, 210+i*120])
        rod((-.02+.235*math.cos(a[0]), .235*math.sin(a[0]), z), (-.02+.235*math.cos(a[1]), .235*math.sin(a[1]), z), .0035, gl, seg=6)
    # offering bowl on lion feet, embers inside
    with at(-.02, 0, .965):
        lathe([(0, .034), (.05, .034), (.055, .038), (.10, .052), (.142, .086), (.158, .122), (.168, .128), (.170, .134), (.164, .139), (.152, .134), (.136, .092), (.096, .064), (0, .056)], m='bronze', seg=48)
        for i in ring(24, .1645):
            ball(.0048, (0, 0, .1395), 'gold', seg=8, rows=5)
        for i in ring(3, .075, 30):
            tube([(0, 0, .046), (.030, 0, .040), (.034, 0, .018), (.028, 0, .006)], [.010, .013, .009, .013], 'bronze', 10)
        for i in range(16):
            a, r_ = rand(0, TAU), rand(0, .095)
            rock(rand(.028, .05), rand(.028, .05), rand(.02, .034), (r_*math.cos(a), r_*math.sin(a), .066+rand(0, .02)+.25*r_*r_*6), 'glow#ff6a24' if i % 3 == 0 else 'stone#2a2624', sub=1)
        flame(.26, .085, (0, 0, .085))
    for x, y, h in ((-.70, .30, .15), (-.62, .345, .09), (-.67, -.29, .11), (.70, -.28, .17), (.62, -.33, .08), (.68, .28, .12)):
        candle(h, .026, (x, y, .960))
    # ritual knife, scattered bones, moss in the joints
    with at(.36, -.22, .968, (0, 0, 28)):
        with at(0, 0, .004, (0, 90, 0)):
            blade([(.014, 0), (.017, .06), (.011, .15), (0, .19)], .006, 'silver', curve=.012)
            lathe([(0, -.095), (.010, -.095), (.012, -.085), (.0075, -.075), (.0095, -.045), (.0075, -.012), (.018, -.006), (.018, .002), (0, .002)], m='bone#3a2c22', seg=16)
    r = np.random.default_rng(4)
    for i in range(26):
        x, y = r.uniform(-1, 1), r.choice([-1, 1])*r.uniform(.5, .655)
        if i < 15:
            moss(r.uniform(.05, .12), (x, y*(1 if i % 3 else .93), .135 if abs(y) > .505 else .27), (1.3, 1, .2))


@asset('fantasy', 'goblin-raider', RPG+' tower-defense', 'enemy creature character')
def _():
    S.budget = 46000
    S.lean *= 1.15
    g, d, l, warm = '#66763a', '#3b4a24', '#97965a', '#8c5a40'
    cone, ell, tone = M4.cone, M4.ell, M4.paint
    keep, S.lean = S.lean, 1.25
    grip = np.array([.292, -.055, .700])

    def mottled(P):
        """Blotched, sun-darkened skin: patches, freckles over the back and paler folds."""
        a, b, f = waves(P, 9, 3), waves(P, 26, 8), waves(P, 70, 5)
        k = 1+.16*a+.10*b
        k -= .34*np.clip(f-.42, 0, 1)*np.clip(.55+P[:, 1]*4, 0, 1)*2
        return np.c_[k*(1+.05*b), k, k*(1-.08*a)]

    # ---- head: heavy brow, hooked nose, wide snarl
    H = [ell((0, -.085, .868), (.108, .118, .090), g), ell((0, -.150, .792), (.086, .074, .046), g), cone((0, .015, .845), (0, -.02, .735), .066, .072, g),
         ell((0, -.180, .806), (.062, .046, .033), g), cone((0, -.160, .757), (0, -.212, .741), .030, .017, l),
         cone((0, -.182, .884), (0, -.252, .846), .017, .020, g), cone((0, -.252, .846), (0, -.287, .800), .023, .0145, warm), ell((0, -.02, .93), (.05, .08, .035), d)]
    for s in sides():
        H += [cone((s*.010, -.203, .882), (s*.058, -.196, .905), .0165, .0175, g), cone((s*.058, -.196, .905), (s*.100, -.140, .908), .0165, .011, g),
              ell((s*.077, -.150, .832), (.032, .036, .022), l), cone((s*.026, -.212, .828), (s*.066, -.190, .795), .012, .008, g),
              ell((s*.0225, -.252, .820), (.0125, .017, .0125), warm), cone((s*.092, -.100, .795), (s*.088, -.150, .775), .026, .018, g),
              cone((s*.090, -.055, .870), (s*.128, -.036, .884), .034, .024, g),
              tone(ell((s*.048, -.200, .846), (.036, .03, .024), '#5a3a34', k=.018))]
    for x, y, z, r in ((.071, -.158, .860, .0065), (.040, -.182, .925, .0055), (-.088, -.140, .815, .0070), (-.018, -.262, .853, .0060), (.018, -.225, .757, .0055), (-.055, -.110, .950, .0065), (.012, -.277, .826, .0040)):
        H.append(ell((x, y, z), r, warm, k=.006))
    C = [ell((s*.0475, -.203, .860), (.0285, .024, .0195), k=.008, rot=(0, s*14, 0)) for s in sides()]
    for s in sides():
        C += [cone((0, -.234, .782), (s*.042, -.222, .780), .0115, .0115, k=.006), cone((s*.042, -.222, .780), (s*.078, -.175, .802), .0110, .0045, k=.006),
              cone((s*.0115, -.281, .806), (s*.0165, -.262, .818), .0052, .0050, k=.004)]
    folds = M4.wrinkles([((0, -.205, .935), .042, (0, .25, 1), .0024, 74), ((0, -.225, .868), .026, (.15, .3, 1), .0026, 110),
                         ((.090, -.165, .800), .030, (1, .9, .4), .0020, 95), ((-.090, -.165, .800), .030, (-1, .9, .4), .0020, 95), ((0, -.02, .77), .05, (0, .3, 1), .0024, 60)], .0009, 34.)
    H += [tone(ell((0, -.212, .782), (.075, .024, .0085), '#3a1512', k=.008))]
    M4.sculpt(H, .020, .0046, 'skin', C, folds, .00060, blur=.010, shade=mottled)
    S.lean = keep
    for s in sides():
        eyeball((s*.0475, -.176, .860), (s*.12, -1, -.05), .0255, '#e8a41c', .50, .80, '#d8cf9a', .34, 'skin#56642f', .70, seg=26)
        mid = spline([(s*.108, -.040, .872), (s*.200, -.010, .912), (s*.300, .026, .955), (s*.405, .070, .985)], 6)

        def ear(u, v):
            c_ = [np.interp(v, np.linspace(0, 1, len(mid)), mid[:, i]) for i in range(3)]
            q = 2*u-1
            w_ = .0535*min(1, .52+2.0*v)*max(0, 1-v**1.7)**.80+.0012
            nick = .010*max(0, 1-abs(v-.62)/.035)+.007*max(0, 1-abs(v-.38)/.025) if q < -.5 else 0
            low_ = 1.16 if q < 0 else .86
            fold = -.034*(q*q-.35)*(1-v)**.55-.006*math.sin(q*7+v*4)*(1-v)
            return c_[0], c_[1]+fold+.010*math.sin(v*math.pi), c_[2]+(q*low_*(w_-nick))
        p = sheet(ear, 14, 22, 'skin#ffffff', .0065, soft=75)
        h_ = len(p.V)//2
        first = p.V[:h_, 1].mean() < p.V[h_:, 1].mean()
        front_ = (np.arange(len(p.V)) < h_) == first
        t_ = np.clip((np.abs(p.V[:, 0])-.12)/.27, 0, 1)
        skin_, in_ = blend(np.clip(t_*1.15, 0, 1), g, g, warm), blend(np.clip(t_, 0, 1), '#7a4a3c', '#94604a', '#7c4a34')
        vein = np.clip(waves(p.V*[.5, 1, 1], 38, 4)*1.4-.35, 0, 1)[:, None]
        p.tint = np.where(front_[:, None], in_*(1-.45*vein), skin_)*(1+.12*waves(p.V, 20, 3))[:, None]
        torus(.0165, .0019, (s*.318, .030, .948), 'gold', (0, 20, 0), 20, 6, axis='x')
    torus(.0125, .0018, (-.352, .046, .962), 'iron', (0, -10, 0), 18, 6, axis='x')
    # crooked teeth, two of them tusks
    M4.sculpt([cone((-.040, -.186, .780), (0, -.200, .779), .013, .014, '#4a1512'), cone((.040, -.186, .780), (0, -.200, .779), .013, .014, '#4a1512')], .01, .006, 'gloss')
    arch_ = lambda x: -.2255+3.6*x*x
    for x, h, up, w in ((-.050, .031, 1, .0074), (-.034, .012, 1, .0052), (-.021, .015, 1, .0054), (-.007, .011, 1, .0052), (.009, .014, 1, .0056), (.024, .010, 1, .0050), (.037, .013, 1, .0052), (.052, .034, 1, .0078),
                        (-.041, .013, -1, .0050), (-.027, .010, -1, .0050), (-.013, .015, -1, .0056), (.002, .009, -1, .0048), (.031, .015, -1, .0056), (.044, .010, -1, .0048)):
        lathe([(0, -.006), (w, -.003), (w*.92, h*.35), (w*.45, h*.8), (0, h)], (x, arch_(x)+.004, .772+1.4*x*x if up > 0 else .793+1.4*x*x), ('bone#c9b27a', 'bone#b89a5e', 'bone#d8c794')[int(abs(x)*999) % 3], 9,
              (-10 if up > 0 else 172, x*-160, 0), soft=60)
    # greasy topknot bound with cord
    G_ = []
    for i in range(34):
        a, r = S.rng.uniform(-math.pi, math.pi), S.rng.uniform(.3, 1)
        p0 = np.array([.046*r*math.sin(a), -.055+.070*r*math.cos(a), 0])
        p0[2] = .868+.090*math.sqrt(max(0, 1-(p0[0]/.108)**2-((p0[1]+.085)/.118)**2))+.002
        G_.append([p0, p0*[.45, .5, 0]+[0, -.012, .982], (p0[0]*.12, .004+p0[1]*.1, 1.004)])
    hair(G_, .017, ('#1a130e', '#3d2b1c'), (0, -.05, .88), 3, .9)
    G_ = []
    for i in range(24):
        a = i*2.4
        e = S.rng.uniform(.7, 1.2)
        G_.append([(.004*math.cos(a), .004, .995), (.020*math.cos(a), .024+.014*math.sin(a), 1.046), (.050*math.cos(a)*e, .078+.034*math.sin(a), 1.030-.02*e), (.066*math.cos(a)*e, .118+.03*math.sin(a), .955-.03*e)])
    hair(G_, .016, ('#1a130e', '#4a3422'), (0, .02, .98), 3, .4)
    wrap([(0, -.002, .984), (0, .003, 1.002), (0, .009, 1.018)], [.0125, .0115, .0135], 5, .0065, 'leather~.4#7a2a1c', .002)

    # ---- body: lean, hunched, ribs and sinew
    B = [ell((0, -.030, .628), (.112, .088, .088), g), ell((0, -.038, .515), (.094, .086, .078), l), ell((0, -.004, .445), (.122, .102, .046), g), ell((0, .022, .505), (.100, .070, .062), g), cone((0, .035, .705), (0, -.01, .765), .066, .056, g),
         cone((0, .055, .70), (0, .062, .46), .024, .022, d)]
    for z in (.735, .69, .645, .60, .555, .51, .465):
        B.append(ell((0, .080-.9*abs(z-.62)**2, z), (.011, .012, .013), d, k=.012))
    for s in sides():
        B += [ell((s*.052, -.090, .660), (.050, .026, .032), g), ell((s*.026, -.108, .555), (.024, .016, .022), l), ell((s*.025, -.110, .510), (.024, .017, .021), l), ell((s*.026, -.100, .466), (.024, .017, .021), l),
              ell((s*.060, .040, .665), (.046, .032, .058), d), cone((s*.045, .015, .752), (s*.140, .0, .716), .036, .034, g), ell((s*.152, -.004, .694), (.047, .046, .048), g), cone((s*.055, -.082, .425), (s*.090, -.045, .460), .018, .016, g), tone(ell((s*.056, -.114, .648), (.0085, .010, .0085), warm, k=.006))]
    A = {-1: [(-.152, -.004, .694), (-.262, .040, .585), (-.300, -.080, .535)], 1: [(.152, -.004, .694), (.262, .065, .610), tuple(grip+[0, .010, -.012])]}
    for s, (a, e, w) in A.items():
        a, e, w = map(np.array, (a, e, w))
        u = (e-a)/np.linalg.norm(e-a)
        f = np.cross(u, (w-e)/np.linalg.norm(w-e))
        b = np.cross(f, u)
        b = b/np.linalg.norm(b)*(1 if b @ (w-e) > 0 else -1)
        B += [cone(a, e, .033, .025, g), ell(a*.48+e*.52+b*.015, (.031, .030, .033), l), ell(a*.5+e*.5-b*.016, (.027, .027, .036), d), cone(e, e-u*-.004-b*.010, .023, .017, warm),
              cone(e, w, .027, .0165, g), ell(e*.72+w*.28+b*.008, (.029, .031, .029), g), cone(e*.6+w*.4, w, .012, .010, l)]
    F = {}
    for s in sides():
        hp, k, f = np.array([s*.068, .0, .405]), np.array([s*.128, -.092, .262]), np.array([s*.118, .040, .098])
        F[s] = f
        B += [cone(hp, k, .058, .035, g), ell(hp*.55+k*.45+[s*.010, -.014, .008], (.042, .046, .060), g), ell(k+[0, -.018, .004], (.024, .018, .026), warm), cone(k, f, .033, .0185, g),
              ell(k*.66+f*.34+[0, .024, .004], (.026, .032, .044), d), cone(k+[0, -.016, -.02], f+[0, -.012, 0], .014, .012, l), cone(f, f+[0, .024, -.052], .020, .021, d),
              cone(f+[0, .004, -.044], f+[s*.014, -.092, -.068], .026, .020, g), ell(f+[s*.017, .004, .002], (.010, .012, .012), l, k=.012)]
        for i in range(3):
            o = f+[s*(.014+(i-1)*.024), -.094, -.071]
            m_ = o+[s*(i-1)*.010, -.030, .010]
            B += [cone(o, m_, .0145, .0125, g, k=.010), cone(m_, m_+[s*(i-1)*.006, -.026, -.010], .0120, .0105, warm, k=.008)]
    ribs = M4.wrinkles([((s*.075, -.045, .585), .050, (s*.25, -.25, 1), .0034, 34) for s in sides()]+[((0, -.115, .490), .05, (0, 0, 1), .0014, 60)], .0009, 26.)
    low = [q for q in B]
    S.lean = 1.4
    M4.sculpt(B, .026, .0078, 'skin', (), ribs, .0018, blur=.016, shade=mottled)
    S.lean = keep

    def cling(p, c, off):
        """Push p out from the body's middle c until it lies off above the skin."""
        p, c = np.asarray(p, float), np.asarray(c, float)
        v = (p-c)/np.linalg.norm(p-c)
        t = np.linspace(0, .4, 400)
        q = M4._field(c+t[:, None]*v, low, .026, (), None)
        return c+v*(t[np.argmax(q > off)] if (q > off).any() else .2)

    # ---- hands with claws
    def hand(curl, up, thumb, spread, at_, rot):
        with at(*at_, rot=rot):
            q = digits((0, 0, 0), (0, -1, 0), 4, .078, .0098, spread, curl, up, g, thumb)
            n = len(q)
            M4.sculpt([cone((0, .030, 0), (0, -.004, 0), .0160, .0170, g)]+[cone(a, b, r0, r1, warm if 3 <= i < 15 and i % 3 == 0 or i == n-1 else g) for i, (a, b, r0, r1, _) in enumerate(q)]
                      + [ell(np.asarray(q[3+3*i][0])+np.asarray(up)*.004, .0098, warm) for i in range(4)], .007, .0033, 'skin', (), None, .0005, blur=.006, shade=mottled)
            for a, b, r0, r1, _ in [q[i] for i in (5, 8, 11, 14)]+[q[-1]]:
                t = np.asarray(b)-a
                t = t/np.linalg.norm(t)
                dn = -np.asarray(up, float)
                b = np.asarray(b)+t*r1*.6
                tube([b-t*.004, b+t*.009+dn*.001, b+t*.022+dn*.006], [.0066, .0052, .0007], 'bone#2e251a', 8, 3)
    hand(.34, (0, 0, 1), -1, .034, (-.302, -.088, .532), (12, 0, -10))
    hand(1.02, (1, 0, 0), 1, .0215, grip, (-16, 0, -6))
    for s in sides():
        for i in range(3):
            o = F[s]+[s*(.014+(i-1)*.024)+s*(i-1)*.017, -.152, -.071]
            tube([o+[0, .006, .003], o+[0, -.008, .001], o+[0, -.020, -.009]], [.0088, .0068, .0008], 'bone#2e251a', 9, 3)

    # ---- hide kilt with a fur hem, belt, pouch, bottle and a stolen purse
    r = np.random.default_rng(3)
    jag = np.interp(np.linspace(0, 1, 97), np.linspace(0, 1, 27), r.uniform(0, 1, 27))

    def kilt(u, v, o=0., L0=.120):
        a = TAU*u
        L = L0+.070*jag[int(round(u*96)) % 97]+.035*max(0, -math.sin(a))
        k = 1+.34*v**.8+.055*v*math.sin(a*9)+.03*v*math.sin(a*17+1)+o
        return .121*k*math.cos(a), .101*k*math.sin(a)-.006, .462-L*v
    p = sheet(kilt, 72, 8, 'leather~1.2#ffffff', .005)
    paint(p, lambda P: blend(np.clip(.5+.45*waves(P, 14, 6)-(.36-P[:, 2])*2.2, 0, 1), '#2f1f13', '#6a4a2c', '#8a6640'))
    fr = [p]
    p = sheet(lambda u, v: kilt(u, v, .035, .045), 72, 3, 'leather~1.2#ffffff', .006)
    paint(p, lambda P: blend(np.clip(.5+.5*waves(P, 20, 2), 0, 1), '#4a3a2a', '#7a6448'))
    fur(.036, (0, 0, -1), [p], 620, .7, .22)
    a = np.linspace(0, TAU, 41)[:-1]
    loft([[(q[0]*math.cos(t), q[0]*.83*math.sin(t)-.006, .458+q[1]) for q in ((.118, -.020), (.133, -.020), (.136, 0), (.133, .020), (.118, .020))] for t in np.r_[a, a[:1]]], 'leather~.6#33200f', caps=False, soft=40)
    pipe(.027, .019, .009, (0, -.121, .458), 'brass', axis='y', seg=24)
    box(.0055, .007, .036, (.004, -.128, .458), 'brass', c=True)
    for t in np.radians((-140, -122, -58, -40, 20, 160)):
        ball(.0060, (.136*math.cos(t), .113*math.sin(t)-.006, .458), 'brass', seg=9, rows=5)
    with at(-.100, -.090, .415, (0, 0, -48)):
        M4.sculpt([ell((0, 0, 0), (.034, .021, .036)), ell((0, 0, .016), (.034, .023, .020))], .010, .005, 'leather~.6#6a4622')
        extr(soften([(-.034, .0), (.034, 0), (.029, .038), (-.029, .038)], .008), .006, (0, -.0235, -.006), 'leather~.6#3b2412', 'xz')
        ball(.0052, (0, -.0285, .003), 'brass', seg=10, rows=6)
    with at(.108, -.074, .432, (0, 10, 40)):
        lathe([(0, -.062), (.015, -.062), (.019, -.054), (.019, -.026), (.008, -.012), (.0075, .0), (.010, .002), (.010, .006), (0, .006)], m='glass#7a2a24', seg=16)
        cyl(.0075, .014, (0, 0, .004), 'wood#b08a5a', seg=10)
        torus(.0095, .0022, (0, 0, -.004), 'rope#a08a60', seg=14, seg2=5)
    # chest strap laid over the ribs, hung with teeth
    way = spline([(.115, -.02, .735), (.095, -.12, .690), (.035, -.16, .610), (-.035, -.16, .535), (-.105, -.10, .470)], 7)
    q = [cling(c, (0, -.015, c[2]-.01), .002) for c in way]
    unit = lambda v: v/np.linalg.norm(v)
    N = [unit(c-np.array([0, -.015, c[2]-.01])) for c in q]
    T_ = np.gradient(np.array(q), axis=0)
    X_ = np.cross(T_, N)
    X_ /= np.linalg.norm(X_, axis=1)[:, None]
    loft([[c+x*o+n*h for o, h in ((-.0165, -.002), (-.0150, .007), (.0150, .007), (.0165, -.002))] for c, x, n in zip(q, X_, N)], 'leather~.6#4a2d17', soft=40)
    for c, n in list(zip(q, N))[4:-3:5]:
        ball(.0068, c+n*.0068, 'brass', seg=10, rows=6)
    # studded shoulder plate, bracers, foot wraps, teeth on a cord
    with at(.172, -.002, .708, (0, 34, 0)):
        for i in range(3):
            ball(.071-.003*i, (0, 0, -.006-i*.019), 'iron#565a62', s=(1.04, 1.06, .72), lo=6, seg=26, rows=14)
            torus(.0725-.003*i, .0040, (0, 0, .000-i*.019), 'iron#7a7c82', seg=20, seg2=5)
        for a in (-60, 0, 60):
            with at(0, 0, .020, (0, 0, a)):
                lathe([(0, 0), (.0110, 0), (.0085, .018), (.004, .036), (0, .046)], (.0, -.036 if a == 0 else -.032, .020), 'bone#cdbb8a', 10, (36, 0, 0))
    for s, (a, e, w) in A.items():
        e, w = np.array(e), np.array(w)
        wrap([e*.62+w*.38, e*.3+w*.7, e*.04+w*.96], [.0335, .0290, .0225], 5, .0185, 'leather~.6#5a3820', .0035)
    for s in sides():
        f, k = F[s], np.array([s*.128, -.092, .262])
        wrap([f*.52+k*.48, f*.8+k*.2, f+[0, .004, -.012]], [.0345, .0275, .0250], 6, .0150, 'leather~.6#9a8a66', .0035)
    cord = [cling((.17*math.sin(t), -.03-.15*math.cos(t), .735-.035*math.cos(t)), (0, -.01, .725-.035*math.cos(t)), .004) for t in np.radians(np.linspace(-56, 56, 13))]
    tube(cord, .0028, 'rope#5a4630', 6, 2)
    for i in range(2, 11):
        t = math.radians(np.linspace(-56, 56, 13)[i])
        lathe([(0, .003), (.0055, .0), (.0052, -.008), (.0025, -.021), (0, -.028+.006*(i % 2))], cord[i]+np.array([0, -.004, -.001]), 'bone#d0bd8c', 8, (-14, 0, math.degrees(t)))

    # ---- notched seax in the raised fist
    with at(*grip, rot=(-16, 0, -6)):
        with at(-.026, -.054, .0):
            lathe([(0, -.066), (.011, -.064), (.0140, -.055), (.0105, -.044), (.0095, 0), (.0105, .040), (0, .040)], m='bone#4a3626', seg=16)
            wrap([(0, 0, -.038), (0, 0, 0), (0, 0, .034)], [.0100, .0096, .0102], 7, .0090, 'leather~.4#2a1a0f', .0018)
            extr(soften([(-.020, 0), (.029, 0), (.031, .011), (-.018, .011)], .004), .020, (0, 0, .038), 'iron#5b5d63', 'yz')
            o = [(-.015, 0), (.023, 0), (.0275, .07), (.0250, .077), (.0290, .084), (.032, .146), (.0285, .153), (.0325, .161), (.030, .215), (.006, .285), (-.013, .230), (-.0160, .12)]
            extr([(-y, z) for y, z in o][::-1], .0062, (0, 0, .048), 'steel#a9acb0', 'yz', b=.0026, grain='z')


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
    c, g = 'enamel#56646f', 'gunmetal'

    def shell():
        loft([[(x*k, y*k2, z) for x, y in rrect(1.10, .74, .07, 5)] for z, k, k2 in ((.05, .95, .93), (.07, .98, .97), (.10, 1, 1), (.60, 1, 1), (.63, .98, .97), (.65, .95, .93))], c)
    z = [(slab(rrect(.50, .24, .03, x=-.10, y=.24), -.5, -.30, 'xz'), 'enamel#475460', .004), (slab(rrect(.20, .24, .03, x=.32, y=.24), -.5, -.30, 'xz'), g, .004),
         (slab(rrect(.74, .30, .03, x=0, y=.32), .30, .5, 'xz'), 'enamel#475460', .004), (slab([(-.8, .468), (.8, .468), (.8, .478), (-.8, .478)], -.5, .5, 'xz'), 'black', 0)]
    for s in sides():
        z += [(slab(rrect(.42, .28, .03, x=0, y=.27), s*.45, s*.7, 'yz'), 'enamel#475460', .004)]
    panels(shell, c, z)
    for x in sides():
        for y in sides():
            for z0, h in ((0, .17), (.53, .17)):
                loft([[(x*.475+u*k, y*.295+v*k, q) for u, v in rrect(.21, .21, .045, 4)] for q, k in ((z0, .88), (z0+.012, .97), (z0+.022, 1), (z0+h-.022, 1), (z0+h-.012, .97), (z0+h, .88))], g, soft=30)
            for z0 in (.05, .125, .575, .645):
                bolt((x*.475, y*.402, z0), .011, (-y*90, 0, 0))
                bolt((x*.582, y*.295, z0), .011, (0, x*90, 0))
            for f, a in (((x*.475, y*.40), 0), ((x*.58, y*.295), 90)):
                pass
        # recessed carry handles
        with at(x*.548, 0, .27, (0, 0, x*90)):
            box(.30, .02, .13, (0, 0, 0), 'black', c=True, b=.004)
            for q in sides():
                box(.03, .05, .05, (q*.115, -.018, .01), g, c=True, b=.006)
            tube([(-.115, -.036, .012), (-.108, -.052, -.012), (0, -.058, -.020), (.108, -.052, -.012), (.115, -.036, .012)], .0105, 'steel', 12)
            box(.11, .026, .026, (0, -.058, -.020), 'rubber', c=True, b=.008)
    # hazard stripe band, inset between the corners
    box(.70, .012, .062, (0, -.371, .43), 'paint#e8a012', c=True, b=.002)
    for i in range(11):
        extr([(-.018, -.0295), (.014, -.0295), (.030, .0295), (-.002, .0295)], .0135, (-.315+i*.062, -.3715, .43), 'black', 'xz', b=0)
    # latches across the lid seam
    for x in (-.24, .24):
        box(.085, .022, .10, (x, -.375, .52), 'steel', c=True, b=.004)
        box(.062, .030, .050, (x, -.381, .535), g, c=True, b=.005)
        cyl(.0075, .10, (x, -.388, .505), 'darksteel', axis='x', seg=12)
        tube([(x-.02, -.392, .515), (x-.02, -.402, .545), (x+.02, -.402, .545), (x+.02, -.392, .515)], .0045, 'steel', 8, 4)
    # keypad, status lights and data port
    with at(.32, -.374, .24):
        box(.15, .012, .19, (0, 0, 0), 'black', c=True, b=.004)
        box(.118, .008, .046, (0, -.007, .060), 'screen#2fd0ff', c=True, b=.002)
        for i in range(3):
            for j in range(4):
                box(.026, .010, .021, (-.038+i*.038, -.008, .016-j*.028), 'rubber' if (i, j) != (2, 3) else 'glow#35ff7a', c=True, b=.003)
        for i, m in enumerate(('glow#35ff7a', 'glow#35ff7a', 'glow#ff4a3a')):
            lathe([(0, 0), (.0075, 0), (.0075, .004), (.004, .008), (0, .009)], (-.038+i*.038, -.005, .112), m, 14, (90, 0, 0))
    louvres(.36, .16, 8, (-.10, -.372, .235), g, frame='darksteel', d=.014)
    for x, q in ((-.33, .125), (.13, .125), (-.33, .35), (.13, .35)):
        screw((x, -.369, q), .009, (90, 0, 0))
    # ribbed lid with a stacking frame and tie-down rings
    for i in range(6):
        loft([[(-.32+i*.128+u*k, v*k3, q) for u, v in rrect(.07, .54, .02, 3)] for q, k, k3 in ((.645, 1.1, 1.02), (.664, 1, 1), (.671, .88, .985), (.671, .3, .9))], g, soft=30)
    for s in sides():
    for y in sides():
        rod((-.36, y*.325, .66), (.36, y*.325, .66), .014, 'steel', seg=14)
        for x in (-.3, 0, .3):
            box(.035, .045, .030, (x, y*.325, .640), g, b=.004)


@asset('scifi', 'command-console', SCI+' social-deduction', 'terminal computer bridge')
def _():
    w, d = 'paint#d6dbe0', 'gunmetal'
    # wrap-round desk in three angled bays
    prof = [(-.40, .10), (-.34, .10), (-.30, .58), (-.46, .655), (-.47, .70), (.02, .865), (.05, .865), (.16, .80), (.16, 0), (-.36, 0), (-.40, .03)]
    for k, (x, y, r) in enumerate(((0, 0, 0), (-.80, -.13, 24), (.80, -.13, -24))):
        W = .86 if k == 0 else .70
        with at(x, y, 0, (0, 0, -r if 0 else r*-1 if 0 else (-24 if k == 2 else 24 if k == 1 else 0)*-1 if 0 else {0: 0, 1: 24, 2: -24}[k]*-1)):
            def body(W=W):
                extr(soften(prof, .018), W, (0, 0, 0), w, 'yz', b=.012)
            z = [(slab(rrect(W-.16, .34, .03, x=0, y=.33), -.45, -.20, 'xz'), d, .004)]
            panels(body, w, z)
            louvres(W-.26, .22, 9, (0, -.312, .33), d, frame='darksteel', d=.016, rot=(4, 0, 0))
            for s in sides():
                box(.012, .30, .018, (s*(W/2+.001), -.05, .64), 'glow#37b8ff', c=True, b=.003)
                for q in (.17, .49):
                    screw((s*(W/2-.105), -.328+(q-.17)*.1, q), .009, (90, 0, 0))
            box(W-.06, .02, .012, (0, -.386, .075), 'glow#37b8ff*.8', c=True, b=.003)
            # sloped control deck
            with at(0, -.215, .79, (18.6, 0, 0)):
                box(W-.05, .46, .012, (0, 0, -.006), 'black', b=.004)
                if k == 0:
                    box(.46, .20, .010, (0, .105, .006), 'darksteel', b=.003)
                    box(.43, .172, .005, (0, .105, .0145), 'screen#0c3a5c', b=.001)
                    for i in range(4):
                        torus(.02+.018*i, .0009, (-.10, .105, .0205), 'glow#5fe0ff', seg=36, seg2=6)
                    for i in range(3):
                        ball(.0045, (-.10+.05*math.cos(i*2.2), .105+.05*math.sin(i*2.2), .021), 'glow#ffb23a', seg=8, rows=6)
                    for i in range(9):
                        box(.010, rand(.02, .11), .001, (.03+i*.018, .04+.02, .0198), 'glow#5affb0', b=0)
                    for r in range(4):
                        for q in range(12):
                            box(.0285, .022, .011, (-.18+q*.0325+(r % 2)*.006, -.045-r*.027, .006), 'plastic#cfd4d8' if (r+q) % 7 else 'plastic#4a90c8', b=.004)
                    box(.15, .022, .011, (0, -.153, .006), 'plastic#cfd4d8', b=.004)
                    torus(.030, .006, (.29, -.09, .008), 'darksteel', seg=28, seg2=8)
                    ball(.026, (.29, -.09, .012), 'gloss#b3261e', lo=0, seg=24)
                    for s in sides():
                        cyl(.016, .018, (-.30+.0*s, -.06+s*.045, .006), 'steel', seg=20)
                        box(.003, .014, .003, (-.30, -.06+s*.045+.004, .023), 'glow#ffb23a', b=0)
                else:
                    for i in range(2):
                        box(.24, .13, .010, (-.145+i*.29, .135, .006), 'darksteel', b=.003)
                        box(.215, .105, .005, (-.145+i*.29, .135, .0145), 'screen#123a52', b=.001)
                        n = 14
                        tube([(-.145+i*.29-.095+.19*t/n, .125+.034*math.sin(t*1.1+k)*math.exp(-abs(t-n/2)*.2), .0208) for t in range(n+1)], .0012, 'glow#5affb0' if i else 'glow#ff8a5a', 6, 2)
                        for t in range(5):
                            box(.19, .0007, .0006, (-.145+i*.29, .092+t*.02, .0196), 'glow#2f7fae', b=0)
                    for i in range(8):
                        box(.012, .115, .003, (-.27+i*.05, -.075, .0055), 'steel', b=.001)
                        box(.026, .020, .018, (-.27+i*.05, -.115+rand(0, .08), .0075), 'plastic#cfd4d8', b=.004)
                    for i in range(6):
                        cyl(.0095, .013, (.165+(i % 3)*.038, -.06-(i//3)*.045, .006), ('glow#ff5545', 'glow#46e0ff', 'glow#ffb23a')[i % 3], seg=18)
                        torus(.0125, .0022, (.165+(i % 3)*.038, -.06-(i//3)*.045, .007), 'steel', seg=20, seg2=6)
    # curved holo display on a rib mast
    for s in sides():
        tube([(s*.16, .10, .80), (s*.17, .16, .95), (s*.17, .13, 1.12)], .022, d, 14)
    box(.46, .06, .06, (0, .115, 1.12), d, c=True, b=.015)
    r0 = 1.15

    def P(a, z, r):
        a = math.radians(a)
        return r*math.sin(a), r*math.cos(a)-1.03, z
    for z0 in (1.03, 1.60):
        loft([[P(a, z0+q, r0+e) for e, q in ((-.012, -.016), (.028, -.016), (.034, 0), (.028, .016), (-.012, .016))] for a in np.linspace(-41, 41, 33)], 'black', soft=35)
    for a in (-41, 41):
        loft([[P(a+u, z, r0+e) for e, u in ((-.012, -.8), (.03, -.8), (.03, .8), (-.012, .8))] for z in (1.02, 1.61)], 'black', soft=30)
    sheet(lambda u, v: P(-40.5+81*u, 1.045+.54*v, r0+.012), 36, 2, 'screen#0b2f57', .012)

    def ui(a0, a1, z0, z1, m, n=4, r=0.):
        sheet(lambda u, v: P(a0+(a1-a0)*u, z0+(z1-z0)*v, r0+.001-r), n, 1, m, 0)
    for a in range(-36, 37, 6):
        ui(a, a+.12, 1.07, 1.56, 'glow#1f5f8f', 1)
    for i in range(6):
        ui(-37, 37, 1.09+i*.09, 1.0915+i*.09, 'glow#1f5f8f', 24)
    t = np.linspace(0, TAU, 57)[:-1]
    for q in (.045, .10, .155):
        tube([P(math.degrees(q*math.cos(k)/r0), 1.32+q*math.sin(k), r0-.001) for k in t], .0016, 'glow#7fe8ff*1.3', 6, 0, True)
    for i in range(5):
        a, q = i*1.35, .03+.028*i
        ball(.0085-.0008*i, P(math.degrees(q*math.cos(a)/r0), 1.32+q*math.sin(a), r0-.002), 'glow#ffb23a*1.3' if i else 'glow#ffe9a0*1.6', seg=12, rows=8)
    for i in range(7):
        h = (.10, .16, .07, .21, .13, .18, .11)[i]
        sheet(lambda u, v, i=i, h=h: P(15+i*2.9+2.1*u, 1.131+h*v, r0-.002), 1, 1, 'glow#5affb0', 0)
        ui(-35, -35+rand(6, 17), 1.52-i*.045, 1.535-i*.045, 'glow#8fe6ff' if i else 'glow#ffb23a', 4)
    ui(15, 35.5, 1.50, 1.535, 'glow#ff5545', 5)


@asset('scifi', 'cryo-pod', SCI+' survival-horror', 'sleep chamber capsule')
def _():
    w, d = 'paint#dde3e8', 'gunmetal'
    lathe([(0, 0), (.66, 0), (.68, .02), (.68, .075), (.655, .095), (.655, .115), (.675, .135), (.66, .21), (.60, .265), (.52, .285), (0, .285)], m=d, seg=48)
    for i in ring(12, .672, 15):
        box(.012, .09, .035, (.006, 0, .03), 'glow#5fdcff' if i % 3 == 0 else 'black', b=.003)
    for i in ring(12, .60):
        bolt((0, 0, .262), .013)
    lathe([(0, 2.13), (.50, 2.13), (.565, 2.15), (.60, 2.19), (.60, 2.235), (.585, 2.25), (.585, 2.265), (.60, 2.28), (.585, 2.36), (.50, 2.43), (.34, 2.47), (0, 2.48)], m=w, seg=48)
    torus(.592, .008, (0, 0, 2.257), 'glow#5fdcff', seg=56, seg2=6)

    def band(r, r2, a0, a1, n=28):
        return np.vstack([arc(r, a0, a1, n), arc(r2, a1, a0, n)])
    # back shell split into plates
    for a0, a1 in ((-22, 48), (49, 131), (132, 202)):
        for z0, z1 in ((.285, 1.02), (1.03, 1.76), (1.77, 2.13)):
            extr(band(.535, .47, a0, a1), z1-z0, (0, 0, z0), w, 'xy', b=.010)
    extr(band(.475, .43, -20, 200), 1.845, (0, 0, .285), 'cloth~2#33414e', 'xy', b=.004)
    for z in (.55, .85, 1.15, 1.45, 1.75):
        t = np.radians(np.linspace(-15, 195, 25))
        tube(np.c_[.427*np.cos(t), .427*np.sin(t), np.full(25, z)], .009, 'glow#8fe9ff', 8, 0)
    # padded berth and restraints
    for z, h in ((.33, .40), (.76, .44), (1.23, .42)):
        sdf([((x, .33, z+q), None, (.13, .075, .13)) for x in (-.11, .11) for q in (.10, h-.10)], .05, 30, 'leather~1.4#47586a')
    sdf([((x, .315, 1.80), None, (.10, .07, .095)) for x in (-.07, .07)], .04, 26, 'leather~1.4#5d7084')
    for z in (.60, 1.36):
        tube([(-.40, .22, z), (-.24, .175, z), (0, .16, z), (.24, .175, z), (.40, .22, z)], .010, 'cloth#20262d', 8, 6, flat=2.6)
        box(.07, .03, .055, (0, .152, z), 'steel', c=True, b=.006)
    # sliding glass door in a frame, with frost at foot and head
    with node('door', -.49, -.19, .30):
        with at(.49, .19, 0):
            extr(band(.522, .506, 206, 334, 30), 1.73, (0, 0, .04), 'glass#7fb8c8', 'xy', b=0)
            for z, h in ((0, .055), (1.755, .06)):
                extr(band(.548, .492, 204, 336, 30), h, (0, 0, z), d, 'xy', b=.008)
            for a in (205.5, 334.5):
                with at(.520*math.cos(math.radians(a)), .520*math.sin(math.radians(a)), .9, (0, 0, a)):
                    box(.060, .034, 1.80, (0, 0, 0), d, c=True, b=.008)
                    box(.006, .010, 1.60, (.032, 0, 0), 'glow#5fdcff', c=True, b=.002)
            tube([(.18, -.535, .72), (.18, -.575, .75), (.18, -.575, 1.05), (.18, -.535, 1.08)], .012, 'steel', 12)
    # hoses, side coolant bottles, terminal
    for s in sides():
        t = np.linspace(0, 1, 70)
        base = spline([(s*.50, .30, .22), (s*.62, .33, .42), (s*.655, .30, .95), (s*.62, .32, 1.7), (s*.50, .28, 2.22)], 18)
        tube(base, .032+.004*np.sin(np.arange(len(base))*1.9), 'rubber', 14, 0)
        for z in (.55, 1.55):
            torus(.0385, .008, (s*.645, .305, z), 'steel', seg=24, seg2=8)
        with at(s*.60, .06, .32):
            cyl(.068, .52, (0, 0, .02), 'enamel#c8d0d6', seg=28, b=.03)
            cyl(.071, .05, (0, 0, .20), 'paint#2b8fc0', seg=28)
            lathe([(0, 0), (.026, 0), (.026, .02), (.014, .03), (.014, .055), (0, .055)], (0, 0, .54), 'brass', 20)
            box(.10, .022, .012, (0, 0, .585), 'enamel#b3261e', c=True, b=.004)
            for z in (.08, .42):
                torus(.071, .006, (0, 0, z), d, seg=28, seg2=6)
    with at(0, -.665, .16, (-28, 0, 0)):
        box(.38, .06, .19, (0, .02, 0), 'black', c=True, b=.012)
        box(.20, .006, .125, (-.065, -.012, 0), 'screen#0d4038', c=True, b=.002)
        p = [(-.155+.018*i, -.0165, (0, 0, .01, 0, 0, .045, -.03, 0, 0, .008, 0)[i]) for i in range(11)]
        tube(p, .0018, 'glow#5affb0*1.4', 6, 0)
        for i in range(6):
            box(.030, .010, .022, (.075+(i % 2)*.045, -.014, .040-(i//2)*.038), ('glow#5affb0', 'glow#ffb23a', 'plastic#c9ced2', 'plastic#c9ced2', 'glow#ff4a3a', 'plastic#c9ced2')[i], c=True, b=.004)
    # sleeper in a sealed thermal suit
    su, tr = 'cloth~1.5#c3ccd2', 'cloth~1.5#3f6f8c'
    body = [((0, .13, 1.40), None, (.165, .095, .16)), ((0, .14, 1.16), None, (.135, .085, .15)), ((0, .14, .99), None, (.155, .095, .10)), ((0, .13, 1.55), (0, .13, 1.62), .055, .05)]
    for s in sides():
        body += [((s*.175, .13, 1.49), None, (.062, .062, .062)), ((s*.185, .13, 1.47), (s*.225, .10, 1.21), .050, .043), ((s*.225, .10, 1.21), (s*.145, -.005, 1.08), .042, .032),
                 ((s*.080, .13, .95), (s*.092, .09, .62), .080, .056), ((s*.092, .09, .62), (s*.090, .12, .40), .058, .038)]
    sdf(body, .03, 62, su)
    for s in sides():
        sdf([((s*.135, -.015, 1.075), (s*.085, -.035, 1.095), .032, .026), ((s*.085, -.035, 1.095), (s*.045, -.035, 1.11), .024, .014)], .012, 34, 'rubber#2c3238')
        sdf([((s*.090, .115, .385), (s*.092, .02, .338), .043, .036)], .02, 30, 'rubber#2c3238')
        torus(.040, .010, (s*.158, .012, 1.095), 'steel', (60, 0, s*38), 24, 8)
        tube([(s*.10, .045, 1.55), (s*.13, .025, 1.42), (s*.105, .035, 1.24), (s*.115, .036, 1.02), (s*.09, .035, .80)], .011, tr, 8, 5, flat=2)
    ball(1, (0, .115, 1.735), su, s=(.098, .112, .128), seg=36, rows=24)
    ball(1, (0, .060, 1.745), 'gloss#0d2a38', s=(.080, .072, .062), seg=32, rows=18)
    sdf([((0, .008, 1.665), None, (.040, .030, .034))], .02, 26, 'rubber#2c3238')
    lathe([(0, 0), (.020, 0), (.022, .008), (.017, .014), (0, .014)], (0, -.018, 1.662), 'steel', 22, (90, 0, 0))
    for s in sides():
        tube([(s*.030, .010, 1.655), (s*.085, .012, 1.62), (s*.120, .08, 1.62), (s*.14, .22, 1.70)], .012, 'rubber#2c3238', 10)
    box(.085, .02, .055, (0, .036, 1.40), 'black', b=.006)
    tube([(-.034+.0068*i, .024, 1.427+(0, 0, .006, 0, .017, -.009, 0, 0, .004, 0, 0)[i]) for i in range(11)], .0016, 'glow#5affb0*1.4', 6, 0)


@asset('scifi', 'hover-drone-scout', SCI+' rail-shooter', 'robot flying camera')
def _():
    w, d = 'paint#e4e7ea', 'gunmetal'

    def body():
        ball(.17, (0, 0, 0), w, s=(1.06, 1.22, .74), seg=40, rows=26)
    z = [(slab(soften([(-.07, .02), (-.055, .14), (.055, .14), (.07, .02)], .015), .02, .3, 'xy'), None, .0025),
         (slab(soften([(-.06, -.17), (-.045, -.04), (.045, -.04), (.06, -.17)], .012), .04, .3, 'xy'), d, .0025)]
    for s in sides():
        z += [(slab(soften([(-.09, .025), (.06, .025), (.10, .055), (-.05, .062)], .008), s*.09, s*.3), 'paint#e8712a', .002),
              (slab(soften([(-.02, -.075), (.12, -.055), (.11, -.02), (-.04, -.02)], .01), s*.09, s*.3), None, .0025)]
    panels(body, w, z, [lambda: cyl(.100, .2, (0, -.24, .0), axis='y', seg=40)])
    t = np.radians(np.linspace(0, 360, 73))[:-1]
    loft([[(q[0]*1.06*math.cos(a), q[0]*1.22*math.sin(a), q[1]) for q in ((.166, -.010), (.174, -.007), (.174, .007), (.166, .010))] for a in np.r_[t, t[:1]]], d, caps=False, soft=30)
    # gimballed main eye
    with at(0, -.150, 0):
        pipe(.100, .080, .045, (0, 0, 0), d, axis='y', seg=40)
        for i in ring(10, .0905, axis='y'):
            screw((0, -.0225, 0), .0042, (90, 0, 0))
        ball(.079, (0, .012, 0), 'black', seg=36, rows=22)
        for r_, y, m in ((.052, -.062, 'steel'), (.041, -.069, 'darksteel')):
            torus(r_, .0052, (0, y, 0), m, axis='y', seg=36, seg2=8)
        ball(.040, (0, -.049, 0), 'gloss#3a0906', s=(1, .75, 1), seg=32, rows=20)
        ball(.017, (0, -.0665, 0), 'glow#ff3a20*1.8', s=(1, .8, 1), seg=20)
        torus(.029, .0018, (0, -.0735, 0), 'glow#ff5a38', axis='y', seg=32, seg2=6)
        ball(.006, (.013, -.077, .016), 'glow#ffffff', seg=8, rows=6)
    for s in sides():
        lathe([(0, 0), (.012, 0), (.013, .003), (.011, .008), (0, .009)], (s*.112, -.128, .045), 'gloss#0b1218', 18, (76, 0, s*38))
        # pivoting arm, ducted fan with stator vanes
        loft([[(s*x, .02+y*k, z0+z_*k2) for y, z_ in rrect(.062, .034, .012, 3)] for x, k, k2, z0 in ((.155, 1.25, 1.3, 0), (.20, .95, .95, .004), (.27, .8, .8, .022), (.305, 1.0, .9, .030))], d, soft=35)
        tube([(s*.16, .055, .0), (s*.22, .075, .022), (s*.30, .065, .036)], .0052, 'rubber', 10)
        cyl(.024, .058, (s*.205, .02, .004), 'steel', axis='y', seg=20)
        with node(f"fan_{'l' if s > 0 else 'r'}", s*.425, .02, .035):
            with at(0, 0, 0, (0, -s*10, 0)):
                lathe([(.112, -.040), (.120, -.046), (.130, -.044), (.142, -.020), (.146, .012), (.140, .036), (.129, .044), (.118, .040), (.112, .020), (.110, -.010), (.112, -.040)], m=w, seg=56)
                lathe([(.1435, -.003), (.1475, -.003), (.1475, .009), (.1435, .009), (.1435, -.003)], m='paint#e8712a', seg=56)
                torus(.119, .0038, (0, 0, -.0445), 'glow#4ad8ff*1.4', seg=56, seg2=6)
                for i in ring(3, 0, 30):
                    loft([[(x, y*.5, z_) for y, z_ in ((-.006, -.030), (0, -.034), (.006, -.030), (.004, -.012), (-.004, -.012))] for x in (.018, .113)], d, soft=40)
                lathe([(0, -.036), (.018, -.032), (.024, -.018), (.024, .012), (0, .012)], m=d, seg=28)
                lathe([(.0, .012), (.021, .012), (.020, .024), (.012, .034), (0, .037)], m='steel', seg=28)
                for i in ring(7):
                    rows = []
                    for u in np.linspace(0, 1, 9):
                        r_, c, tw = .018+.089*u, .013+.012*math.sin(u*2.6), math.radians(42-26*u)
                        rows.append([(r_, y*c*math.cos(tw)+u*u*.012, .016+y*c*math.sin(tw)+q) for y, q in ((-1, 0), (0, .0016), (1, 0), (0, -.0008))])
                    loft(rows, 'carbon', soft=50)
    # belly sensor, twin stun probes, antennae and running lights
    loft([[(x*k, y*k+.01, q) for x, y in rrect(.115, .19, .025, 4)] for q, k in ((-.108, 1), (-.130, .98), (-.148, .84), (-.152, .7))], d, soft=35)
    ball(.030, (0, .045, -.152), 'gloss#0b1218', seg=28)
    for s in sides():
        lathe([(0, 0), (.0115, 0), (.0125, .01), (.0125, .055), (.010, .06), (.010, .085), (.007, .09), (.007, .12), (0, .12)], (s*.033, -.030, -.137), 'steel', 20, (90, 0, 0))
        ball(.0062, (s*.033, -.152, -.137), 'glow#4ad8ff', seg=12)
        tube([(s*.055, .11, .085), (s*.075, .15, .15), (s*.082, .165, .21)], [.0045, .003, .0014], 'black', 8)
        ball(.0062, (s*.0825, .166, .213), 'glow#ff4a30*1.4', seg=12)
        box(.020, .008, .008, (s*.075, .185, -.008), 'glow#ff4a30', c=True, b=.002)
    louvres(.10, .035, 4, (0, .200, .012), d, (0, 0, 180), .010)


@asset('scifi', 'starfighter-delta', 'space-dogfighting shoot-em-up space-exploration', 'spaceship vehicle')
def _():
    c, r_, d = 'paint#d5dae0', 'paint#b8281f', 'gunmetal'
    # fuselage: chined section that flattens toward the engines
    K = [(-3.75, .015, .015, .015, -.05), (-3.5, .07, .055, .05, -.05), (-2.9, .20, .14, .11, -.03), (-2.1, .34, .25, .17, 0), (-1.2, .50, .34, .22, .03), (-.2, .66, .40, .26, .05), (.8, .74, .38, .28, .06), (1.7, .70, .32, .26, .06), (2.25, .56, .22, .20, .05)]
    ys = np.linspace(-3.75, 2.25, 44)
    k = np.array(K)
    W, U, D, Z = (curve(k[:, [0, i]], ys) for i in (1, 2, 3, 4))
    q = np.radians(np.arange(0, 360, 10))
    R = []
    for y, w, u, dn, z in zip(ys, W, U, D, Z):
        x = np.sign(np.cos(q))*np.abs(np.cos(q))**.82*w
        v = np.where(np.sin(q) > 0, np.abs(np.sin(q))**1.25*u, -np.abs(np.sin(q))**.8*dn)
        R.append(np.c_[x, np.full(len(q), y), v+z+1.0])
    z = [(slab(soften([(-.30, -1.95), (-.24, -2.35), (.24, -2.35), (.30, -1.95)], .04), 1.0, 1.6, 'xy'), None, .010), (slab(rrect(.34, .8, .05, x=0, y=1.35), 1.0, 1.7, 'xy'), d, .010),
         (slab([(-1, -2.86), (1, -2.86), (1, -2.80), (-1, -2.80)], .5, 1.6, 'xy'), r_, 0)]
    for s in sides():
        z += [(slab(soften([(s*.32, -.3), (s*.60, -.1), (s*.60, .7), (s*.36, .7)], .05), 1.0, 1.7, 'xy'), None, .010), (slab(rrect(.7, .14, .04, x=-1.35, y=1.06), s*.2, s*.9), None, .010),
              (slab(rrect(.34, .10, .03, x=-2.45, y=1.0), s*.05, s*.9), r_, .008)]
    panels(lambda: loft(R, c, soft=45), c, z, tol=.0015)
    # canopy with frames, seat and pilot tub visible as dark glass
    t = np.linspace(0, 1, 22)
    cw, ch = .285*np.sin(np.clip(t*1.05, 0, 1)**.62*math.pi)**.62+.004, .36*np.sin(np.clip(t, 0, 1)**.72*math.pi)**.75
    cy = -1.95+1.75*t
    cz = 1.0+np.interp(cy, ys, Z)+np.interp(cy, ys, U)*.80
    A = np.radians(np.linspace(-12, 192, 23))
    loft([[(w*math.cos(a), y, z0+h*math.sin(a)) for a in A] for w, h, y, z0 in zip(cw, ch, cy, cz)], 'gloss#0f2233', soft=60)
    for i, th in ((6, .016), (13, .013), (18, .012)):
        tube([((cw[i]+.004)*math.cos(a), cy[i], cz[i]+(ch[i]+.004)*math.sin(a)) for a in A], th, d, 10, 0)
    for s in sides():
        tube([(s*(cw[i]+.006), cy[i], cz[i]+.012) for i in range(1, 21)], .018, d, 10, 0)
    # wings: real aerofoil thickness, flaps, painted leading panel
    for s in sides():
        rows = []
        for u in np.linspace(0, 1, 13):
            x = .52+2.25*u
            le, te, th = -1.05+2.62*u**.94, 1.95+.22*u, .085*(1-u)+.018
            e = np.array([0, .015, .05, .14, .3, .5, .75, 1.])
            f = np.array([.0, .28, .55, .85, 1, .9, .5, .06])
            top = [(s*x, le+(te-le)*a, 1.0+.03*u+th*b*.62) for a, b in zip(e, f)]
            bot = [(s*x, le+(te-le)*a, 1.0+.03*u-th*b*.40) for a, b in zip(e[::-1], f[::-1])]
            rows.append(top+bot[:-1])
        z = [(slab(soften([(s*.98, 1.55), (s*2.35, 1.72), (s*2.42, 2.4), (s*.98, 2.4)], .03), .7, 1.4, 'xy'), None, .014),
             (slab([(s*1.15, -.9), (s*1.15, .75), (s*2.2, 1.35), (s*2.9, 1.35), (s*2.2, -.9)], .7, 1.4, 'xy'), r_, .0)]
        panels(lambda: loft(rows, c, soft=45), c, z)
        for i, (x, y) in enumerate(((1.0, .15), (1.0, 1.0), (1.55, .95), (2.05, 1.5))):
            box(.16, .10, .006, (s*x, y, 1.056-.012*(x-1)), d, b=.002)
        # canted fins
        with at(s*.98, 1.45, 1.05, (0, s*14, 0)):
            rows = []
            for u in np.linspace(0, 1, 7):
                le, te, th = -.55+.95*u, .60+.35*u, .040*(1-u)+.010
                rows.append([(0, le, 1.05*u), (th*.8, le+(te-le)*.2, 1.05*u), (th, le+(te-le)*.45, 1.05*u), (th*.3, te-.02, 1.05*u), (0, te, 1.05*u), (-th*.3, te-.02, 1.05*u), (-th, le+(te-le)*.45, 1.05*u), (-th*.8, le+(te-le)*.2, 1.05*u)])
            loft(rows, r_, soft=40)
            box(.05, .32, .03, (0, .82, 1.05), 'glow#ff4a30', c=True, b=.01)
            for i in range(3):
                box(.075-.018*i, .34, .012, (0, .10+i*.12, .22+i*.18), c, c=True, b=.003)
        # intake, nacelle, petal nozzle with a hot core
        loft([[(s*.70+x*k, y, 1.02+v*k2) for x, v in rrect(.50, .40, .10, 5)] for y, k, k2 in ((-.42, .96, .82), (-.38, 1, .86), (.3, 1.1, 1), (1.2, 1.12, 1.05), (1.9, 1.05, 1.05), (2.2, .95, 1.1))], c, soft=40)
        loft([[(s*.70+x, y, 1.02+v) for x, v in rrect(.42, .28, .07, 5)] for y in (-.44, -.40)], 'black', soft=30)
        for i in range(4):
            box(.012, .05, .27, (s*.70-.15+i*.10, -.43, 1.02), d, c=True, b=.003)
        with at(s*.70, 2.2, 1.02):
            lathe([(.20, 0), (.275, 0), (.285, .02), (.285, .10), (.27, .12), (.20, .12), (.20, 0)], m=d, seg=40, axis='y')
            for i in ring(18, 0, axis='y'):
                loft([[(x*kk, y, rr+q_) for x, q_ in ((-.044, 0), (-.030, .014), (.030, .014), (.044, 0), (0, -.012))] for y, rr, kk in ((.11, .265, 1), (.26, .245, .95), (.40, .205, .82))], 'darksteel', soft=25)
            lathe([(0, .10), (.19, .10), (.20, .16), (.17, .22), (0, .16)], m='glow#4fc3ff*1.6', seg=32, axis='y')
            for r0 in (.07, .14):
                torus(r0, .010, (0, .235, 0), 'glow#cdf1ff*1.5', axis='y', seg=32, seg2=8)
        # wingtip cannon
        with at(s*2.80, 1.15, 1.03):
            lathe([(0, -.95), (.045, -.95), (.070, -.75), (.078, -.2), (.078, .55), (.055, .95), (0, 1.02)], m=c, seg=28, axis='y', soft=40)
            cyl(.030, 1.1, (0, -1.42, 0), 'steel', axis='y', seg=18)
            lathe([(.016, -.02), (.044, -.02), (.048, 0), (.048, .16), (.036, .19), (.016, .19), (.016, -.02)], (0, -2.05, 0), 'black', 24, axis='y')
            for i in range(4):
                torus(.036, .007, (0, -1.12-i*.12, 0), d, axis='y', seg=20, seg2=6)
            box(.05, .5, .006, (0, .15, .077), r_, c=True, b=.002)
    # landing gear with struts, doors and skid plates
    for x, y, g in ((0, -1.95, .88), (.78, 1.05, .80), (-.78, 1.05, .80)):
        cyl(.045, .32, (x, y, g-.30), 'steel', seg=20)
        cyl(.030, .32, (x, y, .12), 'chrome', seg=18)
        beam((x, y+.30, g-.04), (x, y+.02, .42), .035, .035, d)
        for s in sides():
            box(.012, .44, .22, (x+s*.17, y+.06, g-.20), c, (0, s*12, 0), b=.004)
        loft([[(x+a*k_, y+b*k_, z0) for a, b in rrect(.26, .44, .06, 4)] for z0, k_ in ((0, .9), (.02, 1), (.05, 1), (.09, .72), (.12, .4))], d, soft=35)
        tube([(x+.05, y, g-.25), (x+.075, y+.02, .5), (x+.03, y, .2)], .008, 'rubber', 8)
    tube([(.02, -3.70, .955), (.02, -4.05, .955)], [.014, .004], 'steel', 10, 0)


@asset('scifi', 'planet-rover', 'space-exploration colony-sim physics-driving', 'vehicle exploration wheels')
def _():
    w, d, st = 'paint#e8eaec', 'gunmetal', 'steel'
    # insulated electronics box with a deck full of instruments
    panels(lambda: loft([[(x*k, y*k, z) for x, y in rrect(1.16, 1.86, .06, 4)] for z, k in ((.52, .95), (.55, 1), (.78, 1), (.80, .985))], w),
           w, [(slab(rrect(.46, .16, .02, x=y0, y=.665), s*.4, s*.8), None, .006) for s in sides() for y0 in (-.55, 0, .55)]+[(slab(rrect(.7, .14, .02, x=0, y=.665), -1.2, -.8, 'xz'), 'gold', .006)])
    foil = 'gold'
    r = np.random.default_rng(2)
    H = r.normal(0, 1, (15, 21))

    def crinkle(u, v):
        n = H[int(round(v*14)), int(round(u*20))]
        return (u-.5)*.92, .22+(v-.5)*1.10, .955+.010*n*min(1, 8*min(u, 1-u, v, 1-v))-.13*max(0, 1-8*min(u, 1-u, v, 1-v))**2
    sheet(crinkle, 20, 14, foil, .004, soft=25)
    box(.90, 1.08, .13, (0, .22, .80), foil, b=.02)
    # hinged solar wings: cells, busbars, frame
    for k, (x, a) in enumerate(((0, 0), (-.80, 7), (.80, -7))):
        with at(x, .48, 1.13+abs(x)*.05, (-5, a, 0)):
            box(.76, .98, .016, (0, 0, -.008), 'carbon', b=.003)
            for i in range(5):
                for j in range(6):
                    extr(rrect(.138, .150, .018, 1), .004, (-.29+i*.145, -.40+j*.16, .008), 'gloss#14254e' if (i+j) % 5 else 'gloss#1b2f60', 'xy', b=0)
            for i in range(5):
                for e in (-.035, .035):
                    box(.0035, .95, .0015, (-.29+i*.145+e, 0, .0122), 'silver', b=0)
            for s in sides():
                box(.018, 1.0, .026, (s*.385, 0, -.012), st, b=.004)
                box(.78, .018, .026, (0, s*.495, -.012), st, b=.004)
        if x:
            for y in (.15, .8):
                cyl(.016, .09, (x*.5, y, 1.135), d, axis='y', seg=16)
    for x, y in ((-.3, .1), (.3, .1), (-.3, .8), (.3, .8)):
        beam((x, y, .93), (x, y, 1.12), .03, .03, st)
    # rocker-bogie suspension with pivots and motors
    for s in sides():
        X = s*.68
        tube([(X, -.12, .70), (X, -.42, .74), (s*.72, -.74, .60)], [.040, .036, .032], st, 14, 5)
        tube([(X, -.12, .70), (X, .16, .66), (s*.72, .42, .50)], [.040, .036, .032], st, 14, 5)
        tube([(s*.72, .03, .40), (s*.72, .22, .50), (s*.72, .42, .50), (s*.72, .62, .50), (s*.72, .82, .40)], .030, st, 14, 5)
        for y, z in ((-.12, .70), (.42, .50)):
            cyl(.066, .10, (s*.69, y, z), d, axis='x', seg=28)
            cyl(.030, .13, (s*.70, y, z), 'gold', axis='x', seg=20)
            for i in range(6):
                a = i*TAU/6
                bolt((s*.745, y+.048*math.cos(a), z+.048*math.sin(a)), .007, (0, s*90, 0), washer=False)
        cyl(.028, .20, (s*.62, -.12, .70), d, axis='x', seg=20)
        for i, y in enumerate((-.78, .02, .82)):
            cyl(.036, .20, (s*.72, y, .42), d, seg=20)
            cyl(.050, .05, (s*.72, y, .55), 'gold', seg=24)
            tube([(s*.72, y, .42), (s*.74, y, .34), (s*.80, y, .285)], .026, st, 12)
            with node(f"wheel_{'l' if s > 0 else 'r'}{i}", s*.90, y, .285):
                # machined drum with chevron grousers and flexure spokes
                lathe([(.262, -.13), (.272, -.13), (.278, -.12), (.276, 0), (.278, .12), (.272, .13), (.262, .13), (.264, 0), (.262, -.13)], m='steel#8e9298', seg=48, axis='x')
                for j in ring(18, .276, axis='x'):
                    for e in sides():
                        box(.128, .009, .017, (e*.062, 0, .006), 'steel#8e9298', (0, 0, e*24), c=True, b=.002)
                lathe([(0, -.05), (.060, -.05), (.068, -.04), (.068, .04), (.060, .05), (0, .05)], m=d, seg=28, axis='x')
                cyl(.040, .13, (0, 0, 0), 'gold', axis='x', seg=24)
                for j in ring(8, 0, axis='x'):
                    tube([(s*.02, 0, .062), (s*.045, .030, .13), (s*.045, .036, .20), (s*.03, .010, .264)], .0095, st, 6, 2, flat=2.6)
    # mast head with stereo cameras, laser spectrometer eye and wind boom
    with at(.36, -.72, .80):
        cyl(.055, .05, (0, 0, 0), d, seg=28)
        cyl(.030, .66, (0, 0, .04), w, seg=24)
        for z in (.20, .42):
            torus(.032, .006, (0, 0, z), d, seg=24, seg2=8)
        tube([(.034, .01, .05), (.040, .012, .35), (.034, .01, .66)], .007, 'black', 8)
        cyl(.045, .06, (0, 0, .69), d, seg=24)
        with node('mast', .36, -.72, 1.55) if 0 else at(0, 0, .75):
            panels(lambda: loft([[(x, y, z+.09) for x, z in rrect(.40*k, .17*k, .03, 4)] for y, k in ((-.10, .94), (-.09, 1), (.08, 1), (.09, .94))], w), w, [(slab(rrect(.10, .11, .02, x=e*.125, y=.09), -.2, -.05, 'xz'), d, .004) for e in sides()])
            for e in sides():
                lathe([(0, .08), (.022, .08), (.034, .10), (.036, .13), (.030, .135), (.024, .115), (0, .112)], (e*.125, 0, .09), 'black', 28, axis='y', rot=(180, 0, 0)) if 0 else pipe(.036, .026, .05, (e*.125, -.115, .09), 'black', axis='y')
                ball(.027, (e*.125, -.105, .09), 'gloss#142436', s=(1, .5, 1), seg=24)
            pipe(.060, .046, .06, (0, -.115, .115), d, axis='y', seg=32)
            ball(.047, (0, -.108, .115), 'gloss#2a1030', s=(1, .4, 1), seg=28)
            ball(.012, (0, -.112, .042), 'glow#ff4a30', seg=12)
            tube([(.19, 0, .12), (.30, 0, .14), (.34, 0, .14)], [.008, .007, .003], st, 8)
    # dish on a gimbal, whip aerials, power source with cooling fins
    with at(-.40, .98, .82):
        cyl(.05, .10, (0, 0, 0), d, seg=24)
        with at(0, 0, .16, (-34, 0, 24)):
            lathe([(0, .012), (.05, .014), (.15, .045), (.225, .10), (.235, .105), (.238, .100), (.155, .036), (.05, .002), (0, 0)], m=w, seg=44)
            for i in ring(3, 0):
                rod((.18, 0, .07), (.012, 0, .20), .004, st)
            lathe([(0, 0), (.022, .0), (.026, .012), (.016, .03), (0, .032)], (0, 0, .19), 'gold', 20)
    with at(0, 1.06, .74, (-28, 0, 0)):
        cyl(.13, .42, (0, .10, 0), d, axis='y', seg=28)
        for i in ring(12, .13, axis='y'):
            box(.010, .40, .10, (0, .10, .04), w, c=True, b=.003)
    for x, h in ((.45, .50), (.50, .34)):
        tube([(x, .95, .80), (x+.02, .97, .80+h)], [.006, .002], 'black', 8, 0)
    # robot arm with a drill turret
    a, b, e = (-.40, -.95, .66), (-.62, -1.42, .92), (-.30, -1.70, .52)
    for p in (a, b, e):
        cyl(.055, .13, p, d, axis='x', seg=24)
        cyl(.028, .15, p, 'gold', axis='x', seg=20)
    for p, q in ((a, b), (b, e)):
        rod(p, q, .032, w, seg=20)
        p, q = np.array(p), np.array(q)
        tube([p+[.05, 0, .03], (p+q)/2+[.07, 0, .06], q+[.05, 0, .03]], .008, 'black', 8)
    with at(*e):
        cyl(.085, .10, (0, 0, -.13), d, seg=28)
        for i, m in enumerate((st, 'gold', w, 'black')):
            q = i*TAU/4+.5
            cyl(.034, .12, (.085*math.cos(q), .085*math.sin(q), -.20), m, seg=20)
        lathe([(0, -.30), (.006, -.29), (.014, -.22), (.018, -.20), (.030, -.19), (.030, -.12), (0, -.12)], m=st, seg=20)
    for x in (-.28, .28):
        pipe(.034, .026, .05, (x, -.945, .60), 'black', axis='y')
        ball(.026, (x, -.94, .60), 'gloss#142436', s=(1, .5, 1), seg=20)


@asset('scifi', 'energy-core-reactor', SCI+' factory-automation', 'power generator')
def _():
    d, y_, gl = 'gunmetal', 'enamel#cf9a24', 'glow#4fe0ff'
    lathe([(0, 0), (1.08, 0), (1.10, .02), (1.10, .10), (1.06, .13), (1.06, .16), (1.09, .19), (1.06, .27), (.86, .33), (.74, .36), (.72, .46), (.56, .50), (0, .50)], m=d, seg=56)
    lathe([(0, 2.46), (.56, 2.46), (.72, 2.50), (.74, 2.60), (.86, 2.63), (1.02, 2.68), (1.04, 2.72), (1.04, 2.82), (.99, 2.86), (.80, 2.92), (.62, 3.0), (.60, 3.05), (0, 3.06)], m=d, seg=56)
    for z, r in ((.145, 1.066), (2.77, 1.045)):
        torus(r, .012, (0, 0, z), gl, seg=64, seg2=6)
    for i in ring(16, .95, 11):
        bolt((0, 0, .295), .024, (0, 16, 0), washer=False)
    # plasma column behind containment glass, with sparks thrown off it
    for i in range(26):
        a, z = i*2.4, .62+i*.068
        q = .20+.10*math.sin(i*1.7)
        tube([(q*math.cos(a), q*math.sin(a), z), ((q+.05)*math.cos(a+.25), (q+.05)*math.sin(a+.25), z+.05), ((q+.03)*math.cos(a+.5), (q+.03)*math.sin(a+.5), z+.11)], [.0015, .0055, .001], 'glow#d9f8ff*1.8', 4, 2)
    pipe(.47, .455, 1.98, (0, 0, .49), 'glass#5d9aa8', 48, b=0)
    for z, r in ((.50, .50), (2.40, .50)):
        lathe([(.44, 0), (.52, 0), (.54, .015), (.54, .055), (.52, .07), (.44, .07), (.44, 0)], (0, 0, z), 'steel', 48)
    zs = np.linspace(.50, 2.46, 50)
    core = .105+.035*np.sin(zs*9)+.05*np.exp(-((zs-1.47)/.28)**2)
    lathe(np.vstack([[(0, .5)], np.c_[core*.62, zs], [(0, 2.46)]]), m='glow#d9f8ff*1.8', seg=24, soft=70)
    for i in range(4):
        a = zs*5.2+i*TAU/4
        r = core*1.15+.045+.02*np.sin(zs*13+i)
        tube(np.c_[r*np.cos(a), r*np.sin(a), zs], .014+.007*np.sin(zs*17+i*2), gl+'*1.4', 7, 0)
    for s, z in ((1, .50), (-1, 2.46)):
        lathe([(0, 0), (.30, 0), (.27, .06), (.16, .11), (.13, .17), (0, .17)], (0, 0, z), 'copper', 40, (0 if s > 0 else 180, 0, 0))
    # wound field coils on clamps
    for z in (.86, 1.47, 2.08):
        lathe([(.49, z-.080)]+[(.528+.016*abs(math.sin(k*math.pi/3)), z-.080+k*.160/15) for k in range(16)]+[(.49, z+.080)], m='copper', seg=32, soft=60)
        for q in sides():
            lathe([(.485, -.010), (.585, -.010), (.590, 0), (.585, .010), (.485, .010), (.485, -.010)], (0, 0, z+q*.098), d, 36)
        for i in ring(8, .575, 22.5):
            box(.05, .055, .235, (0, 0, z), 'plastic#2a2d31', c=True, b=.008)
            box(.008, .020, .020, (.026, 0, z+.06), 'steel', c=True, b=0)
            box(.008, .020, .020, (.026, 0, z-.06), 'steel', c=True, b=0)
    # four hydraulic struts with armour, hazard marks and light slots
    for i in ring(4, .86, 45):
        panels(lambda: loft([[(x*k, y, z) for x, y in rrect(.17, .27, .025, 4)] for z, k in ((.33, 1.25), (.42, 1), (2.42, 1), (2.60, 1.2))], y_), y_,
               [(slab(rrect(.10, 1.0, .03, x=0, y=1.47), .03, .2), 'black', .006), (slab(rrect(.18, .26, .03, x=0, y=.66), .03, .2), None, .006), (slab(rrect(.18, .26, .03, x=0, y=2.28), .03, .2), None, .006)])
        box(.008, .045, .92, (.088, 0, 1.47), gl, c=True, b=.003)
        for z in (.57, .75, 2.19, 2.37):
            for q in sides():
                ball(.010, (.0855, q*.072, z), 'steel', s=(.4, 1, 1), seg=8, rows=4)
        for k in range(4):
            extr([(-.13, -.02), (-.13, .015), (.13, .125), (.13, .09)], .006, (.0875, 0, .845+k*.07-.05), 'black', 'yz', b=0) if k < 2 else None
        for q in sides():
            tube([(-.03, q*.165, .36), (-.03, q*.165, 1.3), (-.03, q*.165, 2.55)], .020, 'rubber' if q > 0 else 'copper', 12, 3)
            for z in (.7, 1.47, 2.25):
                box(.055, .05, .035, (-.03, q*.160, z), d, c=True, b=.006)
    # base plinth boxes, gauges, cabling, crown with lifting eyes
    for i in ring(4, 1.0):
        box(.20, .34, .20, (.02, 0, .02), d, b=.02)
        with at(.122, 0, .13, (0, 90, 0)):
            torus(.055, .009, (0, 0, .004), 'steel', seg=28, seg2=8)
            cyl(.052, .004, (0, 0, .001), 'paint#eef0f0', seg=28)
            with at(0, 0, .006, (0, 0, rand(-60, 60))):
                box(.004, .042, .003, (0, .016, 0), 'paint#c4281e', b=0)
        tube([(-.02, .17, .10), (.06, .30, .06), (.0, .46, .05), (-.12, .60, .08)], .028, 'rubber', 12)
    for i in ring(3, .56):
        tube([(.10, 0, 2.93), (.05, 0, 3.20), (-.18, 0, 3.34), (-.40, 0, 3.24), (-.44, 0, 3.02)], .045, 'rubber', 16, 7)
        torus(.050, .012, (.075, 0, 3.05), 'steel', (0, -10, 0), 24, 8)
    lathe([(0, 3.05), (.17, 3.05), (.18, 3.07), (.18, 3.16), (.14, 3.20), (.06, 3.21), (0, 3.21)], m='steel', seg=36)
    ball(.05, (0, 0, 3.21), gl+'*1.5', lo=0, seg=24)


@asset('scifi', 'laser-turret-sentry', 'tower-defense base-building-rts extraction-shooter', 'defence gun')
def _():
    w, d, gl = 'enamel#cfd5da', 'gunmetal', 'glow#ff3b30'
    # armoured base on four bolted outriggers
    for i in ring(4, 0, 45):
        loft([[(x, y*k, z*h) for y, z in ((-.5, 0), (.5, 0), (.5, .6), (.32, 1), (-.32, 1), (-.5, .6))] for x, k, h in ((.18, .26, .20), (.40, .20, .125), (.56, .19, .075), (.64, .15, .05))], w, soft=25)
        box(.17, .21, .022, (.57, 0, 0), d, b=.005)
        for y in sides():
            for x in (.52, .625):
                bolt((x, y*.082, .020), .012)
        cyl(.016, .20, (.40, 0, .125), 'steel', seg=14)
        box(.10, .012, .006, (.33, 0, .142), 'paint#e8a012', (0, 19, 0), b=.001)
    lathe([(0, .03), (.33, .03), (.35, .05), (.35, .13), (.32, .17), (.24, .21), (.205, .26), (.195, .30), (.205, .32), (.205, .345), (.185, .36), (.18, .46), (.20, .48), (.245, .485), (.25, .50), (.25, .525), (0, .525)], m=d, seg=48)
    for i in ring(12, .29):
        bolt((0, 0, .182), .013, (0, 30, 0))
    for i in ring(4, .19, 0):
        louvres(.09, .07, 5, (.005, 0, .405), 'darksteel', (0, 0, 90), .012)
    with node('head', 0, 0, .53):
        lathe([(0, 0), (.235, 0), (.24, .008), (.24, .030), (.225, .04), (0, .04)], m='darksteel', seg=48)
        for i in ring(36, .238):
            box(.010, .012, .026, (0, 0, .006), 'steel', b=.002)
        o = [(-.34, .06), (-.30, .045), (.30, .045), (.40, .10), (.42, .22), (.30, .36), (-.12, .40), (-.30, .33), (-.38, .20)]
        z = []
        for s in sides():
            z += [(slab(soften([(-.20, .10), (.16, .09), (.22, .20), (.12, .30), (-.18, .30)], .02), s*.13, s*.4), 'enamel#a8291f', .005),
                  (slab(soften([(.24, .11), (.355, .13), (.36, .21), (.27, .29)], .015), s*.13, s*.4), d, .005)]
        z += [(slab(rrect(.20, .22, .03, x=0, y=.10), .3, .6, 'xy'), None, .005)]
        panels(lambda: loft([[(x*wd, y*k, .22+(z_-.22)*k) for y, z_ in soften(o, .025)] for x, k, wd in zip((-1, -.9, -.6, 0, .6, .9, 1), (.86, .95, 1, 1, 1, .95, .86), [.215]*7)], w), w, z)
        for s in sides():
            for y, q in ((-.17, .125), (.13, .115), (-.155, .275), (.10, .275)):
                bolt((s*.208, y, q), .010, (0, s*90, 0))
            for i in range(4):
                box(.012, .010, .085, (s*.205, .275+i*.022, .19), 'black', (-10, 0, 0), c=True, b=.002)
            # shoulder power cells
            cyl(.045, .24, (s*.255, .06, .20), d, axis='y', seg=28)
            for q in sides():
                torus(.046, .006, (s*.255, .06+q*.085, .20), gl, axis='y', seg=28, seg2=6)
            box(.06, .10, .05, (s*.215, .06, .20), d, c=True, b=.008)
            tube([(s*.255, .18, .20), (s*.25, .28, .24), (s*.17, .33, .30)], .014, 'rubber', 10)
        # targeting eye
        with at(0, -.17, .43):
            loft([[(x*k, y, z_*k+.01) for x, z_ in rrect(.15, .12, .025, 4)] for y, k in ((-.10, .92), (-.09, 1), (.06, 1), (.12, .7))], d, soft=30)
            pipe(.048, .036, .035, (0, -.112, .010), 'steel', axis='y', seg=32)
            ball(.037, (0, -.100, .010), 'gloss#2a0604', s=(1, .6, 1), seg=28)
            ball(.014, (0, -.118, .010), gl+'*1.7', s=(1, .6, 1), seg=16)
            ball(.010, (.052, -.102, .052), 'glow#ffb23a', seg=12)
        tube([(.12, .22, .36), (.13, .24, .56), (.135, .25, .80)], [.009, .005, .002], 'black', 8)
        cyl(.018, .05, (.12, .22, .35), 'steel', seg=16)
        lathe([(0, 0), (.035, 0), (.035, .05), (.030, .055), (0, .055)], (-.11, .20, .365), 'glow#ffb23a', 24)
    with node('barrels', 0, -.27, .745):
        loft([[(x*k, y, z_*k) for x, z_ in rrect(.33, .17, .04, 4)] for y, k in ((-.10, .86), (-.08, 1), (.05, 1), (.09, .9))], d, soft=30)
        cyl(.045, .40, (0, .0, 0), 'steel', axis='x', seg=28)
        for s in sides():
            with at(s*.105, 0, 0):
                cyl(.030, .62, (0, -.36, 0), 'steel', axis='y', seg=24)
                pipe(.056, .032, .07, (0, -.125, 0), d, axis='y', seg=32)
                for i in range(6):
                    lathe([(.028, -.008), (.053, -.008), (.057, -.005), (.057, .005), (.053, .008), (.028, .008), (.028, -.008)], (0, -.19-i*.038, 0), 'darksteel', 32, axis='y')
                    if i < 5:
                        torus(.035, .008, (0, -.209-i*.038, 0), gl+'*1.3', axis='y', seg=28, seg2=8)
                for a in (0, 90, 180, 270):
                    with at(0, 0, 0, (0, a, 0)):
                        box(.012, .27, .010, (0, -.285, .058), d, c=True, b=.003)
                lathe([(.022, -.20), (.050, -.20), (.056, -.185), (.056, -.02), (.044, 0), (.022, 0), (.022, -.20)], (0, -.44, 0), 'black', 36, axis='y')
                for i in range(3):
                    for a in (0, 90):
                        with at(0, -.49-i*.045, 0, (0, a+45, 0)):
                            box(.115, .020, .014, (0, 0, 0), 'steel', c=True, b=.002)
                cyl(.021, .02, (0, -.622, 0), gl+'*1.8', axis='y', seg=24)
            tube([(s*.105, -.10, .075), (s*.105, .02, .11), (s*.06, .12, .10)], .012, 'rubber', 10)


@asset('scifi', 'service-robot-tracked', 'space-trading-sim job-simulator 3d-platformer', 'character android helper')
def _():
    y_, d, st = 'enamel#e2a21f', 'gunmetal', 'steel'
    for s in sides():
        # track: linked shoes round a drive sprocket, idler and bogies
        path = np.vstack([arc(.128, 90, 270, 9, x=-.225, y=.14), arc(.128, -90, 90, 9, x=.225, y=.14)])
        P = np.vstack([path, path[:1]])
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        n = 34
        for i in range(n):
            q = (i+.5)/n*L[-1]
            a = np.array([np.interp(q, L, P[:, k]) for k in (0, 1)])
            b = np.array([np.interp((q+.004) % L[-1], L, P[:, k]) for k in (0, 1)])
            ang = math.degrees(math.atan2(b[1]-a[1], b[0]-a[0]))
            with at(s*.245, a[0], a[1], (ang, 0, 0)):
                box(.150, L[-1]/n*.86, .013, (0, 0, 0), 'rubber', c=True, b=.003)
                box(.150, .011, .017, (0, 0, -.012), 'rubber', c=True, b=.003)
                box(.022, .020, .016, (0, 0, .010), 'darksteel', c=True, b=.003)
        for y, r, k in ((-.225, .098, 1), (.225, .098, 0)):
            for e in sides():
                lathe([(0, -.012), (r*.96, -.012), (r, -.008), (r, .008), (r*.96, .012), (r*.80, .012), (r*.74, .006), (r*.35, .006), (r*.30, .018), (0, .018)], (s*.245+e*.036*1, y, .14), st, 36, axis='x') if e == s else cyl(r, .024, (s*.245+e*.036, y, .14), st, axis='x', seg=28)
            for i in range(6):
                q = i*TAU/6
                cyl(.014, .004, (s*.292, y+.056*math.cos(q), .14+.056*math.sin(q)), 'black', axis='x', seg=16)
            bolt((s*.297, y, .14), .014, (0, s*90, 0))
        for y in (-.105, 0, .105):
            for e in sides():
                cyl(.052, .022, (s*.245+e*.034, y, .076), st, axis='x', seg=26)
            bolt((s*.290, y, .076), .010, (0, s*90, 0))
        cyl(.030, .08, (s*.245, 0, .235), st, axis='x', seg=20)
        extr(soften([(-.24, .11), (.24, .11), (.20, .20), (-.20, .20)], .02), .03, (s*.165, 0, 0), d, 'yz', b=.005)
        loft([[(x, y, .298+.014*math.sin((y+.33)/.66*math.pi)+q) for x, q in ((s*.163, 0), (s*.163, .010), (s*.330, .010), (s*.330, 0))] for y in np.linspace(-.33, .33, 15)], y_, soft=30)
    panels(lambda: loft([[(x*k, y*k, z) for x, y in rrect(.30, .50, .05, 4)] for z, k in ((.10, .9), (.13, 1), (.31, 1), (.34, .92))], d), d, [(slab(rrect(.20, .11, .02, x=0, y=.22), -.4, -.2, 'xz'), y_, .003)])
    for s in sides():
        lathe([(0, 0), (.026, 0), (.028, .010), (.022, .016), (0, .018)], (s*.062, -.248, .225), 'glow#fff2cc*1.3', 24, (90, 0, 0))
    for i in range(3):
        box(.10, .006, .008, (0, -.253, .185-i*.014), 'black', c=True, b=.001)
    with node('torso', 0, 0, .34):
        cyl(.10, .03, (0, 0, 0), 'darksteel', seg=36)
        for i in range(4):
            torus(.062-.002*(i % 2), .010, (0, 0, .038+i*.014), 'rubber', seg=32, seg2=8)
        prof = spline([(.10, .095), (.175, .10), (.215, .145), (.232, .25), (.226, .36), (.190, .435), (.115, .468), (.07, .472)], 5)
        panels(lambda: lathe(np.vstack([[(0, .095)], prof, [(0, .472)]]), m=y_, seg=48, soft=60), y_,
               [(slab(rrect(.25, .20, .025, x=0, y=.285), -.4, -.1, 'xz'), d, .003), (slab(rrect(.26, .24, .03, x=0, y=.27), .1, .4, 'xz'), None, .003)]+[(slab([(-.4, .150), (.4, .150), (.4, .155), (-.4, .155)], -.4, .4, 'xz'), 'black', 0)])
        box(.196, .010, .122, (0, -.2325, .305), 'black', c=True, b=.003)
        box(.176, .006, .104, (0, -.2372, .305), 'screen#0c3c36', c=True, b=.001)
        for i in range(8):
            h = (.03, .055, .042, .07, .05, .078, .06, .036)[i]
            box(.013, .003, h, (-.070+i*.020, -.2412, .262+h/2), 'glow#59ffb0', c=True, b=0)
        for i in range(5):
            cyl(.0085, .012, (-.072+i*.036, -.232, .212), ('glow#ff5a48', 'glow#ffb23a', 'glow#59ffb0', 'plastic#d5d8da', 'plastic#d5d8da')[i], axis='y', seg=16)
        louvres(.15, .10, 6, (0, .232, .28), d, (0, 0, 180), .012, 'darksteel')
        for x in sides():
            for z in (.18, .36):
                screw((x*.105, .213 if z > .3 else .214, z), .007, (-90, 0, 0))
    with node('head', 0, 0, .82):
        for i in range(4):
            torus(.046, .009, (0, 0, .004+i*.013), 'rubber', seg=28, seg2=8)
        def skull():
            loft([[(x*k, y*k2, z) for x, y in rrect(.37, .29, .085, 7)] for z, k, k2 in ((.052, .72, .72), (.058, .84, .84), (.075, .94, .94), (.10, 1, 1), (.24, 1, 1), (.275, .95, .94), (.300, .82, .80), (.312, .62, .58))], y_, soft=60)
        panels(skull, y_, [(slab(rrect(.295, .125, .045, 6, x=0, y=.180), -.3, -.08, 'xz'), 'gloss#0b0e11', .003), (slab(rrect(.12, .18, .03, x=0, y=0), .2, .4, 'xy'), None, .003)])
        for s in sides():
            with at(s*.073, -.1475, .182):
                torus(.034, .0045, (0, 0, 0), st, axis='y', seg=32, seg2=8)
                cyl(.030, .006, (0, .0, 0), 'glow#39c6ee', axis='y', seg=32)
                cyl(.015, .009, (0, -.001, 0), 'glow#e6fbff*1.8', axis='y', seg=24)
            lathe([(0, 0), (.046, 0), (.050, .006), (.050, .020), (.040, .028), (.022, .030), (0, .026)], (s*.183, .01, .18), d, 32, (0, s*90, 0))
            torus(.030, .004, (s*.213, .01, .18), 'glow#39c6ee', axis='x', seg=28, seg2=6)
        for i in range(5):
            box(.012, .006, .004 if i in (0, 4) else .008, (-.034+i*.017, -.1465, .098), 'black', c=True, b=.001)
        lathe([(0, 0), (.022, 0), (.020, .012), (.010, .018), (0, .018)], (.07, .05, .305), d, 22)
        t = np.linspace(0, 1, 60)
        tube(np.c_[.07+.0055*np.cos(t*50), .05+.0055*np.sin(t*50), .32+.035*t], .0018, st, 6, 0)
        rod((.07, .05, .35), (.073, .052, .43), .0035, st, seg=10)
        ball(.017, (.073, .052, .44), 'glow#ff5a48*1.4', seg=20)
    for s in sides():
        with node(f"arm_{'l' if s > 0 else 'r'}", s*.232, 0, .72):
            cyl(.050, .05, (s*.008, 0, 0), d, axis='x', seg=32)
            ball(.056, (s*.050, 0, 0), y_, seg=30)
            pts = spline([(s*.055, 0, -.04), (s*.105, 0, -.10), (s*.115, -.02, -.17)], 14)
            tube(pts, .026+.005*np.sin(np.arange(len(pts))*1.5), 'rubber', 16, 0)
            ball(.040, (s*.115, -.025, -.20), d, seg=26)
            cyl(.020, .092, (s*.115, -.025, -.20), st, axis='x', seg=20)
            with at(s*.115, -.025, -.20, (62, 0, 0)):
                lathe([(0, .02), (.027, .02), (.036, .035), (.042, .07), (.040, .15), (.032, .175), (0, .175)], m=y_, seg=32)
                torus(.0415, .004, (0, 0, .13), d, seg=32, seg2=6)
                cyl(.030, .025, (0, 0, .178), st, seg=26)
                for k in ring(3, 0, 90):
                    tube([(.020, 0, .198), (.050, 0, .222), (.054, 0, .252)], [.011, .010, .009], d, 12, 4)
                    ball(.0115, (.054, 0, .253), st, seg=16)
                    tube([(.054, 0, .253), (.046, 0, .285), (.026, 0, .305)], [.009, .008, .006], d, 12, 4)
                    box(.007, .018, .030, (.034, 0, .290), 'rubber', (0, -48, 0), c=True, b=.003)
