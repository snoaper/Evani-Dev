import sys,struct,subprocess,time,os
sys.dont_write_bytecode=True
sys.path.insert(0,os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MAT={'rimblack':(.03,.03,.032,.3,.6,1,0,0),'chain':(.32,.30,.28,.35,1,1,0,0),'saddle':(.03,.028,.027,.55,0,1,0,0),'grip':(.04,.04,.04,.9,0,1,0,0),'guard':(.03,.03,.03,.3,0,1,0,.4),'amber':(.8,.3,.02,.2,0,1,0,.5),'paint':(.045,.16,.30,.32,.55,1,0,1),'glass':(.03,.04,.04,.03,0,.42,0,0),'lens':(.05,.055,.06,.02,0,.25,0,0),'redlens':(.55,.01,.01,.06,0,.8,0,1),'redin':(.4,.02,.02,.3,0,1,.3,0),
'trim':(.035,.035,.037,.6,0,1,0,0),'gloss':(.012,.012,.013,.12,0,1,0,1),'black':(.03,.03,.03,.45,0,1,0,0),'liner':(.012,.012,.012,.95,0,1,0,0),'rubber':(.045,.045,.047,.85,0,1,0,0),
'alloy':(.62,.63,.65,.28,.9,1,0,.6),'steel':(.6,.6,.6,.3,1,1,0,0),'disc':(.45,.44,.43,.35,1,1,0,0),'caliper':(.25,.25,.26,.5,.4,1,0,0),'chrome':(.9,.9,.9,.06,1,1,0,0),'bulb':(.85,.9,.95,.02,.2,1,.25,0),
'reflector':(.30,.31,.32,.3,.7,1,0,0),'cloth':(.10,.10,.105,.95,0,1,0,0),'leather':(.05,.05,.05,.5,0,1,0,0),'plastic':(.05,.05,.052,.75,0,1,0,0),'plate':(.85,.85,.83,.4,0,1,0,0)}
def write(m,out):
    g={}
    for a,b,c,k in m.t: g.setdefault(k,[]).append((a,b,c))
    with open(out,'wb') as f:
        f.write(struct.pack('<i',len(g)))
        for k in sorted(g,key=lambda k:MAT[k][5]<1):
            ids={};v=[];n=[];t=[]
            for tri in g[k]:
                for i in tri:
                    if i not in ids: ids[i]=len(ids);v+=m.v[i];n+=m.n[i]
                    t.append(ids[i])
            f.write(struct.pack('<8f',*MAT[k])+struct.pack('<ii',len(ids),len(g[k]))+struct.pack('<%df'%len(v),*v)+struct.pack('<%df'%len(n),*n)+struct.pack('<%di'%len(t),*t))
if __name__=='__main__':
    import importlib
    t=time.time();mod,fn=sys.argv[1].split('.');m=getattr(importlib.import_module(mod),fn)()
    write(m,fn+'.bin');print(len(m.t),'tris',round(time.time()-t,1),'s')
