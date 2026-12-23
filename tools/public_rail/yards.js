// What stands at the Shortline's five yards. The yards are invented, so none of this is a drawing of a real
// place, but each thing is built like the real ones and to their size.
//
// Measured from published figures: ISO 40-foot high-cube containers with side panels folded 72, 68, 70 and 68 mm
// and 36 deep, and roofs 20 mm deep every 209; a grain elevator 125 feet high with bins 20 feet across inside,
// as Peavey-Haglin's was; a 53-foot van trailer; a yard tractor with a 116-inch wheelbase. The other sizes are
// ordinary ones for such things, chosen by eye.
// Metres: x along the track to the east, y up from the ground, z to the south. The tracks are to the south.
import * as T from "three"
import {BRICK,CONCRETE,GRAVEL,PAINTED,PANE,ROOFING,RUBBER,SHEET,TIMBER,ribs,site} from "./site.js"
import {SECOND} from "./shortline.js"
import spec from "./through_scenarios.js"

const X=[1,0,0],Y=[0,1,0],Z=[0,0,1],W=[-1,0,0],N=[0,0,-1],both=[-1,1],TURN=Math.PI
const steel=0x5b615f,dark=0x2a2e30,concrete=0xb4aa98,safety=0xe0a51c,white=0xe6e2d6,galvanized=0x9aa1a1
/** The top of the levelled ground, below the top of the rail. */
export const GROUND=-.75

/* ---------- Words ---------- */
/** Painted letters. Without `paper` they are paint on whatever is behind them. `round` bends them about a wall of that radius. */
function words(parent,text,{at,turn=0,wide,high,ink,paper=null,round=0,font="800 112px 'Helvetica Neue',Arial,sans-serif"}){
  const c=document.createElement("canvas"),scale=wide/high
  c.height=160;c.width=Math.min(4096,Math.round(160*scale))
  const ctx=c.getContext("2d")
  if(paper){ctx.fillStyle=paper;ctx.fillRect(0,0,c.width,c.height)}
  ctx.font=font;ctx.textAlign="center";ctx.textBaseline="middle"
  // Letters spread to fill the width, as a sign painter would set them out.
  const free=c.width*.92-ctx.measureText(text).width
  if("letterSpacing" in ctx&&free>0)ctx.letterSpacing=Math.min(60,free/text.length)+"px"
  ctx.fillStyle=ink
  ctx.fillText(text,c.width/2,86,c.width*.94)
  if(!paper){
    // Old paint has come away in places.
    ctx.globalCompositeOperation="destination-out"
    let seed=text.length*7919+17
    const r=()=>((seed=Math.imul(seed,48271)>>>0)/4294967296)
    for(let i=0;i<c.width*1.1;i++){ctx.globalAlpha=.25+.6*r();ctx.fillRect(r()*c.width,r()*160,1+r()*3,1+r()*9)}
  }
  const map=new T.CanvasTexture(c)
  map.colorSpace=T.SRGBColorSpace
  map.anisotropy=8
  const m=new T.MeshStandardMaterial({map,roughness:paper?.5:.85,transparent:!paper,depthWrite:!!paper,polygonOffset:true,polygonOffsetFactor:-2,polygonOffsetUnits:-2})
  const g=round?new T.CylinderGeometry(round,round,high,24,1,true,-wide/round/2,wide/round):new T.PlaneGeometry(wide,high)
  const mesh=new T.Mesh(g,m)
  mesh.position.set(...at)
  mesh.rotation.y=turn
  mesh.receiveShadow=true
  parent.add(mesh)
}

/* ---------- Things that come up more than once ---------- */
/** A caged ladder up a wall that faces south. */
function ladder(s,x,z,from,to,out=.18){
  for(const e of both)s.bar(PAINTED,steel,[x+e*.23,from,z+out],[x+e*.23,to+1.05,z+out],.06,.012)
  for(let y=from+.3;y<to;y+=.305)s.tube(PAINTED,steel,[x-.23,y,z+out],[x+.23,y,z+out],.0095,5)
  for(let y=from+2.4;y<to+.9;y+=1.2){
    const hoop=Array.from({length:9},(_,i)=>{const t=Math.PI*i/8;return [x-.36*Math.cos(t),y,z+out+.02+.7*Math.sin(t)]})
    for(let i=1;i<9;i++)s.bar(PAINTED,steel,hoop[i-1],hoop[i],.05,.006)
  }
  if(to-from>3.4)for(let i=1;i<8;i+=2){const t=Math.PI*i/8,p=[x-.36*Math.cos(t),0,z+out+.02+.7*Math.sin(t)];s.bar(PAINTED,steel,[p[0],from+2.4,p[2]],[p[0],to+.9,p[2]],.03,.005)}
}
/** A handrail along points on a floor, with a knee rail and a toe board. */
function railing(s,points,c=safety,high=1.07){
  for(let i=1;i<points.length;i++){
    const [a,b]=[points[i-1],points[i]],l=Math.hypot(...a.map((v,k)=>b[k]-v)),n=Math.max(1,Math.round(l/1.8))
    for(const h of [high,high*.53])s.tube(PAINTED,c,[a[0],a[1]+h,a[2]],[b[0],b[1]+h,b[2]],.021,6)
    s.bar(PAINTED,c,[a[0],a[1]+.06,a[2]],[b[0],b[1]+.06,b[2]],.1,.006)
    for(let k=0;k<=n;k++){const p=a.map((v,e)=>v+(b[e]-v)*k/n);s.tube(PAINTED,c,p,[p[0],p[1]+high,p[2]],.021,6)}
  }
}
const bollard=(s,x,z)=>s.turned(PAINTED,safety,[x,0,z],Y,[[.085,0],[.085,1.02],[.07,1.07,true],[.03,1.095,true],[0,1.1]],{n:14})
/** A wall lamp under a shade, on a bracket. */
function lamp(s,x,y,z){
  s.tube(PAINTED,dark,[x,y,z],[x,y+.12,z+.55],.018,6)
  s.turned(PAINTED,0x39443f,[x,y-.08,z+.6],Y,[[.2,0],[.17,.06,true],[.05,.17,true],[0,.19]],{n:14})
}
/** A door that rolls up in sections, in a steel frame. */
function lifting(s,x,y,z,wide,high,c){
  const n=Math.round(high/.53),h=high/n
  for(let i=0;i<n;i++){
    s.box(SHEET,c,x,y+i*h+.006,z+.03,wide,h-.012,.045)
    for(const e of [-1,0,1])s.box(PAINTED,galvanized,x+e*wide*.42,y+i*h-.05,z+.056,.07,.1,.008)
  }
  s.box(PANE,0,x-wide*.22,y+high*.58,z+.057,.55,.28,.006)
  s.box(PANE,0,x+wide*.22,y+high*.58,z+.057,.55,.28,.006)
  for(const e of both)s.box(PAINTED,dark,x+e*(wide/2+.06),y,z+.05,.12,high+.12,.1)
  s.box(PAINTED,dark,x,y+high,z+.05,wide+.24,.14,.1)
}
/** A platform along a wall that faces south, at the height of a car's floor, with a canopy hung over it. */
function platform(s,from,to,z,deep=3.4,{canopy=5,c=0x6e7671}={}){
  const mid=(from+to)/2,long=to-from
  s.box(CONCRETE,concrete,mid,0,z+deep/2,long,1.16,deep)
  s.box(PAINTED,safety,mid,1.161,z+deep-.06,long,.012,.1)
  s.bar(PAINTED,steel,[from,1.11,z+deep],[to,1.11,z+deep],.1,.02)
  for(let x=from+1.2;x<to;x+=2.9)s.box(RUBBER,0x191a1a,x,.62,z+deep+.06,.26,.46,.12)
  // Steps at the near end, and a ramp is not needed: forklifts come through the building.
  for(let i=0;i<6;i++)s.box(CONCRETE,concrete,from-.15-.29*i,0,z+deep/2,.3,1.16-.193*(i+1),1.3)
  for(const e of both){
    const w=z+deep/2+e*.62
    for(const [x,y] of [[from-.1,1.16],[from-1.74,.1]])s.tube(PAINTED,safety,[x,y,w],[x,y+.95,w],.021,6)
    s.tube(PAINTED,safety,[from-.1,2.11,w],[from-1.74,1.05,w],.021,6)
  }
  if(!canopy)return
  const lift=.34,seam=[[0,0],[.375,0],[.385,.045],[.4,.045],[.41,0]]
  s.fold(SHEET,c,[mid,canopy,z+deep+.5],X,[0,1,.09],[0,lift,-deep-.5],ribs(long,.41,seam))
  s.fold(SHEET,0x8a8c86,[mid,canopy+lift-.05,z],X,[0,-1,-.09],[0,-lift,deep+.5],ribs(long,.41,[[0,0]]))
  s.box(PAINTED,dark,mid,canopy-.16,z+deep+.46,long,.2,.08)
  for(let x=from+.6;x<=to;x+=(long-1.2)/Math.max(1,Math.round(long/6))){
    s.box(PAINTED,steel,x,1.16,z+deep-.35,.15,canopy-1.2,.15)
    s.box(PAINTED,steel,x,1.16,z+deep-.35,.3,.02,.3)
    s.bar(PAINTED,steel,[x,canopy+.24,z],[x,canopy-.08,z+deep+.4],.16,.1)
    s.bar(PAINTED,steel,[x,canopy-.9,z+deep-.35],[x,canopy-.1,z+deep-1.2],.08,.08)
  }
}

/* ---------- A steel shed for moving freight between cars and trucks ---------- */
const PANEL=[[0,0],[.115,0],[.135,.032],[.17,.032],[.19,0]] // a rib an inch and a quarter high, every foot
function shed(parent,s,x,z,word,{wall=0x8fa3a6,trim=0x33474e,docks=-1}={}){
  const wide=54,deep=20,eave=7.4,rise=1.3
  s.placed([x,0,z],0,()=>{
    s.box(CONCRETE,concrete,0,0,-deep/2,wide+.1,1.16,deep+.1)
    for(const [m,along,out,long] of [[[0,1.16,0],X,Z,wide],[[0,1.16,-deep],W,N,wide],[[-wide/2,1.16,-deep/2],Z,W,deep],[[wide/2,1.16,-deep/2],N,X,deep]])
      s.fold(SHEET,wall,m,along,out,[0,eave-1.16,0],ribs(long,.3048,PANEL))
    s.face(SHEET,wall,[[wide/2,eave,0],[wide/2,eave,-deep],[wide/2,eave+rise,-deep/2]])
    s.face(SHEET,wall,[[-wide/2,eave,-deep],[-wide/2,eave,0],[-wide/2,eave+rise,-deep/2]])
    const seam=[[0,0],[.37,0],[.38,.05],[.395,.05],[.406,0]],over=.35,l=Math.hypot(rise,deep/2)
    s.fold(SHEET,0xa7adaa,[0,eave-over*rise/10,over],X,[0,deep/2/l,rise/l],[0,rise*(1+over/10),-deep/2-over],ribs(wide+.5,.406,seam))
    s.fold(SHEET,0xa7adaa,[0,eave-over*rise/10,-deep-over],W,[0,deep/2/l,-rise/l],[0,rise*(1+over/10),deep/2+over],ribs(wide+.5,.406,seam))
    s.box(SHEET,trim,0,eave+rise-.02,-deep/2,wide+.6,.1,.5)
    for(const e of both){
      for(const f of both)s.bar(SHEET,trim,[e*(wide/2+.22),eave-.1,-deep/2+f*(deep/2+over)],[e*(wide/2+.22),eave+rise-.02,-deep/2],.26,.05)
      for(const f of [0,-deep])s.box(SHEET,trim,e*wide/2,1.16,f,.22,eave-1.2,.22)
    }
    // Gutter and downpipes.
    s.box(SHEET,trim,0,eave-.16,.42,wide+.5,.14,.15)
    for(let k=-3;k<=3;k++){s.box(SHEET,trim,k*8.9,1.3,.09,.1,eave-1.5,.08);s.bar(SHEET,trim,[k*8.9,eave-.28,.09],[k*8.9,eave-.1,.4],.1,.08)}
    for(let k=-2;k<=2;k++){
      const m=k*9.6
      lifting(s,m,1.16,0,3.05,3.05,0xd9d5c6)
      lamp(s,m+2.35,4.35,.02)
      if(k<2){
        s.box(PAINTED,trim,m+4.8,1.16,.03,1.04,2.16,.06)
        s.box(PAINTED,0x5f3a2c,m+4.8,1.18,.07,.92,2.1,.045)
        s.box(PAINTED,galvanized,m+5.16,2.15,.12,.05,.14,.06)
        for(const e of both){
          s.box(PAINTED,white,m+4.8+e*1.55,2.35,.03,1.24,.95,.07)
          s.box(PANE,0,m+4.8+e*1.55,2.4,.07,1.12,.84,.01)
          s.box(PAINTED,white,m+4.8+e*1.55,2.4,.075,.035,.84,.02)
        }
      }
    }
    platform(s,-26,26,0,3.4,{canopy:5.15})
    // Fans on the ridge, and a stack from the heater.
    for(const k of [-18,-6,6,18])s.turned(PAINTED,galvanized,[k,eave+rise-.25,-deep/2],Y,[[.42,0],[.42,.55],[.78,.6],[.74,.86,true],[.3,1.02,true],[0,1.05]],{n:20})
    s.tube(PAINTED,galvanized,[21,eave+.2,-4],[21,eave+2.1,-4],.13,10)
    // Truck docks in one end, with rubber seals round the doors.
    s.placed([docks*wide/2,0,-deep/2],docks*TURN/2,()=>{
      for(const e of both){
        const m=e*4.4
        lifting(s,m,1.2,.01,2.6,2.9,0xd9d5c6)
        for(const f of both)s.box(RUBBER,0x141516,m+f*1.5,1.1,.24,.34,3.3,.46)
        s.box(RUBBER,0x141516,m,4.1,.24,3.34,.5,.46)
        for(const f of both){s.box(RUBBER,0x17181a,m+f*.95,.6,.08,.3,.5,.16);bollard(s,m+f*2.35,.9)}
        s.box(PAINTED,steel,m,1.12,.14,2,.05,.28)
      }
    })
  })
  words(parent,word,{at:[x,6.35,z+.045],wide:19,high:1.25,ink:"#22363d",paper:"#e4decb"})
}

/* ---------- A grain elevator poured without a stop ---------- */
function elevator(parent,s,x,z){
  const R=3.25,high=38.1,gap=2*R-.06,n=5
  s.placed([x,0,z-R],0,()=>{
    const west=-(n-1)/2*gap
    s.box(CONCRETE,concrete,0,0,-gap/2,n*gap+1.4,.35,2*gap+1)
    for(let i=0;i<n;i++)for(const row of [0,-gap]){
      s.turned(CONCRETE,i%2?0xc4baa7:0xbdb3a1,[west+i*gap,0,row],Y,[[R,0],[R,high]],{n:44})
      // Doors at the foot, and a vent at the top of each bin.
      if(!row){
        s.box(PAINTED,steel,west+i*gap,.35,R-.02,1.02,1.9,.14)
        s.box(PAINTED,0x6f7d78,west+i*gap,.4,R+.02,.9,1.78,.13)
      }
    }
    s.box(CONCRETE,0xaea48f,0,high,-gap/2,n*gap+.3,.3,2*gap+.5)
    for(let i=1;i<n;i++)for(const row of [R*.55,-gap-R*.55]){
      s.tube(PAINTED,galvanized,[west+i*gap,high+.3,row],[west+i*gap,high+1.1,row],.16,10)
      s.turned(PAINTED,galvanized,[west+i*gap,high+1.05,row],Y,[[.34,0],[.05,.24],[0,.25]],{n:12})
    }
    railing(s,[[-n*gap/2,high+.3,gap*.5],[n*gap/2,high+.3,gap*.5],[n*gap/2,high+.3,-1.5*gap]],0xb9b4a2)
    railing(s,[[-n*gap/2,high+.3,gap*.5],[-n*gap/2,high+.3,-1.5*gap]],0xb9b4a2)
    // The headhouse, where the legs lift the grain, and the gallery whose belt spreads it over the bins.
    const hx=west+.5*gap,hw=1.7*gap,hd=1.45*gap,top=high+15.2
    s.box(CONCRETE,0xbfb5a2,hx,high+.3,-gap/2,hw,top-high-.3,hd)
    s.box(CONCRETE,0xa59b87,hx,top,-gap/2,hw+.5,.34,hd+.5)
    s.box(ROOFING,0x4b4a47,hx,top+.34,-gap/2,hw+.1,.03,hd+.1)
    s.box(CONCRETE,0xbfb5a2,hx+1.6,top+.34,-gap/2,3.2,2.5,3)
    for(let f=0;f<4;f++)for(let i=-2;i<=2;i++){
      const y=high+1.7+f*3.6,wx=hx+i*hw/5.4,wz=-gap/2+hd/2
      s.box(CONCRETE,0x9b917e,wx,y-.12,wz+.03,1.12,.12,.14)
      s.box(PAINTED,0x3e4c48,wx,y,wz+.01,1.02,1.5,.05)
      s.box(PANE,0,wx,y+.05,wz+.03,.94,1.4,.03)
      for(const e of [-.16,.16])s.box(PAINTED,0x3e4c48,wx+e,y+.05,wz+.045,.03,1.4,.02)
      for(const e of [.5,.97])s.box(PAINTED,0x3e4c48,wx,y+e,wz+.045,.94,.03,.02)
    }
    const gx=hx+hw/2,gl=n*gap/2-gx
    s.fold(SHEET,0x8e9a98,[gx+gl/2,high+.3,-gap/2+1.9],X,Z,[0,2.9,0],ribs(gl,.3048,PANEL))
    s.fold(SHEET,0x8e9a98,[gx+gl/2,high+.3,-gap/2-1.9],W,N,[0,2.9,0],ribs(gl,.3048,PANEL))
    s.fold(SHEET,0x8e9a98,[gx+gl,high+.3,-gap/2],N,X,[0,3.2,0],ribs(3.8,.3048,PANEL))
    s.fold(SHEET,0xa7adaa,[gx+gl/2,high+3.18,-gap/2+2.05],X,[0,.99,.14],[0,.32,-2.05],ribs(gl+.3,.406,[[0,0],[.37,0],[.38,.05],[.395,.05],[.406,0]]))
    s.fold(SHEET,0xa7adaa,[gx+gl/2,high+3.18,-gap/2-2.05],W,[0,.99,-.14],[0,.32,2.05],ribs(gl+.3,.406,[[0,0],[.37,0],[.38,.05],[.395,.05],[.406,0]]))
    for(let k=1;k<gl/3;k++)s.box(PANE,0,gx+k*3,high+1.5,-gap/2+1.95,1.1,.8,.03)
    ladder(s,west+n*gap-gap*1.5,R-.1,.4,high+.3,.3)
    // The bin over the second track. Grain comes down to it in a pipe from the headhouse, and it fills cars by weight.
    const bx=6,bz=R-z-7,foot=12.6,legs=3.15
    for(const e of both)for(const f of both){
      const p=[bx+e*2.1,bz+f*legs]
      s.box(CONCRETE,concrete,p[0],0,p[1],.8,.5,.8)
      for(const w of both)s.box(PAINTED,steel,p[0],.5,p[1]+w*.12,.26,foot-.5,.02)
      s.box(PAINTED,steel,p[0],.5,p[1],.014,foot-.5,.24)
    }
    for(const e of both){
      s.bar(PAINTED,steel,[bx-2.1,foot-.15,bz+e*legs],[bx+2.1,foot-.15,bz+e*legs],.35,.18)
      s.bar(PAINTED,steel,[bx+e*2.1,foot-.15,bz-legs],[bx+e*2.1,foot-.15,bz+legs],.35,.18)
      for(const [a,b] of [[.6,6.5],[6.5,.6],[6.5,12.3],[12.3,6.5]])s.bar(PAINTED,steel,[bx-2.1,a,bz+e*legs],[bx+2.1,b,bz+e*legs],.075,.075)
      s.bar(PAINTED,steel,[bx-2.1,6.5,bz+e*legs],[bx+2.1,6.5,bz+e*legs],.15,.1)
      for(const f of both)s.bar(PAINTED,steel,[bx+f*2.1,8.4,bz+e*legs],[bx+f*2.1,foot-.3,bz+e*.5],.09,.09)
    }
    const bin=[[bx-2.3,bz-2.3],[bx+2.3,bz-2.3],[bx+2.3,bz+2.3],[bx-2.3,bz+2.3]]
    for(const [m,along,out] of [[[bx,foot,bz+2.3],X,Z],[[bx,foot,bz-2.3],W,N],[[bx-2.3,foot,bz],Z,W],[[bx+2.3,foot,bz],N,X]])s.fold(SHEET,0xa3a9a4,m,along,out,[0,5.4,0],ribs(4.6,.23,[[0,0],[.07,0],[.1,.045],[.15,.045],[.18,0]]))
    s.box(SHEET,0x8b918d,bx,foot+5.4,bz,4.8,.1,4.8)
    for(let i=0;i<4;i++){
      const [a,b]=[bin[(i+1)%4],bin[i]],low=p=>[bx+(p[0]-bx)*.12,foot-2.5,bz+(p[1]-bz)*.12]
      s.face(SHEET,0x949a95,[low(a),low(b),[b[0],foot,b[1]],[a[0],foot,a[1]]].reverse())
    }
    s.tube(PAINTED,safety,[bx,foot-3.6,bz],[bx,foot-2.4,bz],.31,16)
    s.tube(PAINTED,dark,[bx,foot-4.6,bz],[bx,foot-3.5,bz],.26,16)
    railing(s,[[bx-2.35,foot+5.5,bz+2.35],[bx+2.35,foot+5.5,bz+2.35],[bx+2.35,foot+5.5,bz-2.35]])
    const from=[hx+hw/2-1,high+6,-gap/2+hd/2],to=[bx,foot+6.6,bz]
    s.tube(PAINTED,0x8f9591,from,to,.23,14)
    s.tube(PAINTED,0x8f9591,[to[0],to[1]+.15,to[2]],[to[0],foot+5.4,to[2]],.23,14)
    const at=t=>from.map((v,i)=>v+(to[i]-v)*t)
    for(let i=0;i<14;i++){
      const [p,q]=[at(i/14),at((i+1)/14)],sag=v=>[v[0],v[1]-1.05,v[2]]
      s.tube(PAINTED,steel,sag(p),sag(q),.035,6)
      s.tube(PAINTED,steel,i%2?p:sag(p),i%2?sag(q):q,.022,5)
      s.tube(PAINTED,steel,p,sag(p),.022,5)
    }
    // Where trucks tip their loads: a drive-through shed over a grating.
    const tx=west+n*gap+4.2
    for(const [m,along,out,l] of [[[tx,0,2.6],X,Z,6.2],[[tx,0,-15.4],W,N,6.2]])for(const e of both)s.fold(SHEET,0x9ca6a2,[m[0]+e*2.55,0,m[2]],along,out,[0,6.1,0],ribs(1.1,.3048,PANEL))
    s.fold(SHEET,0x9ca6a2,[tx-3.1,0,-6.4],Z,W,[0,6.1,0],ribs(18,.3048,PANEL))
    s.fold(SHEET,0x9ca6a2,[tx+3.1,0,-6.4],N,X,[0,6.1,0],ribs(18,.3048,PANEL))
    for(const f of [2.62,-15.42])s.box(SHEET,0x9ca6a2,tx,4.9,f,4.1,1.2,.05)
    s.fold(SHEET,0x8b918d,[tx,6.1,2.9],X,[0,1,0],[0,0,-18.6],ribs(6.6,.406,[[0,0],[.37,0],[.38,.05],[.395,.05],[.406,0]]))
    s.box(PAINTED,dark,tx,.02,-6.4,3.2,.03,5)
    for(const e of both)for(const f of [2.9,-15.7])bollard(s,tx+e*2.3,f)
  })
  // One letter to a bin, as high as a man could reach from a swinging stage in three goes.
  ;[..."GRAIN"].forEach((letter,i)=>words(parent,letter,{at:[x+(i-2)*gap,28.5,z-R],wide:3.6,high:5.2,ink:"#2d4a45",round:R+.02}))
}

/* ---------- A brick mill ---------- */
function mill(parent,s,x,z){
  const bays=12,bay=5.1,wide=bays*bay+1.1,deep=4*bay+1.1,floors=5,storey=3.95,brick=0x71483b,sash=0x35463f
  const top=1.2+floors*storey
  const side=n=>{
    // Brick piers carry the floors, and steel windows fill what's between them.
    for(let i=0;i<=n;i++)s.box(BRICK,brick,(i-n/2)*bay,0,-.3,1.1,top+.2,.6)
    for(let f=0;f<=floors;f++)s.box(BRICK,brick,0,f?1.2+f*storey-.62:0,-.36,n*bay,f===floors?.82:f?1.5:2.05,.42)
    for(let f=0;f<floors;f++)for(let i=0;i<n;i++){
      const m=(i-(n-1)/2)*bay,y=f?2.08+f*storey:2.05,h=1.2+(f+1)*storey-.62-y,w=bay-1.1
      s.box(CONCRETE,0xb9ad96,m,y-.13,-.17,w+.1,.13,.3)
      s.box(CONCRETE,0xa89d88,m,y+h-.02,-.2,w+.06,.24,.3)
      s.box(PANE,0,m,y,-.42,w,h,.02)
      for(let k=0;k<=6;k++)s.box(PAINTED,sash,m+(k/6-.5)*(w-.04),y,-.39,k%3?.028:.06,h,.035)
      for(let k=0;k<=4;k++)s.box(PAINTED,sash,m,y+k/4*(h-.03),-.39,w,k%4?.028:.05,.035)
    }
    s.box(BRICK,0x633e33,0,top,-.26,n*bay+1.3,.24,.72)
    s.box(BRICK,brick,0,top+.24,-.3,n*bay+1.1,1.15,.5)
    s.box(CONCRETE,0xb9ad96,0,top+1.39,-.3,n*bay+1.25,.14,.66)
  }
  s.placed([x,0,z],0,()=>{
    side(bays)
    s.placed([0,0,-deep+0],TURN,()=>side(bays))
    for(const e of both)s.placed([e*(wide/2),0,-deep/2],e*TURN/2,()=>side(4))
    s.box(ROOFING,0x55534e,0,top-.1,-deep/2,wide-.8,.12,deep-.8)
    s.box(BRICK,brick,-16,top,-deep/2,8,5.4,7)
    s.box(CONCRETE,0xb9ad96,-16,top+5.4,-deep/2,8.3,.16,7.3)
    s.box(ROOFING,0x55534e,-16,top+5.56,-deep/2,7.9,.02,6.9)
    for(const k of [-4,6,17])s.turned(PAINTED,galvanized,[k,top,-deep/2-2],Y,[[.5,0],[.5,1.1],[.95,1.16],[.9,1.5,true],[.3,1.75,true],[0,1.78]],{n:20})
    // Two dust collectors, each a cyclone on legs.
    for(const k of [11,24]){
      s.turned(SHEET,0x8f9692,[k,top+1.2,-deep/2+3],Y,[[.14,0],[1.05,2.4],[1.05,4.1],[.5,4.35],[.5,5],[.72,5.05],[0,5.3]],{n:24})
      for(let q=0;q<4;q++){const t=TURN/4+q*TURN/2;s.tube(PAINTED,steel,[k+Math.cos(t)*1.1,top,-deep/2+3+Math.sin(t)*1.1],[k+Math.cos(t)*1.06,top+3.7,-deep/2+3+Math.sin(t)*1.06],.045,6)}
    }
    platform(s,-24,24,.05,3.4,{canopy:5.1,c:0x5f6a62})
    for(let k=-2;k<=2;k++)lifting(s,k*2*bay+bay/2,1.16,.02,3.05,2.75,0x6b5a48)
    // The boilerhouse chimney, with iron hoops.
    const cx=wide/2+7,cz=-deep+4,tall=36,r=y=>2.15-.024*y
    s.box(BRICK,brick,cx,0,cz,5.4,3.2,5.4)
    s.box(CONCRETE,0xb9ad96,cx,3.2,cz,5.6,.22,5.6)
    s.turned(BRICK,brick,[cx,3.4,cz],Y,[[r(0),0],[r(tall-2.4),tall-2.4],[r(tall-2.4)+.16,tall-2.2],[r(tall-2.4)+.16,tall-1.6],[r(tall-2.4)+.34,tall-1.4],[r(tall-2.4)+.34,tall-.5],[r(tall)+.1,tall],[r(tall)-.4,tall],[r(tall)-.4,tall-1]],{n:36})
    for(let y=4;y<tall-3;y+=5.2)s.turned(PAINTED,dark,[cx,3.4+y,cz],Y,[[r(y)+.02,0],[r(y)+.02,.09],[r(y)-.05,.09]],{n:36})
    ladder(s,cx,cz+2.05,3.4,3.4+tall-3,-.35)
  })
  words(parent,"SHORTLINE  MILLING  CO.",{at:[x,1.2+floors*storey+.82,z-.035],wide:30,high:1.06,ink:"#e9dfc6",font:"700 128px Georgia,serif"})
}

/* ---------- A railroad's water tank on legs ---------- */
function tank(parent,s,x,z){
  const R=4.27,legs=6,foot=27.4,shell=6.4,c=0x9ba5a2
  s.placed([x,0,z],0,()=>{
    const at=(k,y)=>{const t=TURN/legs+k*2*TURN/legs,r=R+.12+(foot-y)*.052;return [Math.cos(t)*r,y,Math.sin(t)*r]}
    const levels=[.6,9.4,18.2,foot]
    for(let k=0;k<legs;k++){
      const p=at(k,0),q=at(k,foot+1.6),t=TURN/legs+k*2*TURN/legs,side=[-Math.sin(t)*.15,0,Math.cos(t)*.15]
      s.box(CONCRETE,concrete,p[0],0,p[2],1.15,.55,1.15,-t)
      // Two channels laced together.
      for(const e of both)s.bar(PAINTED,c,[p[0]+side[0]*e,.55,p[2]+side[2]*e],[q[0]+side[0]*e,q[1],q[2]+side[2]*e],.03,.26)
      for(let i=0;i<40;i++){
        const a=at(k,.7+i*.68),b=at(k,.7+(i+1)*.68),e=i%2?1:-1
        s.bar(PAINTED,c,[a[0]+side[0]*e,a[1],a[2]+side[2]*e],[b[0]-side[0]*e,b[1],b[2]-side[2]*e],.05,.01)
      }
      for(let i=0;i<3;i++){
        const [a,b]=[at(k,levels[i]),at(k+1,levels[i+1])],[d,e]=[at(k+1,levels[i]),at(k,levels[i+1])]
        s.tube(PAINTED,c,a,b,.017,5)
        s.tube(PAINTED,c,d,e,.017,5)
        if(i)s.bar(PAINTED,c,a,d,.17,.12)
      }
    }
    // Plates in rings, each lapped over the next and riveted, with a round bottom and a cone for a roof.
    const bowl=Array.from({length:9},(_,i)=>{const t=Math.PI/2*i/8;return [R*Math.sin(t),foot-R*.92*Math.cos(t),i>0&&i<8]})
    bowl[0][0]=.5
    s.turned(PAINTED,c,[0,0,0],Y,[...bowl,[R,foot+shell]],{n:48})
    for(const y of [foot,foot+1.6,foot+3.2,foot+4.8,foot+shell-.1])s.turned(PAINTED,c,[0,y,0],Y,[[R,-.05],[R+.012,-.05],[R+.012,.05],[R,.05]],{n:48})
    for(const y of [foot+1.6,foot+3.2,foot+4.8])for(let i=0;i<72;i++)for(const e of both){
      const t=2*TURN*i/72,q=[Math.cos(t)*(R+.012),y+e*.03,Math.sin(t)*(R+.012)]
      s.turned(PAINTED,c,q,[Math.cos(t),0,Math.sin(t)],[[.016,0],[.009,.01],[0,.012]],{n:5})
    }
    s.turned(PAINTED,0x7f8987,[0,foot+shell,0],Y,[[R+.22,-.06],[R+.24,0],[.32,2.35],[.3,2.6],[.12,2.8,true],[0,2.86]],{n:48})
    s.turned(PAINTED,c,[0,foot+shell+2.8,0],Y,[[.03,0],[.03,.5],[.14,.62,true],[.03,.76,true],[0,1.5]],{n:12})
    s.turned(PAINTED,0x87918e,[0,0,0],Y,[[.75,0],[.75,.5],[.46,.55],[.46,foot-R*.92+.1]],{n:24})
    // A walk round the foot of the shell.
    s.turned(PAINTED,steel,[0,foot-.02,0],Y,[[R,0],[R+.86,0],[R+.86,.1],[R,.1]],{n:48})
    for(const h of [.6,1.12])for(let i=0;i<48;i++){
      const p=t=>[Math.cos(t)*(R+.82),foot+.08+h,Math.sin(t)*(R+.82)]
      s.tube(PAINTED,c,p(2*TURN*i/48),p(2*TURN*(i+1)/48),.018,5)
      if(h>1&&i%2===0){const q=p(2*TURN*i/48);s.tube(PAINTED,c,[q[0],foot,q[2]],q,.018,5)}
    }
    const [a,b]=[at(1,2.5),at(1,foot)]
    for(const e of both)s.bar(PAINTED,steel,[a[0]+e*.2,a[1],a[2]+.3],[b[0]+e*.2,b[1],b[2]+.3],.05,.01)
    for(let i=0;i<80;i++){const p=a.map((v,k)=>v+(b[k]-v)*i/80);s.tube(PAINTED,steel,[p[0]-.2,p[1],p[2]+.3],[p[0]+.2,p[1],p[2]+.3],.009,4)}
  })
  words(parent,"SHORTLINE",{at:[x,foot+3.5,z],wide:8.6,high:1.5,ink:"#26343a",round:R+.03})
}

/* ---------- Boxes, trailers and the tractor that moves them ---------- */
const FOLD=[[0,0],[.072,0],[.14,-.036],[.21,-.036]]
/** A forty-foot high-cube container on its bottom castings, its doors to the east. */
function container(s,c){
  const long=12.192,wide=2.438,high=2.896,l=long/2,w=wide/2
  s.fold(PAINTED,c,[0,.17,w-.012],X,Z,[0,high-.24,0],ribs(long-.36,.278,FOLD))
  s.fold(PAINTED,c,[0,.17,-w+.012],W,N,[0,high-.24,0],ribs(long-.36,.278,FOLD))
  s.fold(PAINTED,c,[-l+.02,.17,0],Z,W,[0,high-.24,0],ribs(wide-.3,.25,[[0,0],[.11,0],[.128,-.0456],[.232,-.0456]]))
  s.fold(PAINTED,c,[0,high-.012,w-.05],X,Y,[0,0,-wide+.1],ribs(long-.4,.209,[[0,0],[.091,0],[.1045,-.02],[.1955,-.02]]))
  for(const e of both){
    s.box(PAINTED,c,0,.03,e*(w-.025),long-.3,.158,.05)
    s.box(PAINTED,c,0,high-.075,e*(w-.03),long-.3,.06,.06)
    for(const f of both){
      s.box(PAINTED,c,f*(l-.08),.1,e*(w-.075),.16,high-.2,.15)
      for(const y of [0,high-.118]){
        s.box(PAINTED,c,f*(l-.089),y,e*(w-.081),.178,.118,.162)
        s.box(RUBBER,0x08090a,f*(l-.089),y+.028,e*(w+.0006),.08,.062,.002)
        s.box(RUBBER,0x08090a,f*(l+.0006),y+.028,e*(w-.085),.002,.062,.05)
      }
    }
  }
  for(const f of both)for(const y of [.03,high-.1])s.box(PAINTED,c,f*(l-.05),y,0,.1,f>0?.12:.1,wide-.3)
  // The doors: two leaves with four bars that lock into the frame.
  for(const e of both){
    s.box(PAINTED,c,l-.045,.17,e*.565,.05,high-.34,1.1)
    for(const y of [.3,.82,1.34,1.86,2.38])s.box(PAINTED,c,l-.018,y,e*.565,.012,.36,.98)
    s.box(RUBBER,0x15171a,l-.02,.16,e*.012,.014,high-.32,.02)
    for(const q of [.24,.86]){
      s.tube(PAINTED,galvanized,[l+.012,.13,e*q],[l+.012,high-.12,e*q],.017,8)
      for(const y of [.12,high-.2])s.box(PAINTED,galvanized,l+.006,y,e*q,.04,.09,.12)
      for(const y of [.6,1.25,1.9,2.4])s.box(PAINTED,galvanized,l+.004,y,e*q,.03,.05,.09)
      s.bar(PAINTED,galvanized,[l+.035,1.1,e*q],[l+.035,1.06,e*(q+.46)],.03,.012)
    }
    for(const y of [.4,1.1,1.8,2.5])s.box(PAINTED,c,l-.012,y,e*(w-.13),.03,.13,.09)
  }
  s.box(PAINTED,0x4c3a2a,0,.13,0,long-.4,.03,wide-.12)
}
function wheels(s,x,z,{twin=true,r=.51}={}){
  for(const e of both){
    const o=z+e*(twin?.93:1.03)
    for(const q of twin?[0,.33]:[0]){
      const m=o+e*(q-(twin?.165:0))
      s.turned(RUBBER,0x1c1d1e,[x,r,m-e*.14],[0,0,e],[[r*.56,0],[r*.94,.0],[r,.05,true],[r,.23,true],[r*.94,.28],[r*.56,.28]],{n:28})
    }
    const face=o+e*(twin?.31:.12)
    s.turned(PAINTED,0xc7c9c5,[x,r,face-e*.12],[0,0,e],[[r*.57,.14],[r*.5,.13],[r*.47,-.02],[r*.24,-.02],[r*.22,.06],[r*.12,.1],[0,.1]],{n:24})
    for(let i=0;i<10;i++){const t=TURN*i/5;s.tube(PAINTED,0x85888a,[x+Math.cos(t)*r*.32,r+Math.sin(t)*r*.32,face-e*.14],[x+Math.cos(t)*r*.32,r+Math.sin(t)*r*.32,face-e*.095],.017,6)}
  }
  s.tube(PAINTED,dark,[x,r,z-.9],[x,r,z+.9],.065,10)
}
/** A 53-foot van trailer, its doors to the west, standing on its legs. */
function trailer(s,c=0xdcdcd6){
  const l=16.15/2,w=1.295,floor=1.18,top=4.11
  s.box(SHEET,c,0,floor,0,2*l-.1,top-floor-.05,2*w-.02)
  s.box(SHEET,0xc8cac6,0,top-.06,0,2*l,.06,2*w-.06)
  for(const e of both){
    s.box(PAINTED,0xb5b9b8,0,floor-.02,e*(w-.01),2*l,.2,.04)
    s.box(PAINTED,0xb5b9b8,0,top-.16,e*(w-.01),2*l,.12,.035)
    for(const f of both)s.box(PAINTED,0xb5b9b8,f*(l-.04),floor,e*(w-.04),.1,top-floor-.03,.1)
    for(let x=-l+1.22;x<l-.6;x+=1.22)s.box(SHEET,c,x,floor+.18,e*(w-.008),.05,top-floor-.34,.008)
    for(let i=0;i<13;i++)s.box(PAINTED,i%2?0xe8e8e2:0xa81f1a,-l+.8+i*1.2,floor+.03,e*(w+.012),.46,.05,.003)
    // Skirts that keep the wind out from under it.
    s.box(SHEET,0xcfd0cb,1.1,.36,e*(w-.07),7.2,floor-.38,.02)
    s.box(PAINTED,steel,l-2.6,.12,e*.72,.12,floor-.1,.12)
    s.box(PAINTED,steel,l-2.6,.0,e*.72,.3,.12,.3)
  }
  s.bar(PAINTED,steel,[l-2.6,.7,-.72],[l-2.6,.7,.72],.07,.07)
  for(let x=-l+.4;x<l;x+=.6)s.box(PAINTED,dark,x,floor-.12,0,.07,.11,2*w-.1)
  for(const x of [-l+1.4,-l+2.62])wheels(s,x,0)
  s.box(PAINTED,dark,-l+2,.82,0,2.6,.3,1.05)
  // Doors, lamps, and the bar that keeps cars from going under.
  for(const e of both){
    s.box(SHEET,c,-l+.02,floor+.12,e*.63,.05,top-floor-.3,1.22)
    for(const q of [.32,.95])s.tube(PAINTED,galvanized,[-l-.03,floor+.1,e*q],[-l-.03,top-.16,e*q],.014,6)
    s.box(PAINTED,0xb3201a,-l-.01,floor-.02,e*1.02,.03,.1,.24)
    s.box(PAINTED,steel,-l+.1,.5,e*.5,.09,floor-.5,.09)
  }
  s.box(PAINTED,0xb3201a,-l+.04,.47,0,.1,.11,2.3)
}
/** A yard tractor: one seat, a flat face, and a fifth wheel that lifts. Its front is to the east. */
function hostler(s,c=0xe9e4d4){
  const base=2.946,z=-.42
  for(const e of both)s.bar(PAINTED,dark,[-2.05,.86,e*.43],[2.35,.86,e*.43],.26,.09)
  wheels(s,-base/2,0)
  wheels(s,base/2,0,{twin:false})
  s.box(PAINTED,safety,2.4,.52,0,.16,.42,2.3)
  s.box(PAINTED,c,1.15,.98,.62,2.3,.62,1.18)
  s.box(PAINTED,dark,2.31,1.06,.62,.02,.44,.98)
  for(let i=0;i<7;i++)s.box(PAINTED,steel,2.325,1.09+i*.06,.62,.02,.022,.94)
  // The cab: posts and sheet with real openings, dark inside.
  const x0=.62,x1=2.28,a=z-.66,b=z+.62,floor=1.0,sill=1.86,head=2.82,roof=3.02
  s.box(PAINTED,0x17191b,(x0+x1)/2,floor,z-.02,x1-x0-.12,sill-floor,1.16)
  s.box(PAINTED,0x26282a,x0+.42,floor+.5,z,.5,.62,.52)
  s.box(PAINTED,0x26282a,x0+.24,floor+.95,z,.13,.75,.5)
  s.tube(PAINTED,0x111213,[x1-.5,sill-.08,z],[x1-.62,sill+.1,z],.2,16)
  for(const q of [a,b])s.box(PAINTED,c,(x0+x1)/2,floor-.02,q,x1-x0,sill-floor+.02,.05)
  for(const q of [x0,x1])s.box(PAINTED,c,q,floor-.02,z-.02,.05,sill-floor+.02,1.28)
  for(const p of [x0+.03,x1-.03])for(const q of [a+.03,b-.03])s.box(PAINTED,c,p,sill,q,.08,head-sill,.08)
  for(const q of [a,b]){s.box(PANE,0,(x0+x1)/2,sill,q,x1-x0-.12,head-sill,.012);s.box(PAINTED,c,(x0+x1)/2+.1,sill,q,.05,head-sill,.03)}
  for(const q of [x0,x1])s.box(PANE,0,q,sill,z-.02,.012,head-sill,1.14)
  s.box(PAINTED,c,(x0+x1)/2,head,z-.02,x1-x0+.14,.12,1.42)
  s.box(PAINTED,c,(x0+x1)/2,head+.12,z-.02,x1-x0-.1,roof-head-.1,1.2)
  s.turned(PAINTED,0xe08a12,[1.1,roof,z],Y,[[.07,0],[.07,.1],[.05,.16,true],[0,.18]],{n:14})
  for(const q of [a-.24,b+.24]){s.box(PAINTED,dark,x1-.05,1.95,q,.09,.52,.2);s.bar(PAINTED,dark,[x1-.05,2.3,q],[x1-.1,2.42,q<z?a:b],.025,.025)}
  s.tube(PAINTED,0x6a6c6b,[.35,1,.95],[.35,3.15,.95],.055,10)
  s.box(PAINTED,steel,-.5,1.0,0,1.9,.04,1.05)
  s.turned(PAINTED,0x202224,[-base/2+.1,1.14,0],Y,[[0,0],[.46,0],[.46,.07],[.1,.07],[.1,.02],[0,.02]],{n:28})
  for(const e of both){s.box(PAINTED,0xf2efdc,2.49,.68,e*.82,.03,.14,.2);s.box(PAINTED,0xb3201a,-2.06,.8,e*.7,.03,.1,.16);s.box(RUBBER,0x18191a,-2.2,.34,e*.93,.012,.6,.6)}
  for(const q of [.42,.72])s.box(PAINTED,steel,1.1,q,a-.12,.5,.03,.24)
}

/* ---------- Beside the track ---------- */
/** A line of poles from station to station of the wire, which hangs by its own weight between them. */
export function wires(parent){
  const z=WIRES,s=site(),span=43,REACH=16,arms=[-1.12,-.42,.42,1.12]
  for(let i=-REACH;i<=REACH;i++){
    const x=i*span+18,lean=.012*Math.sin(i*5.3)
    s.tube(TIMBER,0x6b5642,[x,-.3,z],[x+lean*9,9.1,z+lean*5],.165,12,.115)
    s.box(TIMBER,0x75604a,x+lean*8+.13,8.35,z,.095,.12,2.6)
    for(const e of both)s.bar(PAINTED,galvanized,[x+lean*8+.19,8.36,z+e*.72],[x+lean*8+.14,7.75,z+e*.06],.035,.006)
    for(const a of arms){
      s.tube(PAINTED,galvanized,[x+lean*8+.13,8.46,z+a],[x+lean*8+.13,8.6,z+a],.01,5)
      s.turned(PANE,0x3d6d64,[x+lean*8+.13,8.57,z+a],Y,[[.045,0],[.06,.02,true],[.05,.06,true],[.032,.075],[.036,.11,true],[.02,.135,true],[0,.14]],{n:12})
      if(i===REACH)continue
      const next=.012*Math.sin((i+1)*5.3)
      // The curve of a hanging wire, near enough a parabola when it's this tight.
      const p=t=>[x+lean*8+.13+(span+(next-lean)*8)*t,8.665-.62*4*t*(1-t),z+a]
      for(let k=0;k<14;k++)s.tube(PAINTED,0x4a4c48,p(k/14),p((k+1)/14),.007,3)
    }
    if(i%4===0){
      s.turned(PAINTED,0x8e9594,[x+.02,6.4,z+.42],Y,[[.21,0],[.23,.03],[.23,.85],[.24,.87],[.1,.97,true],[0,.99]],{n:20})
      for(const e of both){s.turned(PAINTED,0x5d3b2a,[x+e*.1,7.36,z+.42],Y,[[.03,0],[.055,.03],[.03,.07],[.05,.1],[.02,.16],[0,.18]],{n:10});s.tube(PAINTED,0x33352f,[x+e*.1,7.52,z+.42],[x+.1,8.6,z+e*.42],.006,4)}
      s.box(PAINTED,steel,x+.02,6.7,z+.2,.12,.3,.14)
    }
  }
  const mesh=s.finish()
  mesh.position.y=GROUND
  parent.add(mesh)
}
/** A post that marks where a section ends, on concrete, with a word on its plate and paint on both rails. */
export function limit(parent,gauge,word){
  const s=site(),yellow=0xf2b01e,z=2.95,web=gauge/2+.037
  s.box(CONCRETE,concrete,0,-1.05,z,.46,.85,.46)
  s.box(PAINTED,galvanized,0,-.2,z,.22,.016,.22)
  for(const e of both)for(const f of both)s.tube(PAINTED,0x6d7170,[e*.075,-.2,z+f*.075],[e*.075,-.14,z+f*.075],.011,6)
  s.box(PAINTED,yellow,0,-.19,z-.03,.09,2.5,.008)
  for(const e of both)s.box(PAINTED,yellow,e*.045,-.19,z,.006,2.5,.06)
  s.box(PAINTED,yellow,0,1.62,z+.035,.62,.5,.004)
  for(const e of both)for(const y of [1.68,2.05])s.tube(PAINTED,0x8b8f8d,[e*.27,y,z+.036],[e*.27,y,z+.044],.01,6)
  // Paint on the outside and the foot of the rails.
  for(const e of both){s.box(PAINTED,yellow,0,-.1315,e*(web+.0105),.11,.076,.004);s.box(PAINTED,yellow,0,-.045,e*(web+.0375),.11,.03,.003)}
  parent.add(s.finish())
  words(parent,word,{at:[0,1.87,z+.0385],wide:.56,high:.2,ink:"#15171a",paper:"#f2b01e"})
}
/** Two posts and a board with the yard's name, to be read from a train on either track. */
function nameboard(parent,s,x,z,name){
  for(const e of both){s.box(TIMBER,0xd8d2c0,x+e*1.9,0,z,.14,3.35,.14);s.box(CONCRETE,concrete,x+e*1.9,0,z,.4,.08,.4)}
  s.box(PAINTED,0x1f3a37,x,2.2,z,4.3,.86,.05)
  s.box(PAINTED,0xe8dfc8,x,2.16,z,4.4,.05,.09)
  s.box(PAINTED,0xe8dfc8,x,3.05,z,4.4,.05,.09)
  for(const e of both)words(parent,name,{at:[x,2.63,z+e*.031],turn:e>0?0:TURN,wide:4.1,high:.66,ink:"#f1e6c8",paper:"#1f3a37"})
}
/** What stops a car at the end of a track: two bent rails braced against the ties, with a face for the coupler. */
function stop(s,x,z,way,gauge){
  const rail=GROUND*-1,half=gauge/2+.04
  for(const e of both){
    s.bar(PAINTED,0x9b2f1f,[x-way*1.5,rail-.02,z+e*half],[x,rail+1.02,z+e*.32],.14,.07)
    s.bar(PAINTED,0x9b2f1f,[x+way*.9,rail-.02,z+e*half],[x,rail+1.02,z+e*.32],.14,.07)
  }
  s.box(PAINTED,0x9b2f1f,x-way*.06,rail+.68,z,.16,.44,.95)
  s.box(RUBBER,0x1d1c1b,x-way*.17,rail+.74,z,.08,.32,.6)
}

/** The levelled ground of a yard and where its second track runs, both from the yard's own chainage. */
export const PAD={from:-132,to:132,north:-66,south:-10.6},SIDING=[-380,380],WIRES=-12.7
/** Where nothing grows at a yard: west and east ends, north and south sides. Plants keep a few metres off these. */
export const CLEAR=[[PAD.from+3,PAD.to-3,PAD.north+3,PAD.south-1],[...SIDING,-7,-7],[-688,688,WIRES,WIRES]]
/** Everything that stands at one yard. */
export function yard(id,gauge){
  const group=new T.Group(),s=site(),second=SECOND,name=spec.yardNames[id].toUpperCase(),{from,to,north,south}=PAD
  s.face(GRAVEL,0x8b8273,[[from,0,south],[to,0,south],[to,0,north],[from,0,north]])
  for(const [a,b,d,e] of [[[from,south],[to,south],0,1],[[to,south],[to,north],1,0],[[to,north],[from,north],0,-1],[[from,north],[from,south],-1,0]])
    s.face(GRAVEL,0x7c7364,[[a[0]+d*.9+(d?0:Math.sign(a[0])*.9),-.3,a[1]+e*.9+(e?0:Math.sign(a[1]-(north+south)/2)*.9)],[b[0]+d*.9+(d?0:Math.sign(b[0])*.9),-.3,b[1]+e*.9+(e?0:Math.sign(b[1]-(north+south)/2)*.9)],[b[0],0,b[1]],[a[0],0,a[1]]])
  for(const e of both)stop(s,SIDING[e>0?1:0]-e*1.6,second,e,gauge)
  const box=(c,x,y,z,turn=0)=>s.placed([x,y,z],turn,()=>container(s,c))
  const colours=[0x7d3a2c,0x2c5a63,0x9a5a2c,0x4f5d6b,0x8f8a7c,0x355a43,0x26466b]
  const stack=(x,z,n,seed)=>{
    for(let i=0;i<n;i++)for(let k=0;k<1+(i*seed+seed)%3%2+(i%3===1);k++)box(colours[(i*3+k*2+seed)%colours.length],x+i*12.75,k*2.9,z,(i+k)%2?TURN:0)
  }
  if(id===4){
    elevator(group,s,-26,-17)
    shed(group,s,56,-31,"BULK  RECEIVING",{wall:0xa9a48f,docks:1})
    s.placed([14.5,0,-45],TURN/2,()=>trailer(s))
    s.placed([8,0,-28],.35,()=>hostler(s,0xd9b13a))
  }else if(id===5){
    mill(group,s,-42,-27)
    tank(group,s,24,-43)
    shed(group,s,76,-31,"MILL  SHIPPING",{wall:0x9a9f96,trim:0x4d3a2e,docks:1})
    s.placed([22,0,-20],0,()=>trailer(s,0xd2cfc2))
    // Coupled: its fifth wheel is under the trailer's kingpin, 36 inches back from the front.
    s.placed([22+16.15/2-.914+2.946/2-.1,0,-20],0,()=>hostler(s))
  }else{
    const side=id===2?-1:1,m=side*44
    shed(group,s,m,-31,(id===3?"JUNCTION":name)+"  TRANSFER",{wall:id===3?0xa59a83:0x8fa3a6,trim:id===3?0x5a3a2a:0x33474e,docks:side})
    for(const [k,c] of [[-1,0xdcdcd6],[1,0xcfd6d6]])s.placed([m+side*(27+8.6),0,-41+k*4.4],side>0?0:TURN,()=>trailer(s,c))
    s.placed([m-side*36,0,-25],side>0?.25:TURN-.25,()=>hostler(s))
    stack(side>0?-122:58,-36,5,2)
    stack(side>0?-109.5:70.5,-42.5,4,1)
    if(id===3)elevator(group,s,-46,-17)
    else tank(group,s,-side*21,-46)
  }
  nameboard(group,s,id===1||id===3?11:-11,-12.4,name)
  group.add(s.finish())
  group.position.y=GROUND
  return group
}
