"""Decor kit on top of ../../tools/real.py: generated surfaces, turned, swept, framed and sewn parts.
Metres, Z up, the front faces -Y. UVs are in metres divided by each surface's real tile size.
Every shape and picture comes from this code. Blender only applies bevels, cloth and export."""
import fcntl, json, math, os, sys, zlib
from pathlib import Path
import bpy, bmesh
import numpy as np
from mathutils import Vector, Matrix
from PIL import Image, ImageDraw, ImageFilter
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools'))
import real
SIZE = 1024
MADE = Path(os.environ.get('DECOR_CACHE', Path.home() / '.cache/decor-surfaces'))
pi = math.pi; tau = 2 * pi
OWN = [False]
def rng(k): return np.random.default_rng(zlib.crc32(str(k).encode()))
# ---------------------------------------------------------------- surfaces
def lin(c): c=np.asarray(c,np.float32); return np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)
def srgb(c): c=np.clip(c,0,1); return np.where(c<=.0031308,c*12.92,1.055*c**(1/2.4)-.055)
def hexc(h): h=h.lstrip('#'); return np.array([int(h[i:i+2],16)/255 for i in (0,2,4)],np.float32)
def noise(key,beta=2.0,n=None,sx=1,sy=1,lo=0):
    """tileable noise, mean 0, sd 1. sx, sy stretch it along x or y."""
    n=n or SIZE; f=np.fft.fftfreq(n)*n; fx=f[None,:]*sx; fy=f[:,None]*sy; r=np.sqrt(fx**2+fy**2); r[0,0]=1
    a=np.where(r<lo,0,r**(-beta/2)); a[0,0]=0
    x=np.fft.ifft2(np.fft.fft2(rng(key).standard_normal((n,n)))*a).real; return ((x-x.mean())/x.std()).astype(np.float32)
def h2n(h,k=1.0):
    dx=(np.roll(h,-1,1)-np.roll(h,1,1))*k; dy=(np.roll(h,-1,0)-np.roll(h,1,0))*k
    n=np.stack([-dx,dy,np.ones_like(h)],-1); n/=np.linalg.norm(n,axis=-1,keepdims=True); return n*.5+.5
def save(a,name,q=92):
    MADE.mkdir(parents=True,exist_ok=True); p=MADE/f'{name}.jpg'; t=MADE/f'{name}.{os.getpid()}.jpg'
    im=a if isinstance(a,Image.Image) else Image.fromarray((np.clip(a,0,1)*255+.5).astype(np.uint8))
    im.convert('RGB').save(t,quality=q,subsampling=0); os.replace(t,p); return str(p)
MATS={}
SHEEN={}
_wire=real._wire
def _wire_sheen(m,tex=None):
    # velvet's pale edge is an optional glTF sheen layer; loaders without it still show the cloth
    _wire(m,tex)
    if m.name in SHEEN:
        I=m.node_tree.nodes['Principled BSDF'].inputs; I['Sheen Weight'].default_value=1; I['Sheen Roughness'].default_value=.35; I['Sheen Tint'].default_value=(*SHEEN[m.name],1)
    if m.name not in CLEAR: # multiply the colour by the crease shading stored on the vertices
        nt=m.node_tree; B=nt.nodes['Principled BSDF'].inputs['Base Color']; at=nt.nodes.new('ShaderNodeVertexColor'); at.layer_name='Color'; mx=nt.nodes.new('ShaderNodeMix'); mx.data_type,mx.blend_type='RGBA','MULTIPLY'; mx.inputs[0].default_value=1
        if B.is_linked: nt.links.new(B.links[0].from_socket,mx.inputs[6])
        else: mx.inputs[6].default_value=B.default_value
        nt.links.new(at.outputs[0],mx.inputs[7]); nt.links.new(mx.outputs[2],B)
real._wire=_wire_sheen
CLEAR=set()
def shade_creases(objs,rays=20,reach=.16):
    """Contact shading per vertex: how much open air each point sees, stored as COLOR_0."""
    from mathutils.bvhtree import BVHTree
    V=[];F=[];b=0
    for o in objs:
        if o.data.materials[0].name in CLEAR or json.loads(o.data.materials[0]['real'])['cutout']: continue
        M=o.matrix_world; V+=[M@v.co for v in o.data.vertices]; F+=[[b+i for i in p.vertices] for p in o.data.polygons]; b=len(V)
    if not F: return
    T=BVHTree.FromPolygons(V,F); a=np.array(V); size=float(np.linalg.norm(np.ptp(a,axis=0))); R=size*reach; low=a[:,2].min(); rg=np.random.default_rng(7); D=rg.normal(size=(rays,3)); D/=np.linalg.norm(D,axis=1,keepdims=True); D=[Vector(d) for d in D]
    for o in objs:
        me=o.data; q=json.loads(me.materials[0]['real']); floor=.72 if q['metal'] or q['cutout'] or me.materials[0].name.startswith(('brass','chrome','steel','galv','gilt','copper')) else .50; att=me.color_attributes.new('Color','FLOAT_COLOR','POINT'); M=o.matrix_world; N=M.to_3x3(); out=np.ones((len(me.vertices),4),np.float32)
        ext=max(o.dimensions) or 1; coarse=max((max((me.vertices[a].co-me.vertices[b].co).length for a,b in p.edge_keys) for p in me.polygons),default=0)>max(.004,.30*ext) # a big flat face can't hold a soft shadow at its corners
        if me.materials[0].name not in CLEAR and not coarse:
            for i,v in enumerate(me.vertices):
                n=(N@v.normal).normalized(); p=M@v.co+n*size*.0012; s=0; w=0
                for d in D:
                    c=d.dot(n); q=d if c>0 else -d; c=abs(c); w+=c; h=T.ray_cast(p,q,R)[3]
                    if h is not None: s+=c*(1-h/R)
                k=1-s/w; out[i,:3]=floor+(1-floor)*min(1,k*1.12)
        att.data.foreach_set('color',out.ravel())
def half(a): return np.asarray(Image.fromarray((np.clip(a,0,1)*255+.5).astype(np.uint8)).resize((512,512),Image.BOX),np.float32)/255 if a.shape[0]>512 else a
def material(name,tile=1.0,**k):
    if k.get('glass') or k.get('emit') or name=='silvered-glass': CLEAR.add(name)
    if name not in MATS: MATS[name]=real.material(name,**k); MATS[name]['tile']=tile
    return MATS[name]
def put(name,tile,c,h,r,nk=1.0,metal=0,nstr=1):
    """Store colour (linear), height (pixels) and roughness as one tiling material."""
    OWN[0]=True; o=np.stack([np.clip(1-.0*r,0,1),np.clip(r,.03,1),np.full_like(r,metal)],-1)
    return material(name,tile,maps={'color':save(srgb(c),name+'_c'),'normal':save(h2n(h,.5*nk),name+'_n'),'arm':save(half(o),name+'_o')},normal=nstr)
def blurred(key,lx,ly,n=1024):
    """Tileable noise with soft blobs lx by ly pixels wide, mean 0, sd 1."""
    f=np.fft.fftfreq(n); g=np.exp(-2*(pi*f*lx)**2)[None,:]*np.exp(-2*(pi*f*ly)**2)[:,None]
    x=np.fft.ifft2(np.fft.fft2(rng(key).standard_normal((n,n)))*g).real; return ((x-x.mean())/x.std()).astype(np.float32)
def wood_field(key,rings=9,wild=1.0,pores=1.0,n=1024):
    """Flat-sawn grain along V. Returns tone (0 early wood, 1 late wood), pores and fine fibre."""
    x=np.mgrid[0:n,0:n][1]/n; fine=.6*blurred(key+'f',.8,70)+.4*blurred(key+'g',2.2,160); lump=1.0+.45*blurred(key+'l',70,400)
    ph=rings*x+wild*(1.25*blurred(key+'a',95,330)+.22*blurred(key+'b',40,230)+.05*blurred(key+'c',9,90))+.05*fine
    t=ph-np.floor(ph); late=np.where(t<.86,(t/.86)**2.2,1-(t-.86)/.14)*np.clip(lump,.25,1.5); p=blurred(key+'p',.55,13); q=np.clip((p-1.25)*1.0,0,1)*(1.15-.8*np.clip(late,0,1)); return np.clip(late,0,1.2),q*pores,fine
SPECIES=dict(walnut=('#6b4a33','#3b2415',15,1.1,.9),oak=('#c49a66','#9a6f40',20,1.0,1.2),pine=('#d9b27a','#bb8850',12,1.2,.25),mahogany=('#7c3b22','#5a2614',18,.6,1.0),ebonised=('#25201c','#17120f',18,.8,1.2),basswood=('#80583a','#644228',18,.7,.6),maple=('#dcc39a','#c9a878',14,.7,.25),teak=('#a8763f','#83552a',16,.8,.8),bamboo=('#cfae74','#ab8246',34,.15,.5))
def wood(name,species,tile=.6,rough=.5,light=None,dark=None,wild=1.0,polish=1.0):
    if name in MATS: return MATS[name]
    a,b,rings,w,po=SPECIES[species]; t,p,d=wood_field(name,rings,w*wild,po); a,b=lin(hexc(light or a)),lin(hexc(dark or b)); k=np.clip(.82*t+.12*d,0,1)[...,None]; c=(a*(1-k)+b*k)*(1+.07*d+.05*blurred(name+'z',60,300))[...,None]; c=c*(1-.42*p)[...,None]
    return put(name,tile,c,-1.5*p*polish+.10*d-.25*t*polish,np.clip(rough-.05*t+.25*p+.03*d,.05,1),.55)
def weave(name,tint,threads=270,tile=.27,slub=1.0,gap=.25,rough=.93,depth=1.0,twill=0,warp=None,over=None,fuzz=1.0,n=None):
    """Woven cloth drawn thread by thread. warp gives the upright threads a second colour."""
    if name in MATS: return MATS[name]
    n=n or SIZE; threads=2*round(threads/2); y,x=(np.mgrid[0:n,0:n]+.5)/n*threads
    wx=.16*slub*noise(name+'wx',2.2,n,sx=.5,sy=5); wy=.16*slub*noise(name+'wy',2.2,n,sx=5,sy=.5); u,v=x+wx,y+wy; i,j=np.floor(u).astype(int)%threads,np.floor(v).astype(int)%threads
    R=rng(name); ti,tj=R.normal(0,1,threads),R.normal(0,1,threads); fx,fy=u-np.floor(u)-.5,v-np.floor(v)-.5
    thick=lambda t,m:(.5-gap*.5)*(1+.13*slub*t+.17*slub*m); sx,sy=noise(name+'sx',1.5,n,sx=.25,sy=9,lo=4),noise(name+'sy',1.5,n,sx=9,sy=.25,lo=4)
    A=np.clip(1-(fx/np.maximum(thick(ti[i],sx),.12))**2,0,1); B=np.clip(1-(fy/np.maximum(thick(tj[j],sy),.12))**2,0,1)
    up=((i+j)%2==0) if not twill else ((i+j)%4<2); ha=np.sqrt(A)*(.55+.45*np.where(up,np.cos(fy*pi)**.5,-np.cos(fy*pi)*.5+.2)); hb=np.sqrt(B)*(.55+.45*np.where(up,-np.cos(fx*pi)*.5+.2,np.cos(fx*pi)**.5))
    top=ha>hb; h=np.maximum(ha,hb); c0,c1=lin(hexc(tint)),lin(hexc(warp or tint)); tone=np.where(top,1+.05*slub*ti[i]+.065*slub*sx,1+.05*slub*tj[j]+.065*slub*sy); f=noise(name+'f',.5,n,lo=40)
    c=np.where(top[...,None],c1,c0)*(tone*(.42+.62*np.clip(h,0,1))*(1+.05*fuzz*f)*(1+.03*noise(name+'g',2.4,n)))[...,None]
    if over: c=over(c,x/threads,y/threads)
    return put(name,tile,c,h*1.6*depth+.12*fuzz*f,np.full((n,n),rough,np.float32)+.04*f*.5,1.0)
def endgrain(name='end-grain',light='#d9b58a',dark='#a8794c'):
    """Sawn log end: growth rings, faint rays and a drying crack. UVs run 0..1 across the disc."""
    if name in MATS: return MATS[name]
    n=512; y,x=(np.mgrid[0:n,0:n]+.5)/n-.5; x=x+.04; y=y-.03; r=np.hypot(x,y); a=np.arctan2(y,x); w=blurred(name+'w',60,60,n); t=(r*(1+.05*w))*20; t=t-np.floor(t); ray=np.clip(np.cos(a*46+3*w),0,1)**8*np.clip(r*3,0,1); crack=np.clip(1-abs((a-.9+.05*w)*r)/.0025,0,1)*(r<.33); k=(t**2.2)[...,None]
    return put(name,0,(lin(hexc(light))*(1-k)+lin(hexc(dark))*k)*(1+.06*ray+.05*noise(name+'f',.8,n)-.75*crack)[...,None],-.3*t-3*crack,np.full((n,n),.62,np.float32),.7)
def velvet(name,tint,tile=.30):
    if name in MATS: return MATS[name]
    n=SIZE; f=noise(name+'f',.5,n,sx=.8,sy=1.6,lo=60); nap=blurred(name+'n',26,60); SHEEN[name]=tuple(float(v) for v in np.clip(lin(hexc(tint))*2.2+.03,0,1)); c=lin(hexc(tint))*(1+.17*f+.045*nap)[...,None]; return put(name,tile,np.clip(c,0,1),.30*f,np.full((n,n),.97,np.float32),.8)
def yarn(name,tint,tile=.05,fibres=1.0,twist=1.0):
    """Twisted fibre for rope, tassels, fringe and braid; strands run along V."""
    if name in MATS: return MATS[name]
    n=512; y,x=np.mgrid[0:n,0:n]/n; f=noise(name+'f',.9,n,sx=.35,sy=9,lo=6); s=np.sin(tau*(5*x+9*y)+.5*f); c=lin(hexc(tint))*np.clip(1+.16*fibres*f+.13*twist*s,.2,2)[...,None]; return put(name,tile,c,1.2*twist*s+.7*f*fibres,.93+.02*f,1.0)
def sand(name,tint,tile=.02):
    if name in MATS: return MATS[name]
    n=512; f=noise(name+'f',.4,n,lo=50); c=lin(hexc(tint))*np.clip(1+.22*f,.3,1.8)[...,None]; return put(name,tile,c,.8*f,np.full((n,n),.95,np.float32),1)
def travertine(name,tint='#cdb995',tile=.5):
    if name in MATS: return MATS[name]
    n=1024; y=np.mgrid[0:n,0:n][0]/n; w=noise(name+'w',2.6,n,sx=2.5,sy=.8); band=noise(name+'b',1.5,n,sx=9,sy=.5); p=noise(name+'p',1.0,n,sx=2.6,sy=1,lo=9)+.7*np.clip(band,-1,2); pit=np.clip((p-2.2)*1.2,0,1); f=noise(name+'f',1.1,n,lo=10)
    c=lin(hexc(tint))*(1+.10*band+.07*w+.035*f)[...,None]*np.array([1,1,1]); c=c*(1-pit[...,None]*.62)+0*c; return put(name,tile,c,-5*pit+.12*f,np.clip(.42+.45*pit+.03*f,0,1),.8)
def slate(name,tint='#34373b',tile=.5):
    if name in MATS: return MATS[name]
    n=1024; a=noise(name+'a',2.4,n); st=np.round(a*2.2+.35*noise(name+'e',1.6,n,lo=4)); f=noise(name+'f',1.0,n,lo=8); c=lin(hexc(tint))*(1+.10*a+.09*f+.05*(st%2))[...,None]; from_=st*1.6+.9*a; k=np.fft.rfft2(from_); return put(name,tile,c,from_*1.1+.5*f,np.clip(.62+.05*f,0,1),.6)
def marble(name,base='#e9e6df',vein='#8d8a86',tile=.6,k=1.0):
    if name in MATS: return MATS[name]
    n=1024; w=blurred(name+'w',60,60); g=lambda k,l:blurred(name+k,l,l*1.3)+.16*blurred(name+k+'2',l*.28,l*.28)+.05*blurred(name+k+'3',l*.08,l*.08)
    a,b=g('a',110),g('b',70); v=np.exp(-(abs(a)/.035))*np.clip(.65+.45*w,0,1)+.30*np.exp(-abs(a)/.22)+.35*np.exp(-abs(b)/.02)*np.clip(.4-.6*w,0,1); m=np.clip(k*v+.05*w,0,1)[...,None]
    c=lin(hexc(base))*(1-m)+lin(hexc(vein))*m; return put(name,tile,c*(1+.012*noise(name+'f',.8,n))[...,None],0*a,.16+.03*w,1)
def made(name,color,rough,metal=0,tile=.4,mott=.04,rvar=.06,grain=.0,brush=0,bump=0,scratch=0,spots=None,n=512,glow=None):
    """A generated surface: metal, glaze, enamel, wax or plastic with believable unevenness."""
    if name in MATS: return MATS[name]
    OWN[0]=True; c=lin(hexc(color)); m=noise(name+'m',2.2,n); f=noise(name+'f',.9,n,lo=8)
    v=1+mott*m+mott*.4*f; r=rough+rvar*noise(name+'r',1.8,n)+rvar*.4*f; h=bump*noise(name+'h',2.6,n,lo=3)*8+grain*noise(name+'g',.4,n,lo=30)
    if brush: s=noise(name+'b',.8,n,sx=14,sy=.35); h=h+brush*s; r=r+.05*brush*s; v=v+.02*brush*s
    if scratch:
        R=rng(name+'s'); im=Image.new('L',(n,n)); d=ImageDraw.Draw(im)
        for _ in range(int(260*scratch)):
            x,y=R.uniform(0,n,2); t=R.uniform(0,tau); l=R.exponential(35)+6; x2,y2=x+l*math.cos(t),y+l*math.sin(t); s=int(R.uniform(30,140))
            for ox in (-n,0,n):
                for oy in (-n,0,n): d.line((x+ox,y+oy,x2+ox,y2+oy),fill=s)
        s=np.asarray(im,np.float32)/255; h=h-.05*s; r=r+.16*s; v=v+.03*s
    col=np.clip(v,0,3)[...,None]*c
    if spots: col=spots(col,m,f)
    return material(name,tile,maps={'color':save(srgb(col),name+'_c'),'arm':save(np.stack([np.ones_like(r),np.clip(r,.03,1),np.full_like(r,metal)],-1),name+'_o'),'normal':save(h2n(h,.5),name+'_n')},emit=glow)
def printed(name,img,rough=.6,normal=None,nstr=1,rmap=None,tile=0,metal=0):
    """A one-off picture. img is an sRGB array or PIL image; UVs run 0..1 when tile is 0."""
    if name in MATS: return MATS[name]
    OWN[0]=True; M={'color':save(img,name+'_c')}
    if normal is not None: M['normal']=save(normal,name+'_n')
    if rmap is not None: M['arm']=save(np.stack([np.ones_like(rmap),np.clip(rmap,.03,1),np.full_like(rmap,metal)],-1),name+'_o')
    return material(name,tile,maps=M,rough=rough,normal=nstr)
def plain(name,color,rough=.5,metal=0,emit=None): return material(name,1.0,color=tuple(float(x) for x in lin(hexc(color))),rough=rough,metal=metal,emit=emit)
# stock surfaces
def brass(): return made('brass','#e3c88e',.2,1,.35,.015,.035,scratch=.5)
def brass_old(): return made('brass-aged','#b3935c',.34,1,.3,.12,.09,scratch=1,bump=.006,spots=lambda c,m,f:c*(1-.45*np.clip(m-.9,0,1))[...,None])
def steel(): return made('steel-brushed','#c6c6c4',.3,1,.3,.02,.04,brush=.02,scratch=.15)
def chrome(): return made('chrome','#dcdedf',.06,1,.4,.01,.015,scratch=.2)
def black(): return made('black-powdercoat','#1a1a1b',.48,0,.12,.04,.05,grain=.18)
def white(): return made('white-enamel','#eceae4',.28,0,.5,.012,.04,bump=.008)
def iron(): return made('wrought-iron','#24221e',.55,.0,.25,.15,.1,bump=.05,grain=.25)
def cord(c='#1c1b1a'): return plain('flex-'+c.strip('#'),c,.55)
def walnut(): return wood('walnut','walnut',.45,.42,polish=.6)
def oak(): return wood('oak','oak',.45,.5)
def oak_straight(): return wood('oak-straight','oak',.40,.5,wild=.22)
def pine(): return wood('pine','pine',.5,.55)
def mahogany(): return wood('mahogany','mahogany',.45,.3,polish=.35)
def ebony(): return wood('ebonised-wood','ebonised',.4,.4)
def linen(c='#e6dac2',n='linen'): return weave(n,c,200,.20,n=768)
def glass(c='#ffffff',n='clear-glass',rough=.02): return material(n,1.0,color=tuple(float(x) for x in lin(hexc(c))),rough=rough,glass=True)
def bulb_lit(): return material('bulb-lit',1.0,color=(1,.93,.82),rough=.4,emit=(1,.75,.48,3))
def bulb_off(): return plain('bulb-opal','#f2efe8',.25)
# ---------------------------------------------------------------- geometry
PARTS=[]
def obj(name,V,F,m,uv=None,sharp=38,parent=None):
    """uv: per-vertex list (metres), per-face list of lists, or None for box mapping."""
    me=bpy.data.meshes.new(name); me.from_pydata([tuple(map(float,v)) for v in V],[],[tuple(int(i) for i in f) for f in F]); 
    o=bpy.data.objects.new(name,me); bpy.context.scene.collection.objects.link(o); me.materials.append(m)
    if uv is not None:
        L=me.uv_layers.new(name='UVMap'); t=m['tile'] or 1
        for p in me.polygons:
            for j,li in enumerate(p.loop_indices):
                q=uv[p.index][j] if isinstance(uv[0],(list,tuple)) and isinstance(uv[0][0],(list,tuple)) else uv[me.loops[li].vertex_index]
                L.data[li].uv=(q[0]/t,q[1]/t)
    me.validate(clean_customdata=False); o['uvd']=uv is not None; o['sharp']=sharp
    if parent: o.parent=parent
    PARTS.append(o); return o
def boxuv(o,grain=None):
    me=o.data; m=me.materials[0]; t=m['tile'] or 1; L=me.uv_layers.get('UVMap') or me.uv_layers.new(name='UVMap')
    co=np.array([v.co for v in me.vertices]); ext=np.ptp(co,axis=0); g=int(np.argmax(ext)) if grain is None else grain
    R=rng(o.name); off=R.uniform(0,1,2)
    for p in me.polygons:
        n=p.normal; a=max(range(3),key=lambda i:abs(n[i])); ax=[i for i in range(3) if i!=a]
        if g in ax: ax=[x for x in ax if x!=g]+[g]      # grain runs along V
        s=1 if n[a]>=0 else -1
        for li in p.loop_indices:
            c=me.vertices[me.loops[li].vertex_index].co; L.data[li].uv=(s*c[ax[0]]/t+off[0],c[ax[1]]/t+off[1])
def mod(o,kind,**k):
    m=o.modifiers.new(kind,kind)
    for a,b in k.items(): setattr(m,a,b)
    return o
def bevel(o,w,seg=3,angle=35): return mod(o,'BEVEL',width=w,segments=seg,limit_method='ANGLE',angle_limit=math.radians(angle),harden_normals=False)
def place(o,loc=(0,0,0),rot=(0,0,0)):
    o.matrix_world=Matrix.Translation(loc)@(Matrix.Rotation(rot[2],4,'Z')@Matrix.Rotation(rot[1],4,'Y')@Matrix.Rotation(rot[0],4,'X')); return o
def box(name,size,loc,m,b=.002,seg=3,rot=(0,0,0),grain=None):
    x,y,z=[s/2 for s in size]; V=[(sx*x,sy*y,sz*z) for sx in(-1,1) for sy in(-1,1) for sz in(-1,1)]
    F=[(0,1,3,2),(4,6,7,5),(0,4,5,1),(2,3,7,6),(0,2,6,4),(1,5,7,3)]
    o=obj(name,V,F,m); o['grain']=-1 if grain is None else grain
    if b: bevel(o,min(b,min(size)*.45),seg)
    return place(o,loc,rot)
def smoothprof(pts,n=6):
    """Catmull-Rom through (r,z[, 'c']) points; a third item marks a hard corner."""
    P=[(p[0],p[1]) for p in pts]; C=[len(p)>2 for p in pts]; out=[]
    for i in range(len(P)-1):
        p1,p2=map(np.array,(P[i],P[i+1])); p0=np.array(P[i-1]) if i and not C[i] else 2*p1-p2; p3=np.array(P[i+2]) if i+2<len(P) and not C[i+1] else 2*p2-p1
        if C[i] and C[i+1]: out.append(tuple(p1)); continue
        for k in range(n):
            t=k/n; q=.5*((2*p1)+(p2-p0)*t+(2*p0-5*p1+4*p2-p3)*t*t+(3*p1-p0-3*p2+p3)*t**3); out.append((max(q[0],0),q[1]))
    out.append(P[-1]); return out
def lathe(name,prof,m,seg=64,loc=(0,0,0),rot=(0,0,0),warp=None,sharp=38,sweep=tau,plank=False):
    """Turn (r,z) points, bottom to top on the outside, about Z."""
    full=abs(sweep-tau)<1e-6; V=[];F=[];U=[]; prof=[p for i,p in enumerate(prof) if i==0 or math.dist(p[:2],prof[i-1][:2])>1e-6]
    d=[0]
    for a,b in zip(prof,prof[1:]): d.append(d[-1]+math.dist(a[:2],b[:2]))
    rm=max(p[0] for p in prof); w=tau*rm; T=m['tile'] or 1; w=max(1,round(w/T))*T if m['tile'] and w>T*.6 else w
    n=len(prof)
    for i in range(seg+1):
        a=sweep*i/seg
        for j,p in enumerate(prof):
            r,z=p[0],p[1]; v=(r*math.cos(a),r*math.sin(a),z)
            if warp: v=warp(a,r,z,j)
            V.append(v)
    ix=lambda i,j:((i%seg if full else i)*n+j)
    for i in range(seg):
        for j in range(n-1):
            q=[(i,j),(i+1,j),(i+1,j+1),(i,j+1)]
            if prof[j][0]<1e-6: q=[(i,j),(i+1,j+1),(i,j+1)]
            elif prof[j+1][0]<1e-6: q=[(i,j),(i+1,j),(i,j+1)]
            f=[]; u=[]
            for a,b in q:
                f.append(ix(0,b) if prof[b][0]<1e-6 and full else ix(a,b)); u.append((a/seg*w,d[b]) if m['tile'] else (a/seg,d[b]/d[-1]))
            F.append(f);U.append(u)
    if plank: # cut from a board: grain runs straight across the disc instead of round it
        o=rng(name).uniform(0,1,2); lift=[0]
        for a,b in zip(prof,prof[1:]): lift.append(lift[-1]+(b[1]-a[1]))
        U=[[(V[i][0]+o[0]+.6*V[i][2],V[i][1]+o[1]+.25*V[i][2]) for i in f] for f in F]
    used=sorted({i for f in F for i in f}); mp={u:i for i,u in enumerate(used)}
    return place(obj(name,[V[i] for i in used],[[mp[i] for i in f] for f in F],m,U,sharp),loc,rot)
def tube(name,path,r,m,seg=12,closed=False,caps=True,section=None,twist=0):
    """Sweep a circle (or a 2D section) along points; r may be a list."""
    P=[Vector(p) for p in path]; n=len(P); R=r if hasattr(r,'__len__') else [r]*n
    T=[((P[(i+1)%n] if closed or i<n-1 else P[i])-(P[i-1] if closed or i else P[i])).normalized() for i in range(n)]
    up=Vector((0,0,1)) if abs(T[0].z)<.9 else Vector((0,1,0)); N=(up-T[0]*up.dot(T[0])).normalized(); fr=[]
    for i in range(n):
        if i: N=(T[i-1].rotation_difference(T[i]))@N; N=(N-T[i]*N.dot(T[i])).normalized()
        fr.append((N.copy(),T[i].cross(N)))
    fix=0
    if closed: e=T[-1].rotation_difference(T[0])@N; fix=math.atan2(e.dot(fr[0][1]),e.dot(fr[0][0]))
    sec=section or [(math.cos(tau*k/seg),math.sin(tau*k/seg)) for k in range(seg)]; s=len(sec); V=[];F=[];U=[]; L=[0]
    for i in range(1,n+1): L.append(L[-1]+(P[i%n]-P[i-1]).length)
    per=[0]
    for k in range(s): per.append(per[-1]+math.dist(sec[k],sec[(k+1)%s])*max(R))
    for i in range(n):
        a=-fix*i/n+twist*L[i]; c,sn=math.cos(a),math.sin(a); A,B=fr[i]
        for x,y in sec: x,y=x*c-y*sn,x*sn+y*c; V.append(P[i]+A*(x*R[i])+B*(y*R[i]))
    for i in range(n if closed else n-1):
        for k in range(s): F.append([i*s+k,i*s+(k+1)%s,((i+1)%n)*s+(k+1)%s,((i+1)%n)*s+k]); U.append([(per[k],L[i]),(per[k+1],L[i]),(per[k+1],L[i+1]),(per[k],L[i+1])])
    if caps and not closed:
        F.append(list(range(s))[::-1]); U.append([(sec[k][0]*R[0],sec[k][1]*R[0]) for k in range(s)][::-1]); F.append([(n-1)*s+k for k in range(s)]); U.append([(sec[k][0]*R[-1],sec[k][1]*R[-1]) for k in range(s)])
    return obj(name,V,F,m,U,38 if section else min(100,360/seg+14))
def curve(pts,n=12,closed=False):
    P=[np.array(p,float) for p in pts]; k=len(P); out=[]
    for i in range(k if closed else k-1):
        g=lambda j:P[j%k] if closed else (P[j] if 0<=j<k else (2*P[0]-P[1] if j<0 else 2*P[-1]-P[-2]))
        a,b,c,d=g(i-1),g(i),g(i+1),g(i+2)
        for t in np.linspace(0,1,n,endpoint=False): out.append(tuple(.5*(2*b+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3)))
    if not closed: out.append(tuple(P[-1]))
    return out
def sheet(name,fn,nu,nv,m,uv=None,thick=0,wrapu=False,sharp=60):
    """fn(u,v) to a point, u and v 0..1; uv(u,v) in metres (or 0..1 for pictures)."""
    V=[];q=[]; uv=uv or (lambda u,v:(u,v))
    for j in range(nv+1):
        for i in range(nu+1): V.append(fn(i/nu,j/nv)); q.append(tuple(map(float,uv(i/nu,j/nv))))
    F=[(j*(nu+1)+i,j*(nu+1)+i+1,(j+1)*(nu+1)+i+1,(j+1)*(nu+1)+i) for j in range(nv) for i in range(nu)]
    o=obj(name,V,F,m,q,sharp)
    if wrapu: mod(o,'WELD',merge_threshold=1e-5)
    if thick: mod(o,'SOLIDIFY',thickness=thick,offset=0,use_even_offset=True)
    return o
def prism(name,poly,depth,m,b=.002,seg=3,loc=(0,0,0),rot=(0,0,0),holes=(),grain=None,sharp=38):
    """Extrude an XZ outline toward -Y; its back sits on y=0."""
    bm=bmesh.new(); edges=[]
    for ring in [poly,*holes]:
        vs=[bm.verts.new((x,0,z)) for x,z in ring]; edges+=[bm.edges.new((vs[i],vs[(i+1)%len(vs)])) for i in range(len(vs))]
    if holes: bmesh.ops.triangle_fill(bm,edges=edges,use_beauty=True,use_dissolve=True)
    else: bm.faces.new(list(bm.verts))
    ext=bmesh.ops.extrude_face_region(bm,geom=list(bm.faces)); bmesh.ops.translate(bm,verts=[v for v in ext['geom'] if isinstance(v,bmesh.types.BMVert)],vec=(0,-depth,0))
    bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces)); me=bpy.data.meshes.new(name); bm.to_mesh(me); bm.free()
    o=bpy.data.objects.new(name,me); bpy.context.scene.collection.objects.link(o); me.materials.append(m); o['uvd']=False; o['sharp']=sharp; o['grain']=-1 if grain is None else grain; PARTS.append(o)
    if b: bevel(o,b,seg)
    return place(o,loc,rot)
def frame(name,w,h,prof,m,loc=(0,0,0),rot=(0,0,0)):
    """Mitred rectangular frame. prof: closed (inset from opening outward, forward) loop; w,h is the opening."""
    out=[]
    for side in range(4):
        L=(w if side%2==0 else h); n=len(prof); V=[];U=[];F=[];d=[0]
        for a,b in zip(prof,prof[1:]+prof[:1]): d.append(d[-1]+math.dist(a,b))
        off=rng(name+str(side)).uniform(0,2); H=(h if side%2==0 else w)/2
        for s in(-1,1):
            for x,y in prof: V.append((s*(L/2+x),-y,H+x))
        for i in range(n):
            j=(i+1)%n; F.append((i,j,n+j,n+i)); U.append([(d[i],off-V[i][0]*-1),(d[i+1],off+V[j][0]),(d[i+1],off+V[n+j][0]),(d[i],off+V[n+i][0])])
        o=obj(f'{name}-{side}',V,F,m,U); bm=bmesh.new(); bm.from_mesh(o.data); bmesh.ops.recalc_face_normals(bm,faces=bm.faces); bm.to_mesh(o.data); bm.free()
        o.matrix_world=Matrix.Rotation(-side*pi/2,4,'Y'); out.append(o)
    b=out[0]; M=place(b,loc,rot).matrix_world.copy()
    for s,o in enumerate(out): o.matrix_world=M@Matrix.Rotation(-s*pi/2,4,'Y')
    # an open swept strip has no volume to orient by, so face it away from the profile centre
    cx=sum(p[0] for p in prof)/len(prof); cy=sum(p[1] for p in prof)/len(prof)
    for s,o in enumerate(out):
        H=(h if s%2==0 else w)/2; p=o.data.polygons[max(range(len(o.data.polygons)),key=lambda i:o.data.polygons[i].area)]; c=p.center
        if p.normal.dot(Vector((0,c.y+cy,c.z-H-cx)))<0: o.data.flip_normals()
    return out
def disc(name,r,loc,m,rot=(0,0,0),n=32):
    V=[(0,0,0)]+[(r*math.cos(t),r*math.sin(t),0) for t in np.linspace(0,tau,n,endpoint=False)]; return place(obj(name,V,[(0,1+i,1+(i+1)%n) for i in range(n)],m,[(.5+v[0]/r/2,.5+v[1]/r/2) for v in V]),loc,rot)
def ring(r,n=96,z=0,c=(0,0)): return [(c[0]+r*math.cos(t),c[1]+r*math.sin(t),z) for t in np.linspace(0,tau,n,endpoint=False)]
def circ(r,n=48,cx=0,cz=0): return [(cx+r*math.cos(t),cz+r*math.sin(t)) for t in np.linspace(0,tau,n,endpoint=False)]
def rrect(w,h,r,n=6,cx=0,cz=0):
    out=[]
    for k,(sx,sz) in enumerate(((1,1),(-1,1),(-1,-1),(1,-1))):
        for i in range(n+1): t=k*pi/2+i/n*pi/2; out.append((cx+sx*(w/2-r)+r*math.cos(t),cz+sz*(h/2-r)+r*math.sin(t)))
    return out
def ball(name,r,loc,m,seg=32,scale=(1,1,1),rot=(0,0,0)):
    n=seg//2; o=lathe(name,[(r*math.sin(pi*i/n),-r*math.cos(pi*i/n)) for i in range(n+1)],m,seg); o.data.transform(Matrix.Diagonal((*scale,1))); return place(o,loc,rot)
def chain(name,a,b,m,wire=.0016,link=.022,width=.012):
    """Oval links alternating a quarter turn, from a to b."""
    a,b=Vector(a),Vector(b); L=(b-a).length; step=link-2.4*wire; n=max(1,round(L/step)); q=Vector((0,0,1)).rotation_difference(b-a).to_matrix().to_4x4()
    for i in range(n):
        c=a.lerp(b,(i+.5)/n); s=width/2-wire; h=link/2-s-wire; P=[(s*math.cos(t),0,h*(1 if math.sin(t)>=0 else -1)+s*math.sin(t)) for t in np.linspace(0,tau,20,endpoint=False)]
        o=tube(f'{name}{i}',P,wire,m,8,True); o.matrix_world=Matrix.Translation(c)@q@Matrix.Rotation(pi/2*(i%2)+.12*math.sin(i*2.3),4,'Z')
STROKES=dict(B='0,0 0,6 3,6 4,5 4,4 3,3 4,2 4,1 3,0 0,0|0,3 3,3',A='0,0 2,6 4,0|1,2 3,2',C='4,5 3,6 1,6 0,4 0,2 1,0 3,0 4,1',D='0,0 0,6 2,6 4,4 4,2 2,0 0,0',E='4,0 0,0 0,6 4,6|0,3 3,3',F='0,0 0,6 4,6|0,3 3,3',G='4,5 3,6 1,6 0,4 0,2 1,0 3,0 4,1 4,3 2.6,3',H='0,0 0,6|4,0 4,6|0,3 4,3',I='1,0 1,6',J='4,6 4,1 3,0 1,0 0,1',K='0,0 0,6|4,6 0,2.6|1.3,3.6 4,0',L='0,6 0,0 4,0',M='0,0 0,6 2.5,2 5,6 5,0',N='0,0 0,6 4,0 4,6',O='1,0 0,2 0,4 1,6 3,6 4,4 4,2 3,0 1,0',P='0,0 0,6 3,6 4,5 4,4 3,3 0,3',R='0,0 0,6 3,6 4,5 4,4 3,3 0,3|2,3 4,0',S='4,5 3,6 1,6 0,5 0,4 1,3 3,3 4,2 4,1 3,0 1,0 0,1',T='2,0 2,6|0,6 4,6',U='0,6 0,1 1,0 3,0 4,1 4,6',V='0,6 2,0 4,6',Y='0,6 2,3 4,6|2,3 2,0',W='0,6 1.4,0 2.5,4 3.6,0 5,6')
def foil_title(text,w=768,h=128):
    """Stamped gold lettering between two rules, as an alpha-tested decal with worn patches."""
    s=3; im=Image.new('L',(w*s,h*s)); d=ImageDraw.Draw(im); wid=lambda c:{' ':3,'I':2,'M':5,'W':5}.get(c,4)+1.6; u=min(h*s*.50/6,w*s*.80/sum(map(wid,text))); x=(w*s-u*(sum(map(wid,text))-1.6))/2; y=(h*s+6*u)/2
    for c in text:
        for q in STROKES.get(c,'').split('|'):
            P=[tuple(float(v) for v in p.split(',')) for p in q.split()]
            if not P: continue
            for _ in range(3): # bend the shallow corners into curves, keep the square ones
                Q=[P[0]]
                for a,b,e in zip(P,P[1:],P[2:]):
                    t=abs((math.atan2(e[1]-b[1],e[0]-b[0])-math.atan2(b[1]-a[1],b[0]-a[0])+pi)%tau-pi)
                    Q+=[b] if t>1.25 else [tuple(b[i]+(a[i]-b[i])*.28 for i in(0,1)),tuple(b[i]+(e[i]-b[i])*.28 for i in(0,1))]
                P=Q+[P[-1]]
            P=[(x+a*u,y-b*u) for a,b in P]; vert=lambda a,b:abs(a[1]-b[1])>abs(a[0]-b[0])*.6
            for a,b in zip(P,P[1:]): d.line([a,b],fill=255,width=int(u*(1.0 if vert(a,b) else .55)))
            for a in P: r=u*.34; d.ellipse([a[0]-r,a[1]-r,a[0]+r,a[1]+r],fill=255)
            for a in (() if c in 'COSGJ' else (P[0],P[-1])): d.rectangle([a[0]-u*.8,a[1]-u*.17,a[0]+u*.8,a[1]+u*.17],fill=255)
        x+=wid(c)*u
    for z in (.10,.90): d.rectangle([w*s*.04,h*s*z-4,w*s*.96,h*s*z+4],fill=255)
    d.polygon([(w*s*.045,h*s*.5),(w*s*.06,h*s*.4),(w*s*.075,h*s*.5),(w*s*.06,h*s*.6)],fill=255); d.polygon([(w*s*.925,h*s*.5),(w*s*.94,h*s*.4),(w*s*.955,h*s*.5),(w*s*.94,h*s*.6)],fill=255)
    a=np.asarray(im.resize((w,h),Image.LANCZOS),np.float32)/255; worn=noise(text,1.0,1024,lo=10)[:h,:w]; a=np.where(worn>1.75,a*.2,a); OWN[0]=True; n_='foil-'+text.lower(); MADE.mkdir(parents=True,exist_ok=True); p=MADE/(n_+'_a.png'); Image.fromarray((a*255).astype(np.uint8)).save(p)
    if n_ in MATS: return MATS[n_]
    c=np.ones((h,w,3))*np.array([.80,.65,.36])*(1+.05*worn[...,None]); return material(n_,0,maps={'color':save(c,n_+'_c'),'alpha':str(p)},rough=.32,metal=1,cutout=True)
def screw(name,loc,m,r=.0035,rot=(pi/2,0,0),slot=True):
    o=lathe(name,[(r,0),(r,.0004),(r*.8,.0011),(r*.35,.0015),(0,.0016)],m,20,loc,rot)
    if slot: box(name+'s',(r*1.7,r*.28,.0004),(Vector(loc)+Matrix.Rotation(rot[0],3,'X')@Vector((0,0,.0014)))[:],plain('slot-shadow','#0c0b0a',.9),0,rot=(rot[0],rng(name+str(loc)).uniform(0,3) if rot[0] else 0,0 if rot[0] else 1))
    return o
def pillow(name,w,h,m,puff=9.0,frames=36,n=54,parts=None,pin=None,loc=(0,0,0),rot=(0,0,0),shrink=-.02,mass=.25,seed=0,stiff=.4):
    """Sew two cloth panels together and inflate them, so creases come from the simulation."""
    R=rng(name+str(seed)); ny=max(8,round(n*h/w)); V=[];F=[];U=[]; idx={}
    for s in (0,1):
        for j in range(ny+1):
            for i in range(n+1):
                edge=i in(0,n) or j in(0,ny)
                if s and edge: idx[s,i,j]=idx[0,i,j]; continue
                idx[s,i,j]=len(V); x=(i/n-.5)*w; y=(j/ny-.5)*h; k=math.hypot(max(0,abs(x)-w/2+.03),max(0,abs(y)-h/2+.03))/.03; rr=1-.10*max(0,k-1)
                bx,by=1+.055*(1-(2*y/h)**2),1+.055*(1-(2*x/w)**2); V.append((x*rr*bx,y*rr*by,(0 if edge else (.004 if s else -.004))+R.normal(0,.0004)))
        for j in range(ny):
            for i in range(n):
                q=[(i,j),(i+1,j),(i+1,j+1),(i,j+1)]; q=q if s else q[::-1]; F.append([idx[s,a,b] for a,b in q]); U.append([(a/n*w+s*.37,b/ny*h+s*.21) for a,b in q])
    o=obj(name,V,F,m,U,80); c=o.modifiers.new('c','CLOTH').settings; c.quality=6; c.mass=mass; c.tension_stiffness=c.compression_stiffness=25; c.shear_stiffness=8; c.bending_stiffness=stiff; c.use_pressure=True; c.uniform_pressure_force=puff; c.shrink_min=shrink; c.effector_weights.gravity=0
    sc=bpy.context.scene; o.modifiers['c'].point_cache.frame_end=frames
    for f in range(1,frames+1): sc.frame_set(f)
    me=bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get())); o.modifiers.clear(); o.data=me; sc.frame_set(1); mod(o,'SUBSURF',levels=1)
    o['seam']=[idx[0,i,0] for i in range(n)]+[idx[0,n,j] for j in range(ny)]+[idx[0,i,ny] for i in range(n,0,-1)]+[idx[0,0,j] for j in range(ny,0,-1)]
    return place(o,loc,rot)
def cushion(name,w,h,t,m,n=48,seed=0,wr=1.0,crown=.52):
    """A stuffed cushion t thick: full middle, soft ears, gathers along the seam and folds running to the corners."""
    R=rng(name+str(seed)); V=[];F=[];U=[];idx={}; sh=lambda a:math.copysign(abs(a)**.86,a) if 1 else a
    ed=[[(R.uniform(3,17),R.uniform(0,tau),R.uniform(.3,1)) for _ in range(6)] for _ in range(8)]; co=[(R.uniform(5,8),R.uniform(0,tau),R.uniform(.6,1.2)) for _ in range(8)]; dn=[(R.uniform(-.5,.5,2),R.uniform(.25,.5),R.uniform(-.05,.03)) for _ in range(8)]
    wave=lambda E,s:sum(a*math.sin(f*s+p) for f,p,a in E)/2.2
    for s in(0,1):
        for j in range(n+1):
            for i in range(n+1):
                edge=i in(0,n) or j in(0,n)
                if s and edge: idx[s,i,j]=idx[0,i,j]; continue
                x=sh(2*i/n-1); y=sh(2*j/n-1); px=x*w/2*(1-.050*(1-y*y)**1.0*abs(x)**3); py=y*h/2*(1-.050*(1-x*x)*abs(y)**3); q=max(0,(1-abs(x)**2.5)*(1-abs(y)**2.5)); z=t/2*q**crown
                f=0
                for k,(d,along) in enumerate(((1-x,y),(1+x,y),(1-y,x),(1+y,x))): f+=.0042*wr*wave(ed[k+4*s],along*1.6)*math.exp(-d/.16)*min(1,d/.05)*(1-along**4)
                for k,(cx,cy) in enumerate(((1,1),(1,-1),(-1,1),(-1,-1))):
                    r=math.hypot(x-cx,y-cy); a=math.atan2(y-cy,x-cx); fq,ph,am=co[k+4*s]; f+=.0050*wr*am*math.exp(-((r-.42)/.24)**2)*math.sin(a*fq+ph)
                for k in range(4): (c0,c1),rr,am=dn[k+4*s]; z*=1+am*wr*math.exp(-((x-c0)**2+(y-c1)**2)/rr**2)
                z+=f*min(1,q*4); idx[s,i,j]=len(V); V.append((px,py,0 if edge else (z if s else -z)))
        for j in range(n):
            for i in range(n):
                g=[(i,j),(i+1,j),(i+1,j+1),(i,j+1)]; g=g if s else g[::-1]; F.append([idx[s,a,b] for a,b in g]); U.append([(sh(2*a/n-1)*w/2+s*.37,sh(2*b/n-1)*h/2+s*.21) for a,b in g])
    o=obj(name,V,F,m,U,80); mod(o,'SUBSURF',levels=1)
    o['seam']=[idx[0,i,0] for i in range(n)]+[idx[0,n,j] for j in range(n)]+[idx[0,i,n] for i in range(n,0,-1)]+[idx[0,0,j] for j in range(n,0,-1)]; return o
def seam_path(o): return [tuple(o.data.vertices[i].co) for i in o['seam']]
# ---------------------------------------------------------------- finish
MOVE=[]
def movable(name,pivot,*objs):
    """These parts become one named object whose origin is the pivot."""
    MOVE.append((name,pivot,[x for o in objs for x in (o if isinstance(o,(list,tuple)) else [o])]))
def since(mark): return list(PARTS[mark:])
def mark(): return len(PARTS)
def spin(objs,mat):
    for o in objs: o.matrix_world=mat@o.matrix_world
def finish(id):
    for o in PARTS:
        dg=bpy.context.evaluated_depsgraph_get(); me=bpy.data.meshes.new_from_object(o.evaluated_get(dg)); o.modifiers.clear(); o.data=me
        if not o['uvd']: boxuv(o,None if o.get('grain',-1)<0 else o['grain'])
        me.polygons.foreach_set('use_smooth',[True]*len(me.polygons)); me.set_sharp_from_angle(angle=math.radians(o['sharp'])); mod(o,'WEIGHTED_NORMAL',keep_sharp=True)
    dg=bpy.context.evaluated_depsgraph_get()
    for o in PARTS: me=bpy.data.meshes.new_from_object(o.evaluated_get(dg)); o.modifiers.clear(); o.data=me
    bpy.context.view_layer.update(); shade_creases(PARTS)
    taken={o.name for _,_,g in MOVE for o in g}; groups=[(id,None,[o for o in PARTS if o.name not in taken])]+MOVE
    for name,pivot,g in groups:
        if not g: continue
        bpy.ops.object.select_all(action='DESELECT')
        for o in g: o.select_set(True)
        a=g[0]; bpy.context.view_layer.objects.active=a
        if len(g)>1: bpy.ops.object.join()
        a.data.transform(a.matrix_world); a.matrix_world=Matrix.Identity(4)
        if pivot is not None: a.data.transform(Matrix.Translation(-Vector(pivot))); a.location=pivot
        a.name=name; a.data.name=name
def slim(glb):
    """Same model, smaller file: 8-bit crease shading instead of floats, and pictures saved at the size the eye needs."""
    import struct, io; from PIL import ImageFile; ImageFile.MAXBLOCK=2**23
    b=glb.read_bytes(); n=struct.unpack('<I',b[12:16])[0]; j=json.loads(b[20:20+n]); raw=b[28+n:]; bv=j['bufferViews']; D=[raw[v.get('byteOffset',0):v.get('byteOffset',0)+v['byteLength']] for v in bv]
    for i in {p['attributes']['COLOR_0'] for m in j['meshes'] for p in m['primitives'] if 'COLOR_0' in p['attributes']}:
        a=j['accessors'][i]
        if a['componentType']!=5126 or 'byteStride' in bv[a['bufferView']] or a.get('byteOffset'): continue
        k=3 if a['type']=='VEC3' else 4; c=np.frombuffer(D[a['bufferView']],np.float32).reshape(-1,k); o=np.full((len(c),4),255,np.uint8); o[:,:k]=np.clip(c,0,1)*255+.5; D[a['bufferView']]=o.tobytes()
        a.update(componentType=5121,type='VEC4',normalized=True); a.pop('min',None); a.pop('max',None)
    for im in j.get('images',[]):
        if im['mimeType']!='image/jpeg': continue
        nm=im.get('name','').endswith('normal'); t=io.BytesIO(); Image.open(io.BytesIO(D[im['bufferView']])).save(t,'JPEG',quality=80 if nm else 86,subsampling=0 if nm else 2,optimize=True)
        if len(t.getvalue())<len(D[im['bufferView']])*.95: D[im['bufferView']]=t.getvalue()
    out=b''
    for v,d in zip(bv,D): v['byteOffset']=len(out); v['byteLength']=len(d); out+=d+bytes(-len(d)%4)
    j['buffers'][0]['byteLength']=len(out); h=json.dumps(j,separators=(',',':')).encode(); h+=b' '*(-len(h)%4)
    glb.write_bytes(struct.pack('<4sIIII',b'glTF',2,28+len(h)+len(out),len(h),0x4E4F534A)+h+struct.pack('<II',len(out),0x004E4942)+out); return glb.stat().st_size
MODELS={}
def model(id,title,tags,yaw=28,pitch=10):
    def deco(f): MODELS[id]=dict(fn=f,title=title,tags=tags.split(),yaw=yaw,pitch=pitch); return f
    return deco
def build(id):
    m=MODELS[id]; real.reset(); MATS.clear(); PARTS.clear(); MOVE.clear(); OWN[0]=False; m['fn'](); finish(id)
    with open(MADE/'lock','w') as l:
        fcntl.flock(l,fcntl.LOCK_EX); size=slim(real.export('decor',id,m['title'],m['tags']))
        if 1:
            p=real.ROOT/'decor/index.json'; d=json.loads(p.read_text()); d[id]['own_textures']=True; d[id]['bytes']=size; p.write_text(json.dumps(d,indent=1,ensure_ascii=False)+'\n')
