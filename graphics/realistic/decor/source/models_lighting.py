"""Lamps, pendants, lanterns and candles."""
from kit import *

def bulb(z,loc=(0,0),up=True,m=None,s=1.0,name='bulb',rim=True):
    s_=1 if up else -1; p=[(.012,0),(.0135,.016),(.022,.040),(.030,.066),(.0265,.090),(.014,.102),(0,.105)]
    k=mark(); lathe(name,smoothprof([(r*s,h*s) for r,h in p]),m or bulb_lit(),40,(loc[0],loc[1],z),(0 if up else pi,0,0)); return since(k)
def flex(name,pts,r=.003,c='#4a4238'): return tube(name,curve(pts,14),r,cord(c),10)
def drum(rb,rt,zb,zt,m,lining='#d9cdb8',trim=None,seg=128,rib=True):
    lathe('shade',[(rb,zb),(rt,zt)],m,seg); lathe('shade-lining',[(rt-.0016,zt),(rb-.0016,zb)],plain('shade-lining',lining,.9),seg)
    for r,z in((rb,zb),(rt,zt)): tube(f'hem{z}',ring(r,seg,z),.0032,trim or m,10,True)
    if rib: tube('seam',[(rb+.0004,0,zb),(rt+.0004,0,zt)],.0022,m,8,section=[(-.3,-3),(.3,-3),(.3,3),(-.3,3)])
def spider(rt,zt,b,drop=.035):
    for k in range(3): t=k*tau/3+.3; tube(f'spider{k}',curve([(.011*math.cos(t),.011*math.sin(t),zt-drop),(rt*.55*math.cos(t),rt*.55*math.sin(t),zt-drop),(rt*.9*math.cos(t),rt*.9*math.sin(t),zt-drop*.6),(rt*math.cos(t),rt*math.sin(t),zt-.003)],6),.0016,b,8)
    lathe('spider-hub',[(.0045,zt-drop-.002),(.013,zt-drop-.002),(.013,zt-drop+.002),(.0045,zt-drop+.002)],b,24)
def socket(z,b,r=.0195,h=.045): lathe('socket',[(0,z),(r*.8,z),(r,z+.003),(r,z+h*.45),(r*1.07,z+h*.47),(r*1.07,z+h*.55),(r,z+h*.57),(r,z+h-.003),(r*.85,z+h),(0,z+h)],b,48)

@model('ceramic-table-lamp','Celadon ceramic table lamp','lamp light bedside ceramic celadon linen shade',pitch=6)
def _():
    g=made('celadon-glaze','#7f9c8c',.1,0,.35,.10,.025,bump=.008,spots=lambda c,m,f:c*(1-.35*np.clip(f-1.9,0,1))[...,None]); b=brass(); L=linen()
    lathe('foot',[(0,0),(.074,0),(.077,.002),(.078,.006),(.078,.018),(.076,.022),(.071,.024),(0,.024)],walnut(),96)
    w=lambda a,r,z,j:((r+.0007*math.sin(3*a+z*30)+.0004*math.sin(z*420))*math.cos(a),(r+.0007*math.sin(3*a+z*30)+.0004*math.sin(z*420))*math.sin(a),z)
    lathe('body',smoothprof([(.045,.024),(.056,.027),(.075,.06),(.098,.12),(.104,.175),(.094,.225),(.062,.268),(.036,.29),(.029,.305),(.031,.316),(.034,.32)],8)+[(.030,.322),(0,.322)],g,128,warp=w)
    lathe('collar',[(0,.322),(.026,.322),(.027,.324),(.027,.328),(.016,.332),(.014,.336),(.014,.352),(0,.353)],b,64); socket(.352,b); bulb(.397)
    drum(.19,.145,.36,.62,L); spider(.145,.62,b)
    for s in(-1,1): tube(f'harp{s}',curve([(s*.018,0,.36),(s*.045,0,.40),(s*.05,0,.48),(s*.03,0,.565),(0,0,.582)],8),.0017,b,8)
    lathe('finial',smoothprof([(.004,.584),(.012,.587),(.012,.592),(.005,.597),(.009,.604),(.008,.612),(0,.616)]),b,32)
    flex('cord',[(0,.07,.012),(.02,.12,.0032),(.09,.17,.0032),(.17,.15,.0032),(.21,.18,.0032)])

@model('tripod-floor-lamp','Oak tripod floor lamp','lamp light floor tripod oak wood drum shade',pitch=5)
def _():
    o=oak(); b=brass_old(); zt=1.08
    for k in range(3):
        t=k*tau/3-pi/2+.35; c,s=math.cos(t),math.sin(t); a=Vector((.30*c,.30*s,.012)); e=Vector((.035*c,.035*s,zt)); d=(e-a).normalized(); n=18
        P=[a.lerp(e,i/n) for i in range(n+1)]; tube(f'leg{k}',P,[.0125+.0065*math.sin(pi*min(1,i/n*1.1)**.8) for i in range(n+1)],o,24)
        lathe(f'ferrule{k}',[(0,-.012),(.0105,-.012),(.0135,-.009),(.0145,.03),(.0135,.032)],b,32,a,(0,0,0)).matrix_world=Matrix.Translation(a)@Vector((0,0,1)).rotation_difference(d).to_matrix().to_4x4()
        q=a.lerp(e,.42); h=Vector((0,0,.63-.02+.0)); tube(f'stay{k}',[(q.x*.97,q.y*.97,q.z),(0,0,q.z)],.0035,b,12)
        x=Matrix.Translation(e-Vector((0,0,.028)))@Matrix.Rotation(t+pi/2,4,'Z'); p=lathe(f'pin{k}',[(0,-.03),(.006,-.03),(.0075,-.028),(.0075,-.024),(.004,-.022),(.004,.022),(.0075,.024),(.0075,.028),(.006,.03),(0,.03)],b,24); p.matrix_world=x@Matrix.Rotation(pi/2,4,'Y')
    lathe('stay-hub',[(0,-.007),(.012,-.007),(.014,-.005),(.014,.005),(.012,.007),(0,.007)],b,32,(0,0,q.z))
    lathe('hub',[(0,zt-.055),(.02,zt-.055),(.024,zt-.05),(.052,zt+.004),(.056,zt+.008),(.056,zt+.022),(.052,zt+.026),(.02,zt+.028),(.012,zt+.032),(.011,zt+.10),(0,zt+.10)],b,64)
    socket(zt+.095,b); bulb(zt+.14); drum(.235,.21,zt+.07,zt+.37,linen('#ddd2bd','linen-natural')); spider(.21,zt+.37,b,.08)
    tube('stem',[(0,0,zt+.13),(0,0,zt+.30)],.0015,b,8); lathe('finial',smoothprof([(.004,zt+.292),(.011,zt+.295),(.007,zt+.302),(.009,zt+.31),(0,zt+.318)]),b,32)
    a=.35-pi/2+tau/3; flex('cord',[(.0,.0,zt-.05),(.06*math.cos(a),.06*math.sin(a),zt-.3),(.20*math.cos(a),.20*math.sin(a),.35),(.28*math.cos(a),.27*math.sin(a),.05),(.31*math.cos(a),.36*math.sin(a),.0035),(.28,.52,.0035)],c='#2b2622')

@model('bankers-lamp','Brass and green glass bankers lamp','lamp light desk bankers brass green glass library',pitch=14)
def _():
    b=brass(); m0=made('green-cased-glass','#0c5230',.06,0,.4,.05,.015); w=plain('opal-lining','#f3f1ea',.2)
    lathe('base',smoothprof([(0,.0,1),(.098,.0,1),(.1,.004),(.099,.010),(.092,.015),(.082,.017),(.076,.022),(.06,.026),(.03,.031),(.018,.038),(.015,.05)],6)+[(0,.05)],b,128,warp=lambda a,r,z,j:(r*1.0*math.cos(a),r*.86*math.sin(a),z))
    lathe('column',smoothprof([(.013,.045),(.0095,.06),(.0085,.12),(.0085,.2),(.012,.215),(.012,.222),(.0085,.23),(.0085,.292),(.013,.3),(.010,.31),(.0,.316)]),b,48)
    for s in(-1,1): tube(f'yoke{s}',curve([(0,0,.292),(s*.04,0,.30),(s*.085,0,.318),(s*.118,0,.345),(s*.1235,0,.372)],10),.004,b,14); lathe(f'knob{s}',smoothprof([(0,0),(.009,.001),(.009,.007),(.0045,.010),(.0075,.016),(.006,.022),(0,.024)]),b,32,(s*.118,0,.372),(0,s*pi/2,0))
    # half-cylinder shade with rounded ends
    def sh(off):
        def f(u,v):
            x=(u-.5)*2; t=-.12*pi+v*(1.14*pi); e=max(0,abs(x)-.80)/.2; k=math.sqrt(max(0,1-(e*.93)**2)); X=math.copysign(min(abs(x),.80)*.115+.023*math.sin(e*pi/2)*1.0,x); r=(.062+off)*k; return (X*(1+off*8),-r*1.12*math.cos(t)-.004,.352+r*.98*math.sin(t)+.006)
        return f
    sheet('shade',sh(0),72,40,m0,lambda u,v:(u*.27,v*.2)); sheet('shade-lining',sh(-.0028),72,40,w)
    for v in(0,1): tube(f'rim{v}',[sh(-.0014)(u,v) for u in np.linspace(0,1,72)],.0021,m0,10)
    k=mark(); lathe('bulb',smoothprof([(.011,0),(.014,.01),(.015,.05),(.015,.10),(.011,.116),(0,.12)]),bulb_lit(),32,(-.05,0,.372),(0,pi/2,0)); lathe('socket',[(0,-.045),(.013,-.045),(.0155,-.043),(.0155,-.004),(.0135,.004),(0,.004)],b,32,(-.05,0,.372),(0,pi/2,0)); tube('rod',[(-.118,0,.372),(.118,0,.372)],.003,b,12)
    movable('shade',(0,0,.372),[o for o in PARTS if o.name.startswith(('shade','rim'))])
    ch=curve([(.045,-.008,.36),(.046,-.012,.33),(.046,-.012,.285)],14)
    for i,p in enumerate(ch): ball(f'bead{i}',.0017,p,b,10)
    lathe('pull',smoothprof([(0,0),(.005,.002),(.0055,.008),(.003,.016),(.0018,.02)]),b,24,(.046,-.012,.265)); flex('cord',[(0,.08,.008),(.02,.12,.0032),(.10,.16,.0032),(.17,.13,.0032)],c='#5a4126')

@model('articulated-desk-lamp','Spring-arm desk lamp','lamp light desk office articulated spring arm steel',yaw=40,pitch=8)
def _():
    bl=made('red-enamel','#8e1c14',.22,0,.4,.02,.04,bump=.006,scratch=.3); s=steel(); k=black()
    lathe('base',[(0,0),(.083,0),(.086,.003),(.086,.014),(.082,.02),(.03,.027),(.02,.03),(0,.03)],bl,96); lathe('pivot',[(0,.03),(.013,.03),(.013,.055),(.010,.058),(0,.058)],s,32)
    A=Vector((0,0,.07)); B=Vector((-.14,0,.40)); C=Vector((.19,0,.60))
    box('fork',(.03,.026,.05),(0,0,.072),s,.003)
    def arm(n,p,q,gap):
        d=(q-p).normalized(); nrm=Vector((-d.z,0,d.x))
        for y in(-gap,gap): tube(f'{n}{y}',[p+Vector((0,y,0)),q+Vector((0,y,0))],.0045,s,4,section=[(math.sqrt(2)*math.cos(pi/4+i*pi/2),math.sqrt(2)*math.sin(pi/4+i*pi/2)) for i in range(4)])
        for y in(-gap,gap):
            a=p+d*.03+nrm*.017+Vector((0,y*.55,0)); L=.115; N=22; P=[]
            for i in range(N*12+1): t=i/12*tau; e=.35 if False else 1; o=Vector((0,1,0)); P.append(a+d*(.012+L*i/(N*12))+nrm*(.0052*math.cos(t))+o*(.0052*math.sin(t)))
            tube(f'{n}spr{y}',P,.0009,s,6); tube(f'{n}wire{y}',[a,a+d*.012],.0011,s,6); tube(f'{n}rod{y}',[a+d*(.012+L),q-d*.02+nrm*.012+Vector((0,y*.55,0))],.0011,s,6)
    arm('lower',A,B,.012); arm('upper',B,C,.012)
    for i,p in enumerate((A,B,C)):
        lathe(f'bolt{i}',[(0,-.021),(.006,-.021),(.007,-.019),(.007,-.017),(.003,-.016),(.003,.016),(.007,.017),(.007,.021),(.006,.023),(0,.023)],s,24,p,(pi/2,0,0))
    lathe('elbow',[(0,-.009),(.022,-.009),(.024,-.007),(.024,.007),(.022,.009),(0,.009)],bl,40,B,(pi/2,0,0)); lathe('wrist',[(0,-.009),(.017,-.009),(.018,-.007),(.018,.007),(.017,.009),(0,.009)],bl,40,C,(pi/2,0,0))
    m=mark(); M=Matrix.Translation(C+Vector((.012,0,-.004)))@Matrix.Rotation(-.42,4,'Y')
    pr=[(.0,.035),(.022,.035),(.026,.032),(.027,-.018),(.031,-.026),(.05,-.05),(.074,-.10),(.078,-.118)]; lathe('head',[(pr[-1][0]-.001,pr[-1][1])]+pr[::-1],bl,96); lathe('head-in',[(.024,.03),(.0255,-.018),(.0295,-.026),(.0485,-.05),(.0725,-.10),(.077,-.118)],white(),96); tube('lip',ring(.0776,96,-.118),.0014,bl,8,True)
    for i in range(6): t=i*tau/6; box(f'vent{i}',(.0035,.002,.02),(.0272*math.cos(t),.0272*math.sin(t),.010),k,.0008,2,(0,0,t+pi/2))
    bulb(-.012,up=False,s=.85); lathe('switch',[(0,.035),(.006,.035),(.006,.043),(.005,.045),(0,.045)],k,24); spin(since(m),M)
    P=[A+Vector((0,.018,0)),A.lerp(B,.5)+Vector((-.02,.02,0)),B+Vector((-.03,.02,.02)),B.lerp(C,.5)+Vector((0,.02,.0)),C+Vector((-.01,.012,.05)),C+Vector((.02,0,.036))]; tube('flex',curve(P,14),.0024,cord(),10); flex('cord',[(-.05,.066,.01),(-.07,.10,.003),(-.13,.13,.003),(-.19,.11,.003)],.0028,'#1c1b1a')

@model('enamel-pendant-lamp','Enamel dome pendant lamp','lamp light pendant ceiling enamel industrial kitchen',pitch=3)
def _():
    g=made('green-enamel','#23392f',.16,0,.5,.02,.03,bump=.012,scratch=.15); w=white(); b=brass_old(); z=.0
    o=smoothprof([(.196,.0),(.186,.028),(.158,.078),(.11,.122),(.062,.146),(.046,.158),(.042,.18)],8); lathe('shade',o,g,144); lathe('shade-inner',[(r-.0018,h-.001) for r,h in o][::-1],w,144); tube('rolled-rim',ring(.1965,144,.001),.0032,made('worn-rim','#1b2521',.35),10,True)
    lathe('gallery',[(.042,.172),(.046,.174),(.046,.186),(.042,.19),(.034,.194),(.032,.21),(.032,.245),(.028,.252),(.016,.258),(.012,.268),(.009,.27),(0,.27)],b,64)
    for k in range(3): t=k*tau/3+.5; screw(f'scr{k}',(.046*math.cos(t),.046*math.sin(t),.18),b,.0042,(pi/2,0,t+pi/2),False)
    socket(.10,plain('bakelite','#17120f',.35),.021,.07); bulb(.10,up=False,s=1.12)
    tube('flex',curve([(0,0,.27),(.001,0,.5),(-.001,0,.8),(0,0,.965)],16),.0036,scan('braided-flex','rough_linen',.03,'#b9a37c'),12); lathe('rose',smoothprof([(0,.955,1),(.008,.955,1),(.012,.962),(.03,.972),(.048,.985),(.052,.998),(.052,1.004,1),(0,1.004,1)]),b,72)

@model('globe-pendant-lamp','Clear glass globe pendant','lamp light pendant glass globe filament bulb brass',pitch=0)
def _():
    b=brass(); g=glass(); R=.125
    pr=[(R*math.sin(t),.13-R*math.cos(t)) for t in np.linspace(.0,2.80,44)]; inn=[((R-.0022)*math.sin(t),.13-(R-.0022)*math.cos(t)) for t in np.linspace(0,2.80,44)]
    lathe('globe',pr+inn[::-1],g,96); lathe('cap',[(.0,.236),(.043,.236),(.0475,.238),(.0485,.243),(.0485,.258),(.046,.262),(.022,.268),(.016,.274),(.014,.31),(.011,.314),(0,.314)],b,72); socket(.186,b,.017,.052)
    p=smoothprof([(.0125,0),(.014,.012),(.026,.04),(.032,.066),(.027,.09),(.012,.102),(0,.105)]); lathe('bulb-glass',p,glass('#fff2dc','amber-glass'),48,(0,0,.186),(pi,0,0)); lathe('bulb-neck',[(0,.0),(.0125,.0),(.0128,-.012),(0,-.012)],b,32,(0,0,.186),(pi,0,0))
    f=material('filament',1.0,color=(1,.6,.25),rough=.5,emit=(1,.48,.13,18)); lathe('stem',[(0,0),(.004,0),(.003,-.03),(.0015,-.045),(0,-.045)],plain('bulb-stem','#d8d4c8',.2),16,(0,0,.186))
    P=[]
    for i in range(9): t=i*tau/8; P.append((.013*math.cos(t),.013*math.sin(t),.156-(0 if i%2 else .052)))
    for i in range(8): tube(f'fil{i}',[P[i],P[i+1]],.0007,f,6)
    tube('flex',curve([(0,0,.31),(.0008,0,.6),(0,0,.90)],14),.003,cord(),12); lathe('rose',[(0,.888),(.006,.888),(.007,.898),(.05,.902),(.053,.905),(.053,.92),(.051,.922),(0,.922)],b,72)

@model('brass-chandelier','Six-arm brass chandelier','lamp light chandelier ceiling brass candle dining',pitch=2)
def _():
    b=brass_old(); w=made('candle-tube','#e9e0c8',.5,0,.2,.03)
    lathe('stem',smoothprof([(0,0),(.012,.004),(.020,.018),(.012,.032),(.007,.038),(.016,.046),(.040,.068),(.052,.095),(.045,.122),(.022,.142),(.013,.150),(.026,.158),(.026,.168),(.012,.178),(.010,.23),(.016,.25),(.028,.275),(.026,.30),(.012,.322),(.009,.34),(.014,.35),(.008,.36),(.007,.40)],6)+[(0,.40)],b,72)
    flame=smoothprof([(.004,0),(.0055,.004),(.010,.016),(.0115,.027),(.008,.043),(.003,.056),(0,.062)])
    for k in range(6):
        a=k*tau/6+.2; m=mark()
        tube('arm',curve([(.020,0,.163),(.07,0,.135),(.13,0,.085),(.20,0,.075),(.255,0,.115),(.268,0,.165),(.268,0,.183)],10),[.0066]*30+[.006]*31,b,12)
        q=[(.105+.026*(1-t/7.5)*math.cos(t),0,.150+.026*(1-t/7.5)*math.sin(t)) for t in np.linspace(-1.5,6.3,34)]; tube('scroll',q,[.0042-.0016*i/34 for i in range(34)],b,10); ball('scroll-end',.005,q[-1],b,16)
        lathe('pan',smoothprof([(.004,.180),(.014,.182),(.036,.188),(.0415,.196),(.0405,.1985),(.034,.193),(.014,.189),(.0125,.192)],4),b,44,(.268,0,0)); lathe('cup',smoothprof([(.010,.187),(.015,.192),(.0125,.2),(.0165,.212),(.0165,.216),(.0125,.217)],4),b,32,(.268,0,0)); lathe('candle',[(.0112,.205),(.0112,.292),(.0095,.295),(.0045,.2955)],w,32,(.268,0,0)); lathe('candle-bulb',flame,bulb_lit(),20,(.268,0,.295))
        spin(since(m),Matrix.Rotation(a,4,'Z'))
    tube('loop',[(.013*math.cos(t),0,.412+.013*math.sin(t)) for t in np.linspace(0,tau,28,endpoint=False)],.0025,b,10,True); chain('link',(0,0,.418),(0,0,.80),b,.0023,.034,.02)
    tube('flex',curve([(0,.0,.40),(.008,.006,.5),(-.007,-.005,.6),(.007,.004,.7),(0,0,.80)],12),.0022,cord('#6b5a35'),8); lathe('rose',smoothprof([(0,.795,1),(.006,.795),(.010,.806),(.03,.812),(.05,.828),(.06,.842),(.062,.848,1),(0,.848,1)]),b,72)

@model('paper-lantern-pendant','Round paper lantern','lamp light pendant paper lantern bamboo washi',pitch=2)
def _():
    n=1024; f=noise('washi',1.2,n,sx=.6,sy=2); g=noise('washi2',2.4,n); im=Image.new('L',(n,n)); d=ImageDraw.Draw(im); R=rng('washi')
    for _ in range(420):
        x,y=R.uniform(0,n,2); t=R.uniform(0,tau); q=[(x+s*math.cos(t+s*.01*R.normal()),y+s*math.sin(t)) for s in range(0,int(R.uniform(12,60)),6)]; d.line(q,fill=int(R.uniform(60,200)))
    fb=np.asarray(im.filter(ImageFilter.GaussianBlur(.6)),np.float32)/255; c=np.clip(1+.02*f+.02*g+.05*fb,0,1.1)[...,None]*np.array([.93,.90,.82]); OWN[0]=True
    p=material('washi-paper',.45,maps={'color':save(c,'washi_c'),'normal':save(h2n(f*.25+fb*.7,.6),'washi_n')},rough=.85,emit=(1,.80,.55,.22)); R0=.21; H=.185; N=22; seg=140
    def w(a,r,z,j): k=1+.004*math.sin(5*a+j*.4)+.003*math.sin(11*a-j*.9); return (r*k*math.cos(a+.004*j),r*k*math.sin(a+.004*j),z)
    pr=[];rib=[]
    for i in range(N+1):
        t=-1.30+2.60*i/N; r,z=R0*math.cos(t),H*math.sin(t)/math.sin(1.30); rib.append((r,z))
        if i: pr.append(((r0+r)/2*.988,(z0+z)/2))
        pr.append((r,z)); r0,z0=r,z
    lathe('paper',pr,p,seg,sharp=75); bam=scan('bamboo','bamboo_veneer',.3,turn=True)
    for i,(r,z) in enumerate(rib): tube(f'rib{i}',[w(a,r-.0004,z,2*i) for a in np.linspace(0,tau,96,endpoint=False)],.0011 if 0<i<N else .0028,bam,6 if 0<i<N else 10,True)
    k=black(); top=rib[-1]
    for t in(0,pi/2): 
        c,s=math.cos(t),math.sin(t); tube(f'wire{t}',curve([(-top[0]*c,-top[0]*s,top[1]),(-.03*c,-.03*s,top[1]+.004),(0,0,top[1]+.004),(.03*c,.03*s,top[1]+.004),(top[0]*c,top[0]*s,top[1])],5),.0012,k,8)
    lathe('hub',[(0,.10),(.019,.10),(.02,.103),(.02,.145),(.016,.15),(.01,.20),(0,.202)],k,40); bulb(.10,up=False); tube('flex',curve([(0,0,.20),(.001,0,.4),(0,0,.70)],12),.0028,cord('#d9d5cb'),10); lathe('rose',[(0,.69),(.006,.69),(.03,.697),(.042,.708),(.043,.72),(0,.72)],white(),56)

@model('linen-wall-sconce','Brass wall sconce with linen shade','lamp light wall sconce brass linen hallway bedroom',yaw=35,pitch=6)
def _():
    b=brass(); L=linen('#ece3d0'); X=(pi/2,0,0); yb=-.004
    lathe('plate',smoothprof([(0,0,1),(.056,0,1),(.0575,.003),(.056,.008),(.048,.011),(.040,.0115),(.036,.015),(.018,.019),(.012,.024),(0,.026)],5),b,96,(0,0,.10),X)
    tube('arm',curve([(0,-.018,.10),(0,-.07,.085),(0,-.115,.082),(0,-.137,.105),(0,-.14,.14),(0,-.14,.165)],10),.0056,b,16); lathe('cup',smoothprof([(.005,.158),(.012,.160),(.024,.168),(.026,.176),(.022,.178),(.012,.174)]),b,48,(0,-.14,0)); m=mark(); socket(.172,b,.0165,.05); bulb(.222,s=.8); drum(.098,.062,.19,.335,L); spider(.062,.335,b,.03); lathe('finial',smoothprof([(.004,.30),(.01,.303),(.006,.31),(.0075,.317),(0,.323)]),b,24); spin(since(m),Matrix.Translation((0,-.14,0)))
    tube('stem',[(0,-.14,.30),(0,-.14,.31)],.0015,b,8)
    for s in(-1,1): screw(f's{s}',(s*.044,-.0112,.10),b,.0038)
    lathe('switch',smoothprof([(0,0),(.004,.001),(.004,.008),(.0055,.012),(.004,.016),(0,.017)]),b,20,(0,-.024,.10),X)

@model('opal-flush-light','Opal glass flush ceiling light','lamp light ceiling flush opal glass bathroom hallway',yaw=25,pitch=2)
def _():
    b=brass(); o=made('opal-glass','#f1ede2',.12,0,.5,.01,.02,glow=(1,.88,.70,.55))
    lathe('bowl',smoothprof([(0,.0),(.05,.003),(.105,.018),(.145,.048),(.160,.082),(.160,.098)],10),o,128); lathe('band',[(.158,.090),(.1645,.090),(.1665,.092),(.1665,.112),(.1645,.114),(.171,.118),(.172,.121),(.172,.128),(.17,.130),(0,.130)],b,128)
    for k in range(3): t=k*tau/3-pi/2+.3; c,s=math.cos(t),math.sin(t); q=lathe(f'thumb{k}',smoothprof([(0,0),(.003,0),(.003,.006),(.0065,.008),(.0065,.016),(.0055,.018),(0,.018)]),b,24); q.matrix_world=Matrix.Translation((.1655*c,.1655*s,.102))@Matrix.Rotation(t,4,'Z')@Matrix.Rotation(pi/2,4,'Y')

@model('storm-lantern','Galvanised storm lantern','lamp light lantern oil hurricane porch camping',yaw=20,pitch=8)
def _():
    G=made('galvanised','#b4b9ba',.40,1,.16,.035,.05,scratch=.6,bump=.004); k=plain('wick','#d6ccb4',.95); b=brass_old()
    lathe('tank',smoothprof([(0,.004,1),(.066,.004,1),(.070,.0),(.074,.004),(.074,.012),(.072,.02),(.072,.044),(.074,.048),(.072,.053),(.058,.062),(.034,.068),(.030,.074,1),(0,.074,1)],5),G,96); lathe('burner',smoothprof([(.030,.070),(.036,.074),(.036,.084),(.030,.090),(.022,.098),(.012,.104),(.008,.105)]),b,56); box('wick',(.012,.0025,.012),(0,0,.109),k,.0005)
    lathe('gallery',[(.034,.088),(.046,.090),(.048,.094),(.048,.099),(.046,.100)],G,72); pr=smoothprof([(.036,.098),(.044,.115),(.051,.15),(.050,.18),(.041,.215),(.036,.235)],8); lathe('globe',pr+[(r-.0018,z) for r,z in pr][::-1],glass(),80)
    lathe('hood',smoothprof([(.040,.232,1),(.042,.236),(.040,.244),(.030,.250),(.027,.262),(.044,.270),(.046,.276),(.028,.288),(.024,.306),(.012,.316),(0,.318)],5),G,72)
    for i in range(10): t=i*tau/10; box(f'vent{i}',(.007,.002,.004),(.0278*math.cos(t),.0278*math.sin(t),.258),plain('slot-shadow','#0c0b0a',.9),.0008,2,(0,0,t+pi/2))
    for s in(-1,1):
        tube(f'side{s}',curve([(s*.052,0,.056),(s*.074,0,.07),(s*.0865,0,.105),(s*.088,0,.165),(s*.082,0,.225),(s*.062,0,.262),(s*.030,0,.281)],10),.0078,G,18); lathe(f'boss{s}',[(0,0),(.008,0),(.008,.003),(.006,.005),(0,.005)],G,20,(s*.092,0,.215),(0,s*pi/2,0))
        for z in(.10,): tube(f'guard{s}',curve([(s*.082,-.004,z),(s*.055,-.038,z+.02),(0,-.0585,z+.05),(-s*.055,-.038,z+.08),(-s*.082,-.004,z+.10)],8),.0014,G,8); tube(f'guardb{s}',curve([(s*.082,.004,z),(s*.055,.038,z+.02),(0,.0585,z+.05),(-s*.055,.038,z+.08),(-s*.082,.004,z+.10)],8),.0014,G,8)
    m=mark(); tube('handle',curve([(-.096,0,.215),(-.097,.01,.25),(-.085,.035,.31),(-.05,.06,.352),(0,.068,.366),(.05,.06,.352),(.085,.035,.31),(.097,.01,.25),(.096,0,.215)],8),.0017,G,10); movable('handle',(0,0,.215),since(m))
    lathe('filler',[(0,0),(.012,0),(.012,.006),(.010,.008),(0,.009)],G,28,(.045,-.028,.056),(.18,0,0)); lathe('winder',[(0,0),(.0085,0),(.0095,.002),(.0085,.004),(0,.004)],b,18,(0,-.052,.080),(pi/2,0,0)); tube('winder-rod',[(0,-.03,.080),(0,-.053,.080)],.0015,b,8)

@model('pillar-candles','Three pillar candles on a slate tray','candle light wax pillar slate tray',pitch=20)
def _():
    wax=made('ivory-wax','#e6d6b2',.42,0,.25,.05,.05,bump=.015); sl=scan('slate','grey_plaster_03',.7,'#33363a',.95,contrast=1.3,rough=.75); wk=plain('wick-burnt','#16120e',.95); R=rng('tray')
    e=[(x*(1+.0),z) for x,z in rrect(.34,.15,.004,2)]; P=[]
    for i in range(len(e)):
        a,b=e[i],e[(i+1)%len(e)]; n=max(1,int(math.dist(a,b)/.006)); P+=[(a[0]+(b[0]-a[0])*t/n+R.normal(0,.0005),a[1]+(b[1]-a[1])*t/n+R.normal(0,.0005)) for t in range(n)]
    prism('tray',P,.008,sl,.0012,2,(0,0,.0),(-pi/2,0,0)); 
    for i,(x,y,r,h,mel) in enumerate(((-.095,.008,.037,.155,.010),(.0,-.012,.037,.105,.016),(.094,.010,.037,.07,.006))):
        def w(a,rr,z,j,h=h,i=i):
            k=max(0,(z-h*.8)/(h*.2)); d=.0009*math.sin(3*a+i)+.0012*k*math.sin(2*a+i*2)+.0004*math.sin(9*a); return ((rr+d*(rr>r*.5))*math.cos(a),(rr+d*(rr>r*.5))*math.sin(a),z+k*(rr/r)**2*(.003*math.sin(a*2+i)+.002*math.sin(3*a+1)))
        lathe(f'candle{i}',smoothprof([(0,0,1),(r-.0025,0),(r-.0005,.0015),(r,.004),(r,h*.5),(r,h-.006),(r-.0012,h-.0015),(r-.004,h-.0005),(r-.0075,h-.004),(r*.62,h-mel*.85),(r*.3,h-mel),(0,h-mel)],5),wax,96,(x,y,.008),warp=w)
        q=curve([(x,y,.008+h-mel-.002),(x+.0008,y,.008+h-mel+.006),(x+.003,y+.001,.008+h-mel+.012)],4); tube(f'wick{i}',q,[.0011]*7+[.0013,.0009],wk,8)
        for d in range(2):
            t=R.uniform(0,tau); L=R.uniform(.25,.6)*h; tube(f'drip{i}{d}',[(x+(r+.0002)*math.cos(t+.03*math.sin(s*4)),y+(r+.0002)*math.sin(t+.03*math.sin(s*4)),.008+h-.004-L*s) for s in np.linspace(0,1,16)],[.0022+.0006*math.sin(s*9)+(.0016 if s>.85 else 0)*(1.0) for s in np.linspace(0,1,15)]+[.0012],wax,12)

@model('brass-candlesticks','Pair of brass candlesticks','candle light brass candlestick taper mantel dining',pitch=6)
def _():
    b=brass_old()
    for i,(x,y,s,h) in enumerate(((-.07,.0,1.0,.235),(.075,.03,.82,.19))):
        m=mark(); lathe('stick',smoothprof([(0,.0035,1),(.050,.0035,1),(.054,0),(.056,.003),(.055,.008),(.048,.013),(.040,.0145),(.036,.020),(.020,.028),(.0115,.038),(.0165,.046),(.0165,.050),(.010,.057),(.0085,.075),(.0155,.108),(.017,.120),(.0095,.134),(.008,.142),(.0145,.148),(.0145,.153),(.009,.160),(.012,.170),(.0155,.186),(.0235,.193),(.0245,.196),(.0235,.1985),(.0118,.199,1)],7)+[(.0112,.180)],b,96)
        spin(since(m),Matrix.Translation((x,y,0))@Matrix.Scale(s,4)); wx=made('taper-wax','#ded0b0',.4,0,.2,.04,.04,bump=.01); lean=.012*(1 if i else -1); z0=.181*s
        n=30; tube(f'taper{i}',[(x+lean*(t/n)**2,y,z0+h*t/n) for t in range(n+1)]+[(x+lean*1.02,y,z0+h+.004),(x+lean*1.02,y,z0+h+.0055)],[.0108-.0036*t/n for t in range(n+1)]+[.0045,.0012],wx,32); tube(f'wick{i}',curve([(x+lean,y,z0+h),(x+lean+.0005,y,z0+h+.008),(x+lean+.003,y,z0+h+.015)],4),.0009,plain('wick-raw','#cfc6b2',.95),8)
        lathe(f'wax-pool{i}',smoothprof([(.0108,0),(.0135,.0004),(.0128,.0022),(.0108,.0035)]),wx,40,(x,y,.1985*s))

@model('woven-rattan-pendant','Woven rattan pendant lamp','lamp light pendant rattan wicker woven boho',pitch=2)
def _():
    r_=scan('rattan','teak_veneer',.35,'#b98d55',.85,contrast=1.3,turn=True); b=black(); N=52
    prof=smoothprof([(.17,.0),(.183,.03),(.18,.075),(.155,.13),(.112,.178),(.066,.205),(.046,.212)],10); d=[0]
    for p,q in zip(prof,prof[1:]): d.append(d[-1]+math.dist(p,q))
    def at(s): 
        s=min(max(s,0),d[-1]); return np.interp(s,d,[p[0] for p in prof]),np.interp(s,d,[p[1] for p in prof])
    for k in range(N):
        a=tau*k/N; P=[]
        for i,s in enumerate(np.linspace(0,d[-1],28)): r,z=at(s); P.append((r*math.cos(a),r*math.sin(a),z))
        tube(f'stake{k}',P,.0017,r_,5)
    R=rng('rattan'); s=.004; row=0
    while s<d[-1]-.002:
        r,z=at(s); m=N*3; j=R.uniform(-.0004,.0004,4); tube(f'weft{row}',[((r+.0022*math.cos(N/2*a+pi*(row%2))+j[0]*math.sin(a*3))*math.cos(a),(r+.0022*math.cos(N/2*a+pi*(row%2))+j[0]*math.sin(a*3))*math.sin(a),z+.0004*math.sin(5*a+row)+j[1]) for a in np.linspace(0,tau,m,endpoint=False)],.00165*(1+.1*j[2]/.0004),r_,4,True); s+=.0058 if not 14<row<19 else .0105; row+=1
    for (r,z),w in((prof[0],.0048),(prof[-1],.0036)):
        for c in(0,pi): tube(f'rim{z}{c}',[((r+w*.55*math.cos(20*a+c))*math.cos(a),(r+w*.55*math.cos(20*a+c))*math.sin(a),z+w*.55*math.sin(20*a+c)) for a in np.linspace(0,tau,240,endpoint=False)],w*.62,r_,7,True)
    lathe('cap',[(0,.208),(.045,.208),(.047,.21),(.047,.217),(.022,.222),(.014,.23),(.012,.26),(0,.262)],b,48); socket(.145,b,.02,.065); bulb(.145,up=False); tube('flex',curve([(0,0,.26),(.001,0,.45),(0,0,.66)],10),.003,cord(),10); lathe('rose',[(0,.65),(.006,.65),(.007,.66),(.05,.664),(.053,.667),(.053,.682),(0,.682)],b,56)

@model('sphere-table-lamp','Travertine and opal glass table lamp','lamp light table modern stone opal globe',pitch=5)
def _():
    t=scan('travertine','sandstone_cracks',.55,'#cdb893',.75,contrast=.8,rough=.8); b=brass(); o=made('opal-glass','#f3efe6',.1,0,.5,.01,.02,glow=(1,.86,.66,.8))
    lathe('base',[(0,0),(.056,0),(.0585,.0015),(.060,.004),(.060,.146),(.0585,.1488),(.056,.150),(0,.150)],t,96); lathe('gallery',[(0,.150),(.040,.150),(.0415,.152),(.0415,.163),(.040,.165),(0,.165)],b,72)
    ball('globe',.09,(0,0,.243),o,96); lathe('switch',[(0,0),(.007,0),(.0075,.001),(.0075,.006),(.0065,.0075),(0,.008)],b,32,(0,-.0595,.03),(pi/2,0,0)); flex('cord',[(0,.055,.012),(.02,.10,.0032),(.08,.13,.0032),(.14,.11,.0032)],c='#c9c0ae')
