"""Doors, windows, radiators, switches and hooks."""
from kit import *
X=(pi/2,0,0)
def paint(c='#e9e6de',n='satin-paint'):
    """Brushed satin paint: faint strokes along the wood, small runs and dust nibs."""
    if n in MATS: return MATS[n]
    k=1024; s=.7*blurred(n+'s',1.6,150)+.3*blurred(n+'t',5,260); nib=np.clip(blurred(n+'n',1.6,1.6)-3.3,0,1); g=blurred(n+'g',90,140); return put(n,.6,lin(hexc(c))*(1+.012*s+.02*g)[...,None],.30*s+3*nib,.36+.03*s+.03*g,1)
def panel(name,w,h,loc,m,t=.012,field=.045,y=0):
    """Raised and fielded panel with a sunk edge, both faces."""
    k=[]
    for s in(-1,1):
        a=(w/2,h/2); b=(w/2-field,h/2-field); V=[(sx*q[0],s*d,sz*q[1]) for q,d in((a,t*.32),(b,t*.86),((b[0]-.003,b[1]-.003),t)) for sx,sz in((-1,-1),(1,-1),(1,1),(-1,1))]; F=[(r*4+i,r*4+(i+1)%4,r*4+4+(i+1)%4,r*4+4+i) for r in range(2) for i in range(4)]+[(8,9,10,11)]; F=F if s<0 else [f[::-1] for f in F]; k.append(place(obj(f'{name}{s}',V,F,m,None,20),loc))
    return k
def ogee(name,w,h,loc,m,s=1):
    """Moulding round an opening of w by h, on the face that looks toward -Y (s=1) or +Y."""
    p=[(-.013,.0),(-.013,.003),(-.009,.0045),(-.006,.009),(-.002,.011),(.0,.011),(.0,.0)]; return frame(name,w,h,p,m,loc,(0,0,0 if s>0 else pi))
def knob(name,loc,s,b):
    k=[lathe(name,smoothprof([(0,0,1),(.026,0,1),(.027,.002),(.024,.006),(.012,.009),(.0085,.014),(.0085,.024),(.014,.031),(.0245,.042),(.0265,.052),(.022,.061),(.010,.066),(0,.067)],6),b,64,loc,(pi/2*s,0,0))]; return k

@model('panelled-interior-door','Six-panel interior door with frame','door interior panelled painted frame architrave brass knob',yaw=24,pitch=4)
def _():
    p=paint(); b=brass_old(); W,H,T=.762,1.981,.035; z0=.006; R=rng('door'); D=[]
    st=.108; mid=.10; rails=[(z0,.20),(.80,.155),(1.50,.095),(H+z0-.108,.108)]  # bottom, lock, frieze, top
    k=mark()
    for s in(-1,1): box(f'stile{s}',(st,T,H),(s*(W/2-st/2),0,z0+H/2),p,.0012)
    for i,(z,h) in enumerate(rails): box(f'rail{i}',(W-2*st,T-.0004,h),(0,0,z+h/2),p,.0008,grain=0)
    ow=(W-2*st-mid)/2
    for i in range(3):
        lo=rails[i][0]+rails[i][1]; hi=rails[i+1][0]; box(f'muntin{i}',(mid,T-.0004,hi-lo),(0,0,(lo+hi)/2),p,.0008)
        for s in(-1,1):
            c=(s*(mid/2+ow/2),0,(lo+hi)/2); panel(f'panel{i}{s}',ow+.004,hi-lo+.004,c,p,.0125)
            ogee(f'og{i}{s}',ow-.026,hi-lo-.026,(c[0],-.0065,c[2]),p); ogee(f'ob{i}{s}',ow-.026,hi-lo-.026,(c[0],.0065,c[2]),p,-1)
    zk=.94; knob('knob-f',(W/2-.062,-T/2,zk),1,b); knob('knob-b',(W/2-.062,T/2,zk),-1,b)
    for s in(-1,1): lathe(f'escutcheon{s}',smoothprof([(0,0,1),(.0145,0,1),(.015,.0015),(.012,.003),(0,.0032)]),b,40,(W/2-.062,-s*T/2,zk-.075),(s*pi/2,0,0)); prism(f'keyhole{s}',circ(.0032,16,0,.004)[-2:]+circ(.0032,16,0,.004)[:10]+[(-.0022,-.007),(.0022,-.007)],.0004,plain('slot-shadow','#0c0b0a',.9),0,1,(W/2-.062,-s*(T/2+.0031),zk-.075),(0,0,0 if s>0 else pi))
    box('latch-plate',(.0012,.022,.12),(W/2+.0002,0,zk-.02),b,.0004); box('latch',(.009,.010,.016),(W/2+.004,0,zk),b,.003)
    door=since(k); hx=-W/2-.0015; hy=-T/2-.003
    for i,z in enumerate((.20,1.0,1.76)):
        q=lathe(f'pin{i}',[(0,-.054),(.0035,-.054),(.0055,-.050)]+[(.0055,-.0302),(.005,-.0300),(.005,-.0297),(.0055,-.0295),(.0055,.0295),(.005,.0297),(.005,.0300),(.0055,.0302)]+[(.0055,.050),(.0035,.054),(0,.054)],b,24,(hx,hy,z)); box(f'leaf{i}',(.003,.030,.10),(hx,-.003,z),b,.0005)
    movable('door',(hx,hy,z0),door)
    fw,fd=.032,.118
    for s in(-1,1): box(f'jamb{s}',(fw,fd,H+.012),(s*(W/2+.003+fw/2),.026,(H+.012)/2),p,.0012); box(f'stop{s}',(.013,.034,H+.006),(s*(W/2+.003-.0065),T/2+.0195,(H+.006)/2),p,.0015)
    box('head',(W+.006+2*fw,fd,fw),(0,.026,H+.012+fw/2),p,.0012,grain=0); box('stop-head',(W+.006,.034,.013),(0,T/2+.0195,H+.012-.0065),p,.0015,grain=0)
    prof=[(0,0),(0,.010),(.003,.0125),(.010,.0125),(.014,.0155),(.030,.017),(.044,.019),(.050,.022),(.060,.022),(.064,.019),(.066,.015),(.066,0)]; iw,ih=W+.018,H+.018
    # architrave: two uprights with mitred tops and a mitred head, front and back
    for f,yy in((1,-.033),(-1,.085)):
        n=len(prof); g=[]
        for s in(-1,1):
            V=[(s*(iw/2+a),-c,zz if not zz else ih+a) for zz in(0,1) for a,c in prof]; F=[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)]; F=F if s>0 else [q[::-1] for q in F]; g.append(obj(f'arch{f}{s}',V,F,p,None,30))
        V=[(e*(iw/2+a),-c,ih+a) for e in(-1,1) for a,c in prof]; F=[(i,(i+1)%n,n+(i+1)%n,n+i)[::-1] for i in range(n)]; o=obj(f'arch-top{f}',V,F,p,None,30); o['grain']=0; g.append(o)
        for o in g: bm=bmesh.new(); bm.from_mesh(o.data); bmesh.ops.recalc_face_normals(bm,faces=bm.faces); c=sum((v.co for v in bm.verts),Vector())/len(bm.verts); fc=max(bm.faces,key=lambda q:q.calc_area()*(q.normal.y**2)); [q.normal_flip() for q in list(bm.faces)] if fc.normal.y>0 and fc.calc_center_median().y<-.005 else None; bm.to_mesh(o.data); bm.free()
        spin(g,Matrix.Translation((0,yy,0))@Matrix.Rotation(0 if f>0 else pi,4,'Z'))

@model('sash-window','Painted wooden sash window','window sash wooden georgian glass sill house',yaw=26,pitch=4)
def _():
    p=paint('#ebe8e0'); b=brass_old(); g=glass(); W,H=.86,1.42; z0=.06; c=.036
    def sash(n,y,zb,h,horns):
        k=mark(); w=W-.004; sb=.046; top=.036 if horns else .046; bot=.070 if not horns else .036; t=.040
        for s in(-1,1): box(f'{n}st{s}',(sb,t,h),(s*(w/2-sb/2),y,zb+h/2),p,.001)
        box(n+'bot',(w-2*sb,t,bot),(0,y,zb+bot/2),p,.001,grain=0); box(n+'top',(w-2*sb,t,top),(0,y,zb+h-top/2),p,.001,grain=0); iw,ih=w-2*sb,h-top-bot; zc=zb+bot+ih/2
        def bar(nm,a,d):
            pr=[(-.003,-.018),(-.0085,-.004),(-.0085,.002),(-.0035,.004),(-.0035,.017),(.0035,.017),(.0035,.004),(.0085,.002),(.0085,-.004),(.003,-.018)]; o=tube(nm,[a,d],1.0,p,section=pr if 0 else [(q[1],q[0]) for q in pr] if abs(a[0]-d[0])<1e-6 else [(q[0],q[1]) for q in pr]); return o
        for x in(-iw/6,iw/6): box(f'{n}v{x}',(.0165,.030,ih),(x,y,zc),p,.006,3)
        box(n+'h',(iw,.0302,.0165),(0,y,zc),p,.006,3,grain=0)
        for i in range(3):
            for j in range(2):
                w1,h1=iw/3-.012,ih/2-.012; x=(i-1)*iw/3; z=zc+(j-.5)*ih/2; box(f'{n}g{i}{j}',(w1,.003,h1),(x,y+.004,z),g,0,rot=(0,rng(f'{n}{i}{j}').normal(0,.0006),0)); V=[]
                q=[(x-w1/2,z-h1/2),(x+w1/2,z-h1/2),(x+w1/2,z+h1/2),(x-w1/2,z+h1/2)]; r=[(x-w1/2+.008,z-h1/2+.008),(x+w1/2-.008,z-h1/2+.008),(x+w1/2-.008,z+h1/2-.008),(x-w1/2+.008,z+h1/2-.008)]
                for a,e in((0,0),): obj(f'{n}putty{i}{j}',[(u,y+.0145,v) for u,v in q]+[(u,y+.0058,v) for u,v in r],[(m,4+m,4+(m+1)%4,(m+1)%4) for m in range(4)],p,None,20)
        return since(k)
    mz=z0+H/2; lower=sash('lo',.0,z0,H/2+.018,False); upper=sash('up',.047,mz-.018,H/2+.018,True)
    k=mark()
    for s in(-1,1): m0=mark(); lathe(f'lift{s}',smoothprof([(0,0,1),(.011,0,1),(.010,.003),(.005,.006),(.005,.013),(.010,.018),(.010,.024),(0,.027)]),b,32,(s*.2,-.02,z0+.036),X)
    lathe('catch-base',[(0,0),(.017,0),(.017,.003),(.009,.005),(.009,.010),(0,.011)],b,36,(0,.0,mz+.018)); box('catch-arm',(.052,.011,.005),(.012,.012,mz+.031),b,.002,rot=(0,0,.75)); ball('catch-knob',.006,(-.010,-.010,mz+.035),b,16); movable('lower-sash',(0,0,z0),lower+since(k)); movable('upper-sash',(0,.047,mz-.018),upper)
    for s in(-1,1):
        x=s*(W/2+.0125); box(f'box{s}',(.022,.14,H+.03),(s*(W/2+.012),.03,z0+H/2),p,.001); box(f'bead{s}',(.014,.012,H),(s*(W/2-.0045),-.028,z0+H/2),p,.004); box(f'parting{s}',(.010,.006,H),(s*(W/2-.003),.0235,z0+H/2),p,.0015); box(f'case{s}',(.075,.018,H+.06),(s*(W/2+.0475),-.046,z0+H/2+.01),p,.004)
        for z in(.72,): tube(f'cord{s}',[(s*(W/2-.0015),.047,mz+.4),(s*(W/2-.0015),.047,z0+H)],.0028,cord('#d8d0bc'),8)
    box('case-top',(W+.21,.022,.085),(0,-.047,z0+H+.055),p,.005,grain=0); box('head',(W+.046,.14,.022),(0,.03,z0+H+.011),p,.001,grain=0); box('sill-in',(W+.24,.115,.026),(0,-.085,z0-.018),p,.009,4,grain=0); box('apron',(W+.17,.014,.055),(0,-.046,z0-.058),p,.004,grain=0); box('sill-out',(W+.05,.15,.045),(0,.095,z0-.028),p,.005,rot=(-.12,0,0),grain=0)

@model('cast-iron-radiator','Cast iron column radiator','radiator heating cast iron column victorian house',yaw=30,pitch=9)
def _():
    m=made('cast-iron-paint','#dcd8cc',.24,0,.35,.012,.04,bump=.016,grain=.012); b=brass_old(); N=9; P=.060; H=.62; D=.142
    for i in range(N):
        x=(i-(N-1)/2)*P; k=mark(); end=i in(0,N-1)
        for j,y in enumerate((-.053,0,.053)): tube(f'col{i}{j}',[(0,y,.085+(H-.155)*t) for t in np.linspace(0,1,16)],[.0165+.0030*(abs(2*t-1)**5) for t in np.linspace(0,1,16)],m,20)
        for z,s in((H-.058,1),(.092,-1)):
            for y in(-.0265,.0265): tube(f'arch{i}{z}{y}',curve([(0,y-.0265,z-.012*s),(0,y-.022,z+.012*s),(0,y,z+.026*s),(0,y+.022,z+.012*s),(0,y+.0265,z-.012*s)],6),.0170,m,16)
            ball(f'hub{i}{z}',.030,(0,0,z+.002*s),m,28,(.88,1.55,1)); lathe(f'boss{i}{z}',[(0,-P/2+.0005),(.0205,-P/2+.0005),(.0225,-P/2+.003),(.0225,P/2-.003),(.0205,P/2-.0005),(0,P/2-.0005)],m,32,(0,0,z),(0,pi/2,0))
        if end:
            for y in(-.050,.050): tube(f'leg{i}{y}',curve([(0,y*.86,.10),(0,y*1.02,.06),(0,y*1.16,.03),(0,y*1.10,.012)],6),[.0165-.006*t for t in np.linspace(0,1,19)],m,18); lathe(f'foot{i}{y}',smoothprof([(0,0,1),(.018,0,1),(.0195,.004),(.016,.010),(.010,.014)]),m,28,(0,y*1.10,0))
        spin(since(k),Matrix.Translation((x,0,0)))
    e=N*P/2
    for s,z in((1,.092),(-1,.092),(1,H-.058),(-1,H-.058)):
        lathe(f'plug{s}{z}',[(0,0),(.021,0),(.0215,.0015),(.0215,.007),(.0195,.009),(0,.009)],b,6 if 0 else 32,(s*e,0,z),(0,s*pi/2,0))
        lathe(f'hex{s}{z}',[(0,.009),(.0125,.009),(.0125,.016),(.0115,.0172),(0,.0172)],b,6,(s*e,0,z),(0,s*pi/2,0),sharp=25)
    for s in(-1,1): tube(f'tail{s}',[(s*(e+.017),0,.092),(s*(e+.052),0,.092)],.009,b,24); tube(f'pipe{s}',[(s*(e+.052),0,.092),(s*(e+.052),0,.002)],.0075,made('copper','#c98d6a',.25,1,.2,.06,.05,scratch=.5),20); lathe(f'valve{s}',smoothprof([(.0085,.058,1),(.0135,.060),(.0145,.070),(.0145,.108),(.0125,.114),(.0125,.120,1),(0,.120,1)]),b,36,(s*(e+.052),0,0)); lathe(f'floor-ring{s}',smoothprof([(.0078,.007),(.017,.006),(.024,.001),(.024,0,1),(.0078,0,1)]),b,36,(s*(e+.052),0,0))
    w=ebony(); lathe('wheel',smoothprof([(0,.120,1),(.010,.120),(.013,.126),(.022,.132),(.0245,.142),(.0215,.152),(.010,.157),(0,.158)]),w,48,(e+.052,0,0),warp=lambda a,r,z,j:(r*(1+.035*math.cos(8*a)*(r>.018))*math.cos(a),r*(1+.035*math.cos(8*a)*(r>.018))*math.sin(a),z)); lathe('cap',smoothprof([(0,.120,1),(.012,.120),(.0145,.126),(.0135,.142),(0,.146)]),b,36,(-e-.052,0,0))

@model('brass-switch-and-socket','Brass light switch and wall socket','switch socket light electrical outlet brass wall plate',yaw=28,pitch=6)
def _():
    b=brass(); bl=made('black-insert','#19191a',.35,0,.1,.02,.03,grain=.05); dk=plain('slot-shadow','#050505',.9); cz=.045
    def plate(x,w): prism(f'plate{x}',rrect(w,.086,.004),.0052,b,.0018,4,(x,0,cz)); [screw(f'sc{x}{s}',(x+s*.030125 if w<.1 else x+s*.0662,-.0050,cz),b,.0034) for s in(-1,1)]
    plate(-.080,.086); prism('rocker-frame',rrect(.0165,.0275,.0015),.0062,bl,.0006,2,(-.080,0,cz)); r=prism('rocker',rrect(.0135,.0245,.001),.0058,b,.0008,3,(-.080,-.0040,cz),(.10,0,0)); movable('rocker',(-.080,-.006,cz),r)
    plate(.052,.146)
    for s in(-1,1):
        x=.052+s*.036; prism(f'insert{s}',rrect(.044,.042,.004),.0066,bl,.001,3,(x,0,cz-.011),holes=[rrect(.0044,.0085,.0003,1,0,.0115),rrect(.0068,.0044,.0003,1,-.0111,-.0098),rrect(.0068,.0044,.0003,1,.0111,-.0098)]); box(f'dark{s}',(.040,.001,.036),(x,-.0053,cz-.011),dk,0)
        prism(f'sw-frame{s}',rrect(.0145,.0195,.0012),.0062,bl,.0005,2,(x,0,cz+.025)); q=prism(f'sw{s}',rrect(.0115,.0165,.0008),.0054,b,.0007,3,(x,-.0042,cz+.025),(-.10*s,0,0)); movable(f'socket-switch-{"left" if s<0 else "right"}',(x,-.006,cz+.025),q); lathe(f'red{s}',[(0,0),(.0013,0),(0,.0002)],plain('on-dot','#b3261c',.4),12,(x,-.0095,cz+.0305),X) if 0 else None
    box('back-box',(.076,.03,.066),(-.080,.0155,cz),steel(),.002); box('back-box2',(.132,.03,.066),(.052,.0155,cz),steel(),.002)

@model('oak-coat-rack','Wall coat rack with iron hooks','coat rack hooks hallway oak iron wall shelf',yaw=26,pitch=8)
def _():
    o=oak(); k=iron(); W=.80; box('board',(W,.022,.125),(0,0,.085),o,.004,4,grain=0); box('shelf',(W+.03,.135,.020),(0,-.055,.200),o,.004,4,grain=0)
    for s in(-1,1): prism(f'bracket{s}',[(0,0),(0,.105)]+[(.105,.105),(.105,.092)]+[(.105-.085*math.sin(t)-.0,.092-.080*(1-math.cos(t))) for t in np.linspace(.0,pi/2,14)],.022,o,.003,3,(s*(W/2-.05)+.011,-.011,.0855),(0,0,-pi/2),grain=2)
    for i in range(5):
        x=(i-2)*.16; y=-.011; prism(f'hp{i}',[(a,b) for a,b in rrect(.024,.086,.0115,8)],.0042,k,.0014,3,(x,y,.075)); [screw(f'hs{i}{q}',(x,y-.0040,.075+q),k,.0042) for q in(-.030,.030)]
        up=curve([(x,y-.004,.080),(x,y-.022,.076),(x,y-.050,.092),(x,y-.066,.122)],8); tube(f'hu{i}',up,[.0052-.0008*t for t in np.linspace(0,1,len(up))],k,14); ball(f'ub{i}',.0092,up[-1],k,22)
        dn=curve([(x,y-.004,.066),(x,y-.016,.050),(x,y-.034,.034),(x,y-.048,.042),(x,y-.050,.058)],8); tube(f'hd{i}',dn,[.0048-.0006*t for t in np.linspace(0,1,len(dn))],k,14); ball(f'db{i}',.0072,dn[-1],k,20)
