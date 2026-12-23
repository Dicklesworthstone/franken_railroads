// Two more Greenbrier cars above their trucks. The builder's figures were read from search-engine extracts of its
// pages at gbrx.com/railcars, which refused to be fetched directly:
//   53' Husky-Stack single well car (/railcars/53-husky-stack-car/): inside length 53'-0", over couplers 76'-8.75",
//   inside width 8'-11.5", extreme width 9'-10.75", light weight 51,000 lb, load limit 169,000 lb, AAR Plate H;
//   containers of 20 to 53 ft in the well and 40 to 53 ft on top.
//   Multi-Max autorack (/railcars/multi-max/): inside length 89'-9.5", over couplers 93'-10", extreme width
//   10'-8 7/16", extreme height 19'-0", light weight 98,500-104,000 lb, load limit 72,000-80,000 lb, gross rail load
//   176,000-184,000 lb, AAR Plate J. Its base car (/railcars/89-low-level-flatcar-for-automotive-service/): rail to
//   loading deck 3'-3.625". Truck centres 64'-0" and a bi-level A deck 80" high are from the builder's Auto-Max
//   conversion page (/sustainable-conversions/auto-max-bi-level-deck-conversion/), the same family of 89-ft racks.
//   BNSF's table for its enclosed tri-level racks (american-rails.com/racks.html): 90'-0" over strikers, 9'-1 3/8"
//   inside, decks 62 7/8, 62 3/8 and 69 3/16 in clear. Those don't fit under this car's roof on this car's deck, so
//   they keep their proportions and shrink to fit.
// Containers: ISO 668 for the 40-ft high cube (12,192 x 2,438 x 2,896 mm, its fittings 11,985 mm apart along it and
// 2,259 mm across), ISO 1161 for the corner fittings (178 x 162 x 118 mm, top hole about 124 x 63 mm), and the domestic
// box at 53'-0" x 8'-6" x 9'-6", with fittings at the 40-ft places so it can ride on a 40. Marks are laid out as
// ISO 6346 has them: owner code, serial and check digit, size and type, and hatched stripes on boxes over 2.6 m high.
// A box in the bottom of a well rides about 10 in above the rail (FRA, An evaluation of hazmat double stack COFC
// configurations, 1990; US 5,730,063). The well's side sill depth, end structure, guides, stiffeners and floor, the
// rack's posts, eaves, roof, doors and perforations, the boxes' corrugations and door gear, and the well car's truck
// centres (64 ft, so the wheels clear the well's end walls) are estimates made to fit the figures above, not
// measured from drawings or photographs. Owners, paint, marks and numbers are made up; a match with a registered
// owner code would be chance. Metres, +X forward, +Y up from the rail, +Z right. The hand brake is at +X.
import * as T from "three"
import {batch,owned,serial,sides,surfaces,weather} from "./forge.js"
import {mirror,round,slab,turned} from "./solids.js"
import {along,enamel,rail} from "./locomotive.js"
import {cylinder} from "./rigging.js"

const FLAT=[Math.PI/2,0,0],iron=0x5c5953,gear=0x6f6b63
const lerp=(a,b,t)=>a+(b-a)*t,ft=(f,i=0)=>(12*f+i)*.0254

/** The well car's figures. `reach` is how far short of the coupler's pulling face its body stops. */
export const WELL={inside:ft(53),over:ft(76,8.75),width:ft(8,11.5),extreme:ft(9,10.75),seat:ft(0,10),centers:ft(64),reach:.2}
/** The autorack's. Its couplers stand further out than other cars' by the difference between its two lengths. */
export const RACK={inside:ft(89,9.5),over:ft(93,10),strikers:ft(90),extreme:ft(10,8+7/16),high:ft(19),deck:ft(3,3.625),
  centers:ft(64),width:ft(9,1+3/8),bi:ft(0,80),tri:[62.875,62.375,69.1875].map(i=>ft(0,i)),reach:.2+(ft(93,10)-ft(90))/2-.425}
/** The boxes. */
export const BOX={iso:{L:12.192,W:2.438,S:11.985,P:2.259},dom:{L:ft(53),W:ft(8,6)},high:ft(9,6),fitting:[.178,.162,.118]}
/** What a well car may carry, bottom box first. */
export const LOADS={"53/53":["53","53"],"40/53":["40","53"],"53":["53",null],empty:[null,null]}
export const LEVELS=["tri-level","bi-level"]

/* ---------- Sheet metal ---------- */
/** A polygon's normal by Newell's method, which a bent or degenerate one doesn't upset. */
function newell(q){
  const n=[0,0,0]
  q.forEach((p,i)=>{const r=q[(i+1)%q.length];n[0]+=(p[1]-r[1])*(p[2]+r[2]);n[1]+=(p[2]-r[2])*(p[0]+r[0]);n[2]+=(p[0]-r[0])*(p[1]+r[1])})
  const l=Math.hypot(...n)||1
  return n.map(v=>v/l)
}
/** Flat faces, each a list of corners in order round it, kept sharp. `uv(p)` gives a corner's place in a picture. */
function faces(b,color,list,mat=enamel,uv){
  const v={pos:[],norm:[],rgb:[],uv:[],idx:[]},c=new T.Color(color)
  for(const q of list){
    const k=v.pos.length/3,n=newell(q)
    for(const p of q){
      const a=b.shade?b.shade(...p):1
      v.pos.push(...p);v.norm.push(...n);v.rgb.push(c.r*a,c.g*a,c.b*a);v.uv.push(...(uv?uv(p):[1,1]))
    }
    for(let i=2;i<q.length;i++)v.idx.push(k,k+i-1,k+i)
  }
  b.surface(mat,v)
}
/** A sheet bent to `profile`, [along, out] pairs, drawn across from edge 0 to edge 1 by `at(point, edge)`. It faces `out`. */
function sweep(b,color,profile,at,out,mat=enamel){
  const list=[]
  for(let i=1;i<profile.length;i++){
    const p=profile[i-1],q=profile[i],f=[at(p,0),at(q,0),at(q,1),at(p,1)],n=newell(f)
    list.push(n[0]*out[0]+n[1]*out[1]+n[2]*out[2]>0?f:f.reverse())
  }
  faces(b,color,list,mat)
}
/** Trapezoidal corrugation from a to b at about `pitch`: a flat, a slope `deep` in, a flat and a slope back. */
function flutes(a,b,pitch,deep,[f,g,h]=[.26,.244,.252]){
  const n=Math.max(1,Math.round((b-a)/pitch)),p=(b-a)/n,out=[[a,0]]
  for(let i=0;i<n;i++){const u=a+i*p;out.push([u+f*p,0],[u+(f+g)*p,-deep],[u+(f+g+h)*p,-deep],[u+p,0])}
  return out
}
/** How far in a profile is at `u`. */
function depth(profile,u){
  for(let i=1;i<profile.length;i++){const [a,w]=profile[i-1],[c,y]=profile[i];if(u<=c)return c>a?lerp(w,y,(u-a)/(c-a)):y}
  return profile.at(-1)[1]
}
/** Where a profile bends, as fractions of the way from u0 to u1, in order. */
const bends=(profile,u0,u1)=>[0,...profile.map(([u])=>(u-u0)/(u1-u0)).filter(t=>t>1e-6&&t<1-1e-6).sort((a,c)=>a-c),1]
/**
 * A picture on a surface: `place(t, v)` runs from its lower left (0, 0) to its upper right (1, 1) as seen from outside.
 * It's cut at `ts` across and `vs` up so it lies on every bend.
 */
function printed(b,mat,rect,place,ts=[0,1],vs=[0,1]){
  for(let i=1;i<ts.length;i++)for(let j=1;j<vs.length;j++){
    const [t0,t1,v0,v1]=[ts[i-1],ts[i],vs[j-1],vs[j]]
    b.panel(0xffffff,[place(t0,v0),place(t1,v0),place(t1,v1),place(t0,v1)],mat,[rect[0]+rect[2]*t0,rect[1]+rect[3]*v0,rect[2]*(t1-t0),rect[3]*(v1-v0)])
  }
}
/** Draws with `draw` into a batch of its own, then puts the result into `b` turned by `q` and moved to `to`. */
function placed(b,draw,to,q){
  const own=batch({plain:true}),m=new T.Matrix4().compose(new T.Vector3(...to),q,new T.Vector3(1,1,1)),n=new T.Matrix3().getNormalMatrix(m),p=new T.Vector3()
  draw(own)
  for(const mesh of own.finish().children){
    const g=mesh.geometry,a=g.attributes,v={pos:[],norm:[],rgb:[],uv:[],idx:Array.from(g.index.array)}
    for(let i=0;i<a.position.count;i++){
      p.fromBufferAttribute(a.position,i).applyMatrix4(m);v.pos.push(p.x,p.y,p.z)
      const dim=b.shade?b.shade(p.x,p.y,p.z):1
      v.rgb.push(a.color.getX(i)*dim,a.color.getY(i)*dim,a.color.getZ(i)*dim)
      p.fromBufferAttribute(a.normal,i).applyMatrix3(n).normalize();v.norm.push(p.x,p.y,p.z)
      v.uv.push(a.uv.getX(i),a.uv.getY(i))
    }
    b.surface(mesh.material,v)
    owned.delete(g);g.dispose()
  }
}

/* ---------- Containers ---------- */
/** ISO 6346's check digit for an owner code and serial: letters count from 10, skipping 11, 22 and 33. */
const LETTER=(()=>{const m={};let v=10;for(const c of "ABCDEFGHIJKLMNOPQRSTUVWXYZ"){if(v%11===0)v++;m[c]=v++}return m})()
export const checkDigit=id=>[...id].reduce((s,c,i)=>s+(LETTER[c]??+c)*2**i,0)%11%10
/** Made-up owners. A pale box gets dark lettering. */
export const OWNERS=[
  {code:"SSKU",name:"SIERRA STACK",coat:0x8a3324},
  {code:"TULU",name:"TULE DOMESTIC",coat:0x2d4f7c},
  {code:"CMBU",name:"CAMINO BOX",coat:0xd3d1c8,pale:true},
  {code:"AKFU",name:"ALKALI FLAT",coat:0xb6622c},
  {code:"PNIU",name:"PINON INTERMODAL",coat:0x3d5c44},
  {code:"MSLU",name:"MESA LINE",coat:0x6c7378},
]
/** The serial painted on box `i` of sixteen in an owner's fleet. */
export const serialOf=(k,i)=>String(100000+(k*7919+i*104729)%900000)
const area=(x,y,w,h)=>[x/1024,1-(y+h)/1024,w/1024,h/1024]
const WORD=area(0,512,1024,192),SIZE={40:area(0,704,256,160),53:area(256,704,256,160)},DATA={40:area(512,704,256,160),53:area(768,704,256,160)}
const STRIPE=area(0,864,512,64),CSC=area(512,864,192,128)
/** A number's place in the sheet: the vertex shader reads `slot` from v and adds the car's own index to choose one of 16. */
const NUMBER=slot=>[0,2*(slot+1),1,.5]
const sheets=new Map()
/** One owner's lettering: sixteen numbers, the name, size and type, weights, the height stripes and a safety plate. */
function marks(k){
  if(sheets.has(k))return sheets.get(k)
  const o=OWNERS[k],canvas=document.createElement("canvas"),c=canvas.getContext("2d"),ink=o.pale?"#1f2326":"#f2eee4"
  canvas.width=canvas.height=1024
  c.fillStyle=c.strokeStyle=ink
  for(let i=0;i<16;i++){
    const x=i%2*512,y=Math.floor(i/2)*64,id=o.code+serialOf(k,i),text=o.code+" "+id.slice(4)
    c.font="bold 46px Arial";c.fillText(text,x+12,y+50)
    const w=c.measureText(text+" ").width
    c.lineWidth=3;c.strokeRect(x+12+w,y+10,36,48);c.fillText(String(checkDigit(id)),x+18+w,y+50)
  }
  // The name, and a mark of three slanted bars ahead of it.
  c.font="bold 100px Arial"
  const size=Math.min(132,100*760/Math.max(1,c.measureText(o.name).width))
  c.font=`bold ${size}px Arial`;c.fillText(o.name,214,608+size*.36)
  for(let i=0;i<3;i++){c.beginPath();c.moveTo(20+i*56,684);c.lineTo(62+i*56,532);c.lineTo(96+i*56,532);c.lineTo(54+i*56,684);c.fill()}
  // Size and type, and the weights, for each length.
  for(const [x,code,tare,cube] of [[0,"45G1","3,880 KG  8,550 LB","76.3 CU M  2,694 CU FT"],[256,"53'","4,990 KG  11,000 LB","112.4 CU M  3,970 CU FT"]]){
    c.font="bold 70px Arial";c.fillText(code,x+12,782);c.font="bold 30px Arial";c.fillText("9'6\" HIGH",x+14,836)
    c.font="bold 19px Arial"
    ;["MAX. GROSS","30,480 KG  67,200 LB","TARE",tare,"CU. CAP.",cube].forEach((line,i)=>c.fillText(line,x+524,728+i*24))
  }
  c.fillStyle="#e8b923";c.fillRect(0,864,512,64);c.fillStyle="#141414"
  for(let x=-64;x<512;x+=64){c.beginPath();c.moveTo(x,928);c.lineTo(x+32,928);c.lineTo(x+96,864);c.lineTo(x+64,864);c.fill()}
  c.fillStyle="#8d9093";c.fillRect(512,864,192,128);c.fillStyle="#2b2d2f";c.font="bold 17px Arial"
  ;["CSC SAFETY APPROVAL","ALLOWABLE STACKING","WEIGHT 216,000 KG","RACKING TEST 15,240"].forEach((line,i)=>c.fillText(line,520,890+i*26))
  const map=new T.CanvasTexture(canvas)
  map.colorSpace=T.SRGBColorSpace;map.anisotropy=8
  const mat=new T.MeshStandardMaterial({map,transparent:true,depthWrite:false,alphaTest:.03,roughness:.6,polygonOffset:true,polygonOffsetFactor:-2,polygonOffsetUnits:-2})
  // As forge.js's serials do, read which vehicle this is from the instance, without letting it tint the paint.
  mat.onBeforeCompile=shader=>{
    shader.vertexShader=shader.vertexShader.replace("#include <uv_vertex>",`
      float own=0.;
      #ifdef USE_INSTANCING_COLOR
        own=instanceColor.r;
      #elif defined(USE_INSTANCING)
        own=float(gl_InstanceID);
      #endif
      #include <uv_vertex>
      if(vMapUv.y>1.5){
        float slot=floor(vMapUv.y*.5)-1.,v=(vMapUv.y-2.*(slot+1.))*2.,k=mod(slot*5.+own,16.);
        vMapUv=vec2((mod(k,2.)+vMapUv.x)*.5,1.-(floor(k*.5)+1.-v)*.0625);
      }`).replace("#include <color_vertex>",`
      #include <color_vertex>
      #ifdef USE_INSTANCING_COLOR
        vColor=vec4(1.);
        #ifdef USE_COLOR
          vColor.rgb=color;
        #endif
      #endif`)
  }
  mat.userData.own=true
  mat.addEventListener("dispose",()=>sheets.delete(k))
  surfaces.add(mat);sheets.set(k,mat)
  return mat
}
/**
 * A box standing on y with its middle at x and its doors towards `door`, +1 or -1: castings, frame, corrugated sides,
 * roof and front, the doors with their locking bars, and the owner's marks. `slot` keeps its number from its neighbour's.
 */
function container(b,kind,x,y,door,owner,slot){
  const o=OWNERS[owner],c=o.coat,dim=new T.Color(c).multiplyScalar(.7).getHex(),mat=marks(owner),[fl,fw,fh]=BOX.fitting,H=BOX.high
  const {L,W}=kind==="40"?BOX.iso:BOX.dom,half=L/2,Z=W/2,X=k=>x+door*k,steel=0x7a7770,hole=0x0c0c0c
  // Castings at the corners and, on a 53, set in at a 40's places. The holes show dark.
  const places=[[half-fl/2,Z-fw/2,true],...kind==="53"?[[BOX.iso.S/2,BOX.iso.P/2,false]]:[]]
  for(const [u,v,corner] of places)for(const k of sides)for(const t of sides)for(const up of [0,1]){
    const cx=x+k*u,cy=y+(up?H-fh/2:fh/2),cz=t*v
    b.box(dim,cx,cy,cz,fl,fh,fw,[],enamel)
    if(up)b.box(hole,cx,cy+fh/2+.001,cz,.124,.002,.063)
    if(corner){b.box(hole,cx,cy,cz+t*(fw/2+.001),.078,.05,.002);b.box(hole,cx+k*(fl/2+.001),cy,cz,.002,.05,.063)}
  }
  // Posts, rails, sills and headers.
  for(const t of sides){
    b.box(c,X(half-.06),y+H/2,t*(Z-.08),.12,H-2*fh,.16,[],enamel)
    b.box(c,X(-half+.08),y+H/2,t*(Z-.08),.16,H-2*fh,.16,[],enamel)
    b.box(c,x,y+.091,t*(Z-.0175),L-2*fl,.157,.035,[],enamel)
    along(b,c,[[Z,H-.01],[Z-.06,H-.01],[Z-.06,H-.075],[Z,H-.075]].map(([z,v])=>[t*z,y+v]),x-half+fl,x+half-fl,{bevel:.005})
  }
  b.box(c,X(-half+.08),y+.09,0,.16,.155,W-.32,[],enamel);b.box(c,X(-half+.05),y+H-.06,0,.1,.1,W-.32,[],enamel)
  b.box(c,X(half-.07),y+.095,0,.14,.165,W-.32,[],enamel);b.box(c,X(half-.09),y+H-.12,0,.18,.22,W-.32,[],enamel)
  b.box(0x1c1b19,x,y+.03,0,L-.36,.02,W-.08,[],enamel)
  // Corrugated sides, a stamped roof and a corrugated front.
  const x0=Math.min(X(-half+.16),X(half-.12)),x1=Math.max(X(-half+.16),X(half-.12)),side=flutes(x0,x1,.278,.036),top=flutes(x-half+fl,x+half-fl,.46,.02)
  for(const t of sides){
    sweep(b,c,side,([u,w],k)=>[u,y+(k?H-.075:.17),t*(Z-.004+w)],[0,0,t])
    if(kind==="53")for(const k of sides)b.box(c,x+k*BOX.iso.S/2,y+H/2,t*(Z-.002),.1,H-.25,.008,[],enamel)
  }
  sweep(b,c,top,([u,w],k)=>[u,y+H-.012+w,(k?1:-1)*(Z-.06)],[0,1,0])
  const front=flutes(-Z+.16,Z-.16,.278,.036),xf=x-door*half
  sweep(b,c,front,([u,w],k)=>[xf+door*(.004-w),y+(k?H-.11:.17),u],[-door,0,0])
  // Doors: corrugated across, in frames, each with two locking bars that cam into keepers at the sill and header.
  const xd=x+door*half,low=y+.18,high=y+H-.23,leaf=Z-.17,panel=flutes(low+.06,high-.06,.47,.025)
  for(const t of sides){
    sweep(b,c,panel,([u,w],k)=>[xd-door*(.03-w),u,t*(k?leaf:.01)],[door,0,0])
    for(const z of [.035,leaf-.02])b.box(c,xd-door*.025,(low+high)/2,t*z,.05,high-low,.05,[],enamel)
    for(const v of [low+.03,high-.03])b.box(c,xd-door*.025,v,t*leaf/2,.05,.06,leaf,[],enamel)
    for(const f of [.1,.37,.63,.9])b.box(steel,xd+door*.012,low+(high-low)*f,t*(Z-.16),.03,.07,.1,[],enamel)
    ;[.2,.75].forEach((f,i)=>{
      const z=t*leaf*f,xb=xd+door*.035
      b.tube(steel,.0135,[xb,y+.12,z],[xb,y+H-.14,z],enamel)
      for(const v of [y+.13,y+H-.15]){b.box(steel,xb,v,z,.04,.045,.06,[],enamel);b.box(c,xd+door*.012,v,z,.03,.06,.09,[],enamel)}
      for(const v of [.38,.72])b.box(steel,xd+door*.012,y+H*v,z,.03,.05,.07,[],enamel)
      // The handle lies flat towards the hinges and drops into a retainer.
      const reach=i?.25:.3
      b.box(steel,xb+door*.012,y+1.08,z+t*reach/2,.016,.034,reach,[],enamel)
      b.box(steel,xd+door*.012,y+1.08,z+t*(reach-.01),.03,.07,.035,[],enamel)
    })
  }
  // Marks. Sides: name across the middle, number and size top right, height stripes on the top rails.
  const wide=kind==="40"?4.8:6.6,cell=1.44,code=SIZE[kind],data=DATA[kind]
  for(const s of sides){
    const onSide=(rect,cx,w,yc,h)=>{
      const u0=cx-s*w/2,u1=cx+s*w/2
      printed(b,mat,rect,(t,v)=>{const u=lerp(u0,u1,t);return [u,yc+(v-.5)*h,s*(Z-.001+depth(side,u))]},bends(side,u0,u1))
    }
    onSide(WORD,x,wide,y+H*.56,wide*192/1024)
    const right=x+s*(half-.35-cell/2)
    onSide(NUMBER(slot),right,cell,y+H-.32,cell/8)
    onSide(code,right+s*(cell/2-.3),.48,y+H-.6,.3)
    for(const k of sides)printed(b,mat,STRIPE,(t,v)=>[x+k*(half-.62)+s*(t-.5)*.48,y+H-.0425+(v-.5)*.05,s*(Z+.001)])
  }
  // Doors, seen from behind: number and size on the right door, weights and the safety plate on the left.
  const onDoor=(rect,t0,w,yc,h)=>printed(b,mat,rect,(t,v)=>{const u=yc+(v-.5)*h;return [xd-door*(.028-depth(panel,u)),u,-door*(t0+t*w)]},[0,1],bends(panel,yc-h/2,yc+h/2))
  onDoor(NUMBER(slot),.1,.92,high-.2,.92/8)
  onDoor(code,.12,.4,high-.42,.25)
  onDoor(data,-leaf+.12,.62,y+1.6,.39)
  onDoor(CSC,-leaf+.2,.24,y+1.25,.16)
  // The roof carries the number too, read from the right.
  const r0=X(half-2.1),r1=X(half-.4),ur=[Math.min(r0,r1),Math.max(r0,r1)]
  printed(b,mat,NUMBER(slot),(t,v)=>{const u=lerp(ur[0],ur[1],t);return [u,y+H-.011+depth(top,u),lerp(.12,-.12,v)]},bends(top,ur[0],ur[1]))
}
/** An interbox connector: its flange between the boxes, and the handle that turns its cones. */
function connector(b,x,y,z,t){
  b.box(0x5d5a54,x,y+.014,z,.19,.028,.13,[],enamel)
  b.box(0xc9a03a,x,y+.014,z+t*.1,.03,.014,.08,[],enamel)
}

/* ---------- Well car ---------- */
/**
 * A single 53-ft well car. `m.load` is "53/53", "40/53", "53" or "empty"; `m.boxes` the owners of the bottom and top
 * boxes, by their place in OWNERS. `house` lends cars.js's stencils and fittings.
 */
export function wellCar(b,d,m,house){
  const {data,grab,rungs,picture,flank,grating,bolster,centreSill,handBrake,reservoir,valve,endSill,strips,hat,WEIGHTS,SMALL,PLATE,STENCIL}=house
  const load=LOADS[m.load??"53/53"]
  if(!load)throw RangeError("A well car carries "+Object.keys(LOADS).join(", ")+", not "+m.load)
  const c=0x4a3426,mat=data(m,false),e=d.l/2-.45,at=(m.size?.centers??WELL.centers)/2,X=WELL.inside/2,Z=WELL.width/2
  const deck=1.16,chord=1.58,top=1.84,out=1.466,floor=.16,seat=WELL.seat,x=k=>k*X
  for(const s of sides){
    // The side sill: a web as deep as the well, closed into a box over each truck, under one top chord.
    slab(b,c,round([[-e,top-.02],[e,top-.02],[e,1],[X+.5,1,.12],[X+.18,floor,.1],[-X-.18,floor,.1],[-X-.5,1,.12],[-e,1]],0,3),.012,{at:[0,0,s*(Z+.006)],mat:enamel,bevel:.001})
    along(b,c,[[Z,top],[out+.024,top],[out+.024,chord],[Z,chord]].map(([z,y])=>[s*z,y]),-e,e,{bevel:.01})
    along(b,c,[[Z-.17,floor+.015],[Z+.026,floor+.015],[Z+.026,.4],[Z+.012,.4],[Z+.012,floor],[Z-.17,floor]].map(([z,y])=>[s*z,y]),-X-.2,X+.2,{bevel:.003})
    for(let i=1;i<12;i++)hat(b,c,-X+i*WELL.inside/12,.4,chord,Z+.012,s,.05,.08)
    for(const k of sides){
      slab(b,c,[[X,chord],[e,chord],[e,1],[X+.6,1],[X,1.5]].map(([u,y])=>[k*u,y]),.012,{at:[0,0,s*out],mat:enamel,bevel:.001})
      b.box(c,k*(e+X+.6)/2,1.006,s*(Z+out)/2,e-X-.6,.012,out-Z,[],enamel)
      b.box(c,k*(X+.3),1.25,s*(Z+out)/2,.78,.012,out-Z,[0,0,-k*Math.atan2(.5,.6)],enamel)
      rungs(b,c,1.1,1.75,3,y=>[[k*(e-.12),y,s*out],[k*(e-.58),y,s*out],[0,0,s*.024]])
    }
    // Reporting marks on the box at the left, data at the right, small print on the top chord.
    picture(b,serial,[0,0,1,1],flank(s,-s*9.96,1.29,2,.5,out+.007))
    picture(b,mat,WEIGHTS,flank(s,s*9.7,1.33,1.3,.31,out+.007));picture(b,mat,PLATE,flank(s,s*10.78,1.33,.24,.24,out+.007))
    picture(b,mat,SMALL,flank(s,-s*9.6,1.71,.9,.176,out+.032));picture(b,mat,STENCIL,flank(s,s*9.9,1.71,.6,.213,out+.032))
    strips(b,s,[[-7.2,1.71],[-2.4,1.71],[2.4,1.71],[7.2,1.71]],out+.028,.1,.46)
  }
  // The well's floor: bearers across, with pads where a 53's and a 40's corner fittings land, and cones to place them.
  const pads=[[X-BOX.fitting[0]/2,BOX.dom.W/2-BOX.fitting[1]/2],[BOX.iso.S/2,BOX.iso.P/2]]
  for(const u of [...Array.from({length:11},(_,i)=>-X+(i+1)*WELL.inside/12),...pads.flatMap(([p])=>[-p,p])]){
    along(b,c,[[-Z-.01,.235],[Z+.01,.235],[Z+.01,.222],[-Z-.01,.222]],u-.05,u+.05,{bevel:.003})
    along(b,c,[[-Z,.223],[Z,.223],[Z,floor+.01],[-Z,floor+.01]],u-.006,u+.006,{bevel:.001})
  }
  for(const [p,q] of pads)for(const k of sides)for(const t of sides){
    b.box(0x2c2a27,k*p,seat-.0095,t*q,.26,.019,.2,[],enamel)
    turned(b,0x55524c,[[0,0],[.032,0],[.032,.012],[.012,.042],[0,.044]],{axis:"y",at:[k*p,seat,t*q],around:12})
  }
  for(const k of sides){
    // End walls close the well. Over each truck: bolster, draft sill, deck, crossover platform and end sill.
    along(b,c,[[-Z,deck],[Z,deck],[Z,floor],[-Z,floor]],...(k>0?[X+.004,X+.02]:[-X-.02,-X-.004]),{bevel:.003})
    for(const z of [-.8,0,.8])b.box(c,k*(X+.07),.67,z,.1,1.0,.012,[],enamel)
    bolster(b,c,k*at,Z,deck-.02)
    centreSill(b,c,...(k>0?[at-.45,e]:[-e,-at+.45]))
    slab(b,c,[[X+.02,-Z],[e-.55,-Z],[e-.55,Z],[X+.02,Z]].map(([u,z])=>[k*u,z]),.012,{at:[0,deck-.006,0],turn:FLAT,bevel:.002,mat:enamel})
    grating(b,c,...(k>0?[e-.55,e]:[-e,-e+.55]),-Z+.03,Z-.03,deck+.02)
    endSill(b,c,d,e,k,Z+.05,.86,deck)
    const u=f=>k*(e-f)
    rail(b,[[u(.05),deck,1.36],[u(.05),2.38,1.36],[u(.05),2.45,1.3],[u(.05),2.45,-1.3],[u(.05),2.38,-1.36],[u(.05),deck,-1.36]],.019,c)
    for(const t of sides)for(const v of [1.55,1.98])grab(b,c,[u(.06),v,t*1.42],[u(.5),v,t*1.42],[0,0,t*.06])
    // Container guides at the well's corners, flared at the top to lead a box in.
    for(const t of sides){
      b.box(c,x(k)+k*.028,(deck+2.5)/2,t*(Z-.13),.016,2.5-deck,.26,[],enamel)
      b.box(c,x(k)+k*.15,(top+2.5)/2,t*(Z+.006),.26,2.5-top,.016,[],enamel)
      b.box(c,x(k)+k*(.028+.175*Math.sin(.5)),2.5+.175*Math.cos(.5),t*(Z-.13),.016,.35,.26,[0,0,-k*.5],enamel)
      b.box(c,x(k)+k*.15,2.5+.15*Math.cos(.3),t*(Z+.006+.15*Math.sin(.3)),.26,.3,.016,[t*.3,0,0],enamel)
      b.tube(c,.028,[x(k)+k*.05,2.35,t*(Z-.13)],[x(k)+k*.75,deck+.02,t*(Z-.13)],enamel)
    }
  }
  // The hand brake stands on two posts at one end; reservoir and valve sit on the deck at that end.
  for(const z of [-.96,-.42])b.box(c,e-.13,(deck+2.3)/2,z,.08,2.3-deck,.075,[],enamel)
  b.box(c,e-.13,2.12,-.69,.03,.34,.5,[],enamel)
  handBrake(b,c,e-.1,2.1,-.69,1,deck-.14)
  reservoir(b,c,e-2.05,e-1.05,deck+.25,.75)
  for(const k of [e-1.9,e-1.2])b.box(c,k,deck+.04,.75,.06,.08,.3,[],enamel)
  valve(b,c,e-.75,deck+.24,1.02,1);b.box(c,e-.75,deck+.05,1.02,.14,.1,.1,[],enamel)
  // The brake pipe runs under each end and along the foot of the web. The cylinders are on the trucks.
  const pipe=k=>[[k*(e-.42),.8,-.3],[k*(e-.75),.8,-.3],[k*(e-1.1),.98,-.95],[k*(X+.45),.98,-1.25],[k*(X+.25),.7,-1.42],[k*(X+.12),.3,-1.42]]
  rail(b,[...pipe(-1),...Array.from({length:9},(_,i)=>[lerp(-X,X,i/8),.3,-1.42]),...pipe(1).reverse()],.021,iron)
  for(let u=-X+.85;u<X;u+=1.7)b.box(iron,u,.3,-1.405,.03,.06,.04,[],enamel)
  // What it carries.
  const [low,high]=load,[a,o]=m.boxes??[0,1]
  if(low)container(b,low,0,seat,1,a,0)
  if(high){
    const lift=seat+BOX.high,[u,v]=low==="40"?[BOX.iso.S/2,BOX.iso.P/2]:[BOX.dom.L/2-BOX.fitting[0]/2,BOX.dom.W/2-BOX.fitting[1]/2]
    for(const k of sides)for(const t of sides)connector(b,k*u,lift,t*v,t)
    container(b,high,0,lift+.028,-1,o,1)
  }
}

/* ---------- Autorack ---------- */
/**
 * Perforated steel: round holes 50 mm across on a staggered 90 mm pitch, so the decks show through close by. Far off,
 * where a hole is smaller than a pixel or two, the sheet darkens by what it lets through instead. Its inside is in
 * shade. A face's uv is in metres.
 */
export const screen=new T.MeshStandardMaterial({vertexColors:true,roughness:.5,metalness:.3,side:T.DoubleSide})
screen.defines={USE_UV:""}
screen.onBeforeCompile=shader=>{
  weather(shader)
  shader.fragmentShader=shader.fragmentShader.replace("#include <clipping_planes_fragment>",`
    #include <clipping_planes_fragment>
    float sieve=1.;
    {
      vec2 cell=vec2(.09,.0779),g=vUv/cell;
      g.x+=.5*mod(floor(g.y),2.);
      float r=length((fract(g)-.5)*cell),px=max(length(fwidth(vUv)),1e-6),near=1.-smoothstep(.005,.012,px);
      if(near>.5&&r<.025)discard;
      sieve=1.-.3*(1.-near);
    }`).replace("#include <color_fragment>",`#include <color_fragment>
    diffuseColor.rgb*=sieve*(gl_FrontFacing?1.:.55);`)
}
screen.userData.own=true
surfaces.add(screen)
/**
 * An enclosed autorack on an 89-ft flatcar. `m.load` is "tri-level" or "bi-level". Its couplers are cushioned and
 * stand out further than other cars', so its strikers and end sills are set in from where iron.js hangs them.
 */
export function autorack(b,d,m,house){
  const {data,rungs,picture,flank,bolster,bearer,handBrake,reservoir,valve,endSill,brakePipe,strips,hat,SHIFT,WEIGHTS,SMALL,PLATE,STENCIL}=house
  const level=m.load??"tri-level"
  if(!LEVELS.includes(level))throw RangeError("An autorack is "+LEVELS.join(" or ")+", not "+m.load)
  const cushion=(d.l-RACK.strikers)/2-.425,ends={l:d.l-2*cushion},e=ends.l/2-.45,at=(m.size?.centers??RACK.centers)/2,deck=RACK.deck,S=SHIFT.autorack
  const frame=0x2f2c29,rack=0xb3b5b0,board=0x3b4045,roof=0x9a9c98,door=0xa9aba6,inner=0x55575a,edge=0x8d8f8b,steel=0x7d7a72,mat=data(m,false)
  const XR=RACK.inside/2,PZ=1.52,EAVE=5,EDGE=5.53,CROWN=RACK.high,n=20,pitch=RACK.inside/n
  const arch=z=>EDGE+(CROWN-EDGE)*(1-(z/1.25)**2)
  // The flatcar: centre sill, side sills, deck, bearers and bolsters, with its brake gear hung beside the centre sill.
  for(const s of sides){
    along(b,frame,[[.165,deck-.012],[.18,deck-.012],[.18,.75],[.204,.75],[.204,.735],[.165,.735]].map(([z,y])=>[s*z,y]),-e+.002,e-.002,{bevel:.002})
    along(b,frame,[[1.33,deck],[1.445,deck],[1.445,.66],[1.33,.66],[1.33,.675],[1.43,.675],[1.43,deck-.015],[1.33,deck-.015]].map(([z,y])=>[s*z,y]),-e,e,{bevel:.003})
    bolster(b,frame,s*at,1.33,deck-.012)
    endSill(b,frame,ends,e,s,1.445,.86,1.12)
    picture(b,mat,WEIGHTS,flank(s,s*(at-2.2),.83,1.3,.31,1.447));picture(b,mat,PLATE,flank(s,s*(at-3.2),.83,.24,.24,1.447))
    picture(b,mat,STENCIL,flank(s,-s*(at-2),.83,.6,.213,1.447));picture(b,mat,SMALL,flank(s,-s*(at-3.3),.83,.9,.176,1.447))
    strips(b,s,[[-(at+1.6),.83],[-4.6,.83],[4.6,.83],[at+1.6,.83]],1.447,.1,.46)
  }
  slab(b,0x3b3733,[[-e,-1.33],[e,-1.33],[e,1.33],[-e,1.33]],.012,{at:[0,deck-.006,0],turn:FLAT,bevel:.002,mat:enamel})
  for(let i=-6;i<=6;i++){const u=i*2.05;if(Math.abs(Math.abs(u)-at)>.5&&!(u>S-.2&&u<S+1.6))bearer(b,frame,u,1.33,deck-.012)}
  cylinder(b,S,deck-.04)
  reservoir(b,frame,S-1.4,S-.4,.8,-.78);valve(b,frame,S+.45,.84,-1.05,-1)
  for(const k of [-1.2,-.6,.32,.6])b.box(frame,S+k,.95,k<0?-.78:-1.05,.05,.1,.1,[],enamel)
  brakePipe(b,ends,.88,-.36,[S+.35,.8,-.98])
  rail(b,[[S-.42,.8,-.78],[S-.1,.81,-.9],[S+.12,.81,-1.05]],.016,iron)
  // Decks inside, seen through the screens: plates on edge beams, with a cross beam under them every bay.
  const room=CROWN-.04-deck-2*.15,k=room/RACK.tri.reduce((s,v)=>s+v),B=deck+RACK.tri[0]*k+.15
  for(const y of level==="bi-level"?[deck+RACK.bi+.15]:[B,B+RACK.tri[1]*k+.15]){
    slab(b,inner,[[-XR+.03,-1.39],[XR-.03,-1.39],[XR-.03,1.39],[-XR+.03,1.39]],.01,{at:[0,y-.005,0],turn:FLAT,bevel:.002,mat:enamel})
    for(const s of sides)along(b,edge,[[1.24,y-.01],[1.39,y-.01],[1.39,y-.15],[1.24,y-.15]].map(([z,v])=>[s*z,v]),-XR+.03,XR-.03,{bevel:.003})
    for(let i=1;i<n;i++)b.box(inner,-XR+i*pitch,y-.08,0,.08,.13,2.48,[],enamel)
  }
  const screens=[],boards=[],metres=p=>[p[0],p[1]]
  for(const s of sides){
    // Screens between posts. The two bays at each end are plated below for the marks, and the hand brake sits in a pocket.
    along(b,rack,[[1.36,deck+.14],[PZ+.02,deck+.14],[PZ+.02,deck],[1.36,deck]].map(([z,y])=>[s*z,y]),-XR,XR,{bevel:.004})
    for(let i=0;i<n;i++){
      const x0=-XR+i*pitch+.04,x1=x0+pitch-.08,plated=i<2||i>=n-2,y0=plated?2.35:deck+.14
      const q=[[x0,y0,s*PZ],[x1,y0,s*PZ],[x1,EAVE-.04,s*PZ],[x0,EAVE-.04,s*PZ]]
      screens.push(s>0?q:q.reverse())
      if(plated){
        const pocket=s<0&&i===n-1,z=pocket?-1.36:s*PZ,p=[[x0,deck+.14,z],[x1,deck+.14,z],[x1,y0,z],[x0,y0,z]]
        boards.push(s>0?p:p.reverse())
        if(pocket){
          for(const u of [x0,x1])b.box(board,u,(deck+.14+y0)/2,-(PZ+1.36)/2,.012,y0-deck-.14,PZ-1.36,[],enamel)
          b.box(board,(x0+x1)/2,y0,-(PZ+1.36)/2,x1-x0,.012,PZ-1.36,[],enamel)
        }
      }
    }
    for(let i=0;i<=n;i++)hat(b,rack,-XR+i*pitch,deck+.14,EAVE,PZ,s,.05,.07)
    along(b,rack,[[1.42,EAVE+.1],[PZ+.075,EAVE+.1],[PZ+.075,EAVE-.04],[1.42,EAVE-.04]].map(([z,y])=>[s*z,y]),-XR,XR,{bevel:.006})
    along(b,rack,[[1.25,EDGE],[PZ+.06,EAVE+.1],[PZ+.045,EAVE+.1],[1.237,EDGE]].map(([z,y])=>[s*z,y]),-XR,XR,{bevel:.002})
    picture(b,serial,[0,0,1,1],flank(s,-s*(XR-pitch),1.78,2.3,.575,PZ+.072))
    for(const t of sides)rungs(b,rack,1.35,2.35,4,y=>[[t*(XR-.04),y,s*PZ],[t*(XR-.5),y,s*PZ],[0,0,s*.082]])
  }
  faces(b,rack,screens,screen,metres)
  faces(b,board,boards)
  faces(b,inner,boards.map(q=>[...q].reverse().map(([u,y,z])=>[u,y,z-Math.sign(z)*.004])))
  // Roof: one arch of galvanised sheet, with a raised seam over every post.
  const curve=[0,.35,.7,.95,1.13,1.25].map(z=>[z,arch(z)])
  along(b,roof,mirror([[0,CROWN-.02],...curve.slice(1).map(([z,y])=>[z,y-.02]),[1.27,EDGE-.02],[1.27,EDGE-.032],...curve.slice(1).reverse().map(([z,y])=>[z,y-.032]),[0,CROWN-.032]]),-XR-.05,XR+.05,{bevel:.002,mat:enamel})
  for(let i=0;i<=n;i++){const u=-XR+i*pitch;along(b,roof,mirror([[0,CROWN],...curve.slice(1).map(([z,y])=>[z,y]),[1.27,EDGE-.01],[1.25,EDGE-.03],...curve.slice(1,-1).reverse().map(([z,y])=>[z,y-.03]),[0,CROWN-.03]]),u-.03,u+.03,{bevel:.004})}
  // Ends: a frame round the opening, and two doors corrugated upright that meet in the middle.
  const opening=z=>Math.abs(z)>1.17?lerp(EAVE,EDGE-.1,(1.48-Math.abs(z))/.31):arch(z)-.13
  const ring=[1.48,1.4,1.3,1.17,.9,.6,.3,0].map(z=>[z,opening(z)])
  const outside=mirror([[0,CROWN-.02],...curve.slice(1).map(([z,y])=>[z,y-.02]),[1.6,EAVE+.1],[1.6,1.12]]),hole=mirror([...[...ring].reverse(),[1.48,1.16]])
  for(const s of sides){
    along(b,rack,outside,...(s>0?[XR-.05,XR]:[-XR,-XR+.05]),{bevel:.004,holes:[hole]})
    for(const t of sides)b.box(rack,s*(XR-.06),(deck+EAVE)/2,t*1.555,.2,EAVE-deck,.09,[],enamel)
    const face=s*(XR+.045),panel=flutes(.012,1.47,.2,.04)
    for(const t of sides){
      sweep(b,door,panel,([u,w],k)=>[face+s*w,k?opening(u)-.02:1.17,t*u],[s,0,0])
      for(const z of [.04,1.44])b.box(door,face+s*.02,(1.17+opening(z))/2,t*z,.04,opening(z)-1.17,.07,[],enamel)
      for(const y of [1.21,2.4,3.75])b.box(door,face+s*.02,y,t*.74,.04,.08,1.4,[],enamel)
      rail(b,Array.from({length:9},(_,i)=>{const z=lerp(.04,1.44,i/8);return [face+s*.02,opening(z)-.04,t*z]}),.025,door)
      for(const y of [1.55,2.65,3.7,4.6])b.box(steel,face+s*.01,y,t*1.5,.06,.12,.12,[],enamel)
      // A locking rod by the meeting edge, worked by a handle low down.
      rail(b,[[face+s*.06,1.2,t*.17],[face+s*.06,3.65,t*.17]],.016,steel)
      for(const y of [1.25,2.4,3.6])b.box(steel,face+s*.035,y,t*.17,.05,.06,.08,[],enamel)
      b.box(steel,face+s*.075,1.62,t*.32,.018,.04,.32,[],enamel)
    }
    b.box(0x232323,face+s*.04,(1.2+opening(0))/2,0,.03,opening(0)-1.25,.025,[],enamel)
  }
  // The hand brake faces out of its pocket near the B end.
  placed(b,own=>handBrake(own,rack,0,0,0,1,-.48),[XR-pitch/2,1.6,-1.36],new T.Quaternion().setFromAxisAngle(new T.Vector3(0,1,0),Math.PI/2))
}
