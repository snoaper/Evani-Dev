// Small sharp things drawn at full size: tracer, embers, splinters, drops, and
// the gas and wake a torpedo leaves. One flat record each, moved in place.
export const SPARK=Object.freeze({DROP:3,TRACE:4,SHOT:5,GAS:6,WAKE:7,CHIP:9});
export const SPARK_FIELDS=24;
// x y z kind, vx vy vz seed, half width, half height, age, life,
// red green blue power, opacity grow gravity drag, axis x y z, share of the wind
export function makeSparks(limit=3072){
  const data=new Float32Array(limit*SPARK_FIELDS);
  let count=0,state=0x8946a332;
  const random=()=>{
    state=(Math.imul(state,1664525)+1013904223)>>>0;
    return state/4294967296;
  };
  return {
    data,random,signed:()=>random()*2-1,
    get count(){return count},
    clear(){count=0;state=0x8946a332},
    // Returns the offset of the record in data, or -1 when full.
    add(kind,x,y,z,w,h,life,vx,vy,vz,opacity,r,g,b,power=1){
      if(count>=limit)return -1;
      const o=count++*SPARK_FIELDS;
      data[o]=x;data[o+1]=y;data[o+2]=z;data[o+3]=kind;
      data[o+4]=vx;data[o+5]=vy;data[o+6]=vz;data[o+7]=random();
      data[o+8]=w;data[o+9]=h;data[o+10]=0;data[o+11]=life;
      data[o+12]=r;data[o+13]=g;data[o+14]=b;data[o+15]=power;
      data[o+16]=opacity;data[o+17]=data[o+18]=data[o+19]=0;
      data[o+20]=1;data[o+21]=data[o+22]=data[o+23]=0;
      return o;
    },
    step(dt,windX,windY){
      for(let i=count-1;i>=0;i--){
        const o=i*SPARK_FIELDS,age=data[o+10]+=dt,gravity=data[o+18],z=data[o+2],kind=data[o+3];
        if(age>=data[o+11]||gravity&&z< -.27||kind===SPARK.GAS&&z>1.3){
          const last=--count*SPARK_FIELDS;
          if(last!==o)data.copyWithin(o,last,last+SPARK_FIELDS);
          continue;
        }
        const soft=-Math.expm1(-dt*data[o+19]),share=data[o+23];
        data[o+4]+=(windX*share-data[o+4])*soft;
        data[o+5]+=(windY*share-data[o+5])*soft;
        data[o+6]*=1-soft*.51;
        data[o]+=dt*data[o+4];data[o+1]+=dt*data[o+5];
        data[o+2]+=dt*(data[o+6]-.5*gravity*dt);
        data[o+6]-=dt*gravity;
      }
    },
    // Instances for effects.wgsl, from slot at to slot max. Submerged, only gas is seen.
    pack(out,at,max,submerged){
      for(let i=0;i<count&&at<max;i++){
        const o=i*SPARK_FIELDS,kind=data[o+3];
        if(submerged&&kind!==SPARK.GAS)continue;
        const age=Math.min(1,data[o+10]/data[o+11]),extent=data[o+17]*Math.sqrt(age),n=at++*16;
        let dx=data[o+20],dy=data[o+21],dz=data[o+22],alpha=data[o+16]*(1-age*age);
        if(kind===SPARK.CHIP){dx=Math.cos(age*19+data[o+7]);dy=Math.sin(age*24);dz=Math.cos(age*27)}
        else if(data[o+18]){dx=data[o+4];dy=data[o+5];dz=data[o+6]}
        if(kind===SPARK.GAS)alpha*=Math.min(1,age*108)*(1-.65*age);
        out[n]=data[o];out[n+1]=data[o+1];out[n+2]=data[o+2];out[n+3]=kind;
        out[n+4]=dx;out[n+5]=dy;out[n+6]=dz;out[n+7]=data[o+7];
        out[n+8]=data[o+8]+extent;out[n+9]=data[o+9]+extent;out[n+10]=age;out[n+11]=alpha;
        out[n+12]=data[o+12];out[n+13]=data[o+13];out[n+14]=data[o+14];out[n+15]=data[o+15];
      }
      return at;
    }
  };
}
