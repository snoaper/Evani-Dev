"""Batch 4: people, robots, aircraft, boats and hand tools."""
from families import *  # noqa: F401,F403

NPC = RPG+' turn-based-jrpg life-sim'

# ---- people
@asset('characters', 'villager-farmer', NPC+' farming-sim', 'npc human person man')
def _():
    c, r, l = person(top='#c8a35a', low='#4f6078', shoe='#5a3a24', hair='#7a5230', arms=(((-.2, -.02, .64), (-.2, -.13, .6)), ((.17, .01, .62), (.175, -.05, .47))))
    lathe([(.1, 0), (.24, -.015), (.25, -.005), (.12, .02), (.1, .1), (.06, .13), (0, .135)], (0, 0, c[2]+.07), 'straw', 28)
    for s in sides():
        beam((s*.07, -.15, 1.02), (s*.08, -.145, 1.38), .035, .012, 'cloth#3f4f66', (0, 1, 0))
    rod((r[0], r[1], .02), (r[0], r[1], 1.55), .015, 'walnut')
    for i in (-1, 0, 1):
        tube([(r[0], r[1], 1.5), (r[0]+i*.07, r[1], 1.56), (r[0]+i*.07, r[1]-.02, 1.8)], [.008, .008, .003], 'iron', 6, 3)


@asset('characters', 'blacksmith-burly', NPC, 'npc human person smith')
def _():
    c, r, l = person(1.82, '#b87850', '#6a4a3a', '#3a3530', hair=None, w=1.25, belly=.18, beard=('#3a2418', 1.6), sleeve='#b87850', m='skin', arms=(((-.23, -.05, .66), (-.2, -.2, .7)), ((.22, .02, .64), (.24, -.08, .5))))
    sheet(lambda u, v: ((u-.5)*(.36+.1*(1-v)), -.225-.03*math.cos((u-.5)*3)+.1*abs(u-.5)+(.03 if v > .6 else 0), .5+.88*v), 10, 8, 'leather#5a3a26', .012)
    rod((r[0], r[1]+.16, r[2]+.01), (r[0], r[1]-.24, r[2]+.05), .014, 'walnut')
    box(.09, .07, .16, (r[0], r[1]-.25, r[2]-.03), 'iron')


@asset('characters', 'merchant-robed', NPC+' space-trading-sim', 'npc human person trader')
def _():
    c, r, l = person(1.68, '#c08a60', '#7a3a6a', robe='#8a4a7a', w=1.2, belly=.22, beard=('#4a4038', 1.0), hair='#4a4038', belt='gold', arms=(((-.21, -.05, .62), (-.16, -.2, .63)), ((.21, -.05, .62), (.16, -.2, .63))))
    blob(.13, (0, .0, c[2]+.15), 'cloth#e0b040', (1.15, 1.1, .75), n=.06, freq=3)
    ball(.025, (0, -.14, c[2]+.16), 'gem#c0243a')
    cup(.055, .07, .01, tuple(r+[0, -.02, .03]), 'cloth#8a6a3a', r2=.04)
    for i in range(7):
        cyl(.014, .004, (r[0]+rand(-.025, .025), r[1]-.02+rand(-.025, .025), r[2]+.09+i*.003), 'gold', seg=12)
    for s in sides():
        beam((s*.045, -.2, 1.3), (s*.08, -.26, .3), .06, .012, 'cloth#e0b040', (0, 1, 0))


@asset('characters', 'mage-apprentice', NPC+' deckbuilder-roguelike', 'npc human person wizard')
def _():
    c, r, l = person(1.66, '#e8bd9a', '#2f4f8a', robe='#37599a', hair='#a8502a', hs='long', w=.92, belt='gold', arms=(((-.19, -.03, .64), (-.2, -.16, .62)), ((.19, -.06, .66), (.15, -.22, .74))))
    rod((r[0], r[1], .01), (r[0], r[1], 1.7), .014, 'walnut')
    crystal(.045, .16, (r[0], r[1], 1.72), 'gem#48c0f0')
    for a in (0, 120, 240):
        with at(r[0], r[1], 0, (0, 0, a)):
            tube([(.012, 0, 1.6), (.06, 0, 1.68), (.045, 0, 1.78)], [.011, .01, .004], 'walnut', 7)
    ball(.05, tuple(l+[0, -.02, .12]), 'glow#ffb040*1.2', seg=14, rows=10)
    flame(.12, .035, tuple(l+[0, -.02, .12]), 4)


@asset('characters', 'ranger-huntress', NPC+' stealth-action', 'npc human person archer woman')
def _():
    c, r, l = person(1.72, '#a06a48', '#3f5a3a', '#5a4632', '#33251a', '#1f1612', .92, hs='pony', arms=(((-.17, .01, .62), (-.175, -.05, .47)), ((.21, -.05, .68), (.24, -.2, .7))), stance=.16)
    q = [(l[0], l[1]-.02+.16*math.cos(t*1.35)*1-.13, l[2]+.62*math.sin(t*1.35)/.976) for t in np.linspace(-1, 1, 13)]
    q = [(l[0], l[1]-.02+.24*(abs(t)**2), l[2]+.62*t) for t in np.linspace(-1, 1, 13)]
    tube(q, [.006, .014, .017, .014, .006], 'walnut', 8, 0)
    rod(q[0], q[-1], .0025, 'rope', seg=4)
    with at(.07, .17, 1.0, (0, 24, 0)):
        lathe([(0, 0), (.045, 0), (.06, .46), (.054, .46), (0, .04)], m='leather', seg=16)
        for i in range(6):
            x, y = .025*math.cos(i*2.4), .025*math.sin(i*2.4)
            rod((x, y, .3), (x, y, .64), .0035, 'birch', seg=5)
            box(.024, .002, .07, (x, y, .57), 'paper#c8302a', b=0)
    sheet(lambda u, v: ((u-.5)*(.42+.2*(1-v)), .13+.09*(1-v)-.12*abs(2*u-1)**3+.012*math.cos(u*20), .45+.98*v), 24, 8, 'cloth#33482f', .008)


@asset('characters', 'monk-staff', NPC+' 2d-fighting 3d-fighting', 'npc human person martial arts')
def _():
    c, r, l = person(1.72, '#d8a070', '#d8782a', '#d8782a', '#6a4a2a', None, w=1.0, belt='cloth#7a2f1a', arms=(((-.21, -.04, .67), (-.13, -.2, .68)), ((.22, -.04, .63), (.17, -.18, .56))), stance=.3)
    a, b = np.array(r), np.array(l)
    d = (b-a)/np.linalg.norm(b-a)
    rod(tuple(a-d*.7), tuple(b+d*.7), .016, 'mahogany')
    for i in range(12):
        t = i*TAU/12
        ball(.02, (.1*math.cos(t), -.03+.12*math.sin(t), 1.42-.05*(math.sin(t) < 0)-.03*max(0, -math.sin(t))), 'walnut', seg=10, rows=7)


@asset('characters', 'chef-cheerful', 'cooking-and-time-management tycoon life-sim', 'npc human person cook')
def _():
    c, r, l = person(1.7, '#e0ac84', '#f2f0ea', '#3a3c44', '#1f1f22', '#5a3a22', 1.12, belly=.2, belt=None, beard=None, arms=(((-.2, -.05, .66), (-.19, -.18, .74)), ((.2, -.03, .62), (.13, -.17, .59))))
    lathe([(.1, 0), (.105, .09), (.16, .16), (.165, .22), (.1, .27), (0, .28)], (0, .01, c[2]+.06), 'cloth#f6f4ee', 30, sm=2, flute=(10, .008))
    for s in sides():
        tube([tuple(c+[0, -.11, -.03]), tuple(c+[s*.04, -.108, -.04]), tuple(c+[s*.075, -.095, -.015])], [.013, .012, .002], 'fur#5a3a22', 7)
        for i in range(3):
            ball(.011, (s*.05, -.205+.012*i, 1.18+i*.075), 'black', seg=8, rows=6)
    tube([(-.09, -.05, 1.44), (0, -.12, 1.42), (.09, -.05, 1.44)], .022, 'cloth#c8302a', 8)
    rod(tuple(r+[0, 0, -.03]), tuple(r+[0, -.05, .24]), .009, 'pine')
    ball(.035, tuple(r+[0, -.055, .26]), 'pine', s=(1, .45, 1.3))
    sheet(lambda u, v: ((u-.5)*.36, -.24+.09*abs(2*u-1)**2, .5+.5*v), 10, 5, 'cloth#f6f4ee', .008)


@asset('characters', 'police-officer', 'open-world-crime-sandbox stealth-action life-sim', 'npc human person cop')
def _():
    c, r, l = person(1.8, '#8a5a3c', '#2f4468', '#232c40', '#17171a', '#1a1412', 1.05, belt='black')
    lathe([(.112, 0), (.115, .035), (.15, .075), (.14, .095), (0, .11)], (0, 0, c[2]+.06), 'cloth#232c40', 28)
    extr(np.vstack([arc(.115, 200, 340, 14), arc(.165, 320, 220, 10, 0, .0)]), .008, (0, -.012, c[2]+.065), 'gloss#17171a', 'xy', rot=(10, 0, 0))
    extr(star(5, .026, .012), .008, (0, -.137, c[2]+.128), 'gold')
    extr(star(6, .032, .018), .01, (.07, -.148, 1.32), 'gold')
    box(.03, .012, .13, (0, -.152, 1.27), 'black')
    for s in sides():
        box(.05, .06, .08, (s*.17, 0, .93), 'leather#1c1a18')
    box(.045, .02, .06, (-.08, -.147, 1.27), 'black')


@asset('characters', 'astronaut-suit', 'space-exploration survival-crafting colony-sim', 'npc human person space')
def _():
    w = '#e6e8ea'
    P = [((0, 0, .98), (0, 0, 1.32), .19, .21, w)]
    for s in sides():
        P += [((s*.11, 0, .92), (s*.15, -.02, .5), .12, .1, w), ((s*.15, -.02, .5), (s*.17, .01, .14), .1, .085, w), ((s*.22, 0, 1.38), (s*.36, -.03, 1.12), .1, .08, w), ((s*.36, -.03, 1.12), (s*.34, -.16, .92), .08, .068, w)]
        ball(.07, (s*.335, -.2, .86), 'rubber#6a6f78', s=(.85, 1, 1.1))
        torus(.07, .014, (s*.338, -.172, .905), 'paint#e2622a', rot=(-34, 0, 0), seg=20, seg2=7)
        sdf([((s*.17, .03, .08), (s*.185, -.12, .06), .09, .075, '#6a6f78')], .01, 22, 'plastic')
        torus(.105, .014, (s*.157, -.005, .4), 'paint#e2622a', seg=22, seg2=7)
    sdf(P, .04, 58, 'cloth')
    torus(.15, .025, (0, 0, 1.5), 'steel', seg=30, seg2=8)
    ball(.2, (0, 0, 1.68), 'paint#eceeef', seg=28, rows=18)
    ball(.185, (0, -.035, 1.68), 'gloss#c88a2a', s=(.92, 1, .8), seg=26, rows=16)
    box(.44, .2, .56, (0, .26, .98), 'paint#d5d9dc', b=.05)
    box(.26, .08, .18, (0, -.2, 1.16), 'plastic#4a5058', b=.02)
    for i, q in enumerate(('#ff4030', '#4cff7a', '#3fc8ff')):
        cyl(.016, .02, (-.07+i*.07, -.243, 1.27), 'glow'+q, axis='y', seg=12)
    for s in sides():
        tube([(s*.1, -.21, 1.2), (s*.22, -.18, 1.25), (s*.24, .1, 1.3), (s*.18, .22, 1.2)], .017, 'rubber#8a8f96', 7)
    box(.12, .012, .07, (s*.0+.11, -.21, 1.38), 'paint#2f5fb0')


@asset('characters', 'ninja-shadow', 'stealth-action 2d-fighting beat-em-up endless-runner', 'npc human person assassin')
def _():
    c, r, l = person(1.7, '#d9a880', '#23252e', '#23252e', '#17181d', None, .95, belt='cloth#a8282a', arms=(((-.22, .02, .66), (-.24, -.12, .62)), ((.2, -.06, .67), (.1, -.19, .72))), stance=.32, nose=False)
    ball(.122, tuple(c+[0, .01, .022]), 'cloth#23252e', s=(.96, 1, 1.08), seg=26, rows=16, lo=20)
    ball(.12, tuple(c+[0, .008, -.004]), 'cloth#23252e', s=(.98, 1.02, 1.05), seg=26, rows=16, hi=4)
    torus(.119, .013, tuple(c+[0, .008, .066]), 'cloth#a8282a', seg=26, seg2=7)
    for s in sides():
        tube([tuple(c+[s*.02, .12, .065]), tuple(c+[s*.07, .24, .02]), tuple(c+[s*.05, .33, -.09])], [.016, .02, .004], 'cloth#a8282a', 7, flat=.3)
    with at(*r, rot=(-20, 0, 0)):
        grip(.015, .22, (0, 0, -.08), 'leather#1a1a1e')
        cyl(.04, .008, (0, 0, .14), 'blackiron')
        loft([[(-.002, -.016, z), (.002, -.016, z), (.0035, .012, z), (-.0035, .012, z)] for z in (.148, .74)]+[[(-.0005, .008, .8), (.0005, .008, .8), (.001, .012, .8), (-.001, .012, .8)]], 'steel')
    with at(.0, .16, 1.0, (0, 38, 0)):
        tube([(0, 0, -.12), (0, 0, .55)], .017, 'gloss#17171a', 10, 0)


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
