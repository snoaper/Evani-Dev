"""What you see through the windows: dashboard, dials, screen, vents, console, door trims and pedals."""
import math

from surf import Mesh, add, bend, lathe, pad, tube


def outward(rows, mat):
    """A sheet whose faces point away from the middle of its points."""
    m = Mesh()
    m.grid(rows, mat)
    n = len(m.v)
    c = tuple(sum(p[k] for p in m.v) / n for k in range(3))
    if sum(sum((p[k] - c[k]) * q[k] for k in range(3)) for p, q in zip(m.v, m.n)) < 0:
        m = Mesh()
        m.grid(rows, mat, flip=True)
    return m


def disc(r, mat, at, lean=0., rim=None, seg=28):
    """Round face looking back at the driver (-x), tipped up by `lean`."""
    m = Mesh()
    m.join(lathe([(0, 0), (r, 0)], mat, seg, 'x'))
    if rim:
        m.join(lathe([(r, 0), (r + .001, -.005), (r + .004, -.006), (r + .006, .0)], rim, seg, 'x'))
    if sum(n[0] for n in m.n[:seg + 1]) > 0:
        m.t, m.n = [(a, c, b, k) for a, b, c, k in m.t], [tuple(-q for q in n) for n in m.n]
    c, s = math.cos(lean), math.sin(lean)
    m.v = [(x * c + z * s + at[0], y + at[1], -x * s + z * c + at[2]) for x, y, z in m.v]
    m.n = [(x * c + z * s, y, -x * s + z * c) for x, y, z in m.n]
    return m


def dial(at, r, lean, turn=.6):
    """Instrument with a chrome ring, marks and a needle."""
    m = disc(r, 'dialface', at, lean, 'alloy')
    c, s = math.cos(lean), math.sin(lean)

    def on(y, z, out=.0015):
        return (at[0] - out * c + z * s, at[1] + y, at[2] + out * s + z * c)
    for i in range(11):
        q = math.radians(225 - 27 * i)
        u, v = math.cos(q), math.sin(q)
        k = .70 if i % 2 == 0 else .80
        m.join(tube([on(-u * r * k, v * r * k), on(-u * r * .92, v * r * .92)], .0009, 'white', 4))
    q = math.radians(225 - 270 * turn)
    m.join(tube([on(0, 0, .003), on(-math.cos(q) * r * .78, math.sin(q) * r * .78, .003)], .0011, 'orangetrim', 5))
    m.join(disc(r * .16, 'black', on(0, 0, .0045), lean, seg=12))
    return m


def vent(at, w=.13, h=.050):
    m = pad((.016, w, h), .007, 'black', n=3, at=at)
    m.join(pad((.010, w + .010, h + .010), .005, 'alloy', n=3, at=add(at, (.004, 0, 0))))
    for i in range(4):
        m.join(pad((.012, w - .016, .003), .001, 'trim', n=2, at=add(at, (-.005, 0, h * (-.30 + .20 * i)))))
    return m.join(pad((.012, .010, .016), .003, 'alloy', n=2, at=add(at, (-.009, 0, 0))))


def dashboard(half, drive, modern=True, stack=True):
    """Full-width dashboard centred on its top pad, facing the seats (-x)."""
    m, W = Mesh(), half - .13
    section = [(.26, -.02), (.25, .05), (.20, .085), (.08, .100), (-.08, .102), (-.17, .096), (-.212, .080), (-.224, .064), (-.216, .050), (-.200, .042),
               (-.197, .010), (-.196, -.022), (-.212, -.030), (-.216, -.042), (-.206, -.054), (-.185, -.120), (-.150, -.185), (-.080, -.220), (.10, -.225)]
    rows = []
    for i in range(27):
        y = W * (i / 13 - 1)
        k = abs(y) / W
        near = math.exp(-((y - drive) / .19) ** 4) * .012
        rows.append([(x + (.030 * k ** 3 if x > -.1 else -.025 * k ** 4), y * (1 - .10 * max(x, 0) / .26), z + (near if z > .06 else 0) - .010 * k ** 4 * (z > .06)) for x, z in section])
    skins = [r[:11] for r in rows], [r[10:13] for r in rows], [r[12:15] for r in rows], [r[14:] for r in rows]
    whole = outward(rows, 'plastic')
    for part, mat in zip(skins, ('plastic', 'dashtrim', 'alloy', 'plastic')):
        p = Mesh()
        p.grid(part, mat, flip=whole.t[0][:3] != (0, 1, len(section) + 1))
        m.join(p)
    for y in (W - .105, .105, -.105, .105 - W):
        m.join(vent((-.206, y, .010)))
    # Hood and instruments in front of the driver
    hood = []
    for i in range(9):
        t = i / 8
        r = .155 + .010 * math.sin(math.pi * t)
        hood.append([(-.03 - .245 * t, drive + r * math.cos(q) * (.90 + .10 * t), .085 + (.036 + .068 * t ** .7) * math.sin(q) ** .8) for q in (math.pi * j / 18 for j in range(19))])
    m.join(outward(hood, 'plastic'))
    under = Mesh()
    inner = [[(x, drive + (y - drive) * .955, z - .005) for x, y, z in r] for r in hood[3:]]
    under.grid(inner, 'black')
    if sum(n[2] for n in under.n) > 0:
        under = Mesh()
        under.grid(inner, 'black', flip=True)
    m.join(under).join(outward([hood[-1], inner[-1]], 'plastic'))
    m.join(pad((.012, .232, .066), .005, 'gloss', n=3, at=(-.196, drive, .114)))
    m.join(dial((-.2035, drive + .066, .115), .0295, -.10, .30)).join(dial((-.2035, drive - .066, .115), .0295, -.10, .12))
    m.join(pad((.003, .050, .046), .001, 'screenblue', n=2, at=(-.2035, drive, .115)))
    if modern:                                   # touch screen standing on the dashboard
        s = pad((.016, .262, .150), .007, 'gloss', n=4)
        s.join(pad((.002, .240, .128), .001, 'screenblue', n=2, at=(-.0085, 0, 0)))
        for j, (y, z, a, b) in enumerate(((.075, .018, .070, .070), (-.045, .034, .130, .034), (-.045, -.006, .130, .034), (0, -.046, .220, .016))):
            s.join(pad((.0015, a, b), .0005, 'screenlight' if j in (0, 3) else 'screenmid', n=2, at=(-.0100, y, z)))
        c, q = math.cos(.14), math.sin(.14)
        s.v, s.n = ([(x * c + z * q, y, -x * q + z * c) for x, y, z in k] for k in (s.v, s.n))
        m.join(s, at=(-.215, -.0, .150))
    if stack:                                    # heating controls and switches
        m.join(pad((.014, .225, .052), .006, 'gloss', n=3, at=(-.210, 0, -.082)))
        for y in (-.082, 0, .082):
            m.join(lathe([(.0205, .0), (.0195, -.016), (.0165, -.019), (0, -.019)][::-1], 'alloy', 24, 'x'), at=(-.216, y, -.082))
            m.join(pad((.003, .002, .012), .0008, 'white', n=2, at=(-.236, y, -.074)))
        for i in range(6):
            m.join(pad((.010, .030, .012), .003, 'trim', n=2, at=(-.213, -.0875 + .035 * i, -.045)))
    # Glovebox shut line, column and stalks
    g = -1 if drive > 0 else 1
    a, b = g * (W - .06), g * .17
    line = bend([(-.2075, a, -.062), (-.2075, b, -.062), (-.170, b, -.158), (-.170, a, -.158), (-.2075, a, -.062)], radius=.02)
    m.join(tube(line, .0022, 'gap', 5)).join(pad((.012, .075, .014), .004, 'alloy', n=3, at=(-.206, (a + b) / 2, -.076)))
    m.join(tube([(-.12, drive, .035), (-.20, drive, .035), (-.33, drive, .030), (-.35, drive, .028)], [.050, .048, .036, .028], 'plastic', 18))
    for s in (-1, 1):
        m.join(tube(bend([(-.30, drive + s * .03, .038), (-.305, drive + s * .09, .048), (-.300, drive + s * .145, .056)], radius=.03), [.0065] * 4 + [.0085] * 30, 'black', 8))
    return m


def console(length=1.1, high=.22):
    """Tunnel between the seats with gear lever, cup holders, hand brake and armrest; its top is at z = 0."""
    m = pad((length, .215, high), .035, 'plastic', n=6, at=(-length / 2, 0, -high / 2))
    m.join(pad((.46, .165, .010), .004, 'dashtrim', n=4, at=(-.30, 0, .002)))
    m.join(lathe([(.046, .004), (.047, .010), (.042, .012)], 'alloy', 28, 'z'), at=(-.17, 0, 0))
    m.join(lathe([(.042, .010), (.036, .030), (.026, .050), (.014, .066), (.009, .080)], 'leather', 24, 'z', lambda q, r, h: .0016 * math.sin(h * 420)), at=(-.17, 0, 0))
    m.join(lathe([(.0085, .07), (.0085, .115), (.017, .122), (.0225, .140), (.021, .158), (.012, .168), (0, .170)], 'gloss', 24, 'z'), at=(-.17, 0, 0))
    for x in (-.34, -.45):
        m.join(lathe([(.034, .009), (.040, .010), (.041, .006)][::-1], 'alloy', 28, 'z'), at=(x, 0, 0)), m.join(lathe([(0, .0078), (.035, .0078)][::-1], 'liner', 28, 'z'), at=(x, 0, 0))
    m.join(pad((.34, .195, .085), .030, 'leather', n=6, puff=.006, at=(-.74, 0, .045)))
    m.join(tube([(-.60, .078, .010), (-.44, .078, .040), (-.36, .078, .052), (-.33, .078, .056)], [.012, .012, .014, .012], 'leather', 14))
    return m


def door_trim(length=.62):
    """Armrest, pull handle, window switches, speaker and pocket, facing the seats (-y)."""
    m = pad((length, .075, .050), .020, 'leather', n=6, at=(0, -.020, 0))
    m.join(tube(bend([(length * .30, -.020, .030), (length * .26, -.050, .085), (length * .02, -.050, .085), (-length * .02, -.020, .030)], radius=.03), .010, 'alloy', 10))
    for i in range(3):
        m.join(pad((.026, .022, .008), .003, 'gloss', n=2, at=(length * .36 - .034 * i, -.030, .027)))
    m.join(pad((length * .82, .045, .085), .018, 'plastic', n=4, at=(0, -.010, -.205)))
    for r in (.066, .044, .022):
        m.join(tube([(length * .26 + r * math.cos(q), -.012, -.105 + r * math.sin(q)) for q in (2 * math.pi * i / 18 for i in range(18))], .0030, 'black', 4, closed=True))
    return m


def pedals(y):
    m = Mesh()
    for dy, w, h in ((-.105, .050, .115), (.015, .075, .055)):
        m.join(pad((.012, w, h), .004, 'rubber', n=3, at=(0, y + dy, .10))).join(tube([(.010, y + dy, .11), (.05, y + dy, .22), (.06, y + dy, .34)], .008, 'black', 8))
    return m
