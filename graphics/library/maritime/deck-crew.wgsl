// Every man on deck is one posed figure. A compute pass poses each man once a
// frame: it puts his bones where the duty asks for them, answers to what the
// ship has just been through and keeps him to true vertical on a rolling deck.
// The mesh holds limbs as tubes along those bones, so a vertex only has to
// look its bone up. Nothing here is read back, so men never touch the game.
struct Company{
    ship:array<vec4f,256>,  // two rows a ship, filled by companyState()
    kit:array<vec4f,192>,   // four rows an outfit, see kitTable()
    hat:array<vec4f,128>,   // eight rings a pattern, see hatTable()
    level:vec4f             // visual detail from 0 to 1, men in the formation
}
struct Post{place:vec4f,duty:vec4u} // boots in hull metres and facing
struct Body{
    at:vec4f,               // boots, and 1 while he is on deck
    fore:vec4f,             // the way he faces, his number, his height
    line:array<vec4f,6>,    // hip, pelvis, chest, hips across, shoulders, gaze
    arm:array<vec4f,6>,leg:array<vec4f,6>,toe:array<vec4f,2>,
    tool:array<vec4f,6>,tone:array<vec4f,10>
}
@group(1) @binding(20) var<uniform> company:Company;
@group(1) @binding(21) var<storage,read> posts:array<Post>;
@group(1) @binding(22) var<storage,read_write> drilled:array<Body>;
@group(1) @binding(23) var<storage,read> bodies:array<Body>;
struct ManIn{
    @location(0) body:vec4f,    // offset across the bone, distance along it, part and region
    @location(1) skin:vec4f     // normal in the same axes, number of the tool tube
}
struct ManOut{
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec3f,
    @location(2) place:vec4f,   // metres from his own boots, his number
    @location(3) @interpolate(flat) tone:vec4f, // colour and roughness
    @location(4) @interpolate(flat) ship:u32
}
struct Posture{
    hip:vec3f,
    low:vec3f,high:vec3f,       // up along the pelvis and along the chest
    across:vec3f,left:vec3f,    // to his left at the hips and at the shoulders
    gaze:vec3f,
    wrist:array<vec3f,2>,ankle:array<vec3f,2>,toe:array<vec3f,2>,
    elbows:f32,tool:f32
}
fn flatTurn(v:vec3f,a:f32)->vec3f{
    let c=cos(a);let s=sin(a);
    return vec3f(v.x*c-v.y*s,v.x*s+v.y*c,v.z);
}
fn squareTo(axis:vec3f,want:vec3f)->vec3f{
    let v=want-axis*dot(want,axis);
    let l=length(v);
    if(l>.04){return v/l;}
    return normalize(cross(axis,vec3f(.35,.21,.91)));
}
// One stride. x is how far the boot is ahead of the hip, y how high it is.
fn footfall(u:f32)->vec2f{
    let p=fract(u);
    if(p<.58){return vec2f(mix(.34,-.34,p/.58),0.);}
    let q=(p-.58)/.42;
    return vec2f(mix(-.34,.34,q*q*(3.-2.*q)),.12*sin(3.14159*q));
}
// seat, reach, height and span describe the fitting he works. mount holds the
// time his gun last fired, its elevation and its train.
fn posture(role:u32,seed:f32,seat:f32,reach:f32,height:f32,upright:vec2f,state:vec4f,mount:vec4f,gait:f32)->Posture{
    let time=frame.theatre.w;
    let own=seaRnd(vec2f(seed*977.,3.7));
    let idle=time*(.21+.13*own.x)+seed*61.;
    var crouch=.02+.05*own.x;
    var lean=.03+.05*own.y;
    var bow=0.;
    var side=0.;
    var twist=.2*sin(idle*.7);
    var look=vec2f(.5*sin(idle)+.22*sin(idle*2.3+seed*9.),-.05);
    var base=0.;
    // Wrists from the middle of the shoulders in the chest's own axes, and
    // from the boots where the hands rest on something fixed.
    var wl=vec3f(.07,.255,-.5);var wr=vec3f(.05,-.255,-.5);
    var gl=vec3f(0.);var gr=vec3f(0.);
    var grip=vec2f(0.);
    var al=vec3f(.04,.115,.082);var ar=vec3f(-.04,-.115,.082);
    var splay=.2;
    var elbows=.35;
    var tool=0.;
    var steady=0.;      // 1 for a man who stays at his gun when it hurts
    switch role{
        case 0u,1u:{    // watch and lookout
            let spell=time*(.055+.03*own.x)+seed*17.;
            let f=fract(spell);
            let chosen=seaRnd(vec2f(floor(spell),seed*71.)).x;
            let up=smoothstep(0.,.05,f)*(1.-smoothstep(.93,.99,f))*step(chosen,select(.4,.86,role==1u));
            let sweep=(.35+.4*own.y)*sin(time*.17+seed*44.);
            twist=mix(twist,sweep*.7,up);
            look=mix(look,vec2f(sweep*.35,.02),up);
            grip=vec2f((1.-up)*step(.01,reach));
            gl=vec3f(reach,.22,height);gr=vec3f(reach,-.2,height);
            wl=mix(wl,vec3f(.2,.06,.13),up);wr=mix(wr,vec3f(.2,-.06,.13),up);
            elbows=mix(.35,.9,up);tool=up;
        }
        case 2u:{       // telephone talker
            wl=vec3f(.2,.06,-.1);
            wr=mix(wr,vec3f(.24,-.1,-.2),smoothstep(.2,.6,sin(idle*1.7)));
            look.y=-.1;tool=1.;
        }
        case 3u,7u:{    // trainer, pointer, tube trainer: wheels follow the mount
            let turn=(mount.z+mount.y)*26.+seed*6.;
            let w=vec2f(cos(turn),sin(turn))*.095;
            grip=vec2f(1.);base=seat;
            gl=vec3f(reach+w.x,.19,height+w.y);gr=vec3f(reach-w.x,-.19,height-w.y);
            twist=0.;look=vec2f(.05*sin(idle),.03);lean=.13;
            if(seat>0.){
                al=vec3f(.42,.14,max(.1,seat-.34));ar=vec3f(.4,-.14,max(.1,seat-.34));
            }else{al=vec3f(.12,.16,.082);ar=vec3f(-.16,-.16,.082);}
            steady=.75;
        }
        case 4u:{       // loader of an automatic gun, a clip in his arms
            let busy=1.-smoothstep(4.,7.,time-mount.x);
            let c=fract(time*.62+seed);
            let load=smoothstep(.1,.3,c)*(1.-smoothstep(.5,.7,c))*busy;
            let fetch=smoothstep(.7,.82,c)*(1.-smoothstep(.9,1.,c))*busy;
            wl=vec3f(.27,.13,-.27);wr=vec3f(.27,-.13,-.27);
            grip=vec2f(load);
            gl=vec3f(reach,.12,height);gr=vec3f(reach,-.12,height);
            crouch+=.24*fetch;lean+=.45*fetch;
            twist=mix(twist*.4,-1.1,fetch);look=vec2f(.12*sin(idle),-.12-.2*fetch);
            tool=1.-fetch;steady=.6;
        }
        case 5u:{       // shellman, from the ready rack to the tray
            let busy=1.-smoothstep(9.,14.,time-mount.x);
            let c=fract(time*.23+seed);
            let fetch=smoothstep(.04,.16,c)*(1.-smoothstep(.32,.48,c))*busy;
            let ram=smoothstep(.56,.7,c)*(1.-smoothstep(.84,.95,c))*busy;
            twist=-1.5*fetch+.12*sin(idle);
            wl=vec3f(.3,.17,-.3)+ram*vec3f(.18,-.05,.12);
            wr=vec3f(.29,-.15,-.27)+ram*vec3f(.16,.05,.1);
            lean=.09+.32*fetch+.14*ram;crouch+=.2*fetch;
            look=vec2f(.1*sin(idle*1.3),-.12);
            tool=1.-smoothstep(.72,.8,c)*(1.-smoothstep(.96,1.,c))*busy;steady=.6;
        }
        case 6u:{       // shoulders in the rests of an Oerlikon or a 25 mm
            let e=mount.y;
            grip=vec2f(1.);twist=0.;
            gl=vec3f(reach-.06*e,.12,height-.3*e);gr=vec3f(reach-.06*e,-.12,height-.3*e);
            crouch=.12+.42*max(0.,e);lean=.2-.42*e;look=vec2f(0.,.05+.9*e);
            al=vec3f(.05,.2,.082);ar=vec3f(-.17,-.2,.082);
            steady=.8;
        }
        case 8u:{       // depth charge party: heave when one goes
            let age=time-state.z;
            let heave=smoothstep(0.,.22,age)*(1.-smoothstep(1.,2.3,age));
            grip=vec2f(1.);twist=.1*sin(idle);
            gl=vec3f(reach+.16*heave,.2,height-.3*heave);gr=vec3f(reach+.16*heave,-.18,height-.3*heave);
            lean=.2+.4*heave;crouch+=.08+.2*heave;look=vec2f(.35*sin(idle)*(1.-heave),-.15);
            al=vec3f(.16,.15,.082);ar=vec3f(-.2,-.15,.082);
            steady=.4;
        }
        case 9u:{       // signal lamp
            grip=vec2f(1.);twist=0.;lean=.07;
            gl=vec3f(reach,.17,height);gr=vec3f(reach,-.17,height-.02*step(.5,fract(time*2.9+seed)));
            look=vec2f(0.);tool=1.;
        }
        case 10u:{      // hauling a hoist close up
            let pull=smoothstep(.1,.35,sin(time*.17+seed*23.));
            let a=.42*sin(time*2.8+seed*6.)*pull;
            grip=vec2f(1.);twist=0.;tool=1.;
            gl=vec3f(.3,.05,1.36+a);gr=vec3f(.3,-.05,1.3-a);
            lean=.03-.1*pull;look=vec2f(.1*sin(idle),.12+.6*pull);
        }
        case 11u:{      // hose party, braced against the branch
            lean=.27;crouch=.14;twist=.16*sin(time*.6+seed*8.);
            al=vec3f(.3,.12,.082);ar=vec3f(-.3,-.13,.082);
            wl=vec3f(.42,.03,-.33);wr=vec3f(.1,-.21,-.4);
            look=vec2f(0.,-.08);tool=1.;steady=.7;
        }
        case 12u:{      // on his way somewhere
            let l=footfall(gait);let r=footfall(gait+.5);
            al=vec3f(l.x,.09,.082+l.y);ar=vec3f(r.x,-.09,.082+r.y);
            let swing=cos(6.28318*(gait-.02));
            wl=vec3f(.04-.24*swing,.235,-.47);wr=vec3f(.04+.24*swing,-.235,-.47);
            twist=-.12*swing;lean=.07;crouch=.03;splay=.06;
            look=vec2f(.25*sin(idle),-.12);
        }
        case 13u:{      // off his feet for a minute
            base=max(.12,seat);
            let knee=max(.46,base);
            al=vec3f(.5,.14,.082);ar=vec3f(.46,-.15,.082);
            grip=vec2f(1.);lean=.24;
            gl=vec3f(.4,.13,knee+.07);gr=vec3f(.38,-.14,knee+.07);
        }
        case 14u:{      // at the rail, waving to men in the water
            let wave=smoothstep(-.2,.3,sin(time*.31+seed*40.));
            grip=vec2f(1.,0.);
            gl=vec3f(.36,.2,1.0);
            wr=mix(vec3f(.2,-.3,-.25),vec3f(.13,-.32+.17*sin(time*6.1+seed*20.),.47),wave);
            lean=.16;twist=.12*sin(idle);look=vec2f(.3*sin(idle),-.16);
        }
        case 15u:{      // swabbing down
            let m=sin(time*1.7+seed*12.);
            wl=vec3f(.38,.04+.09*m,-.36);wr=vec3f(.27,-.07+.09*m,-.1);
            lean=.36;crouch=.1;twist=.3*m;look=vec2f(0.,-.5);
            al=vec3f(.16,.15,.082);ar=vec3f(-.16,-.15,.082);tool=1.;
        }
        case 16u:{      // hands on an aircraft, ready to push
            grip=vec2f(1.);twist=0.;lean=.42;bow=.2;
            gl=vec3f(.6,.24,height);gr=vec3f(.6,-.24,height);
            al=vec3f(-.06,.13,.082);ar=vec3f(-.44,-.13,.082);look=vec2f(.2*sin(idle),.1);
        }
        case 17u:{      // the wheel
            let w=.4*sin(time*.31+seed*5.);
            grip=vec2f(1.);twist=0.;look=vec2f(.06*sin(idle),-.1);
            gl=vec3f(reach,.29*cos(w+.3),height+.29*sin(w+.3));
            gr=vec3f(reach,-.29*cos(w-.3),height-.29*sin(w-.3));
            steady=.9;
        }
        case 18u:{      // an eye to the bearing sight
            let bent=smoothstep(-.3,.1,sin(time*.19+seed*30.));
            grip=vec2f(1.);twist=0.;
            gl=vec3f(reach,.14,height);gr=vec3f(reach,-.14,height);
            lean=.05+.28*bent;look=mix(look,vec2f(0.,-.08),bent);
        }
        case 19u:{      // batsman
            let a=.05+.26*sin(time*.55+seed*3.);
            wl=vec3f(.12,.67,a);wr=vec3f(.12,-.67,a);
            twist=0.;look=vec2f(0.,.05);elbows=.1;tool=1.;
            al=vec3f(.02,.22,.082);ar=vec3f(-.02,-.22,.082);
        }
        default:{}
    }
    // A hit nearby: down for a second or two, then back to it. Gun crews
    // flinch and carry on.
    let nerve=.1+.5*own.x;
    let since=time-state.x;
    let duck=smoothstep(nerve*.4,nerve*.4+.2,since)*(1.-smoothstep(1.2+2.4*own.y,2.1+3.4*own.y,since))*(1.-steady);
    crouch+=(.86-crouch)*duck;lean+=(.62-lean)*duck;look.y-=.35*duck;
    grip*=1.-duck;
    wl=mix(wl,vec3f(.1,.12,.27),duck);wr=mix(wr,vec3f(.1,-.12,.27),duck);

    var q:Posture;
    let flat=vec3f(0.,1.,0.);
    q.low=normalize(vec3f(bow+.4*lean+.8*upright.x,.5*side+.8*upright.y,1.));
    q.high=normalize(vec3f(lean+upright.x,side+upright.y,1.));
    q.across=squareTo(q.low,flatTurn(flat,.35*twist));
    q.left=squareTo(q.high,flatTurn(flat,twist));
    let rough=1.+1.7*length(upright);
    al.y*=rough;ar.y*=rough;
    q.ankle[0]=al;q.ankle[1]=ar;
    if(base>0.){q.hip=vec3f(0.,0.,base+.1);}
    else{
        q.hip=vec3f(-.24*lean-.2*crouch+.7*upright.x,.7*upright.y,.9-.45*crouch);
        // Never so high that a boot leaves the plating.
        let dl=q.hip.xy+q.across.xy*.09-al.xy;let dr=q.hip.xy-q.across.xy*.09-ar.xy;
        let l2=.703-dot(dl,dl);let r2=.703-dot(dr,dr);
        let most=min(select(9.,.082+sqrt(max(.05,l2)),al.z<.09),select(9.,.082+sqrt(max(.05,r2)),ar.z<.09));
        q.hip.z=min(q.hip.z,most);
    }
    let fore=cross(q.left,q.high);
    let chest=q.hip+q.low*.22+q.high*.355;
    q.wrist[0]=mix(chest+fore*wl.x+q.left*wl.y+q.high*wl.z,gl,grip.x);
    q.wrist[1]=mix(chest+fore*wr.x+q.left*wr.y+q.high*wr.z,gr,grip.y);
    let yaw=twist+look.x;
    q.gaze=vec3f(cos(yaw)*cos(look.y),sin(yaw)*cos(look.y),sin(look.y));
    q.toe[0]=flatTurn(vec3f(1.,0.,0.),splay+.3*twist);
    q.toe[1]=flatTurn(vec3f(1.,0.,0.),-splay+.3*twist);
    q.elbows=elbows;q.tool=tool;
    return q;
}
struct Limb{mid:vec3f,end:vec3f}
// American helmets came in olive drab and were painted from the ship's store.
const helmets=array<vec3f,5>(vec3f(.042,.044,.026),vec3f(.026,.037,.062),vec3f(.026,.037,.062),vec3f(.092,.106,.132),vec3f(.15,.168,.196));
fn bend(root:vec3f,goal:vec3f,a:f32,b:f32,pole:vec3f)->Limb{
    let d=goal-root;
    let far=max(.001,length(d));
    let u=d/far;
    let l=clamp(far,abs(a-b)+.05,a+b-.002);
    let c=(a*a+l*l-b*b)/(2.*a*l);
    return Limb(root+u*(a*c)+squareTo(u,pole)*(a*sqrt(max(0.,1.-c*c))),root+u*l);
}
fn armOf(q:Posture,k:u32)->array<vec3f,3>{
    let s=select(1.,-1.,k==1u);
    let root=q.hip+q.low*.22+q.high*.352+q.left*(.183*s);
    let fore=cross(q.left,q.high);
    let pole=-.3*fore+q.left*(q.elbows*s)-q.high*.8;
    let l=bend(root,q.wrist[k],.285,.255,pole);
    return array<vec3f,3>(root,l.mid,l.end);
}
fn legOf(q:Posture,k:u32)->array<vec3f,3>{
    let s=select(1.,-1.,k==1u);
    let root=q.hip+q.across*(.09*s);
    let l=bend(root,q.ankle[k],.425,.42,q.toe[k]+vec3f(0.,.1*s,.12));
    return array<vec3f,3>(root,l.mid,l.end);
}
struct Spot{p:vec3f,n:vec3f}
fn alongLimb(l:array<vec3f,3>,first:f32,second:f32,across:vec3f,body:vec3f,n:vec3f)->Spot{
    let u=normalize(l[1]-l[0]);let w=normalize(l[2]-l[1]);
    let t=body.z;
    let p=select(l[1]+w*((t-1.)*second),l[0]+u*(t*first),t<1.);
    let axis=normalize(mix(u,w,smoothstep(.84,1.16,t))+vec3f(.0001,0.,0.));
    let x=squareTo(axis,across);
    let y=cross(axis,x);
    return Spot(p+x*body.x+y*body.y,x*n.x+y*n.y+axis*n.z);
}
fn legPoint(l:array<vec3f,3>,d:f32)->vec3f{
    return select(mix(l[1],l[2],min(1.,(d-.425)/.42)),mix(l[0],l[1],d/.425),d<.425);
}
// What he holds: two tubes at most, from a to b.
struct Tool{a:vec3f,b:vec3f,r:f32,tone:vec4f}
fn toolOf(q:Posture,role:u32,n:u32,reach:f32,height:f32,span:f32,seed:f32)->Tool{
    let fore=cross(q.left,q.high);
    let left=armOf(q,0u);let right=armOf(q,1u);
    let palmL=left[2]+normalize(left[2]-left[1])*.085;
    let palmR=right[2]+normalize(right[2]-right[1])*.085;
    let mid=(palmL+palmR)*.5;
    let chest=q.hip+q.low*.22+q.high*.33;
    let brass=vec4f(.42,.29,.09,.36);let steel=vec4f(.09,.1,.105,.45);
    let sign=select(1.,-1.,n==1u);
    var t=Tool(q.hip,q.hip,0.,steel);
    switch role{
        case 0u,1u:{
            let head=q.hip+q.low*.22+q.high*.54;
            let ear=squareTo(q.gaze,q.left);
            let eye=head+q.gaze*.115+ear*(.034*sign)+q.high*.012;
            t=Tool(eye,eye+q.gaze*.155,.029*smoothstep(.6,.9,q.tool),vec4f(.02,.02,.02,.4));
        }
        case 2u:{if(n==0u){t=Tool(chest+fore*.15+q.high*.03,chest+fore*.22+q.high*.09,.036,vec4f(.03,.03,.032,.5));}}
        case 4u:{
            let drop=-q.high*(.075*f32(n))+fore*.02;
            t=Tool(mid+q.left*.17+drop,mid-q.left*.17+drop,.038*step(.5,q.tool),brass);
        }
        case 5u:{
            let axis=normalize(q.left+q.high*.18);
            let a=mid+fore*.05+q.high*.03;
            let nose=n==1u;
            // The case first, then the painted projectile.
            t=Tool(a+axis*span*select(-.5,.1,nose),a+axis*span*select(.1,.5,nose),
                span*.09*select(1.,.88,nose)*step(.5,q.tool),select(brass,vec4f(.05,.062,.066,.5),nose));
        }
        case 9u:{
            let lamp=vec3f(reach+.03,0.,height);
            if(n==0u){t=Tool(lamp,lamp+vec3f(.34,0.,0.),.135,steel);}
            else{t=Tool(vec3f(reach+.2,0.,0.),lamp+vec3f(.17,0.,-.12),.035,steel);}
        }
        case 10u:{if(n==0u){t=Tool(vec3f(.33,0.,.12),vec3f(.33,0.,4.),.006,vec4f(.3,.27,.2,.9));}}
        case 11u:{
            let canvas=vec4f(.34,.29,.2,.9);
            let along=normalize(palmL-palmR);
            if(n==0u){t=Tool(palmR-along*.12,palmL+along*.42,.032,mix(canvas,brass,.6));}
            else{t=Tool(palmR-along*.1,vec3f(-1.25,-.34,.05),.034,canvas);}
        }
        case 15u:{
            let foot=vec3f(.86,.3*q.wrist[0].y,.03);
            if(n==0u){t=Tool(palmR+normalize(palmR-foot)*.3,foot,.014,vec4f(.36,.25,.13,.8));}
            else{t=Tool(foot+vec3f(0.,.15,0.),foot-vec3f(0.,.15,0.),.035,vec4f(.42,.4,.35,.95));}
        }
        case 19u:{
            let palm=select(palmL,palmR,n==1u)+q.left*(.2*sign);
            t=Tool(palm-fore*.012,palm+fore*.012,.17,vec4f(.62,.36,.03,.7));
        }
        default:{}
    }
    return t;
}
fn figure(p:Post)->Body{
    var f:Body;
    let duty=p.duty;
    let ship=duty.x&127u;
    let joint=(duty.x>>7u)&127u;
    let role=(duty.x>>14u)&31u;
    let kit=((duty.x>>19u)&63u)*4u;
    let need=(duty.x>>25u)&7u;
    let seed=f32(duty.y&65535u)/65535.;
    let zone=(duty.y>>16u)&255u;
    let rank=f32(duty.y>>24u)/255.;
    let a=unpack2x16float(duty.z);let b=unpack2x16float(duty.w);
    let seat=a.x;let reach=a.y;let height=b.x;let span=b.y;
    let state=company.ship[ship*2u];let more=company.ship[ship*2u+1u];
    var here=true;
    switch need{
        case 1u:{here=state.w>.5;}
        case 2u,5u:{here=state.w<.5;}
        case 3u:{here=more.w*p.place.y>0.;}
        case 4u:{here=(u32(more.x)&(1u<<min(zone,15u)))!=0u;}
        // A deck gun nobody mans until it is wanted
        case 6u:{here=frame.theatre.w-state.y<75.;}
        default:{}
    }
    // The company thins out man by man when she is abandoned or dives.
    let aboard=more.y<=0.||(more.y<.98&&fract(seed*7.13)*.94+.03>more.y);
    if(!(here&&aboard&&company.level.x*1.35+.1>=1.-rank)){return f;}

    var at=p.place.xyz;
    var facing=p.place.w;
    var gait=0.;
    if(role==12u){
        // Up and down his beat, turning about at each end.
        let d=frame.theatre.w*(1.05+.45*fract(seed*31.7))+seed*height*14.;
        let u=fract(d/(2.*height))*2.;
        let e=.34/height;
        at+=vec3f(cos(facing),sin(facing),0.)*((select(2.-u,u,u<1.)-.5)*height);
        facing+=3.14159*(smoothstep(1.-e,1.+e,u)+smoothstep(2.-e,2.+e,u)+select(0.,smoothstep(-e,e,u)-1.,u<e));
        gait=d/1.17;
    }
    var fore=vec3f(cos(facing),sin(facing),0.);
    var mount=vec4f(-99.,0.,0.,0.);
    if(joint>0u){
        let start=u32(rigRows[ship>>2u][ship&3u])+(joint-1u)*4u;
        let r0=rigRows[start];let r1=rigRows[start+1u];let r2=rigRows[start+2u];
        mount=rigRows[start+3u];
        let q=vec4f(at,1.);
        at=vec3f(dot(r0,q),dot(r1,q),dot(r2,q));
        fore=vec3f(dot(r0.xyz,fore),dot(r1.xyz,fore),0.);
    }
    let port=vec3f(-fore.y,fore.x,0.);
    let fold=marks[ship*25u].yz;
    if(fold.x>0.){
        let dx=at.x-fold.y;
        let angle=fold.x*sign(dx)*smoothstep(0.,2.1,abs(dx));
        at=vec3f(fold.y+dx*cos(angle)+at.z*sin(angle),at.y,at.z*cos(angle)-dx*sin(angle));
    }
    // Men stand to true vertical, not to the deck, and lean into a turn.
    let axis=shipRotation(fleet[ship]);
    let plumb=vec3f(axis[0].z,axis[1].z-.11*more.z,0.)*.8;
    let upright=clamp(vec2f(dot(plumb,fore),dot(plumb,port)),vec2f(-.45),vec2f(.45));
    let q=posture(role,seed,seat,reach,height,upright,state,mount,gait);
    let coat=company.kit[kit];let legs=company.kit[kit+1u];let hat=company.kit[kit+2u];let vest=company.kit[kit+3u];
    f.at=vec4f(at,1.);
    f.fore=vec4f(fore.xy,seed,.955+.085*fract(seed*23.3));
    f.line[0]=vec4f(q.hip,hat.w);f.line[1]=vec4f(q.low,coat.w);f.line[2]=vec4f(q.high,legs.w);
    f.line[3]=vec4f(q.across,vest.w);f.line[4]=vec4f(q.left,f32(ship));f.line[5]=vec4f(q.gaze,0.);
    for(var k=0u;k<2u;k++){
        let arm=armOf(q,k);let leg=legOf(q,k);
        for(var j=0u;j<3u;j++){f.arm[k*3u+j]=vec4f(arm[j],0.);f.leg[k*3u+j]=vec4f(leg[j],0.);}
        f.toe[k]=vec4f(q.toe[k],0.);
        let t=toolOf(q,role,k,reach,height,span,seed);
        f.tool[k*3u]=vec4f(t.a,t.r);f.tool[k*3u+1u]=vec4f(t.b,0.);f.tool[k*3u+2u]=t.tone;
    }
    // Washing makes dye paler and greyer, so shirts of one issue differ.
    let washed=fract(seed*53.7);let worn=.74+.5*washed;
    let faded=mix(coat.rgb,vec3f(dot(coat.rgb,vec3f(.3,.5,.2))),.42*washed)*worn;
    let flash=vec3f(.6,.57,.5);
    let pattern=u32(hat.w);let kind=pattern&31u;
    // Painted steel is duller than new paint. Caps are cloth.
    let hard=(kind>0u&&kind<6u)||kind==12u;
    var skin=mix(vec3f(.37,.195,.12),vec3f(.225,.108,.062),fract(seed*17.3));
    if(kit<48u&&fract(seed*119.)<.07){skin=vec3f(.06,.03,.018);}
    let lot=(pattern&128u)!=0u;
    let top=select(hat.rgb,helmets[u32(fract(seed*71.9)*4.999)],lot)*(.82+.36*fract(seed*43.1));
    f.tone[0]=vec4f(faded,.92);
    f.tone[1]=vec4f(legs.rgb*(.76+.48*fract(seed*91.3)),.92);
    f.tone[2]=vec4f(skin,.55);
    f.tone[3]=vec4f(top,select(.93,.78,hard));
    f.tone[4]=vec4f(top*.62,select(.93,.78,hard));
    f.tone[5]=vec4f(select(faded,vest.rgb*(.84+.32*fract(seed*67.3)),vest.w>0.),.93);
    f.tone[6]=vec4f(.018,.017,.016,.5);
    f.tone[7]=vec4f(select(skin,flash,(pattern&64u)!=0u),.7);
    f.tone[8]=vec4f(select(skin*.86,flash,(pattern&32u)!=0u),.8);
    f.tone[9]=vec4f(select(mix(vec3f(.025,.019,.015),vec3f(.13,.075,.035),pow(fract(seed*37.9),3.)),flash,(pattern&32u)!=0u),.8);
    return f;
}
// One posture a man and frame. Every vertex of him then only reads it.
@compute @workgroup_size(64) fn crewDrill(@builtin(global_invocation_id) id:vec3u){
    if(id.x<u32(company.level.y)){drilled[id.x]=figure(posts[id.x]);}
}
struct Seen{p:vec3f,n:vec3f,place:vec4f,tone:vec4f,ship:u32,drawn:bool}
fn limbAt(l:array<vec4f,3>,first:f32,second:f32,across:vec3f,body:vec3f,n:vec3f)->Spot{
    return alongLimb(array<vec3f,3>(l[0].xyz,l[1].xyz,l[2].xyz),first,second,across,body,n);
}
fn dressed(v:ManIn,man:u32)->Seen{
    var o:Seen;
    let place=bodies[man].at;
    if(place.w<.5){return o;}
    let tag=u32(v.body.w);
    let part=tag&15u;
    var region=tag>>4u;
    let line=bodies[man].line;
    let hip=line[0].xyz;let low=line[1].xyz;let high=line[2].xyz;
    var s=Spot(vec3f(0.),vec3f(0.,0.,1.));
    var held=vec4f(0.);
    if(part==0u){
        let t=v.body.z;
        let c=select(hip+low*.22+high*((t-1.)*.4),hip+low*(t*.22),t<1.);
        let up=normalize(mix(low,high,smoothstep(.6,1.5,t)));
        let x=squareTo(up,mix(line[3].xyz,line[4].xyz,smoothstep(.5,1.6,t)));
        let y=cross(x,up);
        let bulk=select(0.,line[3].w,region==5u);
        let body=v.body.xy*vec2f(1.+.1*bulk,1.+.3*bulk);
        s=Spot(c+x*body.x+y*body.y,x*v.skin.x+y*v.skin.y+up*v.skin.z);
    }else if(part<=2u){
        let gaze=line[5].xyz;
        let c=hip+low*.22+high*.54+gaze*.012;
        let x=squareTo(gaze,line[4].xyz);
        let up=cross(gaze,x);
        if(part==1u){
            s=Spot(c+gaze*v.body.x+x*v.body.y+up*v.body.z,gaze*v.skin.x+x*v.skin.y+up*v.skin.z);
        }else{
            let at=(u32(line[0].w)&31u)*8u;let ring=u32(v.body.z);
            let r=company.hat[at+ring];
            let d=company.hat[at+min(7u,ring+1u)]-company.hat[at+max(1u,ring)-1u];
            let brow=max(0.,v.body.x);let peak=r.w*brow*brow*brow;
            s=Spot(c+gaze*(v.body.x*r.x*1.06+r.z+peak)+x*(v.body.y*r.x*.94)+up*(r.y-.3*max(0.,peak)),
                normalize(gaze*(v.body.x*d.y)+x*(v.body.y*d.y)-up*d.x+up*.001));
        }
    }else if(part<=4u){
        let k=(part-3u)*3u;
        s=limbAt(array<vec4f,3>(bodies[man].arm[k],bodies[man].arm[k+1u],bodies[man].arm[k+2u]),.285,.255,line[4].xyz,v.body.xyz,v.skin.xyz);
    }else if(part<=6u){
        let k=(part-5u)*3u;
        let flare=max(0.,line[2].w)*.3*smoothstep(1.,2.,v.body.z);
        s=limbAt(array<vec4f,3>(bodies[man].leg[k],bodies[man].leg[k+1u],bodies[man].leg[k+2u]),.425,.42,line[3].xyz,
            vec3f(v.body.xy*(1.+flare),v.body.z),v.skin.xyz);
        if(line[2].w<0.&&v.body.z>.82&&v.body.z<1.5){region=2u;}
    }else if(part<=8u){
        let k=part-7u;
        let d=bodies[man].toe[k].xyz;let l=cross(vec3f(0.,0.,1.),d);
        let sole=bodies[man].leg[k*3u+2u].xyz-vec3f(0.,0.,.082);
        s=Spot(sole+d*v.body.x+l*v.body.y+vec3f(0.,0.,v.body.z),d*v.skin.x+l*v.skin.y+vec3f(0.,0.,v.skin.z));
    }else if(part==9u){
        let skirt=line[1].w;
        if(skirt<=0.){return o;}
        let l=array<vec3f,3>(bodies[man].leg[0].xyz,bodies[man].leg[1].xyz,bodies[man].leg[2].xyz);
        let r=array<vec3f,3>(bodies[man].leg[3].xyz,bodies[man].leg[4].xyz,bodies[man].leg[5].xyz);
        let d=mix(-.15,skirt,v.body.z);
        let a=select(legPoint(l,d),l[0]-low*d,d<0.);let b=select(legPoint(r,d),r[0]-low*d,d<0.);
        let x=normalize(a-b);
        let up=normalize(mix(low,(l[0]+r[0]-l[1]-r[1]),.6*v.body.z)+vec3f(0.,0.,.001));
        let y=squareTo(x,cross(x,up));
        let half=.5*distance(a,b)+mix(.092,.125,v.body.z);
        let deep=mix(.135,.165,v.body.z);
        s=Spot((a+b)*.5+x*(v.body.x*half)+y*(v.body.y*deep),x*v.skin.x+y*v.skin.y+up*v.skin.z);
    }else{
        let k=u32(v.skin.w)*3u;
        let a=bodies[man].tool[k];let b=bodies[man].tool[k+1u].xyz;
        if(a.w<=0.){return o;}
        let along=normalize(b-a.xyz);
        let x=squareTo(along,vec3f(0.,.02,1.));let y=cross(along,x);
        let n=x*v.body.x+y*v.body.y;
        s=Spot(mix(a.xyz,b,v.body.z)+n*a.w,n);
        held=bodies[man].tool[k+2u];
    }
    if(region==9u){o.tone=held;}
    else{o.tone=bodies[man].tone[select(region,9u,region>9u)];}
    let f=bodies[man].fore;
    let fore=vec3f(f.xy,0.);let port=vec3f(-f.y,f.x,0.);
    o.place=vec4f(s.p,f.z);
    o.p=place.xyz+(fore*s.p.x+port*s.p.y+vec3f(0.,0.,s.p.z))*f.w;
    o.n=fore*s.n.x+port*s.n.y+vec3f(0.,0.,s.n.z);
    o.ship=u32(line[4].w);
    o.drawn=true;
    return o;
}
@vertex fn crewVertex(v:ManIn,@builtin(instance_index) man:u32)->ManOut{
    let f=dressed(v,man);
    if(!f.drawn){return ManOut(vec4f(0.,0.,-1.,1.),vec3f(0.),vec3f(0.),vec4f(0.),vec4f(0.),0u);}
    let axis=shipRotation(fleet[f.ship]);
    let world=axis*f.p+fleet[f.ship].location.xyz;
    return ManOut(projectOcean(world-vec3f(0.,0.,curvature(world.xy))),world,axis*f.n,f.place,f.tone,f.ship);
}
@vertex fn crewShadow(v:ManIn,@builtin(instance_index) man:u32)->@builtin(position) vec4f{
    let f=dressed(v,man);
    if(!f.drawn){return vec4f(0.,0.,-1.,1.);}
    return vec4f(fromSun(shipRotation(fleet[f.ship])*f.p+fleet[f.ship].location.xyz),1.);
}
@fragment fn crewCloth(i:ManOut)->@location(0) vec4f{
    let ray=frame.camera.xyz-i.world;
    let range=length(ray);
    let eye=ray/range;
    let raw=normalize(i.normal+eye*.0001);
    let n=select(-raw,raw,dot(raw,eye)>0.);
    let pixel=2.*range*frame.forward.w/frame.view.y;
    let near=1.-smoothstep(.003,.019,pixel);
    var base=i.tone.rgb;
    if(near>0.){
        let folds=waterGrain(vec2f(i.place.y*19.+i.place.w*71.,i.place.z*11.+i.place.x*7.));
        let weave=waterGrain(i.place.yz*vec2f(61.,47.)+i.place.w*9.);
        base*=1.+near*select(.12,.42,i.tone.w>.85)*(folds-.5)+near*.14*(weave-.5);
    }
    base*=(.74+.26*smoothstep(0.,.62,i.place.z))*(1.-.24*frame.air.z);
    let sun=frame.sun.xyz;
    let facing=dot(n,sun);
    let l=mix(max(0.,facing),pow(max(0.,.5+.5*facing),2.),.22);
    let lit=visibility(i.world+n*.03);
    let sunTerm=sunLight()*cloudShadow(i.world.xy)*(.06+.94*lit)*(1.-.69*smoothstep(.62,.95,frame.sun.w));
    let amb=skyAmbient();
    let sky=mix(amb,vec3f(luma(amb)),.26)*(.94+.39*n.z)+horizon(n)*.23;
    let fill=mix(sky,sky*1.38+vec3f(.05,.063,.078),smoothstep(.57,.94,frame.sun.w));
    let rebound=vec3f(.14,.213,.232)*(.58+.42*(1.-n.z))*(.36+.64*sun.z);
    var col=base*((fill*1.24+rebound)*(.82+.18*lit)+sunTerm*l);
    let rough=clamp(i.tone.w-.25*frame.air.z,.2,1.);
    if(rough<.86){
        let h=normalize(eye+sun);
        let gloss=mix(90.,7.,rough);
        col+=sunTerm*max(0.,facing)*pow(max(0.,dot(n,h)),gloss)*(.02+.0045*gloss);
        col+=horizon(reflect(-eye,n))*(.05*(1.-rough)+.25*(1.-rough)*power5(1.-max(0.,dot(n,eye))));
    }
    col=mix(col,horizon(-eye)*.76,1.-exp(-range*(.000023+.000119*min(1.7,frame.drift.z))));
    if(frame.optics.y<-.5&&i.ship>0u){col*=1.-.94*frame.daylight.w*(1.-smoothstep(5200.,9300.,range));}
    let blast=frame.glow.xyz-i.world;
    col+=vec3f(3.4,1.02,.224)*base*frame.glow.w*max(0.,dot(n,normalize(blast)))*exp(-length(blast)*.024);
    let hull=fleet[i.ship];
    let abaft=dot(i.world-hull.location.xyz,vec3f(hull.axis.xy,0.));
    col=lunarLight(col)+base*hull.damage.x*vec3f(2.6,.8,.13)*(.73+.27*sin(frame.air.x*19.))*exp(-abs(abaft)*.063);
    col=lampShip(col,base,i.world,n,eye,rough,0.,range);
    return vec4f(col,select(1.,2.+f32(i.ship),frame.camera.z>=5.)+lampTag);
}
