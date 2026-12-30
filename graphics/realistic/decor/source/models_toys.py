"""Nursery toys."""
from kit import *
X=(pi/2,0,0)
def lacquer(n,c): return made('toy-'+n,c,.27,0,.25,.03,.04,bump=.012,scratch=.25)
def hair_cards(n_,c):
    """Eight tufts side by side in one picture, with the hair shape in the alpha map."""
    s=1536; h=768; R=rng(n_); A=Image.new('L',(s,h)); C=Image.new('RGB',(s,h),tuple(int(x*255) for x in hexc(c))); da,dc=ImageDraw.Draw(A),ImageDraw.Draw(C); w=s/8
    for k in range(8):
        for i in range(36):
            x0=(k+.5)*w+R.uniform(-.40,.40)*w; b=R.normal(0,.16)*w; wv=R.uniform(3,9); ph=R.uniform(0,tau); top=R.uniform(.55,.97); T=np.linspace(0,1,26); P=[(min(max(x0+b*t*t+wv*math.sin(t*9+ph)*t,k*w+5),k*w+w-5),h-1-t*top*h) for t in T]; v=R.uniform(.62,1.30)
            for j in range(25): t=T[j]; z=max(1,round(5.4*(1-t)**.45)); da.line([P[j],P[j+1]],fill=255,width=z); q=v*(.42+.75*t); dc.line([P[j],P[j+1]],fill=tuple(int(np.clip(x*255*q,0,255)) for x in hexc(c)),width=z+2)
    OWN[0]=True; a=MADE/(n_+'_a.png'); MADE.mkdir(parents=True,exist_ok=True); A.resize((s//2,h//2),Image.LANCZOS).save(a); return material(n_,0,maps={'color':save(C.resize((s//2,h//2),Image.LANCZOS),n_+'_c'),'alpha':str(a)},rough=.85,cutout=True)
def pelt(name,c,tile=.05,n=1024):
    """Short combed hair as a tiling surface, seen between the tufts."""
    R=rng(name); C=Image.new('RGB',(n,n),tuple(int(x*255*.42) for x in hexc(c))); H=Image.new('L',(n,n),0); dc,dh=ImageDraw.Draw(C),ImageDraw.Draw(H)
    for i in range(9000):
        x,y=R.uniform(0,n,2); a=pi/2+R.normal(0,.55); l=R.uniform(50,120); b=R.normal(0,.5); q=R.uniform(.5,1.12); k=int(90+165*i/9000); col=tuple(int(min(255,v*255*q)) for v in hexc(c)); P=[(x+math.cos(a+b*t)*l*t,y+math.sin(a+b*t)*l*t) for t in(0,.33,.66,1)]
        for ox in(-n,0,n):
            for oy in(-n,0): W=[(p+ox,r+oy) for p,r in P]; dc.line(W,fill=col,width=5); dh.line(W,fill=k,width=4)
    return put(name,tile,lin(np.asarray(C,np.float32)/255),np.asarray(H.filter(ImageFilter.GaussianBlur(1)),np.float32)/40,np.full((n,n),.9,np.float32),1)
def beech(): return wood('beech','maple',.35,.45,'#d9b58a','#bf9365')

@model('teddy-bear','Mohair teddy bear','toy teddy bear plush soft nursery child',yaw=22,pitch=8)
def _():
    n=1024; fur=pelt('mohair-pelt','#c4975a',.05,768); R=rng('ted'); pad=velvet('paw-felt','#c9a878',.12); bl=plain('glass-eye','#0d0a08',.05); th=yarn('nose-thread','#241812',.012,.5); B=[]
    def part(nm,c,s,rot=(0,0,0),seg=28): # sewn, slightly lumpy stuffed shapes
        o=ball(nm,1,c,fur,seg,s,rot); P=R.uniform(0,tau,6)
        for v in o.data.vertices: d=v.co.normalized(); v.co*=1+.018*math.sin(5*d.x+P[0])*math.sin(4*d.z+P[1])+.012*math.sin(9*d.y+P[2]+3*d.z)
        B.append(o); return o
    part('body',(0,0,.128),(.074,.066,.098)); h=mark(); part('head',(0,-.004,.268),(.064,.060,.058)); part('muzzle',(0,-.054,.254),(.030,.028,.025),seg=24); [part(f'ear{s}',(s*.050,.004,.318),(.024,.012,.024),(0,s*.5,0),24) for s in(-1,1)]
    for s in(-1,1): part(f'arm{s}',(s*.088,-.020,.165),(.026,.027,.066),(.45,-s*.62,0),30); part(f'leg{s}',(s*.055,-.082,.040),(.034,.068,.034),(.06,0,s*.30),32)
    for s in(-1,1): # pads sit on the soles and paws
        M=B[[o.name for o in B].index(f'leg{s}')].matrix_world; lathe(f'sole{s}',smoothprof([(.027,0),(.020,.005),(0,.0075)]),pad,36).matrix_world=Matrix.Translation(M@Vector((0,-.063,0)))@Matrix.Rotation(s*.30,4,'Z')@Matrix.Rotation(pi/2+.06,4,'X')
    # fur: alpha-tested tufts, each card a dozen curved hairs, rooted on the cloth and combed downward
    V=[];F=[];U=[];cards=hair_cards('mohair','#c4975a'); mouth=lambda w:min((w-Vector(q)).length for q in((0,-.084,.257),(0,-.084,.253),(0,-.083,.249),(0,-.0815,.244),(.004,-.0808,.2415),(-.004,-.0808,.2415),(.008,-.0795,.2395),(-.008,-.0795,.2395),(.012,-.0768,.2398),(-.012,-.0768,.2398)))
    for o in B:
        me=o.data; M=o.matrix_world; N3=M.to_3x3(); area=np.array([p.area for p in me.polygons]); cnt=int(area.sum()*{'head':62000,'muzzle':150000}.get(o.name,46000)); pick=R.choice(len(area),cnt,p=area/area.sum()); ey=np.ptp([v.co.y for v in me.vertices])/2
        # spread the roots evenly: of six random spots keep the one farthest from every tuft so far
        VC=np.array([v.co for v in me.vertices]); PV=[list(p.vertices) for p in me.polygons]; got=np.zeros((cnt,3)); spots=[]
        for g in range(cnt):
            f=R.choice(pick,6); ab=R.uniform(0,1,(6,2)); c4=np.array([VC[[PV[i][0],PV[i][1],PV[i][2],PV[i][-1]]] for i in f]); a,b=ab[:,:1],ab[:,1:]; qq=(c4[:,0]*(1-a)+c4[:,1]*a)*(1-b)+(c4[:,3]*(1-a)+c4[:,2]*a)*b; w_=0 if g==0 else int(np.argmax(((qq[:,None]-got[None,:g])**2).sum(2).min(1))); got[g]=qq[w_]; spots.append((int(f[w_]),Vector(qq[w_])))
        for f,q in spots:
            p=me.polygons[f]; nr=(N3@p.normal).normalized(); w=M@q
            if o.name.startswith('leg') and q.y<-ey*.90 or (w-Vector((0,-.082,.264))).length<.0085 or w.y<-.066 and mouth(w)<.0028 or min((w-Vector((s*.0235,-.056,.282))).length for s in(-1,1))<.0112: continue
            L=.0135*R.uniform(.75,1.2)*(.36 if o.name=='muzzle' else .72 if o.name=='head' else 1); dn=Vector((R.normal(0,.35),R.normal(0,.35),-1)); dn.y-=1.6*max(0,nr.z-.45); dn.y+=1.6*max(0,-nr.z-.6); dn=Vector(R.normal(0,1,3)) if R.random()<.35 else dn; dn=(dn-nr*dn.dot(nr)).normalized(); t=dn.cross(nr).normalized(); t=(t+dn*R.normal(0,.25)).normalized(); wd=.0082*R.uniform(.8,1.2); d1=(nr*.85+dn*.55).normalized(); d2=(nr*.25+dn).normalized(); r0=w-nr*.0012; r1=r0+d1*L*.5; r2=r1+d2*L*.5; i=len(V); V+=[r0-t*wd,r0+t*wd,r1-t*wd,r1+t*wd,r2-t*wd,r2+t*wd]; F+=[(i,i+1,i+5,i+4)] if o.name=='muzzle' else [(i,i+1,i+3,i+2),(i+2,i+3,i+5,i+4)]; k=R.integers(0,8)/8; U+=[(k,0),(k+.125,0),(k,.5),(k+.125,.5),(k,1),(k+.125,1)]
    obj('fur',V,F,cards,U,180)
    for s in(-1,1): ball(f'eye{s}',.0068,(s*.0235,-.0545,.282),bl,24,(1,.7,1))
    for i in range(9): x=(i-4)*.0021; k=1-abs(i-4)/5; tube(f'nose{i}',curve([(x,-.0805,.2715-.0008*abs(i-4)),(x*.8,-.0850,.2655),(x*.35,-.0838,.2665-.009*k-.002)],4),.00125,th,6)
    tube('mouth0',curve([(0,-.0835,.257),(0,-.0838,.250),(0,-.0815,.244)],4),.0009,th,6); [tube(f'mouth{s}',curve([(0,-.0815,.244),(s*.008,-.0795,.2395),(s*.016,-.0735,.2405)],5),.0009,th,6) for s in(-1,1)]
    rb=weave('ribbon','#3b5166',420,.10,.3,.08,.6,n=512); z=.222; rr=[(.0505+.002*math.sin(2*a)) for a in np.linspace(0,tau,60)]
    sheet('ribbon',lambda u,v:(((.053+.006*math.sin(pi*v))*math.cos(u*tau)),-.006+(.050+.006*math.sin(pi*v))*math.sin(u*tau),z+(v-.5)*.017+.003*math.sin(u*tau)),64,5,rb,lambda u,v:(u*.33,v*.017))
    for s in(-1,1): sheet(f'bow{s}',lambda u,v:(s*(.004+.034*math.sin(u*pi)**.8*(1 if 1 else 0)),-.062-.013*math.sin(u*tau)-.004*math.cos((v-.5)*3),z-.003+(v-.5)*.022*(.45+.55*math.sin(u*pi))+.006*math.sin(u*pi)),26,5,rb,lambda u,v:(u*.07,v*.02)); sheet(f'tail{s}',lambda u,v:(s*(.004+.022*u+(v-.5)*.016*(.5+.5*u)),-.062-.006*u-.0025*math.sin(u*7),z-.004-.048*u-(.007*abs(v-.5)*2 if u>.99 else 0)),16,6,rb,lambda u,v:(u*.05,v*.018))
    ball('bow-knot',.0075,(0,-.066,z-.003),rb,20,(.9,.7,1.05))

@model('wooden-toy-train','Wooden toy train with wagons','toy train wooden painted nursery child railway',yaw=32,pitch=14)
def _():
    w=beech(); r,bu,y,g=lacquer('red','#a3271d'),lacquer('blue','#24507c'),lacquer('yellow','#d79a26'),lacquer('green','#386b45'); s_=steel(); Y90=(0,pi/2,0)
    def wheels(x,xs,rad,c,nm):
        for i,a in enumerate(xs):
            for s in(-1,1): o=lathe(f'{nm}w{i}{s}',[(0,0),(rad-.0015,0),(rad,.0015),(rad,.0075),(rad-.0015,.009),(rad*.62,.0095),(rad*.58,.0075),(.007,.0075),(.0062,.0095),(0,.0105)],c,48,(x+a,s*.0235,rad),(s*-pi/2,0,0)); d=ball(f'{nm}p{i}{s}',.0032,(x+a,s*.0345,rad),w,16); movable(f'{nm}-wheel-{i}-{"front" if s<0 else "back"}',(x+a,0,rad),o,d)
            tube(f'{nm}ax{i}',[(x+a,-.0235,rad),(x+a,.0235,rad)],.003,w,12)
    # engine
    box('chassis',(.118,.044,.014),(-.105,0,.022),w,.003,4,grain=0); lathe('boiler',[(0,0),(.0185,0),(.0205,.002),(.0205,.064),(.0185,.066),(0,.066)],r,64,(-.160,0,.049),Y90); lathe('boiler-band',[(.0207,.018),(.0212,.0185),(.0212,.0225),(.0207,.023)],y,64,(-.160,0,.049),Y90); box('cab',(.038,.044,.050),(-.072,0,.0535),bu,.003,4); prism('roof',[(-.026*math.cos(t),.010*math.sin(t)) for t in np.linspace(0,pi,16)][::-1]+[(-.026,-.004),(.026,-.004)],.050,r,.0015,3,(-.097,0,.0825),(0,0,pi/2),grain=0)
    for s in(-1,1): lathe(f'cab-window{s}',[(0,0),(.009,0),(.0095,.0004),(0,.0004)],w,32,(-.072,s*.0221,.061),(s*-pi/2,0,0)); 
    lathe('funnel',smoothprof([(.007,.066,1),(.0068,.078),(.0085,.088),(.0125,.093),(.0125,.097,1),(.0085,.097,1),(.006,.088,1),(0,.088,1)]),y,40,(-.145,0,0)); lathe('dome',smoothprof([(.0085,.067,1),(.0085,.072),(.006,.078),(0,.080)]),y,36,(-.118,0,0)); lathe('smokebox',smoothprof([(0,0),(.006,.0),(.0135,-.0015),(.0165,.0)][::1]) if 0 else [(0,-.004),(.004,-.0035),(.006,0)],y,28,(-.160,0,.049),Y90) if 0 else ball('lamp',.006,(-.161,0,.049),y,24,(.6,1,1))
    wheels(-.105,(-.040,-.012),.0125,y,'engine'); wheels(-.105,(.034,),.0165,y,'engine-rear')
    def hook(x): lathe(f'mag{x}',[(0,0),(.0055,0),(.006,.0005),(.006,.004),(.0055,.0045),(0,.0045)],s_,28,(x,0,.022),Y90)
    # log wagon and block wagon
    box('wagon1',(.095,.044,.012),(.018,0,.021),g,.003,4,grain=0); wheels(.018,(-.030,.030),.0125,r,'wagon-one'); 
    for i,(yy,z) in enumerate(((-.012,.0365),(.012,.0365),(0,.0565))): 
        lathe(f'log{i}',[(0,0),(.0095,0),(.0112,.0015),(.0112,.0745),(.0095,.076),(0,.076)],w,28,(-.020,yy,z+.002),Y90); disc(f'end{i}',.0096,(.0563,yy,z+.002),endgrain(),Y90); disc(f'endb{i}',.0096,(-.0203,yy,z+.002),endgrain(),(0,-pi/2,0))
    for x in(-.010,.046):
        for s in(-1,1): lathe(f'stake{x}{s}',[(.0025,0),(.0025,.022),(.0015,.024),(0,.0243)],w,16,(x,s*.0205,.026))
    x0=.137; box('wagon2',(.095,.044,.012),(x0,0,.021),bu,.003,4,grain=0); wheels(x0,(-.030,.030),.0125,y,'wagon-two'); 
    for i,c in enumerate((r,y,g)): box(f'load{i}',(.024,.026,.024),(x0-.029+.029*i,(-.002,.003,-.001)[i],.0393),c,.002,4,(0,0,(.05,-.09,.03)[i]))
    for x in(-.163,-.044,-.034,.068,.085,.1865): hook(x-.002 if x in(-.163,) else x)

@model('stacking-ring-toy','Wooden stacking rings','toy stacking rings wooden baby nursery rainbow',yaw=25,pitch=18)
def _():
    w=beech(); C=[lacquer(n,c) for n,c in(('red','#a3271d'),('orange','#c96a22'),('yellow','#d79a26'),('green','#386b45'),('blue','#24507c'),('plum','#5b3560'))]; lathe('base',smoothprof([(0,0,1),(.055,0,1),(.058,.003),(.058,.012),(.054,.016),(.040,.018,1),(0,.018,1)]),w,96,plank=True); lathe('post',[(.0085,.017),(.0080,.150),(0,.150)],w,32); z=.0183; R=rng('sr')
    for i,c in enumerate(C):
        r=.050-.0058*i; h=.0098; q=.0100; o=lathe(f'ring{i}',[(q+(r-q)/2+((r-q)/2)*math.copysign(abs(math.cos(t))**.62,math.cos(t)),h+h*math.copysign(abs(math.sin(t))**.72,math.sin(t))) for t in np.linspace(-pi/2,3*pi/2,40)],c,88,(R.normal(0,.0006),R.normal(0,.0006),z)); movable(f'ring-{i+1}',(0,0,z),o); z+=2*h+.0002
    o=lathe('ball',smoothprof([(0,.0,1),(.008,.0,1),(.0155,.006),(.0185,.016),(.0145,.028),(.006,.034),(0,.035)],8),C[0],56,(0,0,z)); movable('ball',(0,0,z),o)

@model('wooden-building-blocks','Painted wooden building blocks','toy blocks wooden building bricks nursery child castle',yaw=28,pitch=14)
def _():
    w=beech(); r,o_,y,g,bu=[lacquer(n,c) for n,c in(('red','#a3271d'),('orange','#c96a22'),('yellow','#d79a26'),('green','#386b45'),('blue','#24507c'))]; e=.0022; u=.036; R=rng('bb'); j=lambda s=.03:R.normal(0,s)
    def cube(n,x,yy,z,m,s=(1,1,1),a=None): return box(n,(u*s[0],u*s[1],u*s[2]),(x,yy,z+u*s[2]/2),m,e,4,(0,0,j() if a is None else a))
    cube('a',-.055,0,0,r); cube('b',.055,.001,0,bu); cube('c',-.054,0,u,w,a=.05); cube('d',.055,0,u,y); cube('plank',0,0,2*u,w,(4.2,1,.5),a=.012)
    arch=[(-u,0),(-u*.52,0)]+[(-u*.52*math.cos(t),u*.52*math.sin(t)) for t in np.linspace(0,pi,20)][1:-1]+[(u*.52,0),(u,0),(u,u),(-u,u)]; prism('arch',arch,u,g,.0018,3,(0,u/2,2.5*u),(0,0,.02),grain=0); cube('f',-.054,0,2.5*u,o_,a=-.04); lathe('cyl',[(0,0),(u/2-.002,0),(u/2,.002),(u/2,u-.002),(u/2-.002,u),(0,u)],r,64,(.055,0,2.5*u)); prism('roof',[(-u*.98,0),(u*.98,0),(0,u*.95)],u,r,.0022,4,(.0,u/2,3.5*u),(0,0,-.03),grain=0); lathe('cone',[(0,0),(u/2-.002,0),(u/2-.0005,.0012),(.0022,u*1.05),(0,u*1.08)],bu,56,(.055,0,3.5*u)); prism('tri',[(-u/2,0),(u/2,0),(0,u*.8)],u,y,.002,4,(-.054,u/2,3.5*u),(0,0,.06),grain=0)
    cube('l1',-.085,-.075,0,y,a=.6); cube('l2',.02,-.085,0,g,(2,1,.5),a=-.35); lathe('l3',[(0,0),(u/2-.002,0),(u/2,.002),(u/2,u-.002),(u/2-.002,u),(0,u)],o_,64,(.095,-.07,u/2),(0,pi/2,.9)); prism('l4',arch,u,bu,.0018,3,(-.025,-.115,0),(0,0,.25),grain=0)
    k=u/2; cube('l5',-.02,-.052,0,r,a=1.1)
