"""Clocks, pictures, mirrors, vases, baskets and other ornaments."""
from kit import *
X=(pi/2,0,0)

def roman_dial(n,r=.375,h=.105,ink=(30,27,24),ground=(236,229,212),track=True,key='dial',s=3):
    """A clock face with stroke-built Roman numerals, drawn from polygons."""
    N=n*s; im=Image.new('RGB',(N,N),ground); d=ImageDraw.Draw(im); c=N/2
    def pt(a,x,y): R=(r+y)*N; return (c+R*math.sin(a)+x*N*math.cos(a),c-R*math.cos(a)+x*N*math.sin(a))
    def bar(a,x0,x1,w,y0=-h/2,y1=h/2): d.polygon([pt(a,x0-w/2,y0),pt(a,x0+w/2,y0),pt(a,x1+w/2,y1),pt(a,x1-w/2,y1)],fill=ink)
    def serif(a,x,w):
        for y in(-h/2,h/2): d.polygon([pt(a,x-w,y-.0022),pt(a,x+w,y-.0022),pt(a,x+w,y+.0022),pt(a,x-w,y+.0022)],fill=ink)
    G={'I':(.026,lambda a,x:(bar(a,x,x,.011),serif(a,x,.0105))),'V':(.052,lambda a,x:(bar(a,x,x-.018,.012),bar(a,x,x+.018,.004),serif(a,x-.018,.011) if 0 else None,[d.polygon([pt(a,x+q-.010,h/2-.0022),pt(a,x+q+.010,h/2-.0022),pt(a,x+q+.010,h/2+.0022),pt(a,x+q-.010,h/2+.0022)],fill=ink) for q in(-.018,.018)])),'X':(.052,lambda a,x:(bar(a,x+.017,x-.017,.012),bar(a,x-.017,x+.017,.004),serif(a,x-.017,.009),serif(a,x+.017,.009)))}
    for i,t in enumerate('XII I II III IIII V VI VII VIII IX X XI'.split()):
        a=i*tau/12; w=sum(G[k][0] for k in t); x=-w/2
        for k in t: G[k][1](a,x+G[k][0]/2); x+=G[k][0]
    if track:
        for q in(.447,.468): d.ellipse([c-q*N,c-q*N,c+q*N,c+q*N],outline=ink,width=max(1,int(.0022*N)))
        for i in range(60): a=i*tau/60; w=.0085 if i%5==0 else .0025; d.polygon([(c+R*N*math.sin(a)+x*N*math.cos(a),c-R*N*math.cos(a)+x*N*math.sin(a)) for R,x in((.447,-w/2),(.447,w/2),(.468,w/2),(.468,-w/2))],fill=ink)
    a=np.asarray(im.resize((n,n),Image.LANCZOS),np.float32)/255; g=np.resize(noise(key,2.2,1024),(1024,1024))[:n,:n]; y,x=np.mgrid[0:n,0:n]/n-.5; e=np.clip((np.hypot(x,y)-.40)/.1,0,1); return a*(1+.012*g-.05*e)[...,None]*np.stack([np.ones_like(e),1-.02*e,1-.07*e],-1)
def face(name,r,y,cz,m):
    V=[(0,y,cz)]+[(r*math.cos(t),y,cz+r*math.sin(t)) for t in np.linspace(0,tau,96,endpoint=False)]; return obj(name,V,[(0,1+i,1+(i+1)%96) for i in range(96)],m,[(.5+v[0]/r/2,.5+(v[2]-cz)/r/2) for v in V])
def spade(name,L,w,y,ang,cz,m,t=.001):
    P=[(-.12,.55),(-.10,.30),(0,.26),(.60,.20),(.66,.62),(.72,1.0),(.79,.66),(.86,.20),(1,.04)]; q=[(a*L,b*w) for a,b in P]; q=[(x,z) for z,x in curve([(a,b,0) for a,b in q],4) for x,z in [(x,z)]] if 0 else [(b,a) for a,b in q]
    poly=[(-b,a) for b,a in q]+[(b,a) for b,a in q[::-1]]; o=prism(name,poly,t,m,.00025,2,(0,y,cz),(0,ang,0)); movable(name,(0,y,cz),o); return o
def dome(r,y0,h,cz,m,seg=80): return lathe('crystal',[(r*math.cos(t),y0+h*math.sin(t)) for t in np.linspace(0,pi/2,12)],m,seg,(0,0,cz),X)

@model('walnut-wall-clock','Walnut wall clock with Roman dial','clock wall walnut roman dial kitchen',yaw=26,pitch=5)
def _():
    w=walnut(); b=brass(); k=plain('blued-steel','#17181d',.3,.6); cz=.16
    lathe('case',[(0,0),(.156,0),(.160,.004),(.161,.022),(.158,.032),(.152,.038),(.147,.0385),(.1445,.035),(.143,.018),(0,.018)],w,128,(0,0,cz),X,plank=True); lathe('bezel',smoothprof([(.1415,.028),(.1455,.036),(.1465,.040),(.1445,.0425),(.141,.0415),(.139,.030)],4),b,128,(0,0,cz),X)
    face('dial',.1415,-.0186,cz,printed('dial',roman_dial(1024),.55)); spade('hour-hand',.078,.0075,-.0205,tau*(10+9/60)/12,cz,k); spade('minute-hand',.112,.0062,-.0235,tau*9/60,cz,k); lathe('hub',[(.0045,.018),(.0045,.026),(.0035,.0275),(0,.028)],b,28,(0,0,cz),X); dome(.139,.036,.007,cz,glass())

@model('mahogany-mantel-clock','Arched mahogany mantel clock','clock mantel mahogany brass antique fireplace',yaw=26,pitch=8)
def _():
    m=mahogany(); b=brass_old(); k=plain('blued-steel','#17181d',.3,.6); W,D,cz=.23,.115,.175
    def arch(w,h,n=40): r=w/2; return [(-r,0),(r,0)]+[(r*math.cos(t),h-r+r*math.sin(t)) for t in np.linspace(0,pi,n)]
    box('plinth',(.285,.15,.022),(0,0,.027),m,.004,4,grain=0); box('plinth-2',(.258,.135,.012),(0,0,.044),m,.005,4,grain=0); prism('case',arch(W,.268),D,m,.004,4,(0,D/2,.050),grain=0)
    P=arch(W,.268,60); e=[(x,-D/2,.050+z) for x,z in [P[1],(W/2,.05),(W/2,.10)]+P[2:]+[(-W/2,.10),(-W/2,.05),P[0]]]; tube('moulding',e,1.0,m,14,section=[(.0052*math.cos(t),.0075*math.sin(t)) for t in np.linspace(0,tau,14,endpoint=False)]); tube('moulding-back',[(x,D/2,z) for x,_,z in e],1.0,m,14,section=[(.0040*math.cos(t),.0050*math.sin(t)) for t in np.linspace(0,tau,14,endpoint=False)]); y=-D/2
    lathe('bezel',smoothprof([(.076,.0),(.084,.001),(.0855,.005),(.082,.010),(.078,.011),(.075,.007)],5),b,112,(0,y,cz),X); face('dial',.0775,y-.0016,cz,printed('dial-cream',roman_dial(1024,ground=(233,222,196),key='dc'),.5)); spade('hour-hand',.041,.0055,y-.0035,tau*(1+50/60)/12,cz,k,.0007); spade('minute-hand',.060,.0044,y-.0055,tau*50/60,cz,k,.0007); lathe('hub',[(.003,0),(.003,.0075),(0,.0085)],b,24,(0,y,cz),X); m0=mark(); dome(.0755,-y+.008,.005,cz,glass())
    for s in(-1,1):
        for q in(-1,1): lathe(f'foot{s}{q}',smoothprof([(0,.0,1),(.010,.0,1),(.016,.004),(.016,.010),(.010,.014),(.012,.017,1),(0,.017,1)]),b,36,(s*.122,q*.058,0))
        lathe(f'winder{s}',[(.0035,0),(.0045,.0006),(.0028,.001),(.0028,.0004),(0,.0004)],b,24,(s*.026,y-.0016,cz-.020),X); m1=mark(); tube(f'side-ring{s}',[(s*(W/2+.006),.018*math.sin(t),.135-.018*math.cos(t)) for t in np.linspace(0,tau,40,endpoint=False)],.0021,b,10,True); lathe(f'boss{s}',smoothprof([(0,0),(.010,0,1),(.009,.004),(.004,.009),(0,.010)]),b,28,(s*W/2,0,.154),(0,s*pi/2,0))
    for q in(-1,1): tube(f'inlay{q}',[(x*.90,y-.0005,.05+z*.955+.006) for x,z in arch(W-.02,.255,60)[2:]],.0009,b,6) if q==1 else None

@model('twin-bell-alarm-clock','Twin bell alarm clock','clock alarm bedside twin bell retro',yaw=28,pitch=8)
def _():
    e=made('teal-enamel','#2f5a5c',.2,0,.3,.02,.03,bump=.006); c=chrome(); k=black(); r=.055; cz=.072; D=.050
    lathe('body',[(0,0),(r-.004,0),(r-.001,.0015),(r,.005),(r,D-.004),(r-.001,D-.001),(0,D-.001)],e,96,(0,D/2,cz),X); lathe('bezel',smoothprof([(r-.007,D-.004),(r+.0015,D-.004),(r+.002,D+.001),(r-.001,D+.004),(r-.006,D+.004),(r-.008,D)],4),c,96,(0,D/2,cz),X); y=-D/2
    n=768; N=n*2; im=Image.new('RGB',(N,N),(243,240,231)); d=ImageDraw.Draw(im); q=N/2; ink=(32,31,30)
    for i in range(60):
        a=i*tau/60; r0,w=(.385,.012) if i%5==0 else (.435,.004)
        if i%15==0: r0,w=.34,.020
        d.polygon([(q+R*N*math.sin(a)+x*N*math.cos(a),q-R*N*math.cos(a)+x*N*math.sin(a)) for R,x in((r0,-w/2),(r0,w/2),(.455,w/2),(.455,-w/2))],fill=ink)
        if i%5==0: g=.472; d.ellipse([q+g*N*math.sin(a)-.007*N,q-g*N*math.cos(a)-.007*N,q+g*N*math.sin(a)+.007*N,q-g*N*math.cos(a)+.007*N],fill=(118,160,96))
    d.ellipse([q-.11*N,q+.12*N,q+.11*N,q+.34*N],outline=ink,width=4)
    for i in range(12): a=i*tau/12; d.line([(q+.085*N*math.sin(a),q+.23*N-.085*N*math.cos(a)),(q+.105*N*math.sin(a),q+.23*N-.105*N*math.cos(a))],fill=ink,width=5)
    face('dial',r-.006,y-.0002,cz,printed('alarm-dial',im.resize((n,n),Image.LANCZOS),.5))
    def hand(nm,L,w,yy,a,m,z=cz): o=prism(nm,[(-w,-L*.18),(w,-L*.18),(w*.55,L*.94),(0,L),(-w*.55,L*.94)],.0006,m,.0002,1,(0,yy,z),(0,a,0)); movable(nm,(0,yy,z),o)
    hand('hour-hand',.026,.0022,y-.0014,tau*(7+20/60)/12,plain('hand-black','#141414',.3)); hand('minute-hand',.039,.0017,y-.0026,tau*20/60,plain('hand-black','#141414',.3)); hand('alarm-hand',.010,.0009,y-.0008,2.2,plain('red-hand','#a02a1c',.4),cz-.0115*2); lathe('hub',[(.0022,0),(.0022,.0038),(0,.0045)],c,20,(0,y,cz),X); dome(r-.007,-y+.003,.004,cz,glass(),64)
    for s in(-1,1):
        a=s*.62; M=Matrix.Translation((0,0,cz))@Matrix.Rotation(a,4,'Y'); g=mark(); lathe(f'post{s}',[(.003,r-.002),(.003,r+.012),(.0055,r+.012),(.0055,r+.0145),(0,r+.0145)],c,24); pr=smoothprof([(.0262,r+.010),(.0265,r+.013),(.0245,r+.021),(.017,r+.029),(.007,r+.0325),(0,r+.033)],7); lathe(f'bell{s}',pr+[(max(0,x-.0008),z-.0009) for x,z in pr[::-1]],c,72); ball(f'nut{s}',.0042,(0,0,r+.0345),c,20,(1,1,.75)); spin(since(g),M)
        L=Matrix.Translation((0,0,cz))@Matrix.Rotation(pi-s*.55,4,'Y'); g=mark(); lathe(f'leg{s}',smoothprof([(.0035,r-.002),(.0045,r+.003),(.003,r+.008),(.0042,r+.018),(.006,r+.0225),(.004,r+.026),(0,r+.027)]),c,28); spin(since(g),L)
    tube('hammer',[(0,0,cz+r),(0,0,cz+r+.028)],.0013,c,10); lathe('hammer-head',[(0,-.0065),(.0036,-.0065),(.0042,-.0055),(.0042,.0055),(.0036,.0065),(0,.0065)],c,24,(0,0,cz+r+.027),(0,pi/2,0)); tube('handle',curve([(-.0515,0,cz+.0725),(-.044,0,cz+r+.040),(-.015,0,cz+r+.055),(.015,0,cz+r+.055),(.044,0,cz+r+.040),(.0515,0,cz+.0725)],8),.0019,c,12)
    for i,(x,z) in enumerate(((-.02,.012),(.02,.012),(0,-.018))): lathe(f'key{i}',[(0,0),(.003,0),(.003,.006),(.0075,.006),(.0075,.0095),(0,.0095)],c,24,(x,D/2,cz+z),(-pi/2,0,0))

def gallery_wire(w,z,m): tube('wire',curve([(-w,.004,z),(0,.006,z+.012),(w,.004,z)],8),.0008,m,6)
def painting(key='dusk',nx=1536,ny=1088):
    """An impressionist river at dusk, laid down as about 26,000 brush strokes, with paint relief."""
    R=rng(key); s=1; im=Image.new('RGB',(nx,ny),(120,104,84)); hm=Image.new('L',(nx,ny),90); d,dh=ImageDraw.Draw(im),ImageDraw.Draw(hm); hz=.47
    ridge=lambda x,a,b,c:hz-a*(.55+.45*math.sin(x*b+c)+.25*math.sin(x*b*2.7+c*2)+.10*math.sin(x*b*7+c))
    def sky(x,y): t=min(1,y/hz); a=np.array([88,112,142])*(1-t)**1.2+np.array([236,178,112])*(1-(1-t)**1.2); g=math.exp(-((x-.64)/.20)**2-((y-hz+.05)/.13)**2); cl=math.sin(x*9+y*31)+math.sin(x*17-y*22+1); return a+np.array([26,38,40])*g*1.6+(np.array([28,2,-14]) if cl>.9 else 0)
    def col(x,y):
        if y<hz:
            if y>ridge(x,.05,9,3.0): return np.array([74,82,84]) if y>ridge(x,.03,14,.4) else np.array([118,120,130])
            return sky(x,y)
        bank=.60+.10*math.sin(x*4+.6)+.26*max(0,.42-x)*2.4; 
        if y>bank: k=(y-bank)/(1-bank+.01); return np.array([92,92,42])*(1-k*.5)+np.array([22,10,-2])*math.sin(x*40+y*60)
        return sky(x,max(0,2*hz-y+.02*math.sin(y*160)))*.80+np.array([4,4,12])
    def stroke(x,y,L,w,a,c,h):
        q=[]; 
        for t in np.linspace(-.5,.5,6): b=a+.5*t*bend; q.append((x+L*t*math.cos(b),y+L*t*math.sin(b)))
        d.line(q,fill=tuple(int(np.clip(v,0,255)) for v in c),width=max(1,int(w))); dh.line(q,fill=int(np.clip(h,0,255)),width=max(1,int(w)))
        for o in(-.28,.05,.3): 
            e=[(px-o*w*math.sin(a),py+o*w*math.cos(a)) for px,py in q]; k=1+R.uniform(-.07,.07); d.line(e,fill=tuple(int(np.clip(v*k,0,255)) for v in c),width=max(1,int(w*.16))); dh.line(e,fill=int(np.clip(h+R.uniform(-45,45),0,255)),width=max(1,int(w*.14)))
    for n_,L,w in((2600,120,34),(6500,62,17),(11000,34,9)):
        for _ in range(n_):
            x,y=R.uniform(0,1),R.uniform(0,1); bend=R.normal(0,1); a=R.normal(0,.25)+(.5*math.sin(x*6) if y<hz else (0 if y<.62 else -1.1+R.normal(0,.3))); c=col(x,y)*(1+R.normal(0,.055))+R.normal(0,5,3); stroke(x*nx,y*ny,L*R.uniform(.6,1.3),w*R.uniform(.7,1.2),a,c,R.uniform(80,150))
    # trees on the left bank, their reflections, reeds and glints
    for tx,ty,sz in((.17,.52,.30),(.29,.50,.20),(.07,.55,.36),(.88,.49,.13),(.94,.49,.17)):
        for k in range(5): bend=.2; stroke((tx+R.normal(0,.004))*nx,(ty-sz*.22)*ny,sz*ny*.6,9*sz/.3,pi/2+R.normal(0,.05),np.array([48,36,28]),120)
        for _ in range(int(3800*sz)):
            t=R.uniform(0,tau); q=math.sqrt(R.uniform(0,1)); x=tx+q*math.cos(t)*sz*.24*(1+.3*math.sin(3*t)); y=ty-sz*.58+q*math.sin(t)*sz*.42; lit=.5+.5*(x-tx)/(sz*.24)-.3*(y-ty+sz*.58)/sz; c=np.array([42,52,30])*(1-.8*lit)+np.array([168,128,56])*max(0,lit)*.8; bend=1; stroke(x*nx,y*ny,R.uniform(9,24),R.uniform(4,10),R.uniform(0,pi),c*R.uniform(.8,1.2),R.uniform(110,220))
        for _ in range(int(900*sz)): x=tx+R.normal(0,.10)*sz; y=hz+.03+abs(R.normal(0,.10)); bend=0; stroke(x*nx,y*ny,R.uniform(18,44),R.uniform(3,7),R.normal(0,.06),np.array([62,60,48])*R.uniform(.8,1.3),130) if y<.60 else None
    for _ in range(420): x=.64+R.normal(0,.05+.10*R.uniform()); y=hz+.01+abs(R.normal(0,.07)); bend=0; stroke(x*nx,y*ny,R.uniform(8,38),R.uniform(2,6),R.normal(0,.04),np.array([250,212,150])*R.uniform(.85,1.03),220) if y<.62 else None
    for _ in range(1500): x=R.uniform(0,1); y=R.uniform(.74,1.0); bend=R.normal(0,1.5); stroke(x*nx,y*ny,R.uniform(24,70),R.uniform(2,5),-pi/2+R.normal(0,.28),np.array([[112,104,46],[70,72,34],[168,142,70],[150,72,44]][R.integers(4)])*R.uniform(.7,1.2),R.uniform(120,230))
    a=np.asarray(im.filter(ImageFilter.GaussianBlur(.6)),np.float32)/255; h=np.asarray(hm.filter(ImageFilter.GaussianBlur(.8)),np.float32)/255; g=np.random.default_rng(3).normal(0,1,(ny,nx)); yy,xx=np.mgrid[0:ny,0:nx]; weave_=np.sin(xx*tau/4)*np.sin(yy*tau/4); return a*(1+.02*weave_)[...,None]*np.array([1,.985,.94]),h2n(h*5+.10*weave_,.55),np.full((ny,nx),.38,np.float32)+.12*(h-.5)

@model('gilt-framed-painting','Gilt-framed river landscape painting','picture painting frame gilt gold landscape art wall',yaw=24,pitch=5)
def _():
    W,H=.70,.496; g=made('gilt','#c79f56',.34,1,.18,.07,.10,scratch=.4,bump=.012,spots=lambda c,m,f:c*(1-.0*m)[...,None]+np.clip(m-1.3,0,1)[...,None]*np.array([.16,.02,.0])); im,n,r=painting(); m=printed('river-at-dusk',im,.4,n,.8,r); cz=.36
    sheet('canvas',lambda u,v:((u-.5)*W,-.012,cz+(v-.5)*H),1,1,m); pr=smoothprof([(-.006,.012,1),(-.006,.020,1),(.004,.024),(.010,.020),(.016,.020),(.030,.026),(.048,.044),(.060,.052),(.070,.050),(.076,.040),(.082,.038),(.088,.030),(.088,.0,1),(-.006,.0,1)],5); frame('frame',W,H,pr,g,(0,0,cz))
    for s in range(4):
        L=(W if s%2==0 else H)+.026; h=(H if s%2==0 else W)/2+.013; n=round(L/.0088); M=Matrix.Translation((0,0,cz))@Matrix.Rotation(-s*pi/2,4,'Y')
        for i in range(n): o=ball(f'bead{s}{i}',.0036,(-L/2+L*(i+.5)/n,-.0212,h),g,8); o.matrix_world=M@o.matrix_world
        c=mark()
        for k in range(-3,4): # acanthus-like corner leaves
            a=k*.42; q=[(.012+.036*t*math.cos(a)*1.15,.036*t*math.sin(a)*(1-.25*t),.004*math.sin(pi*t)) for t in np.linspace(0,1,8)]; ww=[.0008+.0068*math.sin(pi*min(1,t*1.05)**.8) for t in np.linspace(0,1,8)]; tube(f'leaf{s}{k}',[(x*math.cos(-pi/4)-y*math.sin(-pi/4),-z,x*math.sin(-pi/4)+y*math.cos(-pi/4)) for x,y,z in q],ww,g,10)
        ball('boss',.008,(.012*.7,-.002,-.012*.7),g,20,(1,.7,1)); spin(since(c),M@Matrix.Translation((-(W if s%2==0 else H)/2-.066,-.047,(H if s%2==0 else W)/2+.066))@Matrix.Rotation(0,4,'Y'))
    box('backing',(W+.10,.004,H+.10),(0,-.002,cz),plain('brown-paper','#8a6a45',.9),.001)

@model('oak-framed-print','Oak-framed abstract print with mount','picture frame oak print abstract mount glass wall art',yaw=24,pitch=5)
def _():
    W,H=.40,.50; o=oak(); cz=.28; nx,ny=1024,1280; y,x=np.mgrid[0:ny,0:nx]/np.array([ny,nx])[:,None,None]; x,y=np.broadcast_arrays(x,y); 
    a=np.ones((ny,nx,3),np.float32)*lin(hexc('#efe9dc')); gr=rng('riso').normal(0,1,(ny,nx)); w=np.resize(noise('w',2.6,2048),(2048,2048))[:ny,:nx]
    def ink(mask,c,k=.94): t=np.clip(mask*k*(1+.05*w+.10*gr),0,1)[...,None]; a[:]=a*(1-t)+t*a*lin(hexc(c))*1.12
    e=lambda cx,cy,rx,ry,q=0:np.clip((1-np.hypot(((x-cx)*math.cos(q)+(y-cy)*1.25*math.sin(q))/rx,(-(x-cx)*math.sin(q)+(y-cy)*1.25*math.cos(q))/ry))*rx*nx*.7+.5+.5*w,0,1)
    ink(e(.56,.35,.23,.23),'#c4683f'); ink(np.clip((y-.60-.05*np.sin(x*5+.5))*ny*.6,0,1)*np.clip((.86-y+.03*np.sin(x*4))*ny*.6,0,1)*np.clip((x-.13)*nx,0,1)*np.clip((.87-x)*nx,0,1),'#3d5a5c'); ink(e(.36,.58,.16,.33,.18),'#d9b26a'); ink(e(.36,.58,.012,.31,.18),'#3a332c')
    for k in range(5): ink(np.clip(.0016-abs(y-.905-.012*k-.004*np.sin(x*9+k)),0,.0016)/.0016*(x>.18)*(x<.82-.05*k),'#3a332c')
    m=printed('abstract-print',srgb(np.clip(a,0,1)),.85); pw,ph=.255,.319; sheet('print',lambda u,v:((u-.5)*pw,-.0052,cz+.008+(v-.5)*ph),1,1,m); mt=made('mount-board','#f0ece2',.9,0,.2,.01,.02,grain=.12)
    ow,oh=pw-.012,ph-.012; prism('mount',[(-W/2,-H/2),(W/2,-H/2),(W/2,H/2),(-W/2,H/2)],.0022,mt,0,1,(0,-.0055,cz),holes=[[(-ow/2,-oh/2+.008),(ow/2,-oh/2+.008),(ow/2,oh/2+.008),(-ow/2,oh/2+.008)]]); frame('bevel',ow,oh,[(0,.0055),(.0016,.0081),(.0016,.0055)],plain('mount-core','#fbfaf6',.8),(0,0,cz+.008))
    box('glazing',(W+.004,.0018,H+.004),(0,-.0098,cz),glass(),0); frame('frame',W,H,[(-.004,.0112),(-.004,.0215),(-.003,.0225),(.0165,.0225),(.0175,.0215),(.0175,.0),(.0,.0),(.0,.0112)],o,(0,0,cz)); box('backing',(W,.003,H),(0,-.0025,cz),plain('mdf','#8c6e4e',.9),0)

@model('round-brass-mirror','Round brass-framed mirror','mirror wall round brass bathroom hallway',yaw=26,pitch=4)
def _():
    b=brass(); s=material('silvered-glass',1.0,color=(.93,.95,.94),rough=.01,metal=1); r=.30; cz=.36; lathe('rim',[(r-.004,.0),(r+.006,.0),(r+.0075,.0015),(r+.0075,.0245),(r+.006,.026),(r+.0015,.026),(r,.0245),(r,.010),(r-.004,.010)],b,160,(0,0,cz),X)
    lathe('mirror',[(r+.001,.0100),(r-.0005,.0125),(r-.016,.0142),(0,.0142)],s,160,(0,0,cz),X,sharp=2); lathe('back',[(0,.003),(r-.002,.003)],plain('back-felt','#26262a',.95),96,(0,0,cz),(-pi/2,0,0)); [box(f'lug{q}',(.016,.012,.028),(q*.0,-.012,cz+r+.012),b,.004) for q in(0,)]
    tube('strap',curve([(-.0,-.012,cz+r+.022),(0,-.006,cz+r+.04),(0,-.004,cz+r+.052)],6),.003,b,12); lathe('peg',smoothprof([(0,0),(.007,0,1),(.007,.018),(.013,.022),(.014,.030),(.010,.035),(0,.036)]),b,40,(0,0,cz+r+.050),X)

@model('arched-iron-mirror','Arched window-pane mirror','mirror wall arched iron window pane living room',yaw=24,pitch=4)
def _():
    k=iron(); s=material('silvered-glass',1.0,color=(.93,.95,.94),rough=.01,metal=1); W,H=.62,1.05; r=W/2; o=[(-r,0),(r,0)]+[(r*math.cos(t),H-r+r*math.sin(t)) for t in np.linspace(0,pi,48)]; prism('glass',[(x*.98,z*.985+.008) for x,z in o],.004,s,0,1,(0,-.004,.012))
    P=[(x,-.010,z+.012) for x,z in o]; q=[(-r,-.010,.012)]+[(r,-.010,.012)]+[(r,-.010,.012+(H-r)*i/6) for i in range(1,6)]+P[2:]+[(-r,-.010,.012+(H-r)*i/6) for i in range(5,0,-1)]
    tube('jambs',[(r,-.010,.004)]+q[2:]+[(-r,-.010,.004)],1.0,k,4,section=[(.009,.012),(-.009,.012),(-.009,-.012),(.009,-.012)]); box('sill',(W+.018,.024,.018),(0,-.010,.012),k,.002)
    bars=[((0,.012),(0,H+.005))]+[((-r,z),(r,z)) for z in(.25,.49,.73)]
    for i,(a,b) in enumerate(bars): sx,sz=abs(b[0]-a[0]) or .011,abs(b[1]-a[1]) or .011; box(f'bar{i}',(sx,.010,sz),((a[0]+b[0])/2,-.0125,(a[1]+b[1])/2),k,.002)
    for z in(.25,.49,.73): lathe(f'rosette{z}',smoothprof([(0,.0,1),(.012,.0,1),(.012,.003),(.006,.007),(0,.008)]),k,28,(0,-.0165,z),X)

@model('stoneware-vase','Speckled stoneware vase','vase stoneware ceramic pottery speckled',yaw=28,pitch=10)
def _():
    n=1024; y,x=np.mgrid[0:n,0:n]/n; R=rng('speck'); sp=np.clip((blurred('sp',1.1,1.1)-2.5)*2,0,1)+np.clip((blurred('sp2',2.6,2.6)-2.9)*2,0,1); g=noise('gl',2.2,n); edge=.60+.018*blurred('drip',26,900)[0][None,:]+.004*g; t=np.clip((y-(1-edge))/.004,0,1)
    top=1-y; glz=top>(edge*0+ .30+.02*blurred('dr',30,900)[0][None,:]); clay=lin(hexc('#a07a58'))*(1+.07*g+.05*blurred('cl',3,1.2))[...,None]; gl=lin(hexc('#d9d3c3'))*(1+.03*g)[...,None]*(1-.72*np.clip(sp,0,1))[...,None]; lip=np.exp(-((top-(.30+.02*blurred('dr',30,900)[0][None,:]))/.010)**2)[...,None]*glz[...,None]; gl=gl*(1-.35*lip); c=np.where(glz[...,None],gl,clay)
    h=1.2*glz.astype(np.float32); h=np.asarray(Image.fromarray(h).filter(ImageFilter.GaussianBlur(2))) if 0 else h; h=h+.35*np.sin(top*tau*46+g*.6)*(.25+.75*(~glz)); m=printed('stoneware',srgb(np.clip(c,0,1)),.5,h2n(h,.5),.7,np.where(glz,.22+.03*g,.86))
    pr=smoothprof([(.040,.0,1),(.044,.002),(.062,.03),(.080,.075),(.084,.115),(.072,.158),(.048,.190),(.033,.210),(.030,.232),(.036,.250),(.041,.256),(.039,.259)],9); w=lambda a,r,z,j:((r*(1+.006*math.sin(2*a+z*9)+.003*math.sin(3*a)))*math.cos(a),(r*(1+.006*math.sin(2*a+z*9)+.003*math.sin(3*a)))*math.sin(a),z); lathe('body',pr,m,128,warp=w)
    lathe('inside',[(.039,.259),(.0365,.257),(.032,.250),(.0265,.232),(.029,.210),(.040,.190),(.030,.15),(0,.12)],made('vase-inner','#cfc8b6',.3),96); lathe('foot',[(0,.0015),(.036,.0015),(.038,0),(.040,0)],plain('raw-clay','#a07a58',.9),64)

def scroll_flowers(nx=2048,ny=1024):
    """Blue brushwork for porcelain: peonies, scrolling stems, lappets and key bands. Wraps left to right."""
    s=2; N,M=nx,ny; S=Image.new('L',(N,M)); d=ImageDraw.Draw(S); R=rng('jar')
    def each(f): 
        for ox in(-N,0,N): f(ox)
    def blob(pts,v): each(lambda ox:d.polygon([(x+ox,y) for x,y in pts],fill=v))
    def line(pts,v,w): each(lambda ox:d.line([(x+ox,y) for x,y in pts],fill=v,width=w,joint='curve'))
    def leaf(x,y,L,a,v=150):
        p=[(x+L*t*math.cos(a)-L*.26*math.sin(pi*t)*u*math.sin(a),y+L*t*math.sin(a)+L*.26*math.sin(pi*t)*u*math.cos(a)) for u in(1,) for t in np.linspace(0,1,12)]+[(x+L*t*math.cos(a)+L*.26*math.sin(pi*t)*math.sin(a),y+L*t*math.sin(a)-L*.26*math.sin(pi*t)*math.cos(a)) for t in np.linspace(1,0,12)]; blob(p,v); line(p+[p[0]],235,3); line([(x,y),(x+L*.85*math.cos(a),y+L*.85*math.sin(a))],240,2)
    def peony(x,y,r):
        for q,k in((1.0,11),(.74,9),(.5,7),(.28,5)):
            for i in range(k):
                a=i*tau/k+q*3; px,py=x+r*q*.62*math.cos(a),y+r*q*.62*math.sin(a); e=[(px+r*q*.42*math.cos(t)*(1+.12*math.cos(3*(t-a))),py+r*q*.42*math.sin(t)*(1+.12*math.cos(3*(t-a)))) for t in np.linspace(0,tau,30)]; blob(e,int(70+110*(1-q)+R.uniform(0,35))); line(e,235,3)
        blob([(x+r*.13*math.cos(t),y+r*.13*math.sin(t)) for t in np.linspace(0,tau,20)],240)
    K=4; y0=.50*M
    for i in range(K):
        x=(i+.5)*N/K; u=1 if i%2 else -1
        st=[(x+(t-.5)*N/K,y0+u*M*.13*math.sin((t)*tau)) for t in np.linspace(0,1,60)]; line(st,200,7)
        for j in range(9):
            t=j/8*.98; px=x+(t-.5)*N/K; py=y0+u*M*.13*math.sin(t*tau); g=(-1)**j; q=[(px+34*g*w*math.cos(w*3.6),py+g*u*46*w*math.sin(w*3.6+.6)) for w in np.linspace(0,1.25,22)]; line(q,190,5); leaf(px,py,R.uniform(48,74),R.uniform(-.5,.5)+(-pi/2 if g*u>0 else pi/2),int(R.uniform(110,170)))
        peony(x,y0+u*18,96)
        peony(x+N/K/2,y0-M*.0,46)
    for y1,v in((.215,0),(.80,1)):
        for i in range(24):
            x=(i+.5)*N/24; w=N/24*.46; q=[(x-w,y1*M),(x-w,(y1+(.05 if v==0 else -.05))*M),(x,(y1+(.085 if v==0 else -.085))*M),(x+w,(y1+(.05 if v==0 else -.05))*M),(x+w,y1*M)]; blob(q,165); line(q,240,4); blob([(x+(a-x)*.45,y1*M+(b-y1*M)*.5) for a,b in q],30)
    for y1 in(.19,.215,.80,.83,.965): line([(-10,y1*M),(N+10,y1*M)],235,5)
    for i in range(48):
        x=i*N/48; h=.022*M; y1=.155*M; line([(x+4,y1+h),(x+4,y1),(x+34,y1),(x+34,y1+h*.75),(x+16,y1+h*.75),(x+16,y1+h*.35)],225,4); y1=.895*M; q=[(x+a,y1-18*math.sin(a/42.67*pi)) for a in range(0,44,4)]; line(q,220,5)
    a=np.asarray(S.filter(ImageFilter.GaussianBlur(1.4)),np.float32)/255; return a

@model('blue-white-ginger-jar','Blue and white porcelain ginger jar','vase jar porcelain blue white ginger ceramic antique',yaw=20,pitch=10)
def _():
    a=scroll_flowers(); ny,nx=a.shape; g=np.tile(noise('cob',1.6,1024),(1,2)); t=np.clip(a*(1+.20*g),0,1)[...,None]; w,b,dk=lin(hexc('#e9ecea')),lin(hexc('#3f62a8')),lin(hexc('#152a63')); c=np.where(t<.6,w*(1-t/.6)+b*(t/.6),b*(1-(t-.6)/.4)+dk*((t-.6)/.4)); m=printed('blue-and-white',srgb(np.clip(c*(1+.008*g[...,None]),0,1)),.07); p=made('porcelain','#e9ecea',.07,0,.3,.01,.015)
    lathe('jar',smoothprof([(.056,.0,1),(.058,.003),(.060,.012),(.072,.05),(.094,.115),(.104,.165),(.098,.205),(.076,.232),(.052,.243),(.049,.248,1)],10),m,144); lathe('neck',[(.049,.247),(.049,.268),(.0475,.270),(.045,.268),(.045,.24),(.07,.22),(.03,.02),(0,.02)],p,96); lathe('foot-ring',[(0,.006),(.050,.006),(.052,0),(.056,0)],plain('raw-porcelain','#d8cbb8',.8),96)
    lid=mark(); L=lathe('lid',smoothprof([(.0555,.250,1),(.0565,.252),(.0565,.276),(.054,.284),(.040,.293),(.020,.298),(.010,.300),(.008,.303),(.013,.310),(.0125,.317),(.007,.322),(0,.323)],7),p,112)
    bl=plain('cobalt-line','#223d80',.1)
    for r,z in((.0567,.257),(.0567,.273),(.0402,.2932),(.0133,.3125)): tube(f'line{z}',ring(r,96,z),.0007 if r>.02 else .0012,bl,6,True)
    movable('lid',(0,0,.250),since(lid))

@model('fluted-glass-vase','Fluted smoked glass vase','vase glass fluted ribbed smoked',yaw=25,pitch=12)
def _():
    g=glass('#e2dacb','smoked-glass',.015); N=28; o=smoothprof([(0,0,1),(.050,0,1),(.054,.003),(.058,.05),(.066,.12),(.064,.18),(.054,.215),(.052,.235),(.060,.258)],9); i=smoothprof([(.0585,.2585),(.0495,.235),(.0505,.215),(.060,.18),(.0615,.12),(.053,.05),(.044,.016),(0,.013)],8); no=len(o)
    def w(a,r,z,j): k=1+(.022*(abs(math.cos(N/2*a))-.6)*min(1,z/.02)*min(1,max(0,(.25-z)/.03)) if j<no else 0); return (r*k*math.cos(a),r*k*math.sin(a),z)
    lathe('vase',o+i,g,N*8,warp=w)

def book(name,W,H,T,c,z,rot,off,key,gold='POEMS',bands=0):
    """A cloth-bound book lying flat, spine toward -Y."""
    k=mark(); R=rng(key); m=weave('bookcloth-'+key,c,150,.13,.7,.12,.8,n=512); p=made('page-edges','#dfd2b4',.95,0,.06,.02,.02,n=512); b=.0028; g=plain('gold-foil','#c9a55a',.3,1)
    nt=9; V=[]
    box('page',(H-.007,W-.010,T-2*b),(0,.0015,T/2),PAGE(),.0006,2,grain=0); [box(f'board{s}',(H,W,b),(0,.003,(b/2 if s<0 else T-b/2)),m,.0009,3) for s in(-1,1)]
    q=[(-W/2+.004-.0075*math.sin(t),T/2-(T/2)*math.cos(t)) for t in np.linspace(0,pi,14)]; n=len(q); sheet('spine',lambda u,v:((u-.5)*H,q[round(v*(n-1))][0],q[round(v*(n-1))][1]),24,n-1,m,lambda u,v:(u*H,v*(T*1.4)),.0016)
    for s in(-1,1): tube(f'groove{s}',[(-H/2+.0008,-W/2+.0105,T/2+s*T/2),(H/2-.0008,-W/2+.0105,T/2+s*T/2)],.0011,plain('cloth-shadow-'+key,'#%02x%02x%02x'%tuple(int(x*140) for x in hexc(c)),.95),8)
    if gold:
        def strip(x,w,h0=.06,h1=.94): sheet(f'foil{x}{w}',lambda u,v:(x+(u-.5)*w,-W/2+.004-.0085*math.sin(pi*(h0+(h1-h0)*v)),T/2-(T/2+.0009)*math.cos(pi*(h0+(h1-h0)*v))),1,14,g)
        for x in(-.40,-.385,.385,.40): strip(x*H,.0012)
        L=min(.46*H,T*.55*6); hh=L/6/T; sheet('title',lambda u,v:((u-.5)*L,-W/2+.004-.0089*math.sin(pi*(.5-hh/2+hh*v)),T/2-(T/2+.0011)*math.cos(pi*(.5-hh/2+hh*v))),1,10,foil_title(gold))
    for i in range(bands): x=((-.355,-.285,.285,.355) if bands==4 else (-.33,.30,.36))[i]*H; tube(f'band{i}',[(x,a_,b_) for a_,b_ in [( -W/2+.004-.0088*math.sin(t),T/2-(T/2+.001)*math.cos(t)) for t in np.linspace(.12,pi-.12,14)]],.0013,m,8)
    spin(since(k),Matrix.Translation((off[0],off[1],z))@Matrix.Rotation(rot,4,'Z'))
def PAGE():
    if 'page-block' in MATS: return MATS['page-block']
    n=512; l=rng('pg').normal(0,1,n); l=np.convolve(np.r_[l,l,l],[.25,.5,.25],'same')[n:2*n]; y=l[:,None]*np.ones((1,n)); f=noise('pgf',2,n); return put('page-block',.03,lin(hexc('#dccfb1'))*np.clip(1+.17*y+.05*f,0,1.3)[...,None],y*1.1,np.full((n,n),.95,np.float32),1.0)

@model('stacked-books','Stack of old cloth-bound books','books stack old cloth library shelf decor',yaw=24,pitch=16)
def _():
    z=0
    for i,(W,H,T,c,r,o,b) in enumerate(((.165,.240,.036,'#5a2a26',.03,(0,0),0),(.155,.225,.028,'#2c3f4d',-.05,(.004,.002),4),(.145,.215,.042,'#6b6236',.09,(-.004,.004),0),(.135,.200,.022,'#a98f68',-.02,(.006,.003),0),(.120,.180,.030,'#2f4436',.21,(.0,.004),3))): book(f'b{i}',W,H,T,c,z,r,o,f'k{i}',('HISTORY','VOYAGES','GREAT GARDENS','LETTERS','FOLK TALES')[i],b); z+=T+.0003

@model('marble-bookends','Marble bookends with books','bookends marble books shelf',yaw=26,pitch=10)
def _():
    m=marble('white-marble',tile=.30); x=-.115; R=rng('be'); M0=[]
    for i,(W,H,T,c) in enumerate(((.15,.215,.03,'#7b4a35'),(.145,.205,.024,'#38505a'),(.155,.228,.038,'#8c7a55'),(.14,.198,.026,'#40322c'),(.15,.218,.034,'#66704f'),(.145,.21,.027,'#8a3b33'),(.15,.222,.030,'#cabd9e'))):
        k=mark(); book(f'v{i}',W,H,T,c,0,0,(0,0),f'q{i}',('ATLAS','POEMS','THE SEASONS','ESSAYS','GARDENS','VOYAGES','WINDS AND TIDES')[i],3 if i%3==2 else 0); spin(since(k),Matrix.Translation((x+T,W/2-.08,H/2))@Matrix.Rotation(-pi/2,4,'Y')); x+=T+.0004
    x1=x
    for s,xx in((-1,-.1155),(1,x1+.0005)):
        prism(f'end{s}',[(0,0),(s*.075,0),(s*.075,.03)]+[(s*(.0+.075*math.cos(t)),.03+.115*math.sin(t)) for t in np.linspace(.0,pi/2,22)][1:],.10,m,.002,3,(xx,.05,0))

@model('wicker-basket','Round wicker basket with handles','basket wicker willow storage woven laundry log',yaw=25,pitch=16)
def _():
    w=wood('willow','bamboo',.10,.6,'#b98f5c','#84592f'); R=rng('wick'); N=30; rb,rt,H=.15,.205,.26; pr=lambda z:rb+(rt-rb)*(1-(1-z/H)**1.7)
    for k in range(N):
        a=tau*k/N
        for o in(-.012,.012): tube(f's{k}{o}',[(.04*math.cos(a),.04*math.sin(a),.007),(rb*.96*math.cos(a+o),rb*.96*math.sin(a+o),.007)]+[(pr(z)*math.cos(a+o),pr(z)*math.sin(a+o),z+.007) for z in np.linspace(.01,H,9)],.0024,w,5)
    z=.010; row=0
    while z<H-.006:
        r=pr(z); j=R.uniform(-1,1,3); tube(f'w{row}',[((r+.0044*math.cos(N/2*a+pi*(row%2))+.0005*j[0]*math.sin(3*a+row))*math.cos(a),(r+.0044*math.cos(N/2*a+pi*(row%2))+.0005*j[0]*math.sin(3*a+row))*math.sin(a),z+.0009*math.sin(2*a+row*1.7)+.0005*j[1]) for a in np.linspace(0,tau,N*4,endpoint=False)],.0029*(1+.08*j[2]),w,5,True); z+=.0056; row+=1
    for i in range(1,24): r=rb*i/24; tube(f'b{i}',[(r*math.cos(a),r*math.sin(a),.006+.0018*math.cos(N/2*a+pi*(i%2))) for a in np.linspace(0,tau,60,endpoint=False)],.0029,w,4,True)
    for zz,rr,q in((H+.004,rt,.0050),(.005,rb+.002,.0042)):
        for c in(0,tau/3,2*tau/3): tube(f'rim{zz}{c}',[((rr+q*math.cos(26*a+c))*math.cos(a),(rr+q*math.cos(26*a+c))*math.sin(a),max(.0038,zz+q*math.sin(26*a+c))) for a in np.linspace(0,tau,300,endpoint=False)],.0036,w,6,True)
    for s in(0,pi):
        for c in(0,pi):
            P=[]
            for t in np.linspace(0,pi,84): a=s+.34*math.cos(t); h=H-.03+.095*math.sin(t); r=rt+.006+.010*math.sin(t); P.append(((r+.0036*math.cos(16*t+c))*math.cos(a),(r+.0036*math.cos(16*t+c))*math.sin(a),h+.0036*math.sin(16*t+c)))
            tube(f'h{s}{c}',P,.0040,w,9)

@model('hourglass','Turned wood hourglass','hourglass sand timer wood glass desk ornament',yaw=24,pitch=8)
def _():
    w=walnut(); b=brass_old(); H=.23
    for z,f in((0,1),(H,-1)): lathe(f'plate{z}',smoothprof([(0,.0,1),(.054,.0,1),(.058,.003),(.058,.008),(.054,.012),(.050,.013),(.048,.017,1),(0,.017,1)]),w,96,(0,0,z),(0 if f>0 else pi,0,0),plank=True)
    for k in range(4): a=k*tau/4+pi/4; lathe(f'post{k}',smoothprof([(.004,.015),(.0065,.022),(.004,.032),(.0052,.07),(.0062,.100),(.0067,.115),(.0062,.130),(.0052,.16),(.004,.198),(.0065,.208),(.004,.215)],6),w,28,(.043*math.cos(a),.043*math.sin(a),0))
    h=H/2; half=[(.004,0),(.0045,.004),(.010,.014),(.022,.030),(.0305,.052),(.031,.072),(.027,.090),(.022,.0975)]; o=smoothprof([(r,h-z) for r,z in half[::-1]]+[(r,h+z) for r,z in half[1:]],7); lathe('bulbs',o+[(max(.0022,r-.0012),z) for r,z in o[::-1]],glass(),88); lathe('collar',smoothprof([(.0046,h-.004),(.007,h-.002),(.007,h+.002),(.0046,h+.004)]),b,40)
    s=sand('fine-sand','#c9a877'); r_at=lambda z:np.interp(z,[p[1] for p in o],[p[0] for p in o])-.0016; zs=np.linspace(H/2-.0965,H/2-.056,12); lathe('sand-bottom',[(0,zs[0])]+[(r_at(z),z) for z in zs]+[(.021,zs[-1]+.006),(.010,zs[-1]+.013),(.003,zs[-1]+.0165),(0,zs[-1]+.017)],s,64); zu=np.linspace(H/2+.005,H/2+.034,12); lathe('sand-top',[(0,zu[0])]+[(max(.0016,r_at(z)),z) for z in zu]+[(.013,zu[-1]-.005),(.004,zu[-1]-.011),(0,zu[-1]-.013)],s,64); tube('stream',[(0,0,h+.006),(0,0,zs[-1]+.015)],.0006,s,6)
