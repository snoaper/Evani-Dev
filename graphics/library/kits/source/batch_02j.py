"""Batch 2: four-legged animals."""
from batch_02_kit import *  # noqa: F401,F403

AN = 'open-world-adventure farming-sim virtual-pet'
BACK = lambda p: np.array([0, .9, -.35])+np.c_[p[:, 0]*0, p[:, 1]*0, -np.abs(p[:, 0])*2]


def mottle(V, C, amp=.1, f=3, seed=2, dark=None, ground=0.):
    """Uneven coat: soft patches, a finer grain and dirt near the feet."""
    n = waves(V, f, seed)*.5+waves(V, f*4.3, seed+1)*.3
    C = C*(1+amp*n)[:, None]
    if dark is not None:
        C = mix(C, C*.55, dark(V))
    return C


@asset('creatures', 'horse-chestnut', AN+' open-world-rpg', 'animal mount farm ride')
def _():
    c, dk, mn = '#74401f', '#2a1a13', '#1f1410'
    L, H = .86, 1.56
    B, feet = torso(L, H, 1.55, .66, .225, .245, c, .048, sock=dk, thigh=1.05, hock=.36, knee=.31, ankle=.105, sway=.02)
    P0 = np.array([0, -L/2-.50, 2.02])
    N = [((0, -L/2+.04, H-.24), (0, -L/2-.42, 1.93), .20, .092, c), ((0, -L/2-.02, H-.32), (0, -L/2-.40, 1.80), .15, .085, c), ((0, -L/2+.12, H-.05), (0, -L/2-.40, 2.0), .06, .045, c)]
    t0 = np.array([0, L/2+.24, 1.44])
    V, p = skin(B+N+[(t0-[0, .1, 0], t0+[0, .06, -.14], .055, .035, c)], .020, 80)
    tinted(lambda V, C: mottle(V, mix(C, C*1.25, step(V[:, 2], 1.0, .75)*step(V[:, 2], .6, .8)*.5), .1))
    with at(*P0, rot=(50, 0, 0), s=.64):
        into = frame(P0, 50, .64)
        U, q = skin([((0, 0, 0), None, (.155, .21, .175), 0, c), ((0, -.12, .05), (0, -.70, .0), .125, .085, c), ((0, -.80, -.04), None, (.095, .12, .105), 0, '#3a231a'), ((0, -.79, -.135), None, (.058, .075, .05), 0, '#3a231a'),
                      ((0, -.12, -.13), (0, -.66, -.09), .10, .058, c), *[((s*.075, -.1, -.10), None, (.085, .19, .19), 0, c) for s in sides()], *[((s*.105, -.235, .09), None, (.052, .09, .04), 0, c) for s in sides()],
                      *[((s*.062, -.845, -.02), None, (.036, .05, .045), 0, '#3a231a') for s in sides()], *[into(x) for x in N]], .022, 66,
                     cuts=[*[((s*.088, -.885, -.015), (s*.055, -.90, .012), .017, .013) for s in sides()], *[((s*.105, -.70, -.108), (s*.03, -.93, -.108), .008, .008) for s in sides()]])
        tinted(lambda V, C: mix(mottle(V, C, .08), '#e9e2d6', step(.05-np.hypot(V[:, 0]*1.1, np.maximum(0, abs(V[:, 1]+.32)-.24)*.35), .005, .02)*step(V[:, 2], .06, .1)))
        eye(U, -.235, .055, .036, 'fur'+c, '#3a1f0e', yaw=-14, pupil='bar')
        for s in sides():
            ear(.24, .12, (s*.085, .04, .15), (-34, s*14, s*20), 'fur'+c, '#2a1a14', cup=.6)
        # forelock
        strands([[(rand(-.05, .05), .02, .17), (rand(-.06, .06), -.1, .2), (rand(-.08, .08), -.26, .165), (rand(-.09, .09), -.38, .14)] for _ in range(26)], .03, 'fur', (mn, '#33211a'))
    crest = lambda t: np.array([0, -L/2+.10-.50*t, H-.02+.52*t+.035*math.sin(math.pi*t)])
    li = []
    for i in range(150):
        t = i/149
        a, s = crest(t), (1 if i % 5 else -1)
        l = rand(.26, .4)*(1-.25*t)
        w = np.interp(t, [0, 1], [.13, .1])
        li.append([a, a+[s*w*.55, rand(-.01, .03), .015], a+[s*w*1.12, rand(0, .05), -l*.4], a+[s*(w*1.2+rand(0, .02)), rand(0, .09), -l]])
    strands(li, .05, 'fur', (mn, '#3a261c'))
    li = []
    for i in range(120):
        a = i*2.4
        r = .028*math.sqrt(i/120)
        o = np.array([r*math.cos(a), r*math.sin(a), 0])
        l = rand(.75, 1.0)
        b = t0+[0, .05, -.1]+o
        li.append([b, b+o*1.5+[0, .06, -.12], b+o*3+[rand(-.02, .02), .09, -.45*l], b+o*2.6+[rand(-.03, .03), .06, -.8*l], b+o*1.2+[rand(-.03, .03), .02, -1.02*l]])
    strands(li, .05, 'fur', (mn, '#3a261c'))
    for x, y, f in feet:
        hoof(x, y, .058, .085)


@asset('creatures', 'cow-dairy', AN, 'animal cattle farm milk')
def _():
    c, bk = '#ece7dc', '#1d1a19'
    L, H = 1.04, 1.4
    B, feet = torso(L, H, 1.41, .74, .27, .325, c, .054, hock=.37, knee=.29, thigh=.95, rump=1.05, Db=.78, sway=.03, ankle=.1, shoulder=.95)
    B += [((s*.13, L/2+.02, 1.36), None, (.06, .09, .045), 0, c) for s in sides()]  # hip bones
    B += [((0, L/2-.18, .66), None, (.17, .19, .15), 0, '#e6b3a4'), ((0, -L/2-.12, .84), None, (.06, .13, .18), 0, c)]
    P0 = np.array([0, -L/2-.52, 1.36])
    N = [((0, -L/2+.05, H-.30), (0, -L/2-.42, 1.31), .235, .125, c), ((0, -L/2-.0, H-.44), (0, -L/2-.36, 1.2), .15, .09, c)]
    V, p = skin(B+N, .024, 76)

    def patches(V, C):
        n = waves(V*[1, 1, .8], 2.6, 11, 4)+.25*waves(V, 9, 5)
        k = step(n, .12, .17)*step(V[:, 2], .52, .6)*(1-step(np.abs(C-lin('#e6b3a4')).sum(1), .5, .1))
        return mix(mottle(V, C, .05), bk, k)
    tinted(patches)
    with at(*P0, rot=(42, 0, 0), s=.56):
        into = frame(P0, 42, .56)
        pk = '#d9a596'
        U, q = skin([((0, 0, .02), None, (.19, .22, .18), 0, bk), ((0, -.1, .02), (0, -.68, -.04), .16, .118, c), ((0, -.79, -.05), None, (.152, .13, .125), 0, pk), ((0, -.75, -.155), None, (.1, .1, .055), 0, pk),
                      ((0, -.1, -.13), (0, -.62, -.12), .10, .07, c), *[((s*.105, -.12, -.09), None, (.085, .18, .16), 0, bk) for s in sides()], *[((s*.165, -.26, .085), None, (.05, .085, .045), 0, bk) for s in sides()],
                      ((0, .06, .19), None, (.11, .07, .05), 0, bk), *[into((*x[:4], bk)) for x in N]], .025, 64,
                     cuts=[*[((s*.10, -.905, -.03), (s*.062, -.915, .0), .026, .018) for s in sides()], *[((s*.16, -.66, -.125), (s*.04, -.92, -.13), .009, .009) for s in sides()]])
        tinted(lambda V, C: mix(mix(mottle(V, C, .05), bk, step(np.abs(V[:, 0]), .075, .10)*step(V[:, 1], -.60, -.52)*step(V[:, 2], -.3, -.2)), C, step(V[:, 1], -.66, -.72)))
        eye(U, -.27, .06, .036, 'fur'+bk, '#2a160c', yaw=-12, pupil='bar')
        for s in sides():
            ear(.27, .17, (s*.18, .04, .09), (8, s*88, s*14), 'fur'+bk, '#c99a8c', cup=.45)
            tube([(s*.10, .07, .19), (s*.19, .07, .24), (s*.27, .02, .32), (s*.27, -.05, .40)], [.036, .032, .022, .003], 'bone#c9bd9e', 10)
        for s in sides():  # yellow ear tag
            with at(s*.30, .005, .045, (8, 0, s*12)):
                rextr(rrect(.055, .07, .012), .006, .002, m='plastic#f0c020')
        strands([[(rand(-.08, .08), .05, .22), (rand(-.1, .1), -.02, .235), (rand(-.11, .11), -.12, .2)] for _ in range(34)], .035, 'fur', ('#141211', '#2c2725'))
    # tail and switch
    t = np.array([0, L/2+.24, 1.38])
    q = [t-[0, .08, .02], t+[0, .02, .01], t+[0, .06, -.2], t+[0, .05, -.55], t+[0, .06, -.78]]
    tube(q, [.045, .03, .022, .016, .012], 'fur'+c, 10)
    strands([[q[-1]+[0, 0, .02], q[-1]+[rand(-.04, .04), rand(-.03, .04), -.1], q[-1]+[rand(-.045, .045), rand(-.03, .04), -.2], q[-1]+[rand(-.02, .02), rand(-.02, .02), -.3]] for _ in range(50)], .03, 'fur', ('#1d1a19', '#3a3431'))
    for i in sides():
        for j in sides():
            tube([(i*.065, L/2-.19+j*.06, .56), (i*.07, L/2-.19+j*.065, .50), (i*.072, L/2-.19+j*.065, .465)], [.02, .017, .012], 'skin#dda797', 10)
    for x, y, f in feet:
        hoof(x, y, .066, .08, 'gloss#2b2520', True)


@asset('creatures', 'pig-pink', AN, 'animal farm')
def _():
    c, d = '#dd9c8c', '#c97f72'
    L, H = .70, .78
    B, feet = torso(L, H, .79, .50, .195, .235, c, .043, hock=.30, knee=.27, thigh=1.15, rump=1.1, Db=.54, sway=-.015, ankle=.12, belly='#e6ada0')
    N = [((0, -L/2+.05, H-.24), (0, -L/2-.22, .60), .215, .165, c), ((0, -L/2-.02, H-.36), (0, -L/2-.2, .50), .17, .13, c)]
    V, p = skin(B+N, .024, 72, 'skin')
    tinted(lambda V, C: mix(mottle(V, C, .09, 4), '#8a6650', step(.22+.08*waves(V, 14, 3), V[:, 2], V[:, 2]+.12)*.55))
    P0 = np.array([0, -L/2-.27, .60])
    with at(*P0, rot=(20, 0, 0), s=.44):
        into = frame(P0, 20, .44)
        U, q = skin([((0, 0, .03), None, (.33, .34, .32), 0, c), ((0, -.15, -.02), (0, -.68, -.10), .27, .155, c), ((0, -.76, -.11), None, (.165, .075, .15), 0, d), *[((s*.2, -.14, -.16), None, (.17, .26, .2), 0, c) for s in sides()],
                      ((0, -.2, -.2), (0, -.62, -.25), .16, .075, c), *[((s*.16, -.36, .15), None, (.09, .1, .06), 0, c) for s in sides()], *[into(x) for x in N]], .04, 62, 'skin',
                     cuts=[*[((s*.06, -.86, -.10), None, (.032, .07, .045)) for s in sides()], *[((s*.2, -.5, -.215), (s*.07, -.80, -.225), .011, .011) for s in sides()], ((.12, -.60, .06), (-.12, -.60, .06), .006, .006)])
        tinted(lambda V, C: mottle(V, C, .08, 6))
        eye(U, -.37, .09, .036, 'skin'+c, '#4a2a18', yaw=-24)
        for s in sides():
            ear(.36, .30, (s*.20, -.06, .25), (-20, s*30, s*26), 'skin'+c, '#e8b0a4', cup=.3, tip=.3, back=-1.1)
    t = np.linspace(0, 1, 34)
    a = t*2.2*TAU
    r = .012+.028*np.minimum(1, t*3)
    tube(np.c_[r*np.sin(a), L/2+.20+t*.10, .62+r*np.cos(a)-.03*t], [.018, .014, .011, .004], 'skin'+c, 9, 0)
    for x, y, f in feet:
        hoof(x, y, .046, .055, 'gloss#4a3630', True)
    pelt(p.local, p.F, p.tint, 1100, .016, .0025, BACK, 'fur', .3, mask=lambda q: step(q[:, 2], .45, .7))


@asset('creatures', 'sheep-woolly', AN, 'animal farm wool lamb')
def _():
    w, dk = '#f0eadb', '#2a2523'
    L, H = .66, .80
    B, feet = torso(L, H, .81, .46, .20, .23, w, .030, sock=dk, hock=.33, knee=.28, thigh=1.1, rump=1.05, Db=.50, ankle=.11)
    P0 = np.array([0, -L/2-.30, .92])
    N = [((0, -L/2+.06, H-.18), (0, -L/2-.22, .87), .18, .09, w)]
    V, p = skin(B+N, .026, 64)
    # fleece: rounded locks pushed out of the skin above the legs
    P = p.local
    seeds = P[S.rng.choice(len(P), 900, replace=False)]
    seeds = seeds[seeds[:, 2] > .36]
    from scipy.spatial import cKDTree
    dist, ix = cKDTree(seeds).query(P)
    a, b, c_ = P[p.F].transpose(1, 0, 2)
    fn = np.cross(b-a, c_-a)
    Nn = np.zeros_like(P)
    for i in range(3):
        np.add.at(Nn, p.F[:, i], fn)
    Nn /= np.maximum(np.linalg.norm(Nn, axis=1), 1e-12)[:, None]
    k = step(P[:, 2]+.03*waves(P, 9, 4), .34, .44)*step(np.linalg.norm(P-P0-[0, -.05, -.03], axis=1), .13, .21)
    puff = np.sqrt(np.clip(1-(dist/.045)**2, 0, 1))
    Q = P+Nn*(k*(.030+.034*puff+.010*waves(P, 30, 6)))[:, None]
    p.local = Q
    p.V = Q.copy()
    tone = lin(w)*(.86+.2*puff)[:, None]*(1+.12*np.sin(ix*12.9))[:, None]
    p.tint = np.clip(mix(np.repeat(lin(dk)[None], len(P), 0), tone, k), 0, 1)
    pelt(Q, p.F, p.tint, 3000, .026, .020, lambda q: np.c_[np.sin(q[:, 1]*60), np.cos(q[:, 0]*70), np.sin(q[:, 1]*50+q[:, 0]*50)-.5], 'fur', .4, mask=lambda q: step(q[:, 2], .40, .48)*step(np.linalg.norm(q-P0-[0, -.05, -.03], axis=1), .17, .23), vary=.12)
    with at(*P0, rot=(38, 0, 0), s=.33):
        into = frame(P0, 38, .33)
        U, q = skin([((0, 0, .02), None, (.21, .24, .22), 0, dk), ((0, -.1, 0), (0, -.72, -.05), .175, .095, dk), ((0, -.80, -.06), None, (.095, .10, .09), 0, '#3a3230'), ((0, -.76, -.14), None, (.06, .07, .04), 0, dk),
                      ((0, -.1, -.14), (0, -.64, -.14), .11, .06, dk), *[((s*.10, -.12, -.09), None, (.09, .18, .16), 0, dk) for s in sides()], *[((s*.13, -.27, .10), None, (.05, .09, .04), 0, dk) for s in sides()], (( 0, .3, -.12), (0, 0, 0), .24, .2, dk)], .025, 58,
                     cuts=[*[((s*.055, -.89, -.02), (s*.025, -.91, -.045), .015, .009) for s in sides()], *[((s*.10, -.72, -.115), (s*.02, -.92, -.115), .008, .008) for s in sides()]])
        tinted(lambda V, C: mottle(V, C, .1, 6))
        eye(U, -.29, .055, .040, 'fur'+dk, '#b08a3a', yaw=-14, pupil='bar')
        for s in sides():
            ear(.34, .16, (s*.18, .03, .08), (20, s*104, s*12), 'fur'+dk, '#6a4f48', cup=.5)
        for i in range(34):  # woolly crown
            a, r = i*2.4, .17*math.sqrt(i/34)
            blob(rand(.05, .075), (r*math.cos(a), .06+r*math.sin(a), .215-.6*r*r), 'fur'+w, n=.16, freq=5, sub=2)
    for i in range(16):
        ball(.04*(1-i*.02), (rand(-.02, .02), L/2+.19+.015*math.sin(i), .70-i*.012), 'fur'+w, seg=9, rows=6)
    for x, y, f in feet:
        hoof(x, y, .034, .045, 'gloss#1b1715', True)


def dog(L, H, Dc, wc, wb, leg, coat, belly, sock, hl, poll, neck, muzz=(.13, .075), ears=(.34, .2), iris='#b8862a', tail=None, tail_r=.05, tipc=None, grey=None, tufts=7000, tl=.03, ruff=.07, mask_=None, res=92,
        nose='#141110', ear_in='#cdb8a4', k=.016, eyesize=.034):
    """Fox or wolf: deep chest, tucked belly, long muzzle, brush and layered coat."""
    B, feet = torso(L, H, H*.985, Dc, wc, wb, coat, leg, belly, Db=Dc*.68, sock=sock, hoofed=False, hock=.31, knee=.33, thigh=.98, ankle=.13, paw=.86, shoulder=.95, rump=.95)
    P0 = np.array([0, -L/2-poll[0], poll[1]])
    N = [((0, -L/2+.10*L, H-Dc*.36), (0, P0[1]+hl*.12, P0[2]-hl*.04), neck[0], neck[1], coat), ((0, -L/2-.04*L, H-Dc*.62), (0, P0[1]+hl*.14, P0[2]-hl*.2), neck[0]*.86, neck[1]*.82, belly)]
    T = [np.asarray(q, float)+[0, L/2, 0] for q in tail]
    Tq = spline(T, 4)
    r = np.interp(np.linspace(0, 1, len(Tq)), [0, .15, .55, .85, 1], np.array([.45, .6, 1, .7, .12])*tail_r)
    TP = [(a, b, ra, rb, coat if i < len(Tq)*.72 else (tipc or coat)) for i, (a, b, ra, rb) in enumerate(zip(Tq, Tq[1:], r, r[1:]))]
    V, p = skin(B+N+TP, k*H/.7, res)

    def coatmap(V, C):
        C = mottle(V, C, .1, 5/H)
        if grey:  # dark guard hair on the saddle
            top = step(V[:, 2], H-Dc*.62, H-Dc*.05)*step(V[:, 1], -L*1.1, -L*.5)
            C = mix(C, grey, top*(.42+.4*waves(V, 11/H, 8)))
        return C
    tinted(coatmap)

    def flow(q):
        d = np.tile(np.array([0, .9, -.4]), (len(q), 1))
        tail_ = q[:, 1] > L/2+Dc*.35
        if tail_.any():
            i = np.argmin(((q[tail_][:, None]-Tq[None, :-1])**2).sum(-1), 1)
            d[tail_] = (Tq[1:]-Tq[:-1])[i]/np.linalg.norm(Tq[1:]-Tq[:-1], axis=1)[i][:, None]
        d[q[:, 2] < H*.35] = [0, .1, -1]
        return d

    def length(q):
        l = np.full(len(q), tl)
        l += tl*1.2*(q[:, 1] > L/2+Dc*.35)+tl*.8*step(-q[:, 1], L*.42, L*.62)*step(q[:, 2], H*.55, H*.75)
        return l*np.interp(q[:, 2], [0, H*.25, H*.5], [.25, .45, 1])
    pelt(p.local, p.F, p.tint, tufts, length, tl*.62, flow, 'fur', .13, mask=lambda q: .25+step(q[:, 2], H*.3, H*.5), seg=2)
    with at(*P0, rot=(24, 0, 0), s=hl):
        into = frame(P0, 24, hl)
        a, b = muzz
        w = '#efe6d8' if mask_ is None else mask_
        U, q = skin([((0, .02, .04), None, (.24, .27, .21), 0, coat), ((0, -.14, .02), (0, -.56, -.055), a*1.2, b, coat), ((0, -.60, -.05), None, (b*.98, .10, b*.95), 0, coat), ((0, -.10, -.09), (0, -.53, -.15), a*.9, b*.62, w),
                      *[((s*.13, -.04, -.06), None, (.13, .2, .15), 0, coat) for s in sides()], *[((s*.10, -.25, .13), None, (.06, .10, .045), 0, coat) for s in sides()], *[((s*b*.55, -.55, -.08), None, (b*.6, .14, b*.7), 0, w) for s in sides()],
                      *[into(x) for x in N]], .022, 62,
                     cuts=[*[((s*b*1.15, -.36, -.138), (s*.018, -.71, -.125), .0085, .0085) for s in sides()], *[((s*.145, -.265, .085), None, (.03, .045, .035)) for s in sides()]])

        def face(V, C):
            C = mottle(V, C, .08, 6)
            C = mix(C, w, step(-V[:, 2]+.18*np.abs(V[:, 0])/.2, .02, .09)*step(-V[:, 1], .02, .2)*.92)
            ring_ = np.hypot(np.hypot(V[:, 1]+.27, V[:, 2]-.085), (np.abs(V[:, 0])-.15)*.6)
            return mix(C, '#1c1512', step(.075-ring_, 0, .03)*.8)
        tinted(face)
        eye(U, -.275, .088, eyesize, 'fur#241a15', iris, yaw=-34, sink=.2)
        # nose pad
        sdf([((0, -.695, -.015), None, (.052, .034, .036)), ((0, -.69, -.05), None, (.026, .03, .03))], .012, 22, 'gloss'+nose, cuts=[((s*.028, -.735, -.017), None, (.014, .02, .012)) for s in sides()])
        for s in sides():
            ear(ears[0], ears[1], (s*.135, .06, .19), (-4, s*13, s*16), 'fur'+coat, ear_in, cup=.62, tip=.8, t=.06)
            strands([[(s*.135+rand(-.05, .05), .03, .21), (s*.14+rand(-.04, .05), -.03, .28), (s*.15+rand(-.05, .05), -.05, .28+rand(.05, .12))] for _ in range(12)], .022, 'fur', (ear_in, '#f3ebdf'))
            for i in range(5):
                tube([(s*b*.95, -.56+i*.02, -.075-.012*(i % 3)), (s*(b+.11), -.52+i*.03, -.07-.02*(i % 3)), (s*(b+.2), -.44+i*.04, -.10-.03*(i % 3))], [.0025, .0005], 'black', 4, 3)
        flow2 = lambda q: np.c_[np.sign(q[:, 0])*.35, np.ones(len(q)), -.15*np.ones(len(q))]
        pelt(q.local, q.F, q.tint, int(tufts*.25), lambda z: ruff/hl*step(z[:, 1], -.35, .12)+.028, .034, flow2, 'fur', .10, mask=lambda z: step(z[:, 1], -.75, -.2)*(1-.85*step(.10-np.hypot(np.hypot(z[:, 1]+.27, z[:, 2]-.085), np.abs(z[:, 0])-.15), 0, .05)), seg=2)
    paws(feet, leg, sock, paw=.86)
    claws(feet, leg, .86, l=.35)
    return V


@asset('creatures', 'red-fox', AN+' stealth-action', 'animal forest wild')
def _():
    dog(.42, .43, .165, .066, .062, .0165, '#c25f22', '#eee4d6', '#2b1e19', .185, (.155, .535), (.066, .052), muzz=(.155, .078), ears=(.46, .30), iris='#c98a2a', ear_in='#eadfd0',
        tail=[(0, .06, .37), (0, .15, .335), (0, .27, .25), (0, .40, .20), (0, .52, .215)], tail_r=.062, tipc='#f2eadd', tufts=5000, tl=.024, ruff=.026, res=60, k=.012, eyesize=.035)


@asset('creatures', 'grey-wolf', AN+' survival-crafting', 'animal forest enemy wild')
def _():
    dog(.70, .82, .33, .125, .118, .032, '#85827c', '#cfc7b8', '#a89f90', .30, (.27, .97), (.135, .098), muzz=(.175, .105), ears=(.34, .24), iris='#d8a634', ear_in='#b9ac98', grey='#35322f', eyesize=.028,
        tail=[(0, .10, .70), (0, .19, .62), (0, .25, .44), (0, .27, .28), (0, .29, .16)], tail_r=.07, tipc='#2f2c2a', tufts=5000, tl=.056, ruff=.055, res=54)


@asset('creatures', 'red-deer-stag', AN+' survival-crafting', 'animal forest wild antlers')
def _():
    c, b = '#87552f', '#c2a27e'
    L, H = .78, 1.26
    B, feet = torso(L, H, 1.25, .47, .155, .165, c, .034, belly=b, Db=.38, sock='#6e4a30', hock=.385, knee=.33, thigh=1.12, ankle=.1, sway=.01)
    P0 = np.array([0, -L/2-.36, 1.70])
    N = [((0, -L/2+.05, H-.17), (0, -L/2-.29, 1.63), .15, .075, '#6a4328'), ((0, -L/2-.05, H-.28), (0, -L/2-.27, 1.52), .125, .07, '#6a4328')]
    V, p = skin(B+N, .018, 78)
    tinted(lambda V, C: mix(mottle(V, C, .1, 5), '#dcc7a4', step(V[:, 1], L/2+.10, L/2+.16)*step(V[:, 2], .9, 1.0)))
    pelt(p.local, p.F, p.tint, 4200, lambda q: .028+.085*step(-q[:, 1], L*.42, L*.62)*step(q[:, 2], .95, 1.1), .015, lambda q: np.tile([0, .5, -.75], (len(q), 1)), 'fur', .14, mask=lambda q: .2+step(q[:, 2], .55, .8)+3*step(-q[:, 1], L*.45, L*.6), seg=2)
    with at(*P0, rot=(30, 0, 0), s=.41):
        into = frame(P0, 30, .41)
        U, q = skin([((0, 0, .02), None, (.175, .24, .18), 0, c), ((0, -.1, 0), (0, -.72, -.05), .145, .078, c), ((0, -.79, -.055), None, (.082, .09, .08), 0, '#5a3f2c'), ((0, -.75, -.13), None, (.052, .07, .04), 0, b),
                      ((0, -.1, -.12), (0, -.64, -.12), .10, .05, c), *[((s*.085, -.11, -.08), None, (.08, .17, .15), 0, c) for s in sides()], *[((s*.115, -.26, .085), None, (.05, .09, .04), 0, c) for s in sides()], *[((s*.085, .07, .16), None, (.05, .05, .05), 0, c) for s in sides()],
                      *[into(x) for x in N]], .022, 62, cuts=[*[((s*.052, -.875, -.03), (s*.03, -.885, -.055), .014, .009) for s in sides()], *[((s*.09, -.70, -.105), (s*.02, -.90, -.105), .008, .008) for s in sides()]])
        tinted(lambda V, C: mix(mottle(V, C, .08, 7), '#17110e', step(.045-np.hypot(V[:, 0]*.75, (V[:, 1]+.875)*.8+(V[:, 2]+.03)*.3), 0, .012)))
        eye(U, -.27, .055, .038, 'fur#4a2f1e', '#2f1a0e', yaw=-14, pupil='bar')
        for s in sides():
            ear(.42, .19, (s*.15, .09, .10), (-6, s*62, s*10), 'fur'+c, '#cdb497', cup=.55)
    # antlers: burr, beam and six points with pearled ridges
    hm = 'bone#8a6c48'
    for s in sides():
        a = P0+np.array([s*.037, .0, .085])
        beam_ = spline([a, a+[s*.05, .06, .10], a+[s*.17, .15, .26], a+[s*.27, .14, .48], a+[s*.285, .05, .70], a+[s*.25, -.03, .84]], 6)
        n = len(beam_)
        r = np.interp(np.linspace(0, 1, n), [0, .1, .6, 1], [.024, .021, .015, .003])
        tube(beam_, r, hm, 12, 0)
        for k in range(4):
            t = np.linspace(0, .7, 22)
            i = t*(n-1)
            c0 = np.array([np.interp(i, range(n), beam_[:, j]) for j in range(3)]).T
            q = np.interp(i, range(n), r)
            aa = k*TAU/4+t*2.5
            tube(c0+np.c_[q*np.cos(aa), q*np.sin(aa), 0*aa]*.92, .0028, 'bone#6d5236', 5, 0)
        torus(.028, .007, tuple(a+[0, .002, .008]), hm, (0, s*20, 0), seg=16, seg2=6)
        for f, d in ((.06, (.05, -.19, .06)), (.2, (.05, -.16, .10)), (.45, (.07, -.17, .10)), (.72, (.09, .06, .15)), (.80, (-.02, -.13, .13)), (.90, (.05, .07, .10))):
            c0 = beam_[int(f*(n-1))]
            d = np.array(d)*[s, 1, 1]
            tube([c0, c0+d*.45-[0, 0, .015], c0+d*.8+[0, 0, .01], c0+d+[0, 0, .04]], [.0135, .011, .007, .0012], 'bone#a88d66', 9)
    ball(.055, (0, L/2+.15, 1.11), 'fur#d8c19c', s=(.8, .8, 1.35), seg=16)
    for x, y, f in feet:
        hoof(x, y, .038, .06, 'gloss#1e1814', True)


@asset('creatures', 'brown-bear', AN+' survival-crafting', 'animal forest enemy wild grizzly')
def _():
    c, d = '#5c3d25', '#34221a'
    L, H = .92, 1.12
    B, feet = torso(L, H, 1.04, .64, .29, .315, c, .088, sock=d, hoofed=False, hock=.24, knee=.30, thigh=1.02, ankle=.14, paw=1.0, Db=.62, shoulder=1.05, rump=1.02)
    B.append(((0, -L/2+.10, H-.02), None, (.19, .27, .17), 0, '#6e4c2f'))
    P0 = np.array([0, -L/2-.50, .99])
    N = [((0, -L/2+.06, H-.28), (0, -L/2-.36, .96), .30, .20, c), ((0, -L/2-.06, H-.44), (0, -L/2-.32, .84), .23, .17, c)]
    V, p = skin(B+N, .034, 46)
    tinted(lambda V, C: mix(mottle(V, C, .16, 4), '#8a6540', step(V[:, 2], .85, 1.2)*.35))
    fl = lambda q: np.tile([0, .75, -.6], (len(q), 1))*[1, 1, 1]+np.c_[0*q[:, 0], 0*q[:, 0], -.6*step(-q[:, 2], -.6, -.3)]
    pelt(p.local, p.F, p.tint, 5200, lambda q: np.interp(q[:, 2], [0, .15, .4, .8, 1.2], [.02, .035, .085, .08, .10]), .046, fl, 'fur', .13, mask=lambda q: .3+step(q[:, 2], .2, .4), seg=2, vary=.25)
    with at(*P0, rot=(16, 0, 0), s=.46):
        into = frame(P0, 16, .46)
        m2 = '#8a6846'
        U, q = skin([((0, .02, .06), None, (.36, .34, .32), 0, c), ((0, -.22, .0), (0, -.68, -.09), .185, .115, m2), ((0, -.73, -.085), None, (.115, .10, .105), 0, m2), ((0, -.18, -.14), (0, -.62, -.20), .15, .07, m2),
                      *[((s*.19, -.06, -.07), None, (.18, .24, .2), 0, c) for s in sides()], *[((s*.13, -.30, .15), None, (.085, .11, .06), 0, c) for s in sides()], *[into(x) for x in N]], .033, 58,
                     cuts=[*[((s*.13, -.46, -.165), (s*.02, -.84, -.165), .009, .009) for s in sides()], *[((s*.15, -.375, .085), None, (.03, .04, .03)) for s in sides()]])
        tinted(lambda V, C: mottle(V, C, .1, 5))
        eye(U, -.385, .088, .030, 'fur#2e1f17', '#3a200f', yaw=-42, sink=.2)
        sdf([((0, -.815, -.045), None, (.072, .045, .048)), ((0, -.81, -.095), None, (.03, .035, .035))], .016, 22, 'gloss#17110f', cuts=[((s*.036, -.862, -.05), None, (.018, .024, .015)) for s in sides()])
        for s in sides():
            ear(.21, .24, (s*.245, .06, .28), (-8, s*26, s*22), 'fur'+c, '#3f2a1c', cup=.4, t=.14, tip=.1)
        pelt(q.local, q.F, q.tint, 1500, lambda z: .035+.12*step(z[:, 1], -.42, .05), .05, lambda z: np.c_[np.sign(z[:, 0])*.3, np.ones(len(z)), -.35*np.ones(len(z))], 'fur', .11,
             mask=lambda z: step(z[:, 1], -.66, -.25)*(1-.9*step(.10-np.hypot(z[:, 1]+.385, z[:, 2]-.088), 0, .05)), seg=2, vary=.22)
    ball(.075, (0, L/2+.26, .86), 'fur'+c, s=(1, .9, 1.2), seg=16)
    paws(feet, .088, d)
    claws(feet, .088, 1.0, 'gloss#3a3029', .75)


@asset('creatures', 'lion-male', AN+' survival-crafting', 'animal savanna wild cat')
def _():
    c, b = '#c0904e', '#e0c79c'
    L, H = .92, 1.08
    B, feet = torso(L, H, 1.04, .46, .165, .165, c, .053, belly=b, Db=.38, hoofed=False, hock=.27, knee=.31, thigh=1.08, ankle=.13, paw=1.0, shoulder=1.05)
    P0 = np.array([0, -L/2-.34, 1.13])
    N = [((0, -L/2+.06, H-.17), (0, -L/2-.24, 1.09), .185, .135, c), ((0, -L/2-.04, H-.3), (0, -L/2-.2, .97), .15, .11, c)]
    t0 = np.array([0, L/2+.20, .95])
    Tq = spline([t0-[0, .1, 0], t0+[0, .04, -.05], t0+[0, .13, -.35], t0+[0, .2, -.64], t0+[0, .36, -.74]], 4)
    TP = [(p, q, .034-.012*i/len(Tq), .033-.012*i/len(Tq), c) for i, (p, q) in enumerate(zip(Tq, Tq[1:]))]
    V, p = skin(B+N+TP, .020, 68)
    tinted(lambda V, C: mottle(V, C, .08, 4))
    pelt(p.local, p.F, p.tint, 5000, .024, .012, lambda q: np.tile([0, .9, -.4], (len(q), 1)), 'fur', .18, mask=lambda q: .3+step(q[:, 2], .3, .5), vary=.12)
    e = Tq[-1]
    strands([[e-[0, .03, 0], e+[rand(-.045, .045), .03, rand(-.05, .04)], e+[rand(-.05, .05), .10, rand(-.06, .03)], e+[rand(-.02, .02), .18, rand(-.05, .01)]] for _ in range(70)], .028, 'fur', ('#3a2415', '#5e3c20'))
    with at(*P0, rot=(14, 0, 0), s=.40):
        into = frame(P0, 14, .40)
        w = '#efe0c2'
        U, q = skin([((0, .02, .04), None, (.31, .33, .31), 0, c), ((0, -.18, .03), (0, -.56, -.03), .20, .15, c), *[((s*.085, -.60, -.10), None, (.12, .13, .10), 0, w) for s in sides()], ((0, -.24, -.16), (0, -.54, -.21), .16, .10, w),
                      *[((s*.19, -.12, -.06), None, (.14, .2, .16), 0, c) for s in sides()], *[((s*.12, -.33, .15), None, (.075, .11, .05), 0, c) for s in sides()], *[into(x) for x in N]], .028, 66,
                     cuts=[*[((s*.17, -.50, -.175), (s*.03, -.735, -.155), .009, .009) for s in sides()], *[((s*.155, -.385, .085), None, (.035, .045, .03)) for s in sides()], ((0, -.76, -.15), (0, -.75, -.08), .008, .006)])

        def face(V, C):
            C = mottle(V, C, .07, 6)
            k = np.hypot(np.abs(V[:, 0])-.155, V[:, 2]-.075)
            C = mix(C, w, step(.10-np.hypot(np.abs(V[:, 0])-.13, V[:, 2]-.0), 0, .05)*step(-V[:, 1], .3, .4)*.6)
            C = mix(C, '#20140d', step(.052-k, 0, .02)*step(-V[:, 1], .28, .33))
            d_ = np.minimum(np.abs((V[:, 2]+.10) % .032-.016), 1)
            return mix(C, '#4a3020', (d_ < .006)*(np.abs(V[:, 0]) > .07)*(V[:, 2] < -.05)*(V[:, 2] > -.15)*step(-V[:, 1], .55, .6)*.7)
        tinted(face)
        eye(U, -.385, .078, .040, 'fur#2a1a10', '#c8902c', yaw=-46, sink=.15)
        sdf([((0, -.735, .005), None, (.075, .04, .035)), ((0, -.735, -.035), None, (.03, .035, .035))], .016, 24, 'gloss#5a3128', cuts=[((s*.05, -.77, -.012), None, (.018, .024, .011)) for s in sides()])
        for s in sides():
            ear(.21, .23, (s*.225, .02, .28), (-6, s*30, s*20), 'fur'+c, '#e6d3ae', cup=.4, t=.12, tip=.1)
            for i in range(9):
                a = -.06-.03*(i % 3)
                tube([(s*.13, -.66+.03*(i//3), a), (s*.27, -.68+.05*(i//3), a-.01), (s*.42, -.60+.07*(i//3), a-.05)], [.003, .0005], 'white', 4, 3)
        ball(1, (0, .24, .0), 'fur#4a2c18', s=(.40, .34, .43), seg=22, rows=14)
        # mane in rings, darker outward and down the chest
        li, co, wi = [], [], []
        for ring_, (r0, y0, l, n) in enumerate(((.30, -.10, .22, 90), (.33, .02, .32, 100), (.36, .16, .42, 110), (.38, .32, .48, 110), (.40, .5, .48, 90))):
            for i in range(n):
                a = i*TAU/n+rand(-.04, .04)
                x, z = math.sin(a), math.cos(a)
                k = l*rand(.8, 1.2)*(1.15 if z < -.2 else .85)
                o = np.array([x*r0*.95, y0+rand(-.05, .05), .03+z*r0*(1 if z > 0 else 1.05)])
                d = np.array([x*.72, .72, z*.72-.2])
                li.append([o, o+d*k*.35, o+d*k*.7+[0, 0, -.06*k], o+d*k*[.8, 1.15, .85]+[0, 0, -.42*k]])
                g = ring_/4
                r_ = rand(-.06, .06)
                a_, b_ = lin('#a8713a')*(1+r_*2), lin('#2c1a10')
                co.append((a_+(b_-a_)*min(1, g*.45+(.25 if z < -.3 else 0)), a_+(b_-a_)*min(1, g*.75+(.25 if z < -.3 else 0))))
                wi.append(rand(.05, .085))
        strands(li, wi, 'fur', co)
        # goatee
        strands([[(rand(-.06, .06), -.5+rand(-.06, .06), -.27), (rand(-.06, .06), -.52, -.36), (rand(-.05, .05), -.5, -.46)] for _ in range(26)], .04, 'fur', ('#d9bd8c', '#8f6a3e'))
    paws(feet, .053, c)
    claws(feet, .053, 1.0, 'gloss#3a3029', .35)


@asset('creatures', 'african-elephant', AN+' tycoon', 'animal savanna wild giant')
def _():
    g, d = '#847d75', '#5f5852'
    L, H = 1.75, 3.0
    P = [((0, .05, 2.02), None, (.80, 1.22, .84), 0, g), ((0, .28, 1.72), None, (.76, .98, .74), 0, g), ((0, -.72, 2.18), None, (.62, .55, .72), 0, g), ((0, .95, 2.12), None, (.62, .5, .66), 0, g),
         ((0, -.6, 2.72), (0, .8, 2.68), .20, .26, g), ((0, .1, 2.82), None, (.25, .7, .16), 0, g)]
    feet = []
    for s in sides():
        for y, f in ((-.82, 1), (.86, 0)):
            x = s*(.42 if f else .40)
            e = .1*s*(1 if f else -1)
            P += [((x, y, 1.75), (x*1.02, y+(.02 if f else -.10), 1.05), .37 if f else .43, .25, g), ((x*1.02, y+(.02 if f else -.10), 1.05), (x, y+e*.5, .38), .245, .205, g), ((x, y+e*.5, .42), (x, y+e*.6, .16), .205, .235, g)]
            P.append(((x, y+e*.6-.05, .12), None, (.265, .285, .15), 0, d))
            feet.append((x, y+e*.6-.05, f))
    P += [((0, 1.42, 2.35), (0, 1.55, 1.7), .075, .05, g), ((0, 1.55, 1.7), (0, 1.53, 1.05), .05, .03, g)]
    P0 = np.array([0, -1.62, 2.62])
    # head, trunk and body share one skin so there is no seam
    T = spline([(0, -2.02, 2.36), (0, -2.26, 2.02), (0, -2.36, 1.55), (0, -2.36, 1.05), (0, -2.40, .62), (0, -2.58, .38), (0, -2.75, .46)], 4)
    r = np.interp(np.linspace(0, 1, len(T)), [0, .2, .5, .8, 1], [.275, .215, .16, .115, .085])
    HD = [((0, -.9, 2.35), (0, -1.45, 2.55), .48, .42, g), ((0, -1.58, 2.72), None, (.40, .40, .42), 0, g), *[((s*.16, -1.62, 2.98), None, (.22, .27, .2), 0, g) for s in sides()], ((0, -1.7, 2.45), (0, -2.0, 2.36), .36, .275, g),
          *[((s*.24, -1.62, 2.42), None, (.17, .3, .3), 0, g) for s in sides()], ((0, -1.62, 2.14), (0, -1.98, 1.98), .16, .075, g), *[((s*.27, -1.85, 2.70), None, (.09, .15, .07), 0, g) for s in sides()],
          *[((s*.21, -1.92, 2.28), (s*.255, -2.12, 2.05), .105, .09, g) for s in sides()]]
    HD += [(a, b, ra, rb, g) for a, b, ra, rb in zip(T, T[1:], r, r[1:])]
    V, p = skin(P+HD, .055, 92, 'leather', cuts=[((s*.032, -2.86, .50), (s*.03, -2.74, .44), .026, .02) for s in sides()])

    def hide(V, C):
        C = mottle(V, C, .13, 2)
        # dust on the back, mud on the legs
        C = mix(C, '#a8876a', step(V[:, 2]+.12*waves(V, 5, 9), 2.4, 3.0)*.45)
        return mix(C, '#5a4636', step(-V[:, 2]+.1*waves(V, 6, 4), -.55, -.1)*.5)
    tinted(hide)
    # wrinkles: rings pressed round the trunk and folds at knees and elbows
    Q = p.local
    ti = np.argmin(((Q[:, None]-T[None])**2).sum(-1), 1)
    near = np.linalg.norm(Q-T[ti], axis=1) < r[ti]*1.35
    w = near*np.where(ti > 2, 1, 0)*.008*np.sin((ti+((Q-T[ti])*np.gradient(T, axis=0)[ti]).sum(1)/np.maximum((np.gradient(T, axis=0)[ti]**2).sum(1), 1e-9))*TAU*1.0)
    fold = .009*np.sin(Q[:, 2]*46+3*waves(Q, 3, 5))*np.maximum(np.exp(-((Q[:, 2]-1.0)/.16)**2), np.exp(-((Q[:, 2]-.42)/.12)**2))*(Q[:, 1] > -1.4)
    crease = .010*np.abs(waves(Q, 7, 12))*step(Q[:, 2], 1.0, 1.4)*(Q[:, 1] > -1.3)
    a, b, c_ = Q[p.F].transpose(1, 0, 2)
    fn = np.cross(b-a, c_-a)
    Nn = np.zeros_like(Q)
    for i in range(3):
        np.add.at(Nn, p.F[:, i], fn)
    Nn /= np.maximum(np.linalg.norm(Nn, axis=1), 1e-12)[:, None]
    p.local = Q+Nn*(w+fold-crease)[:, None]
    p.V = p.local.copy()
    p.tint = np.clip(p.tint*(1+18*(w+fold)-6*crease)[:, None], 0, 1)
    eye(V, -1.88, 2.62, .036, 'leather'+g, '#6a4420', yaw=-10, sink=.25)
    for s in sides():  # great ears: rippled sheets with veins and a ragged hem
        def f(u, v, s=s):
            a = math.radians(84-204*v)
            e = 1+.05*math.sin(v*21)+.03*math.sin(v*43)
            R = (.98 if v < .45 else .98+.30*math.sin((v-.45)/.55*math.pi)**1.2)*e
            R *= .62+.38*min(1, v/.16)**.5 if v < .16 else 1
            h = u*R
            return s*(.36+.10*u+h*.84*max(0, math.cos(a))**.8*.92+.02), -1.38+.20*h+.055*math.sin(v*9+u*2)*u+.12*u*u*(v > .4), 2.55+h*math.sin(a)*.98
        q = sheet(f, 12, 26, 'leather'+g, .035, soft=70)
        q.mat = 'leather#ffffff'
        u = np.tile(np.linspace(0, 1, 13), 27)
        col = mix(np.repeat(lin(g)[None], len(u), 0), '#a48377', step(u, .5, 1.)*.45)
        q.tint = np.clip(np.vstack([col, col])*(1+.1*waves(q.V, 5, 3))[:, None], 0, 1)
        for v in (.12, .28, .45, .6, .76):
            tube([np.array(f(u, v+.05*u))+[0, -.02, 0] for u in np.linspace(.05, .82, 8)], [.013, .005], 'leather#7a736b', 6, 2)
        tube([(s*.25, -2.08, 2.10), (s*.30, -2.32, 1.80), (s*.32, -2.66, 1.60), (s*.28, -3.0, 1.66), (s*.24, -3.18, 1.80)], [.078, .072, .058, .036, .006], 'bone#e6dcc2', 16, 6)
        torus(.084, .016, (s*.25, -2.09, 2.09), 'leather'+d, (-42, 0, 0), seg=18, seg2=7)
    for x, y, f in feet:  # toenails
        for i in range(4 if f else 3):
            t = math.radians(-90+(i-(1.5 if f else 1))*27)
            with at(x+.25*math.cos(t), y+.27*math.sin(t), .02, (-8, 0, math.degrees(t)+90)):
                rbox(.105, .05, .12, m='gloss#a89a86', r=.024, seg=3)
    e = np.array([0, 1.53, 1.05])
    strands([[e, e+[rand(-.03, .03), rand(-.03, .03), -.15], e+[rand(-.05, .05), rand(-.04, .04), -.36]] for _ in range(40)], .018, 'fur', ('#1d1917', '#3a332e'))
    strands([[(rand(-.05, .05), y, 3.0-.10*abs(y)), (rand(-.06, .06), y+.03, 3.05-.10*abs(y)), (rand(-.07, .07), y+.07, 3.09-.10*abs(y))] for y in np.linspace(-1.7, -1.4, 40)], .008, 'fur', ('#3a332e', '#5a5048'))
