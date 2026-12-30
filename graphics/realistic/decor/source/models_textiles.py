"""Rugs, curtains, blinds and cushions."""
from kit import *

def fringe(W,H,m,step=.007,L=(.05,.068),key='fringe',r=1.0,z=.0055):
    R=rng(key); V=[];F=[];U=[]
    for s in(-1,1):
        x=-W/2+.004
        while x<W/2-.004:
            l=R.uniform(*L); dx=R.normal(0,.008); q=curve([(x,s*(H/2-.004),z),(x+dx*.3,s*(H/2+.012),z),(x+dx*.7,s*(H/2+l*.6),.0025),(x+dx,s*(H/2+l),.002)],3); rs=[t*r for t in(.0016,.0019,.0021,.0016,.0015,.0017,.0019,.0022,.0024,.0026)]; b=len(V)
            for i,p in enumerate(q):
                for k in range(5): t=tau*k/5; V.append((p[0]+rs[i]*math.cos(t),p[1],max(.0002,p[2]+rs[i]*math.sin(t))))
            for i in range(len(q)-1):
                for k in range(5): f=[b+i*5+k,b+i*5+(k+1)%5,b+i*5+5+(k+1)%5,b+i*5+5+k]; F.append(f if s<0 else f[::-1]); u=[(x+k*.002,i*.007),(x+k*.002+.002,i*.007),(x+k*.002+.002,i*.007+.007),(x+k*.002,i*.007+.007)]; U.append(u if s<0 else u[::-1])
            x+=R.uniform(.9,1.1)*step
    return obj('fringe',V,F,m,U)
def steps(n,e): return [0,e*.1,e*.3,e*.6]+list(np.linspace(e,1-e,n))+[1-e*.6,1-e*.3,1-e*.1,1]
def slab(name,W,H,m,T=.009,wob=.0025,nx=60,ny=84):
    """A rug lying on the floor: soft rounded edge, slight waves. Picture UVs."""
    a,b=steps(nx,.008/W),steps(ny,.008/H)
    def top(u,v):
        x,y=(u-.5)*W,(v-.5)*H; k=min(1,min(W/2-abs(x),H/2-abs(y))/.008); return (x+.004*math.sin(5*y),y+.003*math.sin(4*x),wob*(1+math.sin(3.1*x+1.7*y)*math.sin(2.3*y+.4))+T*(.15+.85*math.sqrt(max(0,1-(1-k)**2))))
    g=lambda q,l:l[round(q*(len(l)-1))]; return sheet(name,lambda u,v:top(g(u,a),g(v,b)),len(a)-1,len(b)-1,m,lambda u,v:(g(u,a),g(v,b)))
def pile_normal(key,nx,ny,k=1.0,row=0):
    n=1024; h=noise(key,.9,n,lo=24)+.5*noise(key+'c',1.6,n,lo=6); y=np.arange(n)
    if row: h=h+row*np.sin(tau*y*128/n)[:,None]
    return np.tile(h2n(h,k*.28),(-(-ny//n),-(-nx//n),1))[:ny,:nx]
def canvas(W,H,nx):
    ny=round(nx*H/W); y,x=np.mgrid[0:ny,0:nx]; return nx,ny,(x+.5)/nx*W-W/2,(y+.5)/ny*H-H/2
def cell(a,p): return (a+p/2)%p-p/2

@model('persian-rug','Hand-knotted Persian-style rug','rug carpet persian oriental wool living bedroom',yaw=35,pitch=42)
def _():
    W,H=1.6,2.3; nx,ny,X,Y=canvas(W,H,1408); q=.0032; X=np.round(X/q)*q; Y=np.round(Y/q)*q; ax,ay=abs(X),abs(Y); e=np.minimum(W/2-ax,H/2-ay)
    red,navy,cream,rust,teal,gold=[lin(hexc(h)) for h in('#6e1f1c','#1d2840','#cdbb96','#96452c','#41625c','#a5803f')]; c=np.empty((ny,nx,3),np.float32); c[:]=red
    def P(m,k): c[m]=k
    def flower(u,v,s,cols,n=8):
        r=np.hypot(u,v)/s; t=np.arctan2(v,u); P(r<.72+.28*np.cos(n*t),cols[0]); P(r<.50+.18*np.cos(n*t),cols[1]); P(r<.2,cols[2])
    def within(keep,fn): cc=c.copy(); fn(); c[~keep]=cc[~keep]
    field=e>.27; g=.23; ii=np.floor(X/g+.5); u=cell(X,g); v=cell(Y+g/2*(ii%2),g); P(field&(abs(u-.03*np.sin(Y*tau/g))<.0045),gold); P(field&(abs(v-.03*np.sin(X*tau/g))<.003),teal)
    within(field,lambda:(flower(u,v,.052,(cream,rust,navy)),flower(cell(X+g/2,g),cell(Y+g/2*(ii%2)+g/2,g),.032,(teal,gold,red),6)))
    r=np.hypot(X/.40,Y/.62); t=np.arctan2(Y/.62,X/.40); lobe=1+.07*np.cos(16*t); P(r<lobe,cream);P(r<lobe*.965,navy); med=r<lobe*.93; k=.12; within(med,lambda:flower(cell(X,k),cell(Y,k),.032,(rust,cream,red),6))
    P(r<.56*lobe,gold);P(r<.53*lobe,red); flower(X,Y*.8,.17,(cream,teal,gold),12); flower(X,Y*.8,.09,(red,cream,navy),8)
    for sx in(-1,1):
        for sy in(-1,1): dx,dy=X-sx*(W/2-.27),Y-sy*(H/2-.27); r=np.hypot(dx/.34,dy/.46); z=field&(r<1+.05*np.cos(14*np.arctan2(dy,dx))); P(z,cream); P(z&(r<.93),teal); within(z&(r<.9),lambda:flower(cell(X,.1),cell(Y,.1),.027,(cream,rust,navy),6))
    def band(a,b,k): P((e>=a)&(e<b),k)
    for a,b,k in((0,.27,navy),(0,.018,red),(.018,.026,cream),(.245,.27,gold),(.252,.262,red),(.066,.074,cream),(.2,.208,cream)): band(a,b,k)
    along=np.where(W/2-ax<H/2-ay,Y,X); p=.115; within((e>=.076)&(e<.198),lambda:(P(abs(e-.137-.022*np.sin(along*tau/p))<.003,gold),flower(cell(along,p),e-.137,.045,(rust,cream,gold)),flower(cell(along+p/2,p),e-.137,.026,(teal,cream,red),6)))
    for a in(.046,.227): within(abs(e-a)<.016,lambda:flower(cell(along,.04),e-a,.013,(gold,cream,red),4))
    ab=np.resize(noise('abrash',2.2,2048,sx=.15,sy=1),(2048,2048))[:ny,:nx]; kn=rng('knot').normal(0,1,(ny//5+2,nx//5+2)); kn=np.kron(kn,np.ones((5,5)))[:ny,:nx]; f=rng('fibre').normal(0,1,(ny,nx)); wear=np.clip(noise('wear',2.4,2048)[:ny,:nx]-.6,0,1.5)
    c*=(1+.07*ab+.09*kn+.07*f)[...,None]; c=c*(1-.12*wear[...,None])+.12*wear[...,None]*np.array([.36,.29,.2]); m=printed('persian-pile',srgb(c),.95,pile_normal('pile',nx,ny,1,.5))
    slab('pile',W,H,m); fringe(W,H,scan('cotton-fringe','rough_linen',.1,'#cfc0a0'))

@model('kilim-runner','Flatweave kilim runner','rug carpet runner kilim flatweave hallway geometric',yaw=38,pitch=40)
def _():
    W,H=.78,2.4; nx,ny,X,Y=canvas(W,H,768); q=.004; X=np.round(X/q)*q; Y=np.round(Y/q)*q; C=[lin(hexc(h)) for h in('#8c3a28','#24344a','#d5c6a4','#b98237','#4d5f4a','#2a211d')]; c=np.empty((ny,nx,3),np.float32); c[:]=C[2]
    p=.40; v=cell(Y,p); d=abs(X)/.30+abs(v)/.2; ix=np.floor(Y/p+.5).astype(int)%3
    for lim,sh in((1.0,5),(.93,0),(.70,2),(.62,1),(.36,3),(.24,2),(.13,0)):
        z=d<lim
        for k in range(3): c[z&(ix==k)]=C[(sh+(k if sh<2 else 0)*(1 if sh else 1))%5 if sh<2 else sh]
    st=(np.round(abs(X)/.012)%2==0); z=(d>1.06)&(abs(X)<.30); c[z&(abs(cell(Y+p/2,p))<.012)&st]=C[0]
    b=abs(X)>.315; c[b]=C[5]; t=abs(cell(Y,.06))/.03; c[b&(abs(X)<.315+.052*t+.004)]=C[3]; c[abs(X)>.374]=C[0]; e=abs(Y)>H/2-.1; c[e]=C[1]; c[e&(np.round(Y/.02)%3==0)]=C[2]
    kn=np.kron(rng('kk').normal(0,1,(ny//4+1,nx//9+1)),np.ones((4,9)))[:ny,:nx]; row=np.kron(rng('kr').normal(0,1,(ny//4+1,1)),np.ones((4,nx)))[:ny]
    c*=(1+.07*kn+.05*row+.05*rng('kf').normal(0,1,(ny,nx)))[...,None]; yy,xx=np.mgrid[0:ny,0:nx]; h=np.sin(tau*xx/8)*.5+np.sin(tau*(yy/4+.5*(xx//8%2)))*.6+.25*kn
    slab('weave',W,H,printed('kilim-weave',srgb(c),.95,h2n(h,.35)),.0042,.0035,40,110); fringe(W,H,scan('wool-fringe','rough_linen',.1,'#d5c6a4'),.011,(.06,.085),'kf',1.15,.003)

@model('braided-jute-rug','Round braided jute rug','rug carpet round jute braided natural',yaw=30,pitch=40)
def _():
    m=scan('jute','hessian_380',.12,'#a98655',.6,contrast=1.5); R=rng('jute'); w=.021; n=round(.60/w); V=[];F=[];U=[]
    # one spiral of three-strand braid
    pts=[];a=.0
    while True:
        r=.008+w*a/tau
        if r>.60: break
        pts.append((a,r)); a+=.0085/max(r,.02)
    L=[0]
    for (a0,r0),(a1,r1) in zip(pts,pts[1:]): L.append(L[-1]+math.hypot(r1-r0,r0*(a1-a0)))
    for s in range(3):
        ph=s*tau/3; b=len(V); k=5
        for i,(a,r) in enumerate(pts):
            t=L[i]/.052*tau+ph; o=.0062*math.sin(t); z=.0055+.0026*math.sin(2*t)+.0012*math.sin(a*2+r*9); c,sn=math.cos(a),math.sin(a)
            for j in range(k): q=tau*j/k+pi/2; V.append(((r+o+.0056*math.cos(q))*c,(r+o+.0056*math.cos(q))*sn,max(0,z+.0046*math.sin(q))))
        for i in range(len(pts)-1):
            for j in range(k): F.append([b+i*k+j,b+i*k+(j+1)%k,b+i*k+k+(j+1)%k,b+i*k+k+j][::-1]); U.append([(j*.006,L[i]+s*.03),(j*.006+.006,L[i]+s*.03),(j*.006+.006,L[i+1]+s*.03),(j*.006,L[i+1]+s*.03)][::-1])
    print(len(F)*2); obj('braid',V,F,m,U,80)

@model('coir-doormat','Coir doormat with striped border','doormat mat coir entrance hallway',yaw=28,pitch=35)
def _():
    W,H=.75,.45; nx,ny,X,Y=canvas(W,H,1408); e=np.minimum(W/2-abs(X),H/2-abs(Y)); n=2048; f=noise('coir',.7,n,lo=10)[:ny,:nx]; g=noise('coirc',2.,n)[:ny,:nx]; c=np.ones((ny,nx,1))*lin(hexc('#9a6f3e')); wob=e+.0009*f; s=((wob>.028)&(wob<.040))|((wob>.048)&(wob<.053)); c[s]=lin(hexc('#2a211b')); c*=np.clip(1+.26*f+.07*g,.15,2)[...,None]
    m=printed('coir-pile',srgb(c),.95,h2n(f,.55)); slab('pile',W,H,m,.016,.0008,120,80); b=len(PARTS); R=rng('coirb'); V=[];F=[];U=[]
    for i in range(7000):
        x,y=R.uniform(-W/2+.002,W/2-.002),R.uniform(-H/2+.002,H/2-.002); a=R.uniform(0,pi); d=.00055; l=R.uniform(.002,.005); dx,dy=R.normal(0,.0016,2); k=len(V); z=.0145; V+=[(x-d*math.cos(a),y-d*math.sin(a),z),(x+d*math.cos(a),y+d*math.sin(a),z),(x+dx,y+dy,z+l+.002)]; F.append((k,k+1,k+2)); U+=[(x/W+.5,y/H+.5)]*3
    obj('bristles',V,F,m,U,180); box('backing',(W-.004,H-.004,.003),(0,0,.0015),plain('rubber','#1a1918',.8),.001,2)

def curtain(name,x0,x1,z0,z1,m,folds,depth=.045,seed='c',gather=None,nv=70,full=2.1,flare=1.0,lining=None):
    """Hanging cloth. gather(v): (centre, width scale) for a tieback."""
    R=rng(seed); ph=R.uniform(-.35,.35,folds+2); am=R.uniform(.75,1.2,folds+2); dr=R.normal(0,1,folds+2); n=folds*18
    def f(u,v):
        z=z1+(z0-z1)*v; k=u*folds; i=int(min(k,folds-1)); fr=k-i; sm=fr*fr*(3-2*fr); lerp=lambda a:a[i]*(1-sm)+a[i+1]*sm
        grow=.75+.35*min(1,v*3); t=tau*(k+lerp(ph)*v*.9); c=math.cos(t); y=depth*.5*lerp(am)*grow*(math.copysign(abs(c)**.75,c)); x=x0+(x1-x0)*u+.012*math.sin(2*t)*-1*grow+.012*lerp(dr)*v; y+=.004*math.sin(9*v+i*1.7)*v+.003*math.sin(23*v+u*40)*v
        if gather: cx,ws=gather(v); x=cx+(x-(x0+x1)/2)*ws; y=y*(.55+.45*ws)*1.15
        return (x,y,z+(.003*math.sin(k*2.2)*v))
    w=(x1-x0)*full; h=z1-z0; o=sheet(name,f,n,nv,m,lambda u,v:(u*w,-v*h),sharp=80); mod(o,'SOLIDIFY',thickness=.0022,offset=0)
    sheet(name+'-hem',lambda u,v:(lambda p,q:(p[0],p[1]-math.copysign(.0026,1),p[2]))(f(u,1-.055*v/ (z1-z0)*1.6),0),n,3,m,lambda u,v:(u*w,-h+v*.09),sharp=80); return o,f
def pole(x0,x1,z,m,r=.014,finial=True):
    tube('pole',[(x0+(x1-x0)*i/20,0,z) for i in range(21)],r,m,32)
    for s,x in((-1,x0),(1,x1)):
        if finial: lathe(f'finial{s}',smoothprof([(0,0),(r*1.25,.001),(r*1.25,.010),(r*.75,.014),(r*.8,.02),(r*1.75,.038),(r*1.7,.058),(r*.8,.07),(0,.073)]),m,40,(x,0,z),(0,s*pi/2,0))
def bracket(x,z,m,r=.014,out=.085):
    lathe('bplate',[(0,0),(.026,0),(.027,.001),(.027,.004),(.025,.006),(0,.006)],m,36,(x,out,z-.02),(pi/2,0,0)); tube('barm',curve([(x,out,z-.02),(x,out*.5,z-.026),(x,.008,z-.024),(x,-.004,z-.018)],6),.0055,m,12); tube('bcup',[(x,(r+.004)*math.cos(t),z+(r+.004)*math.sin(t)) for t in np.linspace(pi*.98,tau*1.0,18)],.0042,m,8)

@model('linen-curtains','Pair of linen curtains on an iron pole','curtain drapes linen window pole eyelet',yaw=22,pitch=6)
def _():
    i=black(); L=linen('#c9bda6','linen-flax'); z=2.30; pole(-1.0,1.0,z,i)
    for s in(-1,0,1): bracket(s*.97 if s else 0,z,i)
    for s in(-1,1):
        a,b=sorted((s*.93,s*.42)); o,f=curtain(f'curtain{s}',a,b,.02,z+.045,L,8,.085,f'lin{s}',flare=1)
        for k in range(16):
            u=(k+.5)/16; p=f(u,.0195); q=lathe(f'eyelet{s}{k}',[(.0165,-.0032),(.0225,-.0028),(.0245,0),(.0225,.0028),(.0165,.0032),(.0150,0),(.0165,-.0032)],steel(),28); A=Vector(f(u+.004,.0195)); B=Vector(f(u-.004,.0195)); t=(A-B).normalized(); q.matrix_world=Matrix.Translation((p[0],p[1]*.0,z))@Matrix.Rotation(pi/2,4,'Y')

@model('velvet-curtain','Tied-back velvet curtain','curtain drapes velvet tieback brass window formal',yaw=20,pitch=6)
def _():
    v=scan('green-velvet','velour_velvet',tint='#1f3b30',contrast=1.2,rough=.9); b=brass_old(); z=2.35; pole(-.45,.75,z,b,.017); [bracket(x,z,b,.017,.10) for x in(-.41,.71)]
    def g(t):
        k=math.exp(-((t-.60)/(.30 if t<.6 else .16))**2); return (.15-.33*k**1.2,1-.80*k)
    o,f=curtain('curtain',-.38,.68,.015,z-.028,v,11,.085,'vel',g,nv=96)
    for k in range(12): 
        u=k/11; p=f(u,0); tube(f'ring{k}',[(p[0],.0225*math.cos(t),z-.0045+.0225*math.sin(t)) for t in np.linspace(0,tau,28,endpoint=False)],.0022,b,8,True); tube(f'hook{k}',curve([(p[0],0,z-.026),(p[0],p[1]*.5,z-.034),(p[0],p[1],z-.04)],4),.0013,b,6)
    c=.15-.33; zt=z-.028-(z-.043)*.60; go=scan('gold-rope','rough_linen',.04,'#a8843f',contrast=1.6)
    P=[(c+.128*math.cos(t),.062*math.sin(t)-.0,zt-.03*math.cos(t)) for t in np.linspace(0,tau,60,endpoint=False)]
    for s in range(3): tube(f'rope{s}',[(p[0]+.0065*math.cos(i*.62+s*tau/3)*math.cos(i/60*tau),p[1]+.0065*math.cos(i*.62+s*tau/3)*math.sin(i/60*tau),p[2]+.0065*math.sin(i*.62+s*tau/3)) for i,p in enumerate([(c+.128*math.cos(t),.066*math.sin(t),zt-.03*math.cos(t)) for t in np.linspace(0,tau,200,endpoint=False)]) ],.0058,go,7,False)
    tx,ty,tz=c-.05,-.072,zt-.005; tube('cord',curve([(tx,ty,tz),(tx-.008,ty-.012,tz-.04),(tx-.01,ty-.012,tz-.11)],6),.0045,go,10); lathe('tassel-head',smoothprof([(.004,0),(.013,-.004),(.017,-.016),(.013,-.028),(.012,-.032),(.017,-.036)][::-1]),go,28,(tx-.01,ty-.012,tz-.105))
    R=rng('tas')
    for k in range(80): t=k*2.4; r=.015*math.sqrt((k+.5)/80); tube(f'th{k}',curve([(tx-.01+r*math.cos(t),ty-.012+r*math.sin(t),tz-.138),(tx-.01+r*1.35*math.cos(t),ty-.012+r*1.35*math.sin(t),tz-.18),(tx-.01+r*1.3*math.cos(t)+R.normal(0,.001),ty-.012+r*1.3*math.sin(t),tz-.225+R.normal(0,.002))],3),.0011,go,5)
    lathe('hook-plate',smoothprof([(0,0),(.022,0,1),(.022,.004),(.012,.009),(0,.010)]),b,36,(c-.17,.10,zt+.03),(pi/2,0,0)); tube('hook',curve([(c-.17,.092,zt+.03),(c-.17,.04,zt+.025),(c-.165,.0,zt+.03),(c-.15,-.015,zt+.045)],6),.0045,b,12)

@model('roman-blind','Striped linen roman blind','blind roman window linen stripe ticking',yaw=28,pitch=4)
def _():
    W,Z=.95,1.3; m=scan('ticking-stripe','rough_linen',.27,'#e4dcca',over=None); n=1024; a=lin(np.asarray(Image.open(MADE/'ticking-stripe_c.jpg'),np.float32)/255); x=np.arange(n)/n*.27; p=.045; d=cell(x,p); k=((abs(d)<.0042)|(abs(abs(d)-.0085)<.0011)).astype(np.float32); k=np.convolve(k,np.ones(3)/3,'same')[None,:,None]; MATS.pop('ticking-stripe')
    a=a*(1-k)+k*a*np.array([.16,.26,.42]); m=material('ticking-stripe-linen',.27,maps={'color':save(srgb(a),'tick_c'),'normal':MADE/'ticking-stripe_n.jpg','arm':MADE/'ticking-stripe_o.jpg'})
    P=[(0,Z-.004),(-.022,Z-.004),(-.024,Z-.03)]; z=Z-.03; zz=.52
    for i in range(12): P.append((-.024-.0015*math.sin(i/12*pi),Z-.03-(Z-.03-zz)*(i+1)/12))
    for k in range(4):
        o=.011*(k+1); zb=zz-.115-.032*k*0-.018*k; P+=[(-.028-o*.8,zz-.03),(-.034-o,zz-.07),(-.032-o,zb),(-.026-o*.8,zb-.007),(-.021-o*.7,zb),(-.022-o*.6,zz-.05)]
    P+=[(-.028-.05,zz-.05),(-.034-.052,zz-.12),(-.03-.05,zz-.205)]
    q=curve([(a,b,0) for a,b in P],5); L=[0]
    for a_,b_ in zip(q,q[1:]): L.append(L[-1]+math.dist(a_,b_))
    N=len(q)-1; nu=40; o=sheet('cloth',lambda u,v:((u-.5)*W*(1+.0025*math.sin(v*30)),q[round(v*N)][0]-.0022*math.sin(u*7+v*11)-.0016*math.sin(u*19)*v,q[round(v*N)][1]-.004*v*math.sin(pi*u)-.0025*v*math.sin(u*13)),nu,N,m,lambda u,v:(u*W,-L[round(v*N)])); mod(o,'SOLIDIFY',thickness=.0018,offset=0)
    box('headrail',(W-.004,.022,.03),(0,-.008,Z-.02),white(),.002); box('bottom-bar',(W-.03,.006,.022),(0,-.0765,zz-.19),m,.002); c=cord('#e3ddd0'); tube('cord',curve([(W/2-.03,-.028,Z-.03),(W/2+.004,-.03,Z-.06),(W/2+.006,-.022,Z-.4),(W/2+.006,-.02,.42)],8),.0011,c,6)
    lathe('acorn',smoothprof([(0,0),(.006,.002),(.0075,.012),(.004,.026),(.002,.028)]),oak(),24,(W/2+.006,-.02,.395))

@model('wooden-venetian-blind','Wooden venetian blind','blind venetian slats wood window',yaw=30,pitch=4)
def _():
    W,Z=.9,1.2; w=scan('basswood','white_oak_veneer',.5,'#8a5a34',.9,contrast=1.1,rough=.8); R=rng('ven'); tape=linen('#b59c78','ladder-tape'); n=26; t=.55
    box('valance',(W+.03,.012,.07),(0,-.040,Z-.035),w,.003); [box(f'ret{s}',(.012,.045,.07),(s*(W/2+.009),-.018,Z-.035),w,.003) for s in(-1,1)]; box('headrail',(W-.01,.046,.038),(0,0,Z-.022),white(),.002)
    zs=[Z-.075-i*.0405 for i in range(n)]; sl=[]
    for i,z in enumerate(zs):
        o=box(f'slat{i}',(W,.05,.0028),(0,0,z),w,.0011,2,(t+R.normal(0,.02),R.normal(0,.0012),0),0); sl.append(o)
    b=box('bottom-rail',(W,.05,.016),(0,0,zs[-1]-.045),w,.004)
    for x in(-.32,.32):
        for s in(-1,1): sheet(f'tape{x}{s}',lambda u,v:(x+(u-.5)*.024,s*.0265*math.cos(.25)+.0012*math.sin(v*60),Z-.04+(zs[-1]-.045-Z+.04)*v),3,120,tape,lambda u,v:(u*.024,v*1.1),.0009)
        for i,z in enumerate(zs): box(f'rung{x}{i}',(.006,.052,.0007),(x,0,z-.0022),tape,0,rot=(t,0,0))
    c=cord('#a98d66')
    for k,x in enumerate((.36,.375)): tube(f'cord{k}',curve([(x,-.03,Z-.06),(x,-.036,Z-.3),(x+.003,-.034,.32+.05*k)],8),.0011,c,6); lathe(f'tassel{k}',smoothprof([(0,0),(.006,.002),(.008,.014),(.004,.03),(.002,.032)]),w,24,(x+.003,-.034,.29+.05*k))
    tube('wand',[(-.38,-.034,Z-.06),(-.38,-.036,Z-.62)],.0045,w,8)

def seampipe(o,m,r=.0032,step=1):
    P=[Vector(p) for p in seam_path(o)][::step]; k=len(P); P=[(P[i-1]+P[i]*2+P[(i+1)%k])/4 for i in range(k)]; return tube('piping',P,r,m,10,True)
def stand(objs,h,lean=.30,yaw=0):
    """Prop a cushion upright, leaning back, and rest it on the ground."""
    spin(objs,Matrix.Rotation(yaw,4,'Z')@Matrix.Rotation(pi/2-lean,4,'X')); 
@model('velvet-cushion','Velvet cushion with piping','cushion pillow velvet sofa bed piping',yaw=22,pitch=12)
def _():
    m=scan('rust-velvet','velour_velvet',tint='#8f3f22',contrast=1.25); o=pillow('cushion',.50,.50,m,11,34,n=48); p=seampipe(o,m); stand([o,p],.5)
@model('linen-cushions','Two stacked linen cushions','cushion pillow linen striped sofa pair',yaw=25,pitch=14)
def _():
    a=linen('#d8cdb7','linen-oat'); b=scan('indigo-linen','rough_linen',tint='#33455c',contrast=1.2); o=pillow('cushion-a',.50,.50,a,8,34,n=44,seed=1); o.data.update(); q=pillow('cushion-b',.45,.45,b,9,34,n=44,seed=5)
    dz=lambda o:min(v.co.z for v in o.data.vertices); q.matrix_world=Matrix.Translation((.02,-.01,-dz(q)-dz(o)+max(v.co.z for v in o.data.vertices)*.80))@Matrix.Rotation(.35,4,'Z'); o.matrix_world=Matrix.Translation((0,0,-dz(o)))
@model('tufted-lumbar-cushion','Woven lumbar cushion with tassels','cushion pillow lumbar woven tassel boho',yaw=20,pitch=12)
def _():
    n=1024; W,H=.60,.35; m0=scan('handloom','hessian_380',.27,'#d9ccb0',.85); a=lin(np.asarray(Image.open(MADE/'handloom_c.jpg'),np.float32)/255); y,x=np.mgrid[0:n,0:n]/n; bl,ru=lin(hexc('#2b2a2c')),lin(hexc('#8e4a2e'))
    zig=abs(cell(y+.055*abs(cell(x*6,1))*2,.25)); k=(zig<.018); a[k]=a[k]*.25+bl*.6; k=abs(cell(y+.125,.25))<.006; a[k]=a[k]*.3+ru*.7; MATS.pop('handloom'); m=material('handloom-woven',.30,maps={'color':save(srgb(a),'handloom2_c'),'normal':MADE/'handloom_n.jpg','arm':MADE/'handloom_o.jpg'})
    o=pillow('cushion',W,H,m,9,34,n=54); S=[Vector(p) for p in seam_path(o)]; k=len(S); y_=scan('tassel-yarn','rough_linen',.1,'#cdbd9b'); ny=max(8,round(54*H/W)); T=[o]
    for i,c in enumerate((0,54,54+ny,108+ny)):
        p=S[c%k]; d=Vector((p.x,p.y,0)).normalized(); R=rng(i); T.append(ball(f'knot{i}',.0085,p+d*.006,y_,20))
        for j in range(26): t=j*2.4; r=.0085*math.sqrt((j+.5)/26); e=Vector((-d.y,d.x,0)); q=lambda s,g:p+d*(.010+s)+e*(r*g*math.cos(t))+Vector((0,-.0,r*g*math.sin(t))); T.append(tube(f't{i}{j}',curve([q(0,.6),q(.02,1.1),q(.055+R.normal(0,.003),1.5)],3),.0012,y_,5))
    stand(T,H)
