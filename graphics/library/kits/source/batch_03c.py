"""Batch 3: sea life."""
from batch_03_parts import *  # noqa: F401,F403

SEA = 'fishing survival-crafting virtual-pet'


# ---- sea life
def counter(lo, hi, z0, z1, L, f=3., patch=.12):
    """Counter-shading: a pale belly that meets the darker back on a wavering line, with soft mottling."""
    def col(V):
        w = waves(V/L*8, f, 5)
        k = step(V[:, 2]+w*(z1-z0)*.35, z0, z1)
        return mix(lo, hi, k)*(1+patch*waves(V/L*20, f, 9))[:, None]
    return col


@asset('creatures', 'great-white-shark', SEA+' open-world-adventure', 'sea ocean predator fish')
def _():
    lo, hi = '#e9ebe8', '#56626d'
    col = counter(lo, hi, -.075, -.015, 4.2, 4., .2)
    with at(0, 0, 1.05):
        # swimming bend: every part goes through the same gentle S
        n0 = len(S.parts)
        q = body([(0, .012, .012, .012, .04), (.02, .075, .06, .055, .035), (.06, .16, .13, .12, .02), (.12, .25, .2, .2, .0), (.2, .335, .29, .3, 0), (.3, .4, .38, .39, 0), (.4, .4, .4, .4, .01),
                  (.52, .33, .35, .36, .02), (.66, .21, .24, .24, .04), (.78, .115, .14, .135, .07), (.87, .06, .075, .07, .09), (.93, .055, .05, .05, .1), (1, .03, .055, .055, .11)], 4.2, 60, 56, 'skin~6', col)
        dk = lambda V: mix(hi, '#3f4a54', step(np.abs(V[:, 2]), 0, 1.2))*(1+.06*waves(V, 5, 3))[:, None]
        fin(((0, -.42, .34), (0, .3, .34)), ((0, .2, .98), (0, .34, .93)), .05, 'skin~6', .16, tint=dk)
        fin(((0, 1.05, .25), (0, 1.28, .2)), ((0, 1.27, .37), (0, 1.36, .35)), .014, 'skin~6', .04, tint=dk)
        fin(((0, 1.12, -.12), (0, 1.33, -.07)), ((0, 1.33, -.25), (0, 1.42, -.23)), .014, 'skin~6', .04, tint=dk)
        fin(((0, 1.86, .1), (0, 2.16, .12)), ((0, 2.5, .92), (0, 2.72, .88)), .05, 'skin~6', .16, tint=dk)
        fin(((0, 1.88, .12), (0, 2.13, .1)), ((0, 2.3, -.5), (0, 2.5, -.46)), .045, 'skin~6', .1, tint=dk)
        for s in sides():
            fin(((s*.3, -.66, -.2), (s*.28, -.12, -.2)), ((s*1.12, .12, -.62), (s*1.1, .28, -.63)), .045, 'skin~6', .12, tint=dk)
            fin(((s*.13, .72, -.2), (s*.12, 1.0, -.18)), ((s*.3, .98, -.36), (s*.28, 1.08, -.36)), .02, 'skin~6', .05, tint=dk)
            for k in range(5):  # gill slits that follow the flank
                t = .222+.02*k
                P = [q(t+.012*math.sin(math.pi*i/8), a) for i, a in enumerate(np.linspace(28, -48, 9))]
                P = [(s*p[0]*1.004, p[1], p[2]) for p in P]
                tube(P, [.004, .013, .013, .003], 'skin#23292e', 6, 0, flat=.5)
                tube([(p[0]*1.004, p[1]-.018, p[2]) for p in P], [.002, .012, .012, .002], 'skin#6c7883', 6, 0)
            e = q(.088, 26)
            nrm = np.array([s*1, -.32, .22])
            eye((s*e[0]*.985, e[1], e[2]), nrm, .03, '#101418', .7, 'skin#48525c')
            for k in (0, 1):
                p = q(.024+.006*k, -20-10*k)
                tube([(s*p[0], p[1], p[2]), (s*p[0]*1.05, p[1]+.03, p[2]-.004)], [.012, .004], 'skin#20262a', 6, 2)
            for i in range(9):  # sensory pores
                p = q(.03+.007*i, 30+12*math.sin(i*2))
                dot(.0045, (s*p[0], p[1], p[2]), 'skin#2b3238', sub=0)
        # open jaws: dark throat, gums and two rows of serrated triangles
        A = np.linspace(-1, 1, 25)
        up = [q(.072+.058*abs(a)**2, -90+62*a)*[1.0, 1, 1] for a in A]
        dn = [q(.1+.036*abs(a)**2, -90+60*a)*[1.0, 1, 1]+[0, .03, -.095*(1-a*a)] for a in A]
        V = np.array([[u, (u*.5+d*.5)+[0, .03, .07*(1-a*a)], d] for u, d, a in zip(up, dn, A)])
        sheet(lambda u, v: V[int(round(v*24)), int(round(u*2))]*[1.01, 1, 1]-[0, 0, .004], 2, 24, 'gloss#5a1418', .01)
        tube(up, [.012, .024, .026, .024, .012], 'skin#c9a8a2', 8, 0)
        tube(dn, [.012, .028, .032, .028, .012], 'skin#d8d2cc', 8, 0)
        for row, (P, d, h) in enumerate(((up, -1, .068), (dn, 1, .052))):
            for i in range(17):
                a = -.88+i*.11
                p = np.array([np.interp(a, A, [w[k] for w in P]) for k in range(3)])
                w = .017*(1-.4*abs(a))
                k = h*(1-.45*abs(a))
                hull([(p[0]-w, p[1], p[2]), (p[0]+w, p[1], p[2]), (p[0], p[1]-.006, p[2]), (p[0], p[1]+.008, p[2]), (p[0]*.97, p[1]+.008, p[2]+d*k)], 'bone#f6f2e6', soft=20)
        for _ in range(5):  # old scars
            t, a = rand(.2, .6), rand(10, 60)
            P = [q(t+.008*i, a+i*rand(1, 5)) for i in range(6)]
            sd = pick(-1, 1)
            tube([(sd*p[0]*1.001, p[1], p[2]*1.001) for p in P], [.001, .005, .001], 'skin#9aa5ae', 5, 0, flat=.4)
        for p in S.parts[n0:]:
            y = p.V[:, 1]
            p.V = p.V+np.c_[.16*np.sin(y*1.15-.5)*np.clip(.35+(y+2.1)/4.2, 0, 1.4), 0*y, 0*y]


@asset('creatures', 'dolphin-bottlenose', SEA+' open-world-adventure', 'sea ocean mammal')
def _():
    def col(V):
        z, y = V[:, 2], V[:, 1]
        w = .02*np.sin(y*5+1)+.012*waves(V, 5, 2)
        z = z+.075*step(-y, .72, .95)
        k = step(z+w, -.1, -.03)*.55+step(z+w, .035, .085)*.45
        c = mix('#e9eef1', '#46586a', k)
        blaze = np.exp(-((y+.62-.6*(z-.02))/.1)**2)*step(z, -.06, .02)*(1-step(z, .1, .17))
        return c+(lin('#8fa3b3')-c)*(blaze*.6)[:, None]
    with at(0, 0, .72, (-16, 0, 0)):
        n0 = len(S.parts)
        q = body([(0, .012, .01, .014, -.056), (.007, .036, .02, .028, -.056), (.03, .045, .028, .036, -.052), (.052, .056, .036, .046, -.045), (.066, .082, .085, .064, -.03), (.1, .122, .14, .096, -.012), (.2, .15, .16, .125, .0), (.3, .19, .185, .185, .0),
                  (.42, .2, .195, .2, 0), (.56, .165, .175, .165, .012), (.7, .11, .125, .115, .02), (.82, .058, .08, .07, .025), (.92, .03, .05, .045, .03), (1, .02, .022, .02, .035)], 2.3, 60, 52, 'gloss', col)
        c2 = lambda V: mix('#46586a', '#364655', step(np.abs(V[:, 0])+np.abs(V[:, 2]), .1, .5))
        fin(((0, -.16, .165), (0, .22, .17)), ((0, .24, .43), (0, .34, .395)), .04, 'gloss', .13, tint=c2)
        for s in sides():
            fin(((s*.15, -.52, -.09), (s*.15, -.3, -.1)), ((s*.42, -.24, -.3), (s*.4, -.16, -.31)), .026, 'gloss', .09, tint=c2)
            fin(((s*0, 1.02, .035), (s*0, 1.22, .035)), ((s*.34, 1.27, .04), (s*.33, 1.34, .04)), .024, 'gloss', .09, tint=c2)
            m = [q(t, a) for t, a in ((.003, -5), (.018, -3), (.036, 0), (.056, 4), (.08, 10), (.105, 20))]  # the smile
            tube([(s*p[0]*1.004, p[1], p[2]) for p in m], [.003, .004, .004, .0025], 'gloss#26323c', 6, 4)
            e = q(.118, 15)
            eye((s*e[0]*.975, e[1], e[2]), (s, -.18, .1), .0145, '#2a1c14', .62, 'gloss#2c3946')
            P = [q(t, a) for t, a in ((.121, 13), (.165, 5), (.24, -12), (.28, -20))]  # stripe from eye to flipper
            tube([(s*p[0]*1.001, p[1], p[2]) for p in P], [.002, .009, .009, .002], 'gloss#33424f', 6, 4, flat=.25)
        tube([(.018*math.cos(a), -.68+.011*math.sin(a), .1745-.12*(.018*math.cos(a))**2*20) for a in np.linspace(.1, math.pi-.1, 9)], [.0008, .0034, .0038, .0034, .0008], 'gloss#141b21', 7, 2, flat=.5)
        for i in range(20):
            for s in sides():
                p = q(.008+.0022*i, -8)
                dot(.0022, (s*p[0]*.99, p[1], p[2]+.002), 'bone#f6f2e6', (1, 1, 1.5), 0)
        for p in S.parts[n0:]:  # arch of a leap
            y = p.V[:, 1]
            p.V = p.V-np.c_[0*y, 0*y, .16*y*y]
    for i in range(16):  # splash off the flukes
        a = rand(-.6, .6)
        dot(rand(.008, .02), (a*.7, 1.05+rand(-.1, .2), rand(.28, .62)), 'liquid#d8f0f8')


@asset('creatures', 'octopus-orange', SEA, 'sea ocean tentacles')
def _():
    c = '#d8643a'
    P = [((0, .15, .42), None, (.17, .22, .185), 0, c), ((0, .27, .4), None, (.12, .15, .13), 0, c), ((0, -.01, .25), None, (.135, .13, .12), 0, c), ((0, -.0, .16), None, (.17, .17, .06), 0, c)]
    for s in sides():
        P.append(((s*.085, -.075, .325), None, (.055, .05, .055), 0, c))
    arms = []
    for i in range(8):
        a = math.radians(22.5+i*45)
        d = np.array([math.cos(a), math.sin(a), 0])
        n = np.array([-d[1], d[0], 0])*(1 if i % 2 else -1)
        L = rand(.92, 1.12)
        k = i % 3
        tip = [(.62, -.02, .1), (.68, -.12, .06), (.6, -.2, .16)][k]
        q = spline([d*.07+[0, 0, .17], d*.2+[0, 0, .1], d*.36*L+n*.05+[0, 0, .045], d*.5*L+n*.07+[0, 0, .04], d*.61*L+n*.0+[0, 0, .05],
                    d*tip[0]*L+n*tip[1]+[0, 0, tip[2]], d*(tip[0]-.07)*L+n*(tip[1]-.03)+[0, 0, tip[2]+.04], d*(tip[0]-.09)*L+n*(tip[1]+.03)+[0, 0, tip[2]+.0]], 5)
        r = np.interp(np.linspace(0, 1, len(q)), [0, .25, .6, 1], [.075, .05, .026, .006])
        arms.append((q, r))
        P += [(tuple(q[j]), tuple(q[min(j+2, len(q)-1)]), r[j], r[min(j+2, len(q)-1)], c) for j in range(0, len(q)-1, 2)]
    sdf(P, .022, 66, 'skin~3')
    p = S.parts[-1]
    V, N = p.local, normals(p)
    bump = np.clip(waves(V, 34, 3), .35, 1.2)-.35
    top = step(V[:, 2], .1, .3)
    p.V = p.V+N*(bump*.015*top)[:, None]
    def col(V):
        w = waves(V, 13, 4)
        k = step(N[:, 2]+.35*w, -.35, .25)
        base = mix('#f0b89a', '#cf4f26', k)
        spot = step(waves(V, 26, 8), .15, .4)*k
        base = base+(lin('#ffb884')-base)*(.55*step(waves(V, 40, 12), .45, .7)*k)[:, None]
        return base+(lin('#7a1c10')-base)*(spot*.75)[:, None]+(np.clip(bump, 0, 1)*.16*top)[:, None]*lin('#ffd0a0')
    paint(p, col)
    for q, r in arms:  # suckers in two rows, on the side that curls inward at the tips
        T = np.gradient(q, axis=0)
        for j in range(7, len(q)-1):
            t = T[j]/np.linalg.norm(T[j])
            down = np.array([0, 0, -1.])-t*(-t[2])
            down /= np.linalg.norm(down)
            sd = np.cross(t, down)
            for s in sides():
                dr = down*.55+sd*s*.83
                pp = q[j]+dr*r[j]*.98
                if pp[2] < .004:
                    continue
                az, el = math.degrees(math.atan2(dr[1], dr[0])), math.degrees(math.acos(dr[2]))
                w = r[j]*.36
                lathe([(w*.75, -w*.3), (w, w*.3), (w*.62, w*.42), (w*.3, w*.05), (0, w*.0)], tuple(pp), 'skin~3#f4cdb8', 8, (0, el, az), soft=70)
    for s in sides():
        eye((s*.098, -.108, .335), (s*.72, -.7, .12), .034, '#e8c04a', .0)
        with at(s*.098, -.108, .335, (0, 0, s*45)):
            box(.044, .012, .012, (0, -.029, 0), 'black', c=True, b=.005)
        torus(.036, .009, (s*.103, -.113, .336), 'skin~3#b8441f', (90+4, 0, s*45), seg=22, seg2=8)
    tube([(-.1, -.02, .2), (-.15, -.06, .2), (-.17, -.1, .215)], [.04, .03, .024], 'skin~3#d8643a', 12)
    lathe([(.024, -.004), (.028, .004), (.018, .004), (.015, -.02)], (-.171, -.105, .217), 'skin~3#a83c1c', 14, (70, 0, -30))


@asset('creatures', 'crab-red', SEA, 'sea beach claws')
def _():
    m = 'gloss'
    hi, lo = '#c22e18', '#f0b48a'
    # carapace: broad front, toothed margin, bumps and grooves
    V, F = ico(4)
    a = np.arctan2(V[:, 1], V[:, 0])
    P = np.c_[V[:, 0]*.172*(1-.18*np.clip(V[:, 1], -.2, 1)), V[:, 1]*.118, np.where(V[:, 2] > 0, V[:, 2]*.074, V[:, 2]*.05)]
    rim = np.exp(-(V[:, 2]/.22)**2)
    P[:, :2] *= (1+rim*(.05*np.maximum(0, np.sin(a*18))*(V[:, 1] < .25)))[:, None]
    g = .006*np.exp(-((np.abs(V[:, 0])-.33-.12*np.cos(V[:, 1]*3))/.07)**2)
    P[:, 2] += np.where(V[:, 2] > .2, -g+.0045*np.clip(waves(V, 9, 3), 0, 1)+.0018*waves(V, 22, 5), 0)
    p = emit(P, F, m, (0, 0, .135), soft=70)
    fleck = step(waves(V, 11, 6), .25, .6)*step(V[:, 2], .1, .5)
    paint(p, lambda Q: (lambda c: c+(lin('#f08a3a')-c)*(fleck*.55)[:, None])(mix(lo, hi, step(Q[:, 2], -.03, .008))*(1-.45*np.exp(-(V[:, 0]**2+(V[:, 1]-.2)**2)/.25)*(V[:, 2] > 0))[:, None]*(1+.16*waves(V, 5, 7))[:, None]))
    for k in range(4):  # belly plates
        box(.1-.014*k, .03, .012, (0, -.035+k*.032, .082), 'gloss#f0c8a0', b=.005)
    def limb(pts, r, tint=(hi, '#8a1c10'), joints=True, flat=.62):
        pts = [np.array(q) for q in pts]
        for i, (a_, b_) in enumerate(zip(pts, pts[1:])):
            d = b_-a_
            last = i == len(pts)-2
            t = tube([a_, a_+d*.18, a_+d*.6, b_-d*.06, b_], [r[i]*.72, r[i]*1.12, r[i]*1.02, r[i+1]*1.1, r[i+1]*(.2 if last else .8)], m, 10, 3, flat=flat)
            paint(t, lambda Q: mix(*tint, np.full(len(Q), .25*i+(.45 if last else 0)))*(1+.12*waves(Q, 60, 4))[:, None])
            if i:
                dot(r[i]*.86, tuple(a_), 'gloss#e88a5a', sub=2)
    for s in sides():
        rod((s*.042, -.098, .16), (s*.05, -.122, .205), .0075, 'gloss#a8281a', .0085, 10)
        eye((s*.0505, -.124, .213), (s*.3, -.9, .25), .0165, '#1a120c', .75)
        for i in range(4):
            y = -.03+i*.034
            limb([(s*.142, y, .118), (s*.2, y*1.5-.004, .15), (s*(.285-.01*i), y*2.2-.012+.012*i, .175-.012*i), (s*(.335-.012*i), y*2.8+.016*i, .08), (s*(.355-.014*i), y*3.1+.02*i, 0)], [.014, .019, .016, .0125, .003])
        limb([(s*.13, -.065, .118), (s*.195, -.098, .15), (s*.225, -.165, .15), (s*.2, -.21, .148)], [.02, .03, .034, .034], flat=.9)
        with at(s*.19, -.262, .15, (0, 0, s*22), 1.5):  # claw with a hinged thumb and toothed edges
            sdf([((0, .02, 0), (0, -.05, .004), .034, .038, hi), ((-s*.012, -.06, .002), (-s*.024, -.118, 0), .024, .013, hi), ((-s*.024, -.118, 0), (-s*.008, -.155, 0), .013, .0035, '#3a1410')], .012, 34, m)
            sdf([((s*.02, -.062, .002), (s*.036, -.1, 0), .017, .012, hi), ((s*.036, -.1, 0), (s*.014, -.148, 0), .012, .0035, '#3a1410')], .008, 24, m)
            for k in range(5):
                dot(.0048, (-s*(.013-.001*k), -.075-.013*k, .001), 'gloss#f0d8c0')
                dot(.004, (s*(.022-.0005*k), -.08-.012*k, .001), 'gloss#f0d8c0')
            for k in range(9):
                dot(rand(.003, .005), (rand(-.026, .026), rand(-.05, .02), .036+rand(-.002, .001)), 'gloss#e06a3a')
        tube([(s*.022, -.112, .15), (s*.05, -.17, .175), (s*.085, -.21, .19)], [.003, .0016, .0006], 'gloss#8a1c10', 6)
        for k in range(2):
            tube([(s*(.012+.012*k), -.108, .128), (s*(.02+.012*k), -.122, .115), (s*(.01+.01*k), -.12, .1)], [.008, .007, .004], 'gloss#e8a07a', 8)
    for i in range(16):
        a, r = i*2.4, .1*math.sqrt((i+.5)/16)
        x, y = r*math.cos(a)*1.15, r*math.sin(a)*.8
        dot(rand(.0035, .006), (x, y, .135+.074*math.sqrt(max(0, 1-(x/.16)**2-(y/.112)**2))), 'gloss#e0633a')


@asset('creatures', 'jellyfish-glowing', SEA+' walking-sim', 'sea ocean deep')
def _():
    with at(0, 0, .78):
        def bell(k, m, fl, z=0., sm=4):
            lathe(spline([(.13*k, .02), (.2*k, -.008), (.228*k, .012), (.232*k, .05), (.215*k, .11), (.175*k, .17), (.11*k, .215), (.04*k, .234), (0, .236)], sm)+[0, z], m=m, seg=32, flute=fl, soft=70)
        bell(1, 'glass#d890ff', (16, .025))
        bell(.93, 'glass#ff9af0', (16, .03), -.012, 3)
        for i in ring(16, 0):  # lit canals under the skin and a lamp at each lappet
            q = [(r*.965, 0, z) for r, z in ((.03, .232), (.1, .214), (.165, .17), (.205, .11), (.223, .05), (.219, .01))]
            tube(q, [.0012, .0024, .003], 'glow#e0a0ff*1.1', 6, 4)
            dot(.0085, (.226, 0, .002), 'glow#8affff*1.4', sub=2)
            sheet(lambda u, v: ((.218+.012*math.sin(v*math.pi)), (v-.5)*.075, .012-.034*u*math.sin(v*math.pi)), 4, 6, 'gem#c07ae8', .003)
        for i in ring(4, .05, 45):  # clover of gonads
            tube([(.035*math.cos(a), .028*math.sin(a), .13+.008*math.cos(a)) for a in np.linspace(.5, TAU-.5, 12)], .0115, 'glow#ffb0f0*1.0', 9, 2)
        lathe(spline([(0, .015), (.05, .02), (.085, .06), (.07, .12), (.03, .155), (0, .16)], 4), m='glass#ffd0ff', seg=24)
        ball(.028, (0, 0, .085), 'glow#ffe8ff*1.3', seg=16, rows=10)
        for i in range(26):
            a, r = rand(0, TAU), rand(.03, .19)
            dot(rand(.0015, .0035), (r*math.cos(a), r*math.sin(a), .03+.17*(1-(r/.21)**2)), 'glow#c8f8ff*1.3', sub=0)
    for i in ring(5, .035, 20):  # frilled oral arms
        L = rand(.5, .66)
        def f(u, v):
            w = .05*(1-u*.75)*(.6+.4*math.sin(u*3))
            e = abs(v*2-1)
            return (.02*math.sin(u*8+i)+(v-.5)*w+.05*u*math.cos(i), .03*math.sin(u*6+i*2)+.017*e*math.sin(u*62+(v > .5)*2)*(1-u*.6), .82-u*L)
        p = sheet(f, 70, 6, 'gem', .0012, soft=70)
        paint(p, lambda V: mix('#ffd8ff', '#9a4ad0', step(.82-V[:, 2], 0, .6)))
    for i in ring(24, .214):
        L = rand(.42, .74)
        ph = rand(0, 6)
        q = [(.018*math.sin(t*7+ph)*t+.02*t, .022*math.sin(t*5+ph*2)*t, .775-L*t) for t in np.linspace(0, 1, 12)]
        tube(q, [.0034, .0026, .0018, .0006], 'gem#c890f0', 5, 2)
        for k in range(3, 11, 2):
            dot(.0032, q[k], 'glow#8affff*1.2', sub=0)


@asset('creatures', 'seahorse-yellow', SEA, 'sea ocean')
def _():
    hi, lo = '#e0a01c', '#f8e6a0'
    P = spline([(0, .018, .312), (0, .034, .285), (0, .02, .245), (0, -.004, .205), (0, -.004, .165), (0, .03, .115), (0, .052, .07), (0, .03, .028), (0, -.008, .022), (0, -.018, .05), (0, .004, .064), (0, .012, .046), (0, .0, .042)], 14)
    n = len(P)
    t = np.linspace(0, 1, n)
    R = np.interp(t, [0, .08, .2, .3, .38, .48, .62, .8, .95, 1], [.017, .0175, .026, .034, .031, .019, .013, .008, .004, .002])
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    X = np.array([1., 0, 0])
    s_ = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    seg = 24
    a = np.arange(seg)*TAU/seg
    rings, kk = [], []
    for i in range(n):  # bony rings with ridges at eight corners
        U = np.cross(T[i], X)
        rib = (.5+.5*math.cos(s_[i]/s_[-1]*TAU*34))**2
        cor = np.maximum(0, np.cos(a*7))**3
        k = R[i]*(1+.07*rib+cor*(.03+.16*rib))
        belly = 1+.12*np.clip(-np.sin(a), 0, 1)*math.exp(-((t[i]-.32)/.1)**2)
        rings.append(P[i]+np.outer(k*np.cos(a)*.82, X)+np.outer(k*belly*np.sin(a), U))
        kk.append(np.c_[np.full(seg, rib), cor])
    p = loft(rings, 'skin~.35', soft=75)
    K = np.vstack(kk+[np.zeros((2, 2))])
    paint(p, lambda V: mix('#b8741a', hi, .25+.75*K[:, 0])+(K[:, 0]*K[:, 1]*.5)[:, None]*lin(lo))
    c = hi
    sdf([((0, .012, .318), None, (.0185, .026, .0215), 0, c), ((0, -.006, .312), (0, -.05, .297), .0125, .0072, c), ((0, -.05, .297), (0, -.066, .292), .0072, .0105, '#f0c050'),
         ((0, .03, .335), (0, .036, .351), .009, .004, c), ((0, .02, .338), (0, .012, .352), .006, .003, c)], .008, 38, 'gloss')
    for i in range(5):  # coronet
        q = i*TAU/5
        tube([(.004*math.cos(q), .034+.004*math.sin(q), .346), (.0085*math.cos(q), .035+.0085*math.sin(q), .357), (.012*math.cos(q), .036+.012*math.sin(q), .366)], [.0036, .0026, .0004], 'gloss#f0c050', 7)
    for s in sides():
        eye((s*.0145, -.002, .3215), (s, -.35, .1), .0075, '#d8782a', .5, 'gloss#c88a20')
        tube([(s*.01, .006, .337), (s*.014, .006, .345), (s*.017, .008, .352)], [.0032, .002, .0004], 'gloss#f0c050', 6)
        rayfin(lambda u, v: (s*(.013+.021*u), .026+.004*u+.012*u*math.sin(v*3), .318-.034*v+.012*u*(.5-v)*2), 6, 24, 7, '#f0c868', '#fff0c0', 'gem', .0012, .0008)
        for k in range(4):
            dot(.0012, (s*.0165, .006+.004*k, .312-.002*k), 'gloss#8a5210', sub=0)
    rayfin(lambda u, v: (.004*math.sin(v*9)*u, .036+.042*u*math.sin(math.pi*(.12+.8*v)), .232-.058*v+.016*u*(.5-v)*2-.004), 7, 40, 12, '#f0c868', '#fff0c0', 'gem', .0014, .0009, '#ffffff')
    for k in range(0, 30):  # back spines on every other ring
        i = int(np.argmin(np.abs(s_/s_[-1]-k/34)))
        if k % 2 or i < 4:
            continue
        o = np.cross(X, T[i])
        rod(tuple(P[i]+o*R[i]*.95), tuple(P[i]+o*(R[i]*1.25+.002)), R[i]*.16+.0006, 'gloss#f0c050', .0004, 6)
    with at(0, .006, 0):  # a stalk of weed to hold on to
        tube([(0, 0, 0), (.003, .0, .03), (-.002, 0, .06), (.004, .004, .1), (.012, .012, .15)], [.0052, .0046, .004, .003, .001], 'leaf#5f8a3a', 10)
        blob(.024, (0, 0, .002), 'stone', (1.4, 1.2, .5), sub=3)
        for i in range(9):
            leaf(.05, .013, (.002, .002, .012+.014*i), 'leaf#6fa045', (0, -48, i*137), n=6, tint=('#3f6a2a', '#a0c060'), t=.0006)


@asset('creatures', 'manta-ray', SEA+' walking-sim', 'sea ocean')
def _():
    dk, wt = '#28333d', '#eceeec'
    def pt(x, v, sg):
        a = abs(x)
        y0 = -.52+.3*a**1.15+.26*a**4
        y1 = .52-.46*a**.62-.02*math.sin(a*9)
        y1 = max(y1, y0+.012)
        w = .5-.5*math.cos(math.pi*v)
        c = (y1-y0)
        yy = 2.6*(.2969*math.sqrt(w)-.126*w-.3516*w**2+.2843*w**3-.1015*w**4)
        t = (.155*math.exp(-(a/.24)**2)+.05*(1-a)+.004)*yy*(1.15 if sg > 0 else .72)
        return x*1.5, y0+c*w, .55+.42*a**1.7-.1*math.sin(a*math.pi)*.9+sg*t
    def top(V):
        x, y = V[:, 0], V[:, 1]
        a = np.abs(x)
        c = mix(dk, '#3c4a56', .5+.5*waves(V, 5, 2))
        shoulder = np.exp(-((y+.27-.35*a)/.11)**2)*step(a, .08, .16)*(1-step(a, .5, .8))
        edge = step(a, 1.2, 1.45)*.5
        return c+(lin(wt)-c)*np.clip(shoulder*.85+edge*.4, 0, 1)[:, None]
    def under(V):
        a = np.abs(V[:, 0])
        c = mix(wt, '#7c8892', step(a+.15*waves(V, 5, 4), .75, 1.35))
        spots = step(waves(V, 17, 6), .45, .6)*np.exp(-(a/.4)**2)*step(V[:, 1], -.1, .1)
        return c+(lin(dk)-c)*(spots*.9)[:, None]
    paint(sheet(lambda u, v: pt(2*u-1, v, 1), 64, 20, 'skin~8', 0, soft=80), top)
    paint(sheet(lambda u, v: pt(1-2*u, v, -1), 64, 20, 'skin~8', 0, soft=80), under)
    tube([(0, .46, .52), (0, .62, .525), (0, 1.0, .5), (0, 1.6, .56)], [.032, .02, .011, .003], 'skin~8#28333d', 12)
    fin(((0, .4, .56), (0, .52, .54)), ((0, .51, .63), (0, .55, .62)), .014, 'skin~8#28333d', .02)
    for s in sides():
        fin(((s*.09, .4, .53), (s*.05, .52, .52)), ((s*.15, .57, .52), (s*.11, .58, .52)), .012, 'skin~8#28333d', .02)
        # cephalic lobe: a curled paddle beside the mouth
        def lobe(u, v):
            r = .03+.02*math.sin(u*3)
            a = (v-.5)*2.6
            return s*(.2+.05*math.sin(u*2.4)-.1*u*u)+s*r*math.sin(a)*(1-u*.35), -.42-.28*u, .525-.05*u-r*math.cos(a)*.6
        paint(sheet(lobe, 14, 10, 'skin~8', .014), lambda V: mix(dk, '#4a5864', step(V[:, 2], .44, .54)))
        eye((s*.262, -.385, .545), (s, -.25, .15), .021, '#20160e', .6, 'skin~8#1d262e')
        for k in range(5):  # gill slits
            x0, y0 = .115+.012*k, -.21+k*.066
            P = []
            for q in np.linspace(0, 1, 6):
                x = (x0+.1*q)/1.5
                a = abs(x)
                f0 = pt(x, 0, -1)[1]
                f1 = pt(x, 1, -1)[1]
                yy = y0+.035*q
                w = np.clip((yy-f0)/(f1-f0), .02, .98)
                P.append((s*x*1.5, yy, pt(x, math.acos(1-2*w)/math.pi, -1)[2]-.002))
            tube(P, [.002, .008, .002], 'skin#30363c', 6, 2, flat=.5)
    tube([(-.17, -.475, .5), (-.09, -.51, .49), (0, -.52, .487), (.09, -.51, .49), (.17, -.475, .5)], [.012, .02, .022, .02, .012], 'skin#14181c', 10, 5, flat=.55)
    for s, x in ((1, .16), (-1, -.05)):  # a pair of remoras under the belly
        with at(x, .02, .4, (0, 0, 6*s)):
            body([(0, .008, .008, .01, 0), (.15, .018, .014, .016, 0), (.4, .02, .016, .018, 0), (.8, .008, .009, .009, 0), (1, .003, .012, .012, 0)], .24, 14, 12, 'gloss', lambda V: mix('#c8ced2', '#3f4850', step(np.abs(V[:, 2]), .004, .012)))


@asset('creatures', 'pufferfish-spiky', SEA, 'sea ocean fish round')
def _():
    top, bel = '#d89a24', '#f8f1dc'
    V, F = ico(5)
    P = V*[.138, .15, .138]
    P[:, 1] -= .022*np.exp(-((V[:, 0]**2+(V[:, 2]+.05)**2)/.05))*(V[:, 1] < 0)
    P[:, 1] += .04*np.exp(-((V[:, 0]**2+V[:, 2]**2)/.035))*(V[:, 1] > 0)
    P *= (1+.006*waves(V, 11, 3))[:, None]
    def col(Q):
        w = waves(V, 4, 2)
        c = mix(bel, top, step(V[:, 2]+.12*w, -.12, .18))
        spots = step(waves(V, 8.5, 5), .22, .42)*step(V[:, 2], .05, .35)
        c = c+(lin('#5a3412')-c)*(spots*.85)[:, None]
        return c+(lin('#e8b8a0')-c)*(.4*np.exp(-((np.abs(V[:, 0])-.55)**2+(V[:, 2]+.12)**2)/.04)*(V[:, 1] < 0))[:, None]
    with at(0, 0, .175):
        paint(emit(P, F, 'gloss', soft=80), col)
        for i in range(120):
            z = 1-2*(i+.5)/120
            a = i*2.39996
            n = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
            if n[1] < -.8 or n[1] > .93 or (n[1] < -.35 and .1 < n[2] < .62 and abs(n[0]) > .25):
                continue
            p = n*[.138, .15, .138]
            d = n+[0, .35, 0]
            d /= np.linalg.norm(d)
            l = rand(.024, .034)
            tube([tuple(p-d*.002), tuple(p+d*l*.25), tuple(p+d*l)], [.0068, .0028, .0003], 'bone#f4e8c8' if n[2] < .1 else 'bone#e8cc90', 7, 0)
        for s in sides():
            eye((s*.068, -.102, .052), (s*.62, -.75, .16), .036, '#3aa0a8', .56, 'gloss#c88a1c')
            rayfin(lambda u, v: (s*(.13+.075*u), .0+.03*u+.02*u*math.sin(v*5), -.005+.07*(v-.5)*(.45+.75*u)), 6, 32, 9, '#e8b040', '#fff0c0', 'gem', .0035, .0014)
            lathe([(.004, 0), (.007, .003), (.0035, .004), (.0025, 0)], (s*.024, -.143, .035), 'gloss#c88a1c', 10, (70, 0, 0))
        # rounded lips over a beak
        torus(.0165, .0085, (0, -.139, -.012), 'skin#e09a78', axis='y', seg=22, seg2=10)
        for z, h in ((-.007, .011), (-.018, .01)):
            rbox(.021, .012, h, (0, -.143, z), 'bone#fbf6e6', .003, .004, c=True)
        box(.0012, .0125, .02, (0, -.1435, -.012), 'black', c=True, b=0)
        rayfin(lambda u, v: (.006*math.sin(v*6)*u, .18+.07*u, .0+.03*(v-.5)*(1+2.0*u)), 7, 36, 10, '#e8b040', '#fff0c0', 'gem', .003, .0016)
        rayfin(lambda u, v: (.004*math.sin(v*6)*u, .095+.045*v+.03*u, .105-.03*v+.05*u), 6, 24, 7, '#e8b040', '#fff0c0', 'gem', .003, .0016)
        rayfin(lambda u, v: (.004*math.sin(v*6)*u, .1+.04*v+.028*u, -.1+.03*v-.04*u), 6, 24, 6, '#e8b040', '#fff0c0', 'gem', .003, .0016)
    for i in range(6):
        k = rand(.004, .011)
        ball(k, (rand(-.03, .05), -.17-rand(0, .04), .2+i*.028), 'glass', seg=11, rows=7)


@asset('creatures', 'starfish-coral-rock', SEA, 'sea reef decor')
def _():
    rock(.58, .46, .2, m='stone#7f7a70', cuts=22, sub=4, seed=4)
    rk = S.parts[-1]
    top = lambda x, y: float(np.sort(rk.local[np.argsort(np.hypot(rk.local[:, 0]-x, rk.local[:, 1]-y)-(rk.local[:, 2] > .05)*5)[:6], 2])[3])
    with at(-.03, -.08, top(-.03, -.08)+.014, (9, 0, 14)):  # five-armed star draped over the stone
        A = np.radians(90+72*np.arange(5))
        prim = [((0, 0, .004), None, (.05, .05, .03), 0, '#e06a2c')]
        ends = []
        for i, a in enumerate(A):
            b = a+(.35, -.3, .25, -.2, .3)[i]
            p0, p1, p2 = np.array([0, 0, .004]), np.array([math.cos(a)*.08, math.sin(a)*.08, .0]), np.array([math.cos(a)*.08+math.cos(b)*.075, math.sin(a)*.08+math.sin(b)*.075, -.016 if math.sin(a) < 0 else -.004])
            prim += [(tuple(p0), tuple(p1), .04, .026, '#e06a2c'), (tuple(p1), tuple(p2), .026, .009, '#e88a4a')]
            ends.append((p0, p1, p2))
        star_ = sdf(prim, .009, 40, 'skin~2')
        for p0, p1, p2 in ends:
            Q = spline([p0, p1, p2], 7)
            T = np.gradient(Q, axis=0)
            for j in range(1, len(Q)):
                r = float(np.interp(j/len(Q), [0, .5, 1], [.036, .027, .01]))
                sd = np.cross(T[j]/np.linalg.norm(T[j]), (0, 0, 1))
                for k in (-1, 0, 1):
                    q = Q[j]+sd*k*r*.62
                    q[2] = np.sort(star_[np.argsort(np.hypot(star_[:, 0]-q[0], star_[:, 1]-q[1])-2*(star_[:, 2] > Q[j][2]))[:3], 2])[1]
                    dot(.0052*(1-.45*j/len(Q))*(1 if k == 0 else .8), tuple(q), 'gloss#fbe0b8', sub=1 if k == 0 and j < 5 else 0)
        
    def branch(p, d, L, r, m, lv):
        d = d/np.linalg.norm(d)
        q = p+d*L+np.array([rand(-.01, .01), rand(-.01, .01), L*.15])
        tube([p, (p+q)/2+np.array([rand(-.006, .006), rand(-.006, .006), 0]), q], [r, r*.86, r*.8], m, 9, 2)
        if lv:
            for s in sides():
                o = np.cross(d, S.rng.normal(size=3))
                branch(q, d+o/np.linalg.norm(o)*.62*s*.8, L*.72, r*.78, m, lv-1)
        dot(r*.86, tuple(q), m if lv else m.split('#')[0]+'#fbe4d8', (1, 1, 1.15), 1)
    for x, y, m, n in ((.17, .07, 'skin~2#d23a5e', 3), (-.2, .1, 'skin~2#e89428', 3)):
        for i in range(n):
            a = i*2.1+x
            branch(np.array([x+.018*math.cos(a), y+.018*math.sin(a), top(x, y)-.02]), np.array([.35*math.cos(a), .35*math.sin(a), 1]), .085, .0165, m, 2)
    for i in range(9):  # tube sponges
        x, y = .02+.028*(i % 3)+rand(-.006, .006), .13+.026*(i//3)+rand(-.005, .005)
        h = rand(.06, .12)
        lathe(rounded([(.012, -.02), (.017, h*.5), (.021, h), (.0165, h+.003), (.012, h*.9), (.009, h*.4), (0, h*.35)], .003, 2), (x, y, top(x, .13)), 'skin~2#7a52b8', 14, (rand(-8, 8), rand(-8, 8), 0))
    with at(.12, -.1, top(.12, -.1)-.004):  # brain coral
        V, F = ico(4)
        w = np.sin(waves(V, 5, 3)*11)
        p = emit(V*[.062, .055, .04]*(1+.05*w)[:, None], F, 'skin~2', soft=60)
        paint(p, lambda Q: mix('#2f7a5a', '#a8d88a', .5+.5*w))
    with at(-.1, .02, top(-.1, .02)):  # anemone
        lathe([(0, -.02), (.024, -.02), (.026, .02), (.02, .028), (0, .024)], m='skin~2#c86a8a', seg=16)
        for i in range(26):
            a, r = i*2.4, .022*math.sqrt((i+.5)/26)
            c, s = math.cos(a), math.sin(a)
            tube([(r*c, r*s, .02), (r*c*1.8, r*s*1.8, .045), (r*c*2.5+.006*s, r*s*2.5, .062)], [.0032, .0028, .0034], 'skin~2#8af0c8', 5, 2)
    for i in range(16):  # barnacles
        x, y = rand(-.22, .22), rand(-.19, -.08)
        r = rand(.006, .011)
        lathe([(r, -r*.6), (r*.55, r*.8), (r*.4, r*.8), (r*.3, r*.1), (0, r*.1)], (x, y, top(x, y)), 'bone', 7, soft=20)
    for x, y in ((-.24, -.02), (.25, -.04), (.0, .2), (.22, .16)):
        for i in range(5):
            h = rand(.1, .2)
            a = rand(0, 6)
            sheet(lambda u, v: (x+.02*math.cos(a)+.016*math.sin(u*7+a)+(v-.5)*.014*(1-u**3), y+.02*math.sin(a)+.01*math.cos(u*6+a), .03+h*u), 12, 2, 'leaf#4f8a4a', .0008, tint=('#2f5a34', '#8abf5a'))


@asset('creatures', 'whale-humpback', SEA+' open-world-adventure walking-sim', 'sea ocean giant mammal')
def _():
    dk, wt = '#2f3943', '#dfe3e2'
    def col(V):
        w = waves(V, .9, 3)+.5*waves(V, 2.6, 4)
        k = step(V[:, 2]+.32*w, -1.05, -.45)
        c = mix(wt, dk, k)
        return c*(1+.1*waves(V, 3.5, 8))[:, None]
    with at(0, 0, 2.3):
        n0 = len(S.parts)
        q = body([(0, .12, .06, .1, .1), (.012, .42, .14, .3, .08), (.06, .78, .3, .62, .04), (.13, 1.02, .5, .92, .0), (.22, 1.26, .8, 1.15, -.05), (.32, 1.4, 1.05, 1.3, -.08), (.42, 1.4, 1.15, 1.28, -.06), (.55, 1.12, 1.02, 1.05, .02),
                  (.68, .74, .74, .72, .12), (.8, .42, .48, .44, .22), (.9, .22, .32, .28, .3), (1, .12, .12, .1, .36)], 12, 54, 52, 'skin~22', col)
        for _ in range(26):
            t, a, sd = rand(.12, .72), rand(-5, 70), pick(-1, 1)
            P = [q(t+.006*i, a+i*rand(-2, 4)) for i in range(6)]
            tube([(sd*p[0]*1.001, p[1], p[2]) for p in P], [.003, .016, .003], 'skin#a4aeb2', 5, 0, flat=.3)
        for _ in range(16):
            p = q(rand(.1, .6), rand(-20, 75))
            torus(rand(.03, .06), .009, (pick(-1, 1)*p[0]*1.0, p[1], p[2]), 'skin#b4bcbe', axis='x', seg=11, seg2=4)
        # throat pleats from the chin to the navel
        for i in range(25):
            a = -90+(i-12)*5.6
            t1 = .56-.012*abs(i-12)
            P = [q(t, a)*[1.0, 1, 1]+[0, 0, 0] for t in np.linspace(.03+.0022*abs(i-12), t1, 22)]
            tube(P, [.012, .04, .046, .04, .008], 'skin~22#c2c8c8' if i % 2 else 'skin~22#d8dcdb', 6, 0, flat=.6)
        c2 = lambda V: mix(dk, '#3f4b56', .5+.5*waves(V, 1.2, 3))
        def flip(V):
            r = np.abs(V[:, 0])
            return mix(wt, dk, step(V[:, 2]+.22*waves(V, 1.5, 2)+.55*(r-1.1)*.4, -1.2, -.7))
        fin(((0, 1.05, 1.0), (0, 1.75, .92)), ((0, 1.72, 1.42), (0, 1.88, 1.3)), .12, 'skin~22', .2, tint=c2)
        for s in sides():
            fin(((s*1.1, -3.1, -.62), (s*1.06, -2.05, -.7)), ((s*3.7, -.55, -1.42), (s*3.55, -.2, -1.42)), .17, 'skin~22', .35, 10, tint=flip)
            for k in range(9):  # knobbled leading edge
                f = .12+k*.095
                p = np.array([1.1, -3.1, -.62])+(np.array([3.7, -.55, -1.42])-np.array([1.1, -3.1, -.62]))*f
                p[1] -= .17*math.sin(math.pi*f)
                dot(.075*(1-.45*f), (s*p[0], p[1], p[2]), 'skin~22#56626c', sub=2)
            fin(((s*0, 5.25, .36), (s*0, 6.15, .36)), ((s*1.95, 6.35, .46), (s*1.9, 6.55, .46)), .13, 'skin~22', .42, 9, tint=c2)
            e = q(.175, -16)
            eye((s*e[0]*.985, e[1], e[2]), (s, -.12, .0), .075, '#2a1c12', .62, 'skin~22#262f37')
            m = [q(t, a) for t, a in ((.004, 6), (.03, 4), (.07, 2), (.12, 0), (.155, -5), (.18, -24))]  # long mouth line
            tube([(s*p[0]*1.006, p[1], p[2]) for p in m], [.02, .034, .034, .03, .012], 'skin#161c21', 8, 5)
            for i in range(3):  # tubercles in rows
                for k in range(6):
                    p = q(.03+k*.024, 24+i*24+3*(k % 2))
                    dot(.036, (s*p[0], p[1], p[2]), 'skin~22#46525c')
            for k in range(7):
                p = q(.02+.02*k, -26-3*(k % 2))
                dot(.032, (s*p[0], p[1], p[2]), 'skin~22#46525c')
            for k in range(20):  # barnacle clusters
                if k < 9:
                    p = q(rand(.01, .035), rand(-80, -30))
                elif k < 14:
                    p = q(rand(.05, .1), rand(-60, -40))
                else:
                    f = rand(.85, .97)
                    p = np.array([1.1+2.6*f, -3.1+2.55*f, -.62-.8*f+.03])
                r = rand(.022, .045)
                lathe([(r, -r*.4), (r*.6, r*.7), (r*.4, r*.7), (r*.3, 0), (0, 0)], (s*p[0], p[1], p[2]), 'bone#cfc8b4', 7, (180 if k < 14 else 0, 0, 0), soft=20)
            torus(.07, .022, (s*.06, -3.55, .735), 'skin#1c2329', (10, 0, s*20), seg=16, seg2=7)
        blob(.13, (0, -3.62, .73), 'skin~22#36414b', (1.5, 1.6, .5), n=.05)
        for p in S.parts[n0:]:  # tail lifted, back arched
            y = p.V[:, 1]
            p.V = p.V+np.c_[0*y, 0*y, .02*np.clip(y-.5, 0, 9)**2-.012*np.clip(-y-1, 0, 9)**2]
