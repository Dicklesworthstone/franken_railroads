// The trees and shrubs along the line, each grown as its own species. Metres, +Y up.
//
// Broadleaf crowns grow by space colonization (Runions, Lane & Prusinkiewicz 2007): buds spread into
// open room inside the crown the species makes. Gray pines grow whorls from forking leaders, Joshua
// trees fork where they have flowered. Every limb is as thick as the twigs it feeds need (the pipe
// model), and leaves inside a crown are as dark as the leaves outside them make it (Beer's law).
// Sizes and habits:
//   blue oak, Quercus douglasii       6-20 m, stem 36-60 cm, round crown on many crooked limbs (USFS FEIS, quedou)
//   interior live oak, Q. wislizeni   10-20 m, dense, dark, evergreen, leafy close to the ground
//   gray pine, Pinus sabiniana        12-24 m, stem 30-90 cm, forked, sparse; needles in threes, 15-32 cm, drooping
//                                     (USFS FEIS, pinsab; conifers.org)
//   Joshua tree, Yucca brevifolia     5-12 m, clear for 1-3 m, then forked; stiff leaves at the tips (USFS FEIS, yucbre; USFWS)
//   California juniper                many stems from the ground, rounded, yellow-green
//   creosote bush, Larrea tridentata  1-2 m, open, on stems fanning from the ground; olive leaves about 1 cm
//   big sagebrush, rubber rabbitbrush 0.5-1.5 m shrubs of the summit and the desert side
// The seeds, and so the individual trees, are invented. No tree here is a survey of a real one.
import * as T from "three"
import {lighting} from "./daylight.js"
import {dice} from "./pile.js"
import {FARTHEST,shadows} from "./planting.js"
import {HILLS,distantLand,hills} from "./soil.js"

const TAU=2*Math.PI, V=(x=0,y=0,z=0)=>new T.Vector3(x,y,z), UP=V(0,1,0)
export {dice}
const jitter=(r,s)=>V((r()-.5)*2*s,(r()-.5)*2*s,(r()-.5)*2*s)

/* ---------- Growth ---------- */
// Wood is a list of {p, up: index of the node it grew from, r: radius}. The ground is y = 0.
function colonize({random,crown,stems,points,step,reach,kill,droop=0,wander=.2}){
  const wood=[],kids=[]
  // Each bud remembers the nearest wood, so new wood only has to be compared with the buds around it.
  const x=new Float32Array(points),y=new Float32Array(points),z=new Float32Array(points)
  const best=new Int32Array(points).fill(-1),least=new Float32Array(points).fill(reach*reach),cells=new Map()
  for(let i=0;i<points;){
    const p=crown(random)
    if(!p)continue
    x[i]=p.x;y[i]=p.y;z[i]=p.z
    const k=Math.floor(p.x/reach)+","+Math.floor(p.y/reach)+","+Math.floor(p.z/reach)
    if(!cells.has(k))cells.set(k,[])
    cells.get(k).push(i++)
  }
  const add=(p,up)=>{
    const n=wood.length,a=Math.floor(p.x/reach),b=Math.floor(p.y/reach),c=Math.floor(p.z/reach)
    wood.push({p,up,r:0});kids.push(0)
    if(up>=0)kids[up]++
    for(let i=a-1;i<=a+1;i++)for(let j=b-1;j<=b+1;j++)for(let k=c-1;k<=c+1;k++)
      for(const q of cells.get(i+","+j+","+k)??[]){
        const d=(x[q]-p.x)**2+(y[q]-p.y)**2+(z[q]-p.z)**2
        if(d<least[q]){least[q]=d;best[q]=n}
      }
    return n
  }
  for(const stem of stems){
    let up=-1
    for(const p of stem)up=add(p,up)
  }
  const live=Array.from({length:points},(_,i)=>i),pull=new Map(),to=V()
  for(let round=0;round<110&&live.length;round++){
    pull.clear()
    for(let i=live.length-1;i>=0;i--){
      const q=live[i],n=best[q]
      if(n<0)continue
      if(least[q]<kill*kill){live[i]=live.at(-1);live.pop();continue}
      if(kids[n]>3)continue
      if(!pull.has(n))pull.set(n,V())
      pull.get(n).add(to.set(x[q],y[q],z[q]).sub(wood[n].p).normalize())
    }
    if(!pull.size)break
    for(const [n,d] of pull){
      d.normalize().add(jitter(random,wander))
      d.y-=droop
      add(wood[n].p.clone().addScaledVector(d.normalize(),step*(.8+.4*random())),n)
    }
  }
  return wood
}

/** Limb thickness from the twigs each limb feeds, scaled so the stem has the girth the species has. */
function thicken(wood,tip,stem,power){
  const kids=new Int32Array(wood.length)
  for(const n of wood)if(n.up>=0)kids[n.up]++
  const sum=wood.map((n,i)=>kids[i]?0:tip**power)
  for(let i=wood.length-1;i>0;i--)if(wood[i].up>=0)sum[wood[i].up]+=sum[i]
  const most=Math.max(...sum)**(1/power),scale=stem/most
  // Only the heavy wood is scaled: a twig is a twig on any tree.
  wood.forEach((n,i)=>{
    const r=sum[i]**(1/power),t=Math.log(r/tip)/Math.max(1e-6,Math.log(most/tip))
    n.r=r*(1+(scale-1)*t)
  })
}

/* ---------- Light inside a crown ---------- */
/**
 * How much of the sky each place sees through the leaves, by Beer's law: light falls by exp(-G a s)
 * over a distance s through leaf area a per cubic metre, with G = 1/2 for leaves facing every way.
 * Leaves pass on about a third of what they catch, so G is taken times the square root of 2/3.
 */
function canopy(list,area){
  const size=.55,cells=new Map(),key=(x,y,z)=>x*73856093^y*19349663^z*83492791
  const cell=p=>key(Math.floor(p.x/size),Math.floor(p.y/size),Math.floor(p.z/size))
  for(const s of list){
    const k=cell(s.at)
    cells.set(k,(cells.get(k)??0)+area*s.w*s.w/size**3)
  }
  const ways=[[0,1,0,1.2]]
  for(let i=0;i<5;i++){
    const a=TAU*i/5
    ways.push([Math.cos(a)*.72,.69,Math.sin(a)*.72,1],[Math.cos(a+.6)*.97,.24,Math.sin(a+.6)*.97,.5])
  }
  const q=V()
  return p=>{
    let sum=0,all=0
    for(const [x,y,z,w] of ways){
      let through=0
      for(let k=1;k<=9;k++)through+=cells.get(cell(q.set(p.x+x*size*k,p.y+y*size*k,p.z+z*size*k)))??0
      sum+=w*Math.exp(-.41*through*size)
      all+=w
    }
    return sum/all
  }
}

/* ---------- Meshes ---------- */
class Shape {
  pos=[];nor=[];col=[];uv=[];open=[];idx=[]
  get at(){return this.pos.length/3}
  add(p,n,c,u,v,open){
    this.pos.push(p.x,p.y,p.z)
    this.nor.push(n.x,n.y,n.z)
    this.col.push(...c)
    this.uv.push(u,v)
    this.open.push(open)
  }
  mesh(){
    const g=new T.BufferGeometry()
    for(const [name,data,size] of [["position",this.pos,3],["normal",this.nor,3],["color",this.col,3],["uv",this.uv,2],["open",this.open,1]])
      g.setAttribute(name,new T.Float32BufferAttribute(data,size))
    g.setIndex(this.idx)
    g.userData.kept=true
    return g
  }
}
/** Smooths each limb a little, then wraps it in bark. Thin wood gets fewer sides. */
function bark(wood,{flare=1.5,sides=9,least=0,open=()=>1,furrow=.06}){
  const out=new Shape(),kids=wood.map(()=>[])
  wood.forEach((n,i)=>n.up>=0&&kids[n.up].push(i))
  const thickest=i=>kids[i].reduce((a,b)=>wood[b].r>wood[a].r?b:a)
  const smooth=wood.map((n,i)=>n.up<0||!kids[i].length?n.p.clone():
    n.p.clone().multiplyScalar(2).add(wood[n.up].p).add(wood[thickest(i)].p).multiplyScalar(.25))
  const chains=wood.flatMap((n,i)=>n.up<0?[[i]]:[])
  while(chains.length){
    const chain=chains.pop()
    let i=chain.at(-1)
    for(;;){
      const next=kids[i].filter(k=>wood[k].r>=least)
      if(!next.length)break
      next.sort((a,b)=>wood[b].r-wood[a].r)
      for(const other of next.slice(1))chains.push([i,other])
      i=next[0]
      chain.push(i)
    }
    if(chain.length<2)continue
    // A side limb starts at its own thickness inside the parent, not at the parent's.
    const side0=wood[chain[0]].up>=0||chain[0]!==0&&wood[chain[0]].r>wood[chain[1]].r*2
    const own=k=>k===0&&side0?wood[chain[1]].r*1.25:wood[chain[k]].r
    const n=Math.max(3,Math.min(sides,Math.round(3+own(0)*42)))
    const base=out.at
    const first=smooth[chain[1]].clone().sub(smooth[chain[0]]).normalize()
    let side=Math.abs(first.y)>.9?V(1,0,0):V(0,1,0),along=0
    chain.forEach((c,k)=>{
      const p=smooth[c]
      const dir=(k?p.clone().sub(smooth[chain[k-1]]):V()).add(k+1<chain.length?smooth[chain[k+1]].clone().sub(p):V()).normalize()
      side=side.clone().addScaledVector(dir,-side.dot(dir)).normalize()
      const over=dir.clone().cross(side)
      if(k)along+=p.distanceTo(smooth[chain[k-1]])
      const spread=p.y<.9&&wood[c].r>.04?1+(flare-1)*(1-Math.max(0,p.y)/.9)**2:1
      const lit=open(p)
      for(let j=0;j<=n;j++){
        const a=TAU*j/n,cos=Math.cos(a),sin=Math.sin(a)
        // Old stems aren't round: buttresses run up from the roots.
        const r=own(k)*spread*(1+furrow*Math.sin(a*3+p.y*.7+c*.01)*Math.min(1,wood[c].r*6)*spread)
        const d=side.clone().multiplyScalar(cos).addScaledVector(over,sin)
        out.add(p.clone().addScaledVector(d,r),d,[1,1,1],j/n*Math.max(1,Math.round(TAU*own(0)/.45)),along/.9,lit)
      }
      if(k)for(let j=0;j<n;j++){
        const b=base+k*(n+1)+j,a=b-n-1
        out.idx.push(a,a+1,b,b,a+1,b+1)
      }
    })
  }
  return out.mesh()
}
/** Where the sprays of leaves are, and how each one lies. */
function sprays(wood,{random,on,size,per,droop=0,spread=.3}){
  const list=[]
  wood.forEach(n=>{
    if(n.up<0||!on(n))return
    const dir=n.p.clone().sub(wood[n.up].p).normalize()
    for(let k=0;k<per;k++){
      const lie=dir.clone().add(jitter(random,.8)).add(V(0,-droop,0)).normalize()
      list.push({at:n.p.clone().add(jitter(random,spread)),lie,w:size*(.72+.56*random()),turn:random()*TAU,cell:Math.floor(random()*4),
        tone:.9+.2*random(),warm:(random()-.5)*.1})
    }
  })
  // In random order, so any first part of the list is an even thinning of the crown.
  for(let i=list.length-1;i>0;i--){const j=Math.floor(random()*(i+1));[list[i],list[j]]=[list[j],list[i]]}
  return list
}
/**
 * The sprays gathered into fewer, larger ones. Each stands in the middle of those it takes the place of, and is as
 * wide as they spread. `clumps` paints them.
 */
function bunched(list,share){
  const kept=list.slice(0,Math.ceil(list.length*share)),cell=1.3*Math.cbrt(1/share)*Math.max(.02,spacing(list)),grid=new Map()
  const key=(x,y,z)=>x*73856093^y*19349663^z*83492791,at=p=>[p.x,p.y,p.z].map(v=>Math.floor(v/cell))
  kept.forEach((s,i)=>{const k=key(...at(s.at));grid.has(k)?grid.get(k).push(i):grid.set(k,[i])})
  const groups=kept.map(()=>[])
  for(const s of list){
    const [x,y,z]=at(s.at)
    let best=-1,near=Infinity
    // Look round about first, then everywhere for the few that stand alone.
    for(let i=-1;i<2;i++)for(let j=-1;j<2;j++)for(let k=-1;k<2;k++)for(const g of grid.get(key(x+i,y+j,z+k))??[]){
      const d=kept[g].at.distanceToSquared(s.at)
      if(d<near){near=d;best=g}
    }
    if(best<0)kept.forEach((o,g)=>{const d=o.at.distanceToSquared(s.at);if(d<near){near=d;best=g}})
    groups[best].push(s)
  }
  return kept.map((s,g)=>{
    const own=groups[g],n=own.length,mid=V(),lie=V()
    let tone=0,warm=0,w=0,apart=0
    for(const o of own){mid.addScaledVector(o.at,1/n).addScaledVector(o.lie,.2*o.w/n);lie.add(o.lie);tone+=o.tone/n;warm+=o.warm/n;w+=o.w/n}
    for(const o of own)apart+=o.at.distanceToSquared(mid)/n
    // The painted sprays fill a disc 1.12 of a card wide less their own width: its spread, seen flat, is made theirs.
    return {...s,at:mid,lie:lie.lengthSq()>.01?lie.normalize():s.lie,tone,warm,w:w+2.06*Math.sqrt(apart),grown:1+2.06*Math.sqrt(apart)/w}
  })
}
/** About how far apart sprays are: what's left to each of the room they fill. */
function spacing(list){
  const box=new T.Box3()
  for(const s of list)box.expandByPoint(s.at)
  const size=box.getSize(V())
  return Math.cbrt(Math.max(1e-6,size.x*size.y*size.z*.5)/list.length)
}
/**
 * Each spray is a bent card with a painted cluster of leaves at their true size. Normals lean away
 * from the middle of the crown, so a crown takes light as a round mass.
 */
function leaves(list,open,{middle,round=.7,droop=0}){
  const out=new Shape()
  for(const s of list){
    // A spray grows from its foot; a bunch lies about its middle.
    const w=s.w,b=out.at,lit=open(s.at),foot=s.grown?.5:.3
    const side=s.lie.clone().cross(Math.abs(s.lie.y)>.95?V(1,0,0):UP).normalize().applyAxisAngle(s.lie,s.turn)
    const face=s.lie.clone().cross(side).normalize()
    const away=s.at.clone().sub(middle).normalize()
    const n=away.clone().multiplyScalar(round).addScaledVector(face,(face.dot(away)<0?-1:1)*(1-round))
    n.y+=.1
    const u0=s.cell%2*.5,v0=(s.cell>>1)*.5,c=[s.tone*(1+s.warm),s.tone,s.tone*(1-s.warm*1.4)]
    for(const [x,y,sag] of [[-.5,0,-.09],[.5,0,-.09],[-.5,1,-.11],[.5,1,-.11],[0,.5,.12]]){
      const p=s.at.clone().addScaledVector(side,x*w).addScaledVector(s.lie,(y-foot)*w).addScaledVector(face,sag*w)
      p.y-=droop*w*y*y*.5
      out.add(p,n.clone().addScaledVector(side,x*.5).normalize(),c,u0+(x+.5)*.5,v0+y*.5,lit)
    }
    out.idx.push(b,b+1,b+4,b+1,b+3,b+4,b+3,b+2,b+4,b+2,b,b+4)
  }
  return out.mesh()
}

/* ---------- Leaves, painted at their true size ---------- */
const TILE=512
/** Four sprays, and for each thinner level four bunches: `bunches` says how many sprays are in one and how much wider it is. */
function sheet(paint,seed,base,bunches){
  const el=document.createElement("canvas")
  el.width=el.height=TILE*2
  const c=el.getContext("2d",{willReadFrequently:true})
  for(let i=0;i<4;i++){
    c.save()
    c.beginPath()
    c.rect(i%2*TILE+3,(1-(i>>1))*TILE+3,TILE-6,TILE-6)
    c.clip()
    // Up on the card is up on the canvas: the twig enters at the bottom middle.
    c.translate((i%2+.5)*TILE,(1-(i>>1)+.97)*TILE)
    paint(c,dice(seed+i*77),i)
    c.restore()
  }
  const tones=toned(el)
  return [printed(c,TILE*2,base),...bunches.map((bunch,i)=>clumps(tones,seed+900+i*77,base,bunch))]
}
function printed(c,n,base){
  // Give clear pixels the leaves' own colour, so smaller mip levels don't bring in black edges.
  const d=c.getImageData(0,0,n,n).data,bytes=new Uint8Array(d.length)
  for(let y=0;y<n;y++)for(let x=0;x<n;x++){
    const i=4*(y*n+x),o=4*((n-1-y)*n+x),a=d[i+3]/255
    for(let k=0;k<3;k++)bytes[o+k]=d[i+k]*a+base[k]*(1-a)
    bytes[o+3]=d[i+3]
  }
  let cover=0
  for(let i=3;i<bytes.length;i+=4)cover+=bytes[i]/255
  const t=tex(bytes,n,true)
  t.userData.cover=cover/(n*n)
  return t
}
/** How many cards are left at each level after the first, for each spray of the whole crown. */
const THINNED=[.3,.12]
/** The sprays at half size in five tones, from shaded to sunlit. */
function toned(sheet){
  const small=document.createElement("canvas")
  small.width=small.height=TILE
  const c=small.getContext("2d",{willReadFrequently:true})
  c.drawImage(sheet,0,0,TILE,TILE)
  const d=c.getImageData(0,0,TILE,TILE).data
  return [.76,.87,.98,1.1,1.22].map(tone=>{
    const el=document.createElement("canvas"),own=new ImageData(TILE,TILE)
    el.width=el.height=TILE
    for(let i=0;i<d.length;i+=4){for(let k=0;k<3;k++)own.data[i+k]=d[i+k]*tone;own.data[i+3]=d[i+3]}
    el.getContext("2d").putImageData(own,0,0)
    return el
  })
}
/**
 * A card that stands for several sprays shows that many, at their own size. Each takes the light a little differently,
 * as sprays do that hang at different angles.
 */
function clumps(tones,seed,base,{grow,each}){
  const n=TILE/2,el=document.createElement("canvas"),r=dice(seed),own=n/grow
  // As many as it stands for, and a few more: in the tree they hang at all depths and angles, and hide one another less.
  const count=Math.round(1.2*each)
  el.width=el.height=n*2
  const c=el.getContext("2d",{willReadFrequently:true})
  for(let i=0;i<4;i++){
    c.save()
    c.beginPath()
    c.rect(i%2*n+2,(1-(i>>1))*n+2,n-4,n-4)
    c.clip()
    for(let k=0;k<count;k++){
      // Spread evenly over the card (a spiral of golden angles), pointing up and outwards from its foot.
      const far=Math.sqrt((k+.5)/count)*(n-own)*.56,turn=k*2.39996+r()*.7,x=(i%2+.5)*n+far*Math.cos(turn),y=(1-(i>>1)+.5)*n+far*Math.sin(turn),j=Math.floor(r()*4)
      c.save()
      c.translate(x,y)
      c.rotate((x-(i%2+.5)*n)/n*1.5+(r()-.5)*1.3)
      c.drawImage(tones[Math.floor(r()*tones.length)],j%2*TILE/2,(1-(j>>1))*TILE/2,TILE/2,TILE/2,-own/2,-own/2,own,own)
      c.restore()
    }
    c.restore()
  }
  return printed(c,n*2,base)
}
function tex(bytes,n,colour){
  const t=new T.DataTexture(bytes,n,n)
  if(colour)t.colorSpace=T.SRGBColorSpace
  t.wrapS=t.wrapT=T.RepeatWrapping
  t.generateMipmaps=true
  t.minFilter=T.LinearMipmapLinearFilter
  t.magFilter=T.LinearFilter
  t.anisotropy=4
  t.needsUpdate=true
  return t
}
const rgb=(r,g,b,f=1)=>`rgb(${r*f|0},${g*f|0},${b*f|0})`
/** A leaf from its half-width along its length, both 0 to 1. */
function leaf(c,x,y,angle,long,wide,shape,fill,vein,curl=0){
  c.save()
  c.translate(x,y)
  c.rotate(angle)
  c.beginPath()
  const N=12
  for(let s=-1;s<=1;s+=2)for(let i=0;i<=N;i++){
    const t=s<0?i/N:1-i/N,w=shape(t)*wide*s*(s<0?1-curl:1+curl*.2)
    if(!i&&s<0)c.moveTo(w,-t*long);else c.lineTo(w,-t*long)
  }
  c.closePath()
  c.fillStyle=fill
  c.fill()
  if(vein){
    c.strokeStyle=vein
    c.lineWidth=Math.max(.8,wide*.07)
    c.beginPath();c.moveTo(0,0);c.lineTo(0,-long*.93);c.stroke()
  }
  c.restore()
}
/** Twigs that fork a few times, with something growing along each. Lengths are in pixels. */
function twigs(c,r,{long,forks,bend,ink,thick,odds=.62,grow}){
  const run=(x,y,a,len,w,deep)=>{
    const n=7
    for(let i=1;i<=n;i++){
      a+=(r()-.5)*bend
      const u=x+Math.sin(a)*len/n,v=y-Math.cos(a)*len/n
      c.strokeStyle=ink;c.lineCap="round";c.lineWidth=Math.max(1.1,w*(1-.55*i/n))
      c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.stroke()
      if(deep<forks&&i>1&&i<n&&r()<odds)run(u,v,a+(r()<.5?-1:1)*(.45+.6*r()),len*(.4+.28*r()),w*.6,deep+1)
      grow(u,v,a,i/n,deep)
      x=u;y=v
    }
  }
  run(0,0,(r()-.5)*.3,long,thick,0)
}
// Shallow lobes, widest past the middle: blue oak. Spiny ovals: live oak.
const lobed=t=>Math.sin(Math.PI*Math.min(1,t**.82))**.7*(.82+.18*Math.cos(t*TAU*3.2))*.5
const oval=t=>Math.sin(Math.PI*t**.9)**.62*(1+.08*Math.sin(t*46))*.5
const PAINT={
  // Leaves 3-8 cm long, dull bluish green above, paler below. The card is 0.55 m across.
  blueOak:(c,r)=>{
    const px=TILE/55
    twigs(c,r,{long:TILE*.72,forks:2,bend:.5,ink:"#7b7365",thick:5,odds:.7,grow:(x,y,a,t,deep)=>{
      for(let k=0;k<(deep?2:1);k++){
        const f=.74+.42*r(),under=r()<.22,b=a+(r()-.5)*2.7
        leaf(c,x,y,b,px*(3.2+4*r()),px*(1.7+1.5*r()),lobed,under?rgb(140,150,122,f):rgb(98+20*r(),116+18*r(),84+14*r(),f),rgb(152,160,126,f),.5*r())
      }
    }})
  },
  // Leaves 2-5 cm, dark, glossy above, set close.
  liveOak:(c,r)=>{
    const px=TILE/50
    twigs(c,r,{long:TILE*.74,forks:2,bend:.55,ink:"#5d564e",thick:5,odds:.75,grow:(x,y,a)=>{
      for(let k=0;k<3;k++){
        const f=.7+.5*r(),b=a+(r()-.5)*2.9
        leaf(c,x+(r()-.5)*px*2,y+(r()-.5)*px*2,b,px*(2.5+2.3*r()),px*(1.4+1.1*r()),oval,rgb(62+15*r(),76+16*r(),44+11*r(),f),r()<.35?rgb(126,142,98,f):null,.55*r())
      }
    }})
  },
  // Bundles of three needles, 15-32 cm, drooping from the shoot. The card is 0.8 m across.
  grayPine:(c,r)=>{
    const px=TILE/80,shoot=TILE*.42
    c.lineCap="round"
    c.strokeStyle="#6d6054";c.lineWidth=6
    c.beginPath();c.moveTo(0,0);c.quadraticCurveTo(12*(r()-.5),-shoot*.5,16*(r()-.5),-shoot);c.stroke()
    for(let i=0;i<64;i++){
      const t=.25+.75*Math.sqrt(r()),y=-shoot*t,side=r()<.5?-1:1
      const a=side*(.1+1.15*r()*(1.2-.5*t)),long=px*(15+15*r()),f=.74+.42*r()
      for(let k=0;k<3;k++){
        const b=a+(k-1)*.05*(.5+r())
        c.strokeStyle=rgb(128+18*r(),142+14*r(),112+14*r(),f)
        c.lineWidth=1.7
        c.beginPath();c.moveTo(0,y)
        c.quadraticCurveTo(Math.sin(b)*long*.55,y-Math.cos(b)*long*.55,Math.sin(b)*long,y-Math.cos(b)*long*.86+long*.26*Math.abs(Math.sin(b)))
        c.stroke()
      }
    }
  },
  // Scale leaves pressed to cord-like shoots, so a spray looks like coral. The card is 0.4 m across.
  juniper:(c,r)=>{
    twigs(c,r,{long:TILE*.76,forks:3,bend:.6,ink:"#77654f",thick:6,odds:.6,grow:(x,y,a)=>{
      for(let k=0;k<3;k++){
        const f=.68+.5*r(),long=18+38*r()
        let u=x,v=y,q=a+(r()-.5)*2
        for(let j=0;j<4;j++){
          q+=(r()-.5)*.6
          const m=u+Math.sin(q)*long/4,n=v-Math.cos(q)*long/4
          c.strokeStyle=rgb(104+18*r(),114+15*r(),70+14*r(),f)
          c.lineCap="round";c.lineWidth=5-j*.7
          c.beginPath();c.moveTo(u,v);c.lineTo(m,n);c.stroke()
          u=m;v=n
        }
        if(r()<.06){c.fillStyle="#969bb4";c.beginPath();c.arc(u,v,5,0,TAU);c.fill()}
      }
    }})
  },
  // Pairs of small waxy leaves on thin gray stems. The card is 0.42 m across.
  creosote:(c,r)=>{
    const px=TILE/42
    twigs(c,r,{long:TILE*.84,forks:3,bend:.42,ink:"#6f675f",thick:5,odds:.55,grow:(x,y,a)=>{
      for(const s of [-1,1])for(let k=0;k<2;k++)
        leaf(c,x,y,a+s*(.5+.8*r()),px*(.8+.7*r()),px*(.38+.3*r()),oval,rgb(106+22*r(),112+18*r(),54+14*r(),.74+.45*r()),null,.4*r())
      if(r()<.05){c.fillStyle="#d8b84a";c.beginPath();c.arc(x,y,4,0,TAU);c.fill()}
    }})
  },
  // Silver-gray wedges 1-4 cm, on upright shoots. The card is 0.3 m across.
  sage:(c,r)=>{
    const px=TILE/30
    twigs(c,r,{long:TILE*.8,forks:2,bend:.3,ink:"#877b6a",thick:5,odds:.7,grow:(x,y,a)=>{
      for(let k=0;k<4;k++)
        leaf(c,x,y,a+(r()-.5)*2.1,px*(1.2+2*r()),px*(.4+.35*r()),t=>t**.8*.5,rgb(142+14*r(),150+12*r(),130+12*r(),.74+.4*r()),null)
    }})
    for(let i=0;i<5;i++){
      // Last year's flower stalks stand above the leaves.
      const x=(r()-.5)*TILE*.5,top=TILE*(.75+.2*r())
      c.strokeStyle="#a3977a";c.lineWidth=2
      c.beginPath();c.moveTo(x*.4,-TILE*.2);c.lineTo(x,-top);c.stroke()
      for(let k=0;k<14;k++){c.fillStyle=rgb(170,156,120,.8+.3*r());c.fillRect(x+(r()-.5)*15,-top+k*7,4,5)}
    }
  },
  // Thread leaves on whippy stems, with the yellow heads of late summer going to seed.
  rabbit:(c,r)=>{
    for(let i=0;i<15;i++){
      let x=(r()-.5)*TILE*.16,y=0,a=(r()-.5)*1.15
      const long=TILE*(.6+.3*r()),n=9
      for(let j=1;j<=n;j++){
        a=a*.95+(r()-.5)*.1
        const u=x+Math.sin(a)*long/n,v=y-Math.cos(a)*long/n,f=.7+.45*r()
        c.strokeStyle=rgb(140,144,104,f);c.lineWidth=2.8*(1.2-j/n)
        c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.stroke()
        for(let k=0;k<3&&j>2;k++){
          const b=a+(r()-.5)*1.6
          c.lineWidth=1.3
          c.beginPath();c.moveTo(u,v);c.lineTo(u+Math.sin(b)*24,v-Math.cos(b)*24);c.stroke()
        }
        x=u;y=v
      }
      for(let k=0;k<18;k++){
        c.fillStyle=rgb(204+20*r(),170+18*r(),82+20*r(),.75+.3*r())
        c.fillRect(x+(r()-.5)*38,y+(r()-.5)*22,3.6,5)
      }
    }
  },
}
const BASE={creosote:[104,108,58],blueOak:[96,112,84],liveOak:[58,71,42],grayPine:[122,136,108],juniper:[108,122,64],sage:[142,148,128],rabbit:[150,146,98]}

/** Bark in vertical plates between furrows, tiling every 0.45 m around and 0.9 m up. */
function barkSheet(seed,[r0,g0,b0],deep,plate){
  const n=256,r=dice(seed),bytes=new Uint8Array(n*n*4),height=new Float32Array(n*n)
  const noise=Float32Array.from({length:n*n},()=>r())
  const f=(x,y,k,l)=>{
    const u=x/k,v=y/l,i=Math.floor(u),j=Math.floor(v),a=u-i,b=v-j,w=n/k,h=n/l
    const q=(p,s)=>noise[((s%h+h)%h)*n+(p%w+w)%w],A=a*a*(3-2*a),B=b*b*(3-2*b)
    return (q(i,j)*(1-A)+q(i+1,j)*A)*(1-B)+(q(i,j+1)*(1-A)+q(i+1,j+1)*A)*B
  }
  for(let y=0;y<n;y++)for(let x=0;x<n;x++){
    const ridge=Math.abs(((x+f(x,y,32,64)*30)/n*plate)%1-.5)*2
    const h=T.MathUtils.smoothstep(ridge,.1,.5)*(.55+.45*T.MathUtils.smoothstep(f(x,y,16,8),.2,.42))
    height[y*n+x]=h*.8+f(x,y,4,8)*.2
  }
  for(let i=0;i<n*n;i++){
    const h=height[i],g=(.84+.3*noise[i])*(1-deep+deep*h)*1.12
    bytes.set([Math.min(255,r0*g),Math.min(255,g0*g),Math.min(255,b0*g),255],i*4)
  }
  const bumps=new Uint8Array(n*n*4)
  for(let y=0;y<n;y++)for(let x=0;x<n;x++){
    const h=(u,v)=>height[((v+n)%n)*n+(u+n)%n]
    const m=V((h(x-1,y)-h(x+1,y))*2.4,(h(x,y-1)-h(x,y+1))*1.6,1).normalize()
    bumps.set([127.5*(m.x+1),127.5*(m.y+1),127.5*(m.z+1),255],(y*n+x)*4)
  }
  return [tex(bytes,n,true),tex(bumps,n,false)]
}
const BARK={
  creosote:[8,[112,104,96],.4,8],
  blueOak:[4,[132,125,114],.5,5],liveOak:[5,[138,130,120],.55,6],grayPine:[6,[122,104,92],.66,4],
  juniper:[7,[158,136,116],.5,9],sage:[8,[138,126,112],.5,8],rabbit:[8,[146,138,110],.4,9],joshua:[9,[146,130,110],.6,7],
}

/* ---------- Species ---------- */
/** A crown made of a few overlapping round masses, the way big limbs carry them. */
function masses(random,{base,high,wide,lobes,squash,lift=0}){
  const parts=[{c:V(0,(base+high)/2,0),r:wide*.62,h:(high-base)/2}]
  for(let i=0;i<lobes;i++){
    const a=TAU*(i+random()*.7)/lobes,d=wide*(.42+.2*random()),r=wide*(.36+.17*random())
    parts.push({c:V(Math.cos(a)*d,base+(high-base)*(.32+lift+.42*random()),Math.sin(a)*d),r,h:r*squash})
  }
  const u=V()
  return rnd=>{
    const m=parts[Math.floor(rnd()*parts.length)]
    // Buds are near the outside of each mass, where the light is.
    u.set(rnd()-.5,rnd()-.5,rnd()-.5).normalize().multiplyScalar(.4+.6*rnd()**.5)
    const y=m.c.y+u.y*m.h
    return y>base*.82&&y<high?V(m.c.x+u.x*m.r,y,m.c.z+u.z*m.r):null
  }
}
/** A stem from the ground, with the lean and kinks an old one has. */
function stem(random,from,to,step,kink){
  const n=Math.max(2,Math.round(from.distanceTo(to)/step)),out=[],off=V()
  for(let i=0;i<=n;i++){
    const t=i/n
    out.push(from.clone().lerp(to,t).add(off.clone().multiplyScalar(Math.sin(Math.PI*t*.8+.2))))
    off.add(V(random()-.5,0,random()-.5).multiplyScalar(kink))
  }
  out[0]=from.clone()
  return out
}
/** Puts wood and leaves together at three levels of detail. `area` is the leaf area on a card of side 1. */
function dress(wood,list,{high,wide,foot,middle,area,round,droop,sides,least,flare,furrow}){
  const seen=canopy(list,area),far=Math.max(least*2.6,.014),crowns=[list,...THINNED.map(share=>bunched(list,share))]
  return {high,wide,foot,
    bunches:crowns.slice(1).map(crown=>({each:list.length/crown.length,grow:crown.reduce((sum,s)=>sum+s.grown,0)/crown.length})),
    levels:crowns.map((crown,k)=>[
      bark(wood,{open:seen,sides:[sides,5,4][k],least:[least,far,far*1.9][k],flare,furrow}),
      leaves(crown,seen,{middle,round,droop}),
    ])}
}
const SPECIES={
  blueOak(random){
    const high=8.5+4*random(),wide=high*(.44+.1*random()),base=1.8+.7*random(),foot=.2+high*.012
    const top=V((random()-.5)*1.1,base+.6,(random()-.5)*1.1),middle=V(0,base+(high-base)*.42,0)
    const wood=colonize({random,crown:masses(random,{base,high,wide,lobes:7,squash:.62}),stems:[stem(random,V(),top,.36,.12)],
      points:2300,step:.29,reach:2.7,kill:.46,wander:.3})
    thicken(wood,.0055,foot,2.3)
    const list=sprays(wood,{random,on:n=>n.r<.0082,size:.5,per:4,spread:.24,droop:.1})
    return dress(wood,list,{high,wide,foot,middle,area:.2,round:.66,sides:11,least:.0062})
  },
  liveOak(random){
    const high=8+4.5*random(),wide=high*(.5+.1*random()),base=.6+.4*random(),foot=.19+high*.012
    const middle=V(0,base+(high-base)*.4,0),stems=[],count=1+Math.floor(random()*2.4)
    for(let i=0;i<count;i++){
      const a=TAU*(i+random()*.5)/count
      stems.push(stem(random,V(Math.cos(a)*.22*(count-1),0,Math.sin(a)*.22*(count-1)),V(Math.cos(a)*.9*(count-1)+.2,base+1.1,Math.sin(a)*.9*(count-1)),.36,.16))
    }
    const wood=colonize({random,crown:masses(random,{base,high,wide,lobes:8,squash:.8,lift:-.08}),stems,points:2600,step:.3,reach:2.6,kill:.48,wander:.24})
    thicken(wood,.0055,foot,2.3)
    const list=sprays(wood,{random,on:n=>n.r<.0086,size:.52,per:4,spread:.26})
    return dress(wood,list,{high,wide,foot,middle,area:.36,round:.74,sides:10,least:.0068})
  },
  grayPine(random){
    const high=13+7*random(),wide=high*(.25+.07*random()),fork=high*(.2+.24*random()),foot=.1+high*.0098,wood=[]
    const put=(p,up,leafy=false)=>{wood.push({p,up,r:0,leafy});return wood.length-1}
    // A branch goes out, then turns up toward the light, with shorter ones off its sides.
    const limb=(up,dir,long,deep)=>{
      const n=Math.max(3,Math.round(long/(deep?.22:.32))),d=dir.clone()
      for(let i=1;i<=n;i++){
        d.add(jitter(random,.1))
        d.y+=.03+.12*i/n
        d.normalize()
        up=put(wood[up].p.clone().addScaledVector(d,long/n),up,i>n*(deep?.3:.55))
        if(deep<2&&i>n*.22&&i<n&&random()<(deep?.45:.8)){
          const q=d.clone().applyAxisAngle(UP,(i%2?1:-1)*(.55+.55*random()))
          limb(up,q,Math.max(.35,long*(1-.7*i/n)*(deep?.4:.55)),deep+1)
        }
      }
    }
    const lean=jitter(random,.09).setY(1).normalize()
    let turn=random()*TAU
    const leader=(up,dir,top,from,room)=>{
      const d=dir.clone(),step=.46
      for(let guard=0;wood[up].p.y<top&&guard<80;guard++){
        d.add(jitter(random,.05)).add(V(0,.06,0)).normalize()
        up=put(wood[up].p.clone().addScaledVector(d,step),up)
        const y=wood[up].p.y,t=(y-from)/(high-from)
        if(t<0){
          // Shaded out below: a few dead stubs.
          if(y>high*.12&&random()<.2){turn+=2.4;put(wood[up].p.clone().add(V(Math.cos(turn)*.5,.1,Math.sin(turn)*.5)),up)}
          continue
        }
        for(let k=0;k<(random()<.4?2:1);k++){
          turn+=2.4+.6*random()
          const long=room*(.5+.6*Math.sin(Math.PI*Math.min(1,.18+t*.9)))*(.55+.5*random())
          limb(up,V(Math.cos(turn),.28+.5*t+.2*random(),Math.sin(turn)).normalize(),long,0)
        }
      }
      put(wood[up].p.clone().addScaledVector(d,.3),up,true)
    }
    let up=put(V(),-1)
    const forks=random()<.25?1:random()<.72?2:3,crown=high*(.2+.12*random()),trunk=lean.clone()
    while(wood[up].p.y<fork){
      trunk.add(jitter(random,.03)).normalize()
      up=put(wood[up].p.clone().addScaledVector(trunk,.46),up)
      if(wood[up].p.y>crown&&random()<.8){turn+=2.4;limb(up,V(Math.cos(turn),.25,Math.sin(turn)).normalize(),wide*(.5+.35*random()),0)}
    }
    const twist=random()*TAU
    for(let i=0;i<forks;i++){
      const a=twist+TAU*i/forks,out=forks>1?.24+.16*random():0
      leader(up,trunk.clone().add(V(Math.cos(a)*out,0,Math.sin(a)*out)).normalize(),high*(i?.76+.2*random():.97),crown,wide*(forks>1?.72:.95))
    }
    thicken(wood,.0075,foot,2.15)
    const middle=V(0,(crown+high)*.46,0),list=sprays(wood,{random,on:n=>n.leafy,size:.7,per:2,droop:.12,spread:.1})
    return dress(wood,list,{high,wide:wide*1.1,foot,middle,area:.14,round:.5,droop:.2,sides:10,least:.0076,flare:1.25})
  },
  juniper(random){
    const high=2.6+2.2*random(),wide=high*(.5+.12*random()),middle=V(0,high*.4,0),stems=[],foot=.07+high*.012
    for(let i=0;i<5;i++){
      const a=TAU*(i+random()*.6)/5,d=wide*.36
      stems.push(stem(random,V(Math.cos(a)*.1,0,Math.sin(a)*.1),V(Math.cos(a)*d,high*.34,Math.sin(a)*d),.2,.09))
    }
    const wood=colonize({random,crown:masses(random,{base:.18,high,wide,lobes:8,squash:1.05,lift:-.06}),stems,points:1500,step:.16,reach:1.4,kill:.23,wander:.24})
    thicken(wood,.0045,foot,2.3)
    const list=sprays(wood,{random,on:n=>n.r<.0068,size:.3,per:3,spread:.1})
    return dress(wood,list,{high,wide,foot,middle,area:.36,round:.62,sides:7,least:.0066,flare:1.3})
  },
  joshua(random){
    // Each arm grows straight until it flowers, then forks in two or three.
    const high=4.4+3.4*random(),wood=[],tips=[],clear=1.2+1.3*random(),foot=.13+high*.011
    const arm=(from,dir,r,deep)=>{
      let up=from
      const long=deep?(.66+.66*random())*(1.1-deep*.06):clear,n=Math.max(3,Math.round(long/.2))
      for(let i=0;i<n;i++){
        const p=up<0?V():wood[up].p.clone().addScaledVector(dir,long/n)
        dir=dir.clone().add(V(random()-.5,.05,random()-.5).multiplyScalar(.2)).normalize()
        wood.push({p,up,r:r*(1-.12*i/n)})
        up=wood.length-1
      }
      const end=wood[up].p
      if(deep>4||end.y>high||deep>1&&random()<.2){tips.push({p:end,dir,r});return}
      const forks=random()<.24?3:2,twist=random()*TAU
      for(let i=0;i<forks;i++){
        const side=Math.abs(dir.y)>.9?V(1,0,0):UP.clone().cross(dir).normalize()
        const way=dir.clone().applyAxisAngle(side,.5+.42*random()).applyAxisAngle(dir,twist+TAU*i/forks)
        way.y=Math.max(-.12,way.y+.16)
        arm(up,way.normalize(),Math.max(.055,r*.84),deep+1)
      }
    }
    arm(-1,V((random()-.5)*.12,1,(random()-.5)*.12).normalize(),foot,0)
    const top=Math.max(...tips.map(t=>t.p.y))+.35,wide=Math.max(...tips.map(t=>Math.hypot(t.p.x,t.p.z)))+.4
    const seen=canopy(tips.map(t=>({at:t.p,w:.62})),1)
    return {high:top,wide,foot,levels:[
      [bark(wood,{open:seen,sides:9,flare:1.2,furrow:.03}),daggers(dice(high*1e6),tips,seen,1)],
      [bark(wood,{open:seen,sides:5,flare:1.2,furrow:.03}),daggers(dice(high*1e6),tips,seen,.42)],
      [bark(wood,{open:seen,sides:4,flare:1.2,furrow:.03}),daggers(dice(high*1e6),tips,seen,.17)],
    ]}
  },
  creosote(random){return bush(random,{high:1.1+.8*random(),wide:.95,points:190,size:.42,per:2,area:.2,droop:-.6,open:1})},
  sage(random){return bush(random,{high:.75+.55*random(),wide:.62,points:330,size:.25,per:3,area:.4,droop:-.5})},
  rabbit(random){return bush(random,{high:.7+.45*random(),wide:.62,points:150,size:.52,per:2,area:.22,droop:-.7})},
}
function bush(random,{high,wide,points,size,per,area,droop}){
  const stems=[],middle=V(0,high*.2,0)
  for(let i=0;i<6;i++){
    const a=TAU*(i+random()*.6)/6
    stems.push(stem(random,V(Math.cos(a)*.03,0,Math.sin(a)*.03),V(Math.cos(a)*wide*.4,high*.4,Math.sin(a)*wide*.4),.12,.04))
  }
  const crown=r=>{
    const a=r()*TAU,t=Math.acos(r()**.8),d=.45+.55*r()**.5
    return V(Math.cos(a)*Math.sin(t)*wide*d,.1+Math.cos(t)*high*.8*d,Math.sin(a)*Math.sin(t)*wide*d)
  }
  const wood=colonize({random,crown,stems,points,step:.085,reach:.8,kill:.12,wander:.2,droop:-.12})
  thicken(wood,.0026,.02,2.2)
  const list=sprays(wood,{random,on:n=>n.r<.0037,size,per,spread:.04,droop})
  return dress(wood,list,{high,wide,foot:.02,middle,area,round:.6,sides:4,least:.003,flare:1})
}
/** Joshua tree leaves: stiff blades 20-35 cm long, bristling at the tips, dead ones folded down the arm below. */
function daggers(random,tips,open,share){
  const out=new Shape(),wider=share<.2?4.4:share<1?2:1
  const blade=(at,dir,long,wide,c,sag,lit)=>{
    const side=dir.clone().cross(Math.abs(dir.y)>.94?V(1,0,0):UP).normalize(),face=side.clone().cross(dir).normalize(),b=out.at
    const mid=at.clone().addScaledVector(dir,long*.42),end=at.clone().addScaledVector(dir,long)
    mid.y-=sag*long*.2;end.y-=sag*long
    // Leaves darken toward the crowded base and pale toward the tip.
    for(const [p,s,f] of [[at,-.4,.5],[at,.4,.5],[mid,-.5,.95],[mid,.5,.95],[end,0,1.2]])
      out.add(p.clone().addScaledVector(side,s*wide),face.clone().addScaledVector(side,s*.8).addScaledVector(dir,.45).normalize(),c.map(v=>v*f),.5,.5,lit)
    out.idx.push(b,b+1,b+2,b+1,b+3,b+2,b+2,b+3,b+4)
  }
  for(const {p,dir,r} of tips){
    const side=Math.abs(dir.y)>.9?V(1,0,0):UP.clone().cross(dir).normalize(),lit=open(p),n=Math.round(64*share),m=Math.round(44*share)
    for(let i=0;i<n;i++){
      // Leaves stand in spirals, the youngest upright in the middle.
      const t=i/n,d=dir.clone().applyAxisAngle(side,.14+1.62*t).applyAxisAngle(dir,i*2.39996)
      const g=.85+.35*random()
      blade(p.clone().addScaledVector(dir,.1-.34*t).addScaledVector(d,r*.7),d,.22+.13*random(),.021*wider,[.2*g,.27*g,.155*g],.02,lit)
    }
    for(let i=0;i<m;i++){
      const t=random(),d=dir.clone().applyAxisAngle(side,2.35+.55*random()).applyAxisAngle(dir,random()*TAU),g=.75+.5*random()
      const off=d.clone().addScaledVector(dir,-d.dot(dir)).normalize().multiplyScalar(r*.9)
      blade(p.clone().addScaledVector(dir,-.24-t*.6).addScaledVector(d,.03).add(off),d,.18+.1*random(),.019*wider,[.36*g,.29*g,.2*g],.1,lit*.9)
    }
  }
  return out.mesh()
}

/* ---------- How stiff each tree is ---------- */
// Green wood: modulus in Pa and density in kg/m3 (USDA Wood Handbook, FPL-GTR-282, table 5; juniper and
// yucca by kinship). The bending of the stem under its own crown gives the period and the lean.
const WOOD={blueOak:[7.6e9,1050],liveOak:[10.9e9,1120],grayPine:[7.9e9,900],juniper:[4.5e9,850],joshua:[1.6e9,600],creosote:[4e9,1000],sage:[3e9,700],rabbit:[2e9,600]}
/** Rayleigh's method: a tapered cantilever, with the crown's mass spread over its upper two thirds. */
export function stiffness(kind,high,wide,foot){
  const [E,density]=WOOD[kind],N=60,dy=high/N
  const r=y=>Math.max(.12,1-y/high)**.8*foot,shape=y=>(y/high)**2*(3-y/high)/2,bend=y=>3*(1-y/high)/(high*high)
  const crown=.5*density*Math.PI*foot*foot*high*.5
  let k=0,m=0,drag=0
  for(let i=0;i<N;i++){
    const y=(i+.5)*dy,R=r(y),leafy=y>high/3?1.5/high:0
    k+=E*Math.PI/4*R**4*bend(y)**2*dy
    m+=(density*Math.PI*R*R+crown*leafy)*shape(y)**2*dy
    // The air's push on a porous crown: 0.5 rho Cd width, with Cd near 0.35.
    drag+=.5*1.1*.35*(leafy?1.5*wide:2*R)*shape(y)*dy
  }
  return {frequency:Math.sqrt(k/m),lean:drag/k}
}

/* ---------- Materials ---------- */
const kept=new Set()
const keep=x=>{kept.add(x);return x}
export const floraMaterial=m=>kept.has(m)
/** Seconds, wind speed in m/s at 10 m, and the direction it blows toward. Trees lean and sway from these. */
export const wind={time:{value:0},speed:{value:4.5},toward:{value:new T.Vector2(.83,.56)}}
/** How far away trees keep every spray, then a third of them, then a tenth, in metres. Beyond that they're pictures. */
// A Joshua tree has so few arms that its outline changes from one picture to the next, so it stays itself for longer.
export const reach={tree:[42,84,150],joshua:[42,84,240],small:[20,40,72],shrub:[9,18,32]}
/**
 * How much a long lens shrinks those distances, and how many pixels a side the pictures of far trees are. `ease` is
 * part of `value`: how many times coarser everything is than it should be, for a machine that can't keep up.
 */
export const lens={value:1,ease:1},album={cell:128,fresh:false,drop,show}
const RANGE={blueOak:"tree",liveOak:"tree",grayPine:"tree",joshua:"joshua",juniper:"small",creosote:"shrub",sage:"shrub",rabbit:"shrub"}
// A tree and its picture change places over a few metres, pixel by pixel, so neither pops.
const CUT="float cut=fract(52.9829189*fract(dot(floor(gl_FragCoord.xy),vec2(.06711056,.00583715))));"
/** Trees of a kind differ a little in colour, by their phase. */
const HUE="vec3(1.+.07*sin(PHASE*40.),1.,1.-.06*sin(PHASE*40.))"
const SWAY=`
  uniform float uTime,uWind,uLens;
  uniform vec2 uToward;
  uniform vec3 uTree; // frequency in rad/s, metres of lean at the top per (m/s)^2, height
  varying float vNear,vOpen;
  attribute float open;
  vec3 swayed(vec3 p,vec3 root,float scale,float phase,float leafy){
    float t=clamp(p.y/(uTree.z*scale),0.,1.2),h=t*t,w=uTree.x/sqrt(scale);
    float gust=.72+.28*sin(uTime*.41-dot(root.xz,uToward)*.045)+.16*sin(uTime*.93+phase*3.);
    float push=uTree.y*scale*uWind*uWind*(gust*gust+.34*sin(uTime*w+phase*6.2832));
    vec2 across=vec2(-uToward.y,uToward.x)*.21*sin(uTime*w*1.07+phase*19.);
    p.xz+=(uToward+across)*push*h;
    p.y-=.5*push*push*h/max(1.,uTree.z*scale);
    // Twigs are lighter and quicker than the stem, and ride on it.
    float quick=uTime*(5.+2.*sin(p.x*3.+phase*9.))+p.y*5.+p.z*4.;
    p+=leafy*.0011*uWind*uWind*vec3(sin(quick),.6*sin(quick*1.3+1.),cos(quick*.9));
    return p;
  }`
function breathe(shader,tree,leafy){
  Object.assign(shader.uniforms,{uTime:wind.time,uWind:wind.speed,uToward:wind.toward,uTree:{value:tree},uLens:lens})
  shader.vertexShader=SWAY+"\n"+shader.vertexShader
    // instanceColor carries tone and phase, not a colour.
    .replace("#include <color_vertex>",`
      vOpen=open;
      #ifdef USE_COLOR
        vColor=vec4(color*${leafy?"instanceColor.x*"+HUE.replaceAll("PHASE","instanceColor.y"):"1."},1.);
      #endif`)
    .replace("#include <begin_vertex>",`#include <begin_vertex>
      {
        mat3 turned=mat3(instanceMatrix);
        float scale=length(turned[1]);
        vec3 root=instanceMatrix[3].xyz;
        transformed=inverse(turned)*swayed(turned*transformed,root,scale,instanceColor.y,${leafy?"1.":"0."});
        vNear=distance((modelMatrix*vec4(root,1.)).xyz,cameraPosition)*uLens;
      }`)
}
/** Shows a level of detail only between two distances. Neighbouring levels are cut by the same pattern, so they fit together. */
const between=(from,to)=>`${CUT}
  if(${from?`smoothstep(${(from*.93).toFixed(2)},${from.toFixed(2)},vNear)<=cut||`:""}smoothstep(${(to*.93).toFixed(2)},${to.toFixed(2)},vNear)>cut)discard;`
/**
 * A leaf smaller than a pixel hides all of what is behind it, in part of the pixel. A see-through pixel would hide the
 * same part each time, so ten sprays would hide no more than one. A threshold that differs from spray to spray, and
 * stays put on the tree, hides as much as the leaves do (Wyman and McGuire, "Hashed alpha testing", 2017).
 */
const SCATTER=`
  float strewn(vec3 v){
    vec2 a=vec2(fract(1.e4*sin(17.*v.x+.1*v.y)*(.1+abs(sin(13.*v.y+v.x)))),v.z);
    return fract(1.e4*sin(17.*a.x+.1*a.y)*(.1+abs(sin(13.*a.y+a.x))));
  }
  float scatter(vec3 at,float wide){
    float level=log2(1./max(wide,1e-5)),low=exp2(floor(level)),f=fract(level);
    float x=mix(strewn(floor(low*at)),strewn(floor(low*2.*at)),f),a=min(f,1.-f),b=1.-a;
    float even=x<a?x*x/max(2.*a*b,1e-4):x<b?(x-.5*a)/b:1.-(1.-x)*(1.-x)/max(2.*a*b,1e-4);
    return clamp(even,.01,.99);
  }`
const SHADE=`
  reflectedLight.indirectDiffuse*=vOpen;
  reflectedLight.indirectSpecular*=vOpen*vOpen;
  reflectedLight.directDiffuse*=.4+.6*vOpen;
  reflectedLight.directSpecular*=vOpen;`
// Leaves shade one another all through a crown, and a rough mat of them hardly shines.
const CROWN=`
  reflectedLight.indirectDiffuse*=.85*vOpen*vec3(1.08,1.,.74);
  reflectedLight.directDiffuse*=(.16+.58*vOpen)*vec3(1.04,1.,.88);
  reflectedLight.indirectSpecular*=.3*vOpen*vOpen;
  reflectedLight.directSpecular*=.55*vOpen;`
// Multisampling covers the edge of each leaf. The canvas must not take that coverage as see-through.
const COVER={alphaToCoverage:true,blending:T.CustomBlending,blendSrc:T.OneFactor,blendDst:T.ZeroFactor,blendSrcAlpha:T.ZeroFactor,blendDstAlpha:T.OneFactor}
const GLOW=`
  #if NUM_DIR_LIGHTS>0
    // Sun through a leaf comes out yellow-green, brightest looking toward the sun.
    vec3 toSun=directionalLights[0].direction;
    float behind=clamp(-dot(normal,toSun)*.7+.45,0.,1.)*(.45+.55*pow(clamp(dot(-normalize(vViewPosition),toSun),0.,1.),3.));
    #ifdef HILL_SHADE
      behind*=boreSun;
    #endif
    outgoingLight+=diffuseColor.rgb*vec3(1.05,1.1,.5)*directionalLights[0].color*behind*vOpen*.13;
  #endif`
function leafy(map,tree,from,to){
  const m=keep(new T.MeshStandardMaterial({map,vertexColors:true,side:T.DoubleSide,roughness:LEAF_ROUGH,...COVER}))
  m.onBeforeCompile=s=>{
    breathe(s,tree,true)
    s.vertexShader="varying vec3 vAt;\n"+s.vertexShader.replace("vOpen=open;","vOpen=open;vAt=position;")
    s.fragmentShader="varying float vNear,vOpen;varying vec3 vAt;\n"+SCATTER+"\n"+s.fragmentShader
      .replace("#include <alphatest_fragment>",`float blur=fwidth(vMapUv.x)*${(map.image.width).toFixed(1)},wide=max(length(dFdx(vAt)),length(dFdy(vAt))),sharp=fwidth(diffuseColor.a);
        ${between(from,to)}
        {
          // Close up, a crisp edge. Far off, as much of each pixel as the leaves really cover.
          float crisp=clamp((diffuseColor.a-.5)/max(sharp,.0001)+.5,0.,1.);
          diffuseColor.a=clamp(mix(crisp,((diffuseColor.a-scatter(vAt,wide))*2.6+.5)*min(1.,diffuseColor.a*8.),smoothstep(1.,2.2,blur)),0.,1.);
          if(diffuseColor.a<.06)discard;
        }`)
      // The sprays' normals already point out of the crown, for either face of a card.
      .replace("#include <normal_fragment_begin>","vec3 normal=normalize(vNormal);vec3 nonPerturbedNormal=normal;")
      .replace("#include <aomap_fragment>",CROWN)
      .replace("#include <opaque_fragment>",GLOW+"\n#include <opaque_fragment>")
  }
  m.customProgramCacheKey=()=>`leafy ${from} ${to} ${map.image.width}`
  return m
}
function solid(options,tree,from,to){
  const m=keep(new T.MeshStandardMaterial({vertexColors:true,roughness:.93,...options}))
  m.onBeforeCompile=s=>{
    breathe(s,tree,false)
    s.fragmentShader="varying float vNear,vOpen;\n"+s.fragmentShader
      .replace("#include <alphatest_fragment>",between(from,to))
      .replace("#include <aomap_fragment>",SHADE)
  }
  m.customProgramCacheKey=()=>`solid ${from} ${to}`
  return m
}
/** Leaves cast the shadow of the leaves, not of the cards they are painted on. */
function shadowOf(map,tree){
  const m=keep(new T.MeshDepthMaterial({side:T.DoubleSide}))
  m.onBeforeCompile=s=>{
    breathe(s,tree,true)
    s.vertexShader=s.vertexShader.replace("vOpen=open;","").replace("#include <begin_vertex>","vOpen=open;\n#include <begin_vertex>")
    s.fragmentShader=s.fragmentShader.replace("#include <alphatest_fragment>","if(diffuseColor.a<.36)discard;")
  }
  m.customProgramCacheKey=()=>"leaf shadow"
  return m
}

/* ---------- The set of trees, grown once ---------- */
const COUNTS={blueOak:4,liveOak:3,grayPine:3,juniper:3,joshua:3,creosote:2,sage:2,rabbit:2}
let grown=null,growing=[],index=0
/** Every kind of tree: a list of individuals, each with its size, stiffness, and meshes at three levels of detail. */
export function species(){
  while(growOne());
  return grown
}
/**
 * Grows the next kind of tree that isn't grown yet, and says whether any are left. A page can call this when it is
 * idle, a kind at a time, so that species() has less to do at once; the trees are the same either way.
 */
export function growOne(){
  if(!grown){grown={};growing=Object.keys(COUNTS).map((kind,k)=>[kind,k]);index=0}
  const next=growing.shift()
  if(!next)return false
  grow(...next)
  return growing.length>0
}
function grow(kind,k){
  {
    const [map,normalMap]=barkSheet(...BARK[kind]),trees=Array.from({length:COUNTS[kind]},(_,i)=>SPECIES[kind](dice(7919*(k+1)+i*104729)))
    const typical=THINNED.map((_,l)=>Object.fromEntries(["grow","each"].map(v=>[v,trees.reduce((sum,t)=>sum+(t.bunches?.[l][v]??0),0)/trees.length])))
    const sheets=PAINT[kind]&&sheet(PAINT[kind],1000+k*50,BASE[kind],typical),paint=sheets?.[0]
    const ends=reach[RANGE[kind]],far=ends.at(-1)
    grown[kind]=trees.map(tree=>{
      const sway=stiffness(kind,tree.high,tree.wide,tree.foot),bend=V(sway.frequency,sway.lean,tree.high)
      const shadow=paint&&shadowOf(paint,bend)
      Object.assign(tree,{kind,sway,ends,far,index:index++,maps:[map,paint],sheets,shadow})
      tree.materials=ends.map((to,k)=>[ends[k-1]??0,to]).map(([from,to],k)=>[
        solid({map,normalMap},bend,from,to),
        paint?leafy(sheets[k],bend,from,to):solid({side:T.DoubleSide,roughness:.6},bend,from,to),
      ])
      return tree
    })
  }
}
export function disposeFlora(){
  if(!grown)return
  for(const list of Object.values(grown))for(const t of list){
    for(const g of t.levels.flat())g.dispose()
    for(const m of [...t.maps,...t.sheets??[]])m?.dispose()
  }
  for(const m of kept){m.map?.dispose();m.normalMap?.dispose();m.dispose()}
  for(const renderer of [...taken.keys()])drop(renderer)
  kept.clear()
  grown=null
}

/* ---------- Pictures of the same trees, for the distance ---------- */
const AROUND=8,VIEWS=[8,29,56].map(d=>d*Math.PI/180)
/** The side of the square that holds a tree from any of the angles it is photographed at. */
const frame=t=>2.08*Math.max(t.wide,t.high/2,.33*t.high+.78*t.wide)
/** The pictures are in a graphics device's own memory, so each renderer takes them for itself. */
const taken=new Map()
function drop(renderer){
  taken.get(renderer)?.dispose()
  taken.delete(renderer)
}
/** Gives the far trees the pictures that this renderer has of them. */
function show(renderer){
  if(!taken.has(renderer))taken.set(renderer,photograph(renderer,album.cell))
  const {colours,faces,rows}=taken.get(renderer)
  if(pictures.colours.value===colours.texture)return
  pictures.colours.value=colours.texture
  pictures.faces.value=faces.texture
  pictures.rows.value=rows
  // A renderer that had already read this frame's uniforms has drawn the trees blank.
  album.fresh=true
}
/** Photographs every tree from eight sides at three heights: its own colours, and which way each part faces. */
function photograph(renderer,cell){
  const all=Object.values(species()).flat(),views=AROUND*VIEWS.length,rows=all.length
  const targets=[0,1].map(()=>new T.WebGLRenderTarget(views*cell,rows*cell,{generateMipmaps:true,minFilter:T.LinearMipmapLinearFilter,anisotropy:4}))
  const vertexShader=`
    attribute float open;
    varying vec3 vN,vC,vAt;varying vec2 vU;varying float vO;
    void main(){vN=normal;vC=color;vU=uv;vO=open;vAt=position;gl_Position=instanceMatrix*vec4(position,1.);}`
  const fragmentShader=`
    uniform sampler2D map;uniform float leaves,faces;
    varying vec3 vN,vC,vAt;varying vec2 vU;varying float vO;
    ${SCATTER}
    void main(){
      vec4 t=texture2D(map,vU);
      // Several leaves fall in each pixel here, so it takes its share of them, spray by spray.
      float wide=max(length(dFdx(vAt)),length(dFdy(vAt)));
      if(leaves>.5&&t.a<scatter(vAt,wide))discard;
      // A picture is lit as leaves are (see CROWN), so bark is stored without the colour that would give it.
      vec3 own=leaves>.5?t.rgb*vC:t.rgb*vC/vec3(1.05,1.,.8);
      gl_FragColor=faces>.5?vec4(normalize(vN)*.5+.5,vO):vec4(sqrt(own),1.);
    }`
  const plain=new T.DataTexture(new Uint8Array([255,255,255,255]),1,1)
  plain.needsUpdate=true
  // All views of all trees are drawn at once: a renderer that queues its work keeps a copy of the whole album for
  // every time it's drawn into, and one of each sheet of leaves for every scene. Each instance's matrix is a
  // whole camera, and the place in the album that its picture goes.
  const camera=new T.OrthographicCamera(-1,1,1,-1,0,400),place=new T.Matrix4(),view=new T.Matrix4(),used=[]
  const scenes=targets.map((_,faces)=>{
    const scene=new T.Scene(),looks=new Map()
    const look=map=>{
      if(!looks.has(map))looks.set(map,new T.ShaderMaterial({vertexShader,fragmentShader,vertexColors:true,side:T.DoubleSide,blending:T.NoBlending,toneMapped:false,
        uniforms:{map:{value:map??plain},leaves:{value:+!!map?.userData.cover},faces:{value:faces}}}))
      return looks.get(map)
    }
    for(const tree of all){
      const half=frame(tree)/2
      Object.assign(camera,{left:-half,right:half,top:half,bottom:-half})
      camera.updateProjectionMatrix()
      const parts=tree.levels[0].map((g,i)=>new T.InstancedMesh(g,look(tree.maps[i?1:0]),views))
      VIEWS.forEach((el,row)=>{
        for(let i=0;i<AROUND;i++){
          const a=TAU*i/AROUND,k=row*AROUND+i
          camera.position.set(Math.cos(a)*Math.cos(el),Math.sin(el),Math.sin(a)*Math.cos(el)).multiplyScalar(200).add(V(0,tree.high/2,0))
          camera.lookAt(0,tree.high/2,0)
          camera.updateMatrixWorld()
          place.makeScale(1/views,1/rows,1).setPosition((2*k+1)/views-1,(2*tree.index+1)/rows-1,0)
          view.multiplyMatrices(place,camera.projectionMatrix).multiply(camera.matrixWorldInverse)
          for(const m of parts)m.setMatrixAt(k,view)
        }
      })
      for(const m of parts){m.frustumCulled=false;scene.add(m);used.push(m)}
    }
    used.push(...looks.values())
    return scene
  })
  const was=renderer.getRenderTarget(),auto=renderer.autoClear,colour=renderer.getClearColor(new T.Color()),alpha=renderer.getClearAlpha(),update=renderer.shadowMap.autoUpdate
  renderer.shadowMap.autoUpdate=false
  renderer.autoClear=true
  renderer.setClearColor(0,0)
  targets.forEach((target,f)=>{
    renderer.setRenderTarget(target)
    renderer.render(scenes[f],camera)
  })
  // A renderer that queues its work still needs these until it has caught up.
  const spent=()=>{for(const o of [plain,...used])o.dispose()}
  if(renderer.waitForGPU)renderer.waitForGPU().then(spent,spent)
  else spent()
  renderer.setRenderTarget(was)
  renderer.setClearColor(colour,alpha)
  renderer.autoClear=auto
  renderer.shadowMap.autoUpdate=update
  return {colours:targets[0],faces:targets[1],rows,dispose(){targets.forEach(t=>t.dispose())}}
}
export const pictures={colours:{value:null},faces:{value:null},rows:{value:1}}
const FACING=`
  attribute vec4 place; // x, y, z, scale
  attribute vec4 who;   // which tree, turn, tone, phase
  attribute vec4 size;  // side of the picture, height, distance it takes over at, unused
  varying vec2 vPic;varying vec3 vPick;varying float vNear,vTurn;varying float vFar,vWide;varying vec3 vTone;`
// Trees on the far hills stand on ground that curves away with the Earth. They give way to the woods
// painted on the ground at the edge of where they're planted.
const AWAY=`
  uniform float uReach;
  varying float vEdge;
  void away(inout vec3 base,inout float drop){
    vec2 off=base.xz-cameraPosition.xz;
    drop=dot(off,off)*6.7e-8;
    base.y-=drop;
    vEdge=1.-smoothstep(uReach*.8,uReach,length(off));
  }`
const awayUniforms=()=>({uReach:distantLand.reach})
const FRAME=`
  vec2 pictureAt(float side,float row){
    vec2 cells=vec2(${(AROUND*VIEWS.length).toFixed(1)},uRows);
    return (vec2(side+row*${AROUND.toFixed(1)},vPick.x)+clamp(vPic,.004,.996))/cells;
  }`
const LEAF_ROUGH=.68
const distant=[null,null]
/** A card for each far tree, turned to the camera, lit by the direction each leaf really faces. */
function distantMaterial(away){
  const old=distant[+away]
  if(old&&kept.has(old))return old
  const m=distant[+away]=keep(new T.MeshStandardMaterial({roughness:LEAF_ROUGH,...COVER}))
  m.onBeforeCompile=s=>{
    Object.assign(s.uniforms,{uColours:pictures.colours,uFaces:pictures.faces,uRows:pictures.rows,uLens:lens},away&&awayUniforms())
    s.vertexShader="uniform float uLens;"+FACING+(away?AWAY:"")+"\n"+s.vertexShader
      .replace("#include <beginnormal_vertex>","vec3 objectNormal=vec3(0.,1.,0.);")
      .replace("#include <begin_vertex>",`
        vec3 base=(modelMatrix*vec4(place.xyz,1.)).xyz;
        float drop=0.;
        ${away?"away(base,drop);":""}
        vec3 eye=cameraPosition-(base+vec3(0.,size.y*.5*place.w,0.));
        float away=length(eye);
        eye/=away;
        vec3 across=normalize(vec3(eye.z,0.,-eye.x)),upward=cross(eye,across);
        vNear=distance(base,cameraPosition)*uLens;
        vFar=size.z;
        vWide=size.x;
        vPic=position.xy+.5;
        vTone=who.z*${HUE.replaceAll("PHASE","who.w")};
        vTurn=who.y;
        float c=cos(who.y),z=sin(who.y);
        float angle=atan(eye.x*z+eye.z*c,eye.x*c-eye.z*z);
        vPick=vec3(who.x,mod(angle/6.2831853*${AROUND.toFixed(1)}+${AROUND.toFixed(1)},${AROUND.toFixed(1)}),0.);
        float raised=asin(eye.y);
        vPick.z=clamp((raised-${VIEWS[0].toFixed(4)})/${(VIEWS[1]-VIEWS[0]).toFixed(4)},0.,1.)+clamp((raised-${VIEWS[1].toFixed(4)})/${(VIEWS[2]-VIEWS[1]).toFixed(4)},0.,1.);
        vec3 transformed=place.xyz+vec3(0.,size.y*.5*place.w-drop,0.)+(across*position.x+upward*position.y)*size.x*place.w;`)
    s.fragmentShader=`uniform sampler2D uColours,uFaces;uniform float uRows;${away?"varying float vEdge;":""}
      varying vec2 vPic;varying vec3 vPick;varying float vNear,vTurn;varying float vFar,vWide;varying vec3 vTone;${SCATTER}${FRAME}\n`+s.fragmentShader
      .replace("#include <map_fragment>",`${CUT}
        if(smoothstep(vFar*.93,vFar,vNear)<=cut)discard;
        ${away?"if(vEdge<=cut)discard;":""}
        // The nearest picture, blended into the next nearest where the two are about to change places.
        vec2 pick=vPick.yz,first=floor(pick+.5),off=pick-first,edge=.5-abs(off);
        vec2 next=first+(edge.x<edge.y?vec2(sign(off.x),0.):vec2(0.,sign(off.y)));
        float share=.5*(1.-smoothstep(0.,.14,min(edge.x,edge.y)));
        vec2 at=pictureAt(mod(first.x,${AROUND.toFixed(1)}),first.y),then=pictureAt(mod(next.x,${AROUND.toFixed(1)}),next.y);
        vec2 dx=dFdx(vPic)/vec2(${(AROUND*VIEWS.length).toFixed(1)},uRows),dy=dFdy(vPic)/vec2(${(AROUND*VIEWS.length).toFixed(1)},uRows);
        vec4 seen=mix(textureGrad(uColours,at,dx,dy),textureGrad(uColours,then,dx,dy),share),facing=mix(textureGrad(uFaces,at,dx,dy),textureGrad(uFaces,then,dx,dy),share);
        // A picture smooths its leaves away. Put them back at the size of a pixel, held still on the tree, and let them
        // go again farther off, where they would only shimmer.
        float wide=max(length(dFdx(vPic)),length(dFdy(vPic)))*vWide,grain=.8*(1.-smoothstep(vFar,vFar*3.,vNear));
        float even=(seen.a-.5)*1.25+.5+(cut-.5)*.2*smoothstep(0.,.3,seen.a),leaf=((seen.a-scatter(vec3(vPic*vWide,vTurn),wide))*2.6+.5)*min(1.,seen.a*8.);
        float solid=clamp(mix(even,leaf,grain),0.,1.),lot=scatter(vec3(vPic*vWide+9.7,vTurn),wide);
        if(solid<.12)discard;
        // Clear pixels are black in the pictures, so blends are divided by how much was covered.
        vec3 hue=seen.rgb/max(seen.a,.02);
        float vOpen=facing.a/max(seen.a,.02);
        diffuseColor=vec4(hue*hue*vTone*(1.+grain*.3*(lot-.5)),solid);`)
      .replace("#include <normal_fragment_begin>",`
        vec3 mine=facing.rgb/max(seen.a,.02)*2.-1.;
        // The more the leaves here face different ways, the shorter their average is. Give each its own way again.
        mine+=grain*sqrt(max(0.,1.-dot(mine,mine)))*(vec3(lot,fract(lot*57.31),fract(lot*913.7))*2.-1.);
        float tc=cos(vTurn),ts=sin(vTurn);
        vec3 normal=normalize((viewMatrix*vec4(mine.x*tc+mine.z*ts,mine.y,-mine.x*ts+mine.z*tc,0.)).xyz);
        vec3 nonPerturbedNormal=normal;`)
      .replace("#include <aomap_fragment>",CROWN)
      .replace("#include <opaque_fragment>",GLOW+"\n#include <opaque_fragment>")
  }
  m.customProgramCacheKey=()=>"distant trees"+away
  return m
}
const shades=[null,null]
/**
 * Shadows of trees too far off for the shadow map: the tree's outline as the sun sees it, laid on the ground
 * in four pieces, each from where sunlight that passes one height lands to where the next does. With a stencil buffer, ground that several trees shade is darkened once.
 */
function shadeMaterial(away){
  const old=shades[+away]
  if(old&&kept.has(old))return old
  return shades[+away]=keep(new T.ShaderMaterial({
    transparent:true,depthWrite:false,polygonOffset:true,polygonOffsetFactor:-3,polygonOffsetUnits:-3,fog:true,
    stencilWrite:true,stencilRef:1,stencilFunc:T.NotEqualStencilFunc,stencilZPass:T.ReplaceStencilOp,
    uniforms:{...T.UniformsUtils.clone(T.UniformsLib.fog),uColours:pictures.colours,uRows:pictures.rows,uSun:lighting.toward,uShadow:lighting.shadow,uLate:lighting.late,...hills,...away&&awayUniforms()},
    vertexShader:`${FACING}${HILLS}${away?AWAY:""}
      attribute vec3 slope;
      attribute vec4 laidDay,laidLate; // how far light goes from four heights, see shadows()
      uniform vec3 uSun;
      uniform float uLate;
      uniform mat4 uShadow;
      varying float vDark;
      varying vec3 vMap;
      #include <common>
      #include <fog_pars_vertex>
      #include <logdepthbuf_pars_vertex>
      void main(){
        vec3 base=(modelMatrix*vec4(place.xyz,1.)).xyz;
        float drop=0.;
        ${away?"away(base,drop);":""}
        vec3 across=normalize(vec3(uSun.z,0.,-uSun.x));
        float square=dot(slope,uSun),tall=size.y*place.w,wide=size.x*place.w;
        // How far up the trunk the light passes that this corner stands for, and where it lands.
        float piece=position.z,high=position.y,most=(wide/(tall*sqrt(1.-uSun.y*uSun.y))-1.)*.5;
        if(high<0.)high=-most;
        if(high>1.)high=1.+most;
        vec4 laid=mix(laidDay,laidLate,uLate),far=abs(laid);
        float from=piece<.5?0.:piece<1.5?far.x:piece<2.5?far.y:far.z,to=piece<.5?far.x:piece<1.5?far.y:piece<2.5?far.z:far.w;
        float drawn=piece<.5?laid.x:piece<1.5?laid.y:piece<2.5?laid.z:laid.w,goes=from+(to-from)*(high*4.-piece);
        vec3 p=vec3(0.,tall*high,0.)-uSun*tall*goes+across*(position.x*wide);
        p.y-=dot(slope,across)/slope.y*position.x*wide;
        vPic=vec2(position.x,(high-.5)*tall*sqrt(1.-uSun.y*uSun.y)/wide)+.5;
        float c=cos(who.y),z=sin(who.y);
        vPick=vec3(who.x,floor(mod(atan(uSun.x*z+uSun.z*c,uSun.x*c-uSun.z*z)/6.2831853*${AROUND.toFixed(1)}+${AROUND.toFixed(1)}+.5,${AROUND.toFixed(1)})),0.);
        vMap=(uShadow*vec4(base+p,1.)).xyz;
        // What's lost is the sun's share of the light on this slope, as it looks on the screen. The sky's stays.
        vDark=1.-pow(.078/(.078+max(0.,square)),.55);
        // Almost level sunlight shades most of the ground already, and the longest shadows are blurred away.
        vDark*=1.-smoothstep(${(FARTHEST*.6).toFixed(1)},${FARTHEST.toFixed(1)},goes);
        vDark*=smoothstep(.08,.3,uSun.y)*hillSun(base.xz)*${away?"vEdge":"(1.-smoothstep(1400.,2100.,distance(base,cameraPosition)))"};
        vec4 mvPosition=viewMatrix*vec4(base+p+slope*.05,1.);
        #ifdef USE_LOGARITHMIC_DEPTH_BUFFER
          // There the polygon offset has no effect, so it's brought a little nearer along the line of sight.
          mvPosition.xyz*=.997;
        #endif
        gl_Position=projectionMatrix*mvPosition;
        #include <logdepthbuf_vertex>
        if(drawn<=0.)gl_Position=vec4(0.,0.,2.,1.);
        vNear=vTurn=vFar=vWide=0.;vTone=vec3(0.);
        #include <fog_vertex>
      }`,
    fragmentShader:`
      uniform sampler2D uColours;uniform float uRows;
      varying vec2 vPic;varying vec3 vPick;varying float vDark;varying vec3 vMap;
      #include <fog_pars_fragment>
      #include <logdepthbuf_pars_fragment>
      ${FRAME}
      void main(){
        #include <logdepthbuf_fragment>
        float a=texture2D(uColours,pictureAt(vPick.y,1.),1.).a;
        // Where two shadows overlap only the first is drawn, so its edge is narrow: it would show as a pale line in the other.
        if(a<.42)discard;
        a=smoothstep(.3,.52,a)*vDark;
        // Near the camera the shadow map does this better.
        vec2 off=abs(vMap.xy-.5);
        if(max(off.x,off.y)<.5)discard;
        if(a<.004)discard;
        #ifdef CLEAR_AIR
          // The haze in front of a shadow is as bright as the haze in front of the tree.
          gl_FragColor=vec4(.0009,.0013,.002,a);
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        #else
          #ifdef USE_FOG
            a*=exp(-fogDensity*fogDensity*vFogDepth*vFogDepth);
          #endif
          gl_FragColor=vec4(.012,.017,.026,a);
        #endif
      }`,
  }))
}

/* ---------- Stands of trees ---------- */
/** The four pieces of a shadow: x is across it, y how far up the tree and z which piece. The ends go on past the tree. */
function pieces(){
  const xyz=[],index=[]
  for(let k=0;k<4;k++){
    for(const y of [k?k/4:-1,k<3?(k+1)/4:2])for(const x of [-.5,.5])xyz.push(x,y,k)
    index.push(4*k,4*k+1,4*k+2,4*k+2,4*k+1,4*k+3)
  }
  const g=new T.BufferGeometry().setIndex(index)
  return g.setAttribute("position",new T.Float32BufferAttribute(xyz,3))
}
/** Pictures of trees, and the shadows they lay on the ground. `place` holds x, y, z and scale; `who` the turn, tone and phase after a gap. */
function cards(trees,place,who,slope,laid,away){
  const n=trees.length,size=new Float32Array(n*4),box=new T.Box3()
  trees.forEach((t,i)=>{
    const [x,y,z,scale]=place.subarray(i*4,i*4+4)
    who[i*4]=t.index
    size.set([frame(t),t.high,t.far,0],i*4)
    box.expandByPoint(V(x-8,y,z-8)).expandByPoint(V(x+8,y+t.high*scale,z+8))
  })
  const shapes=[new T.PlaneGeometry(1,1),pieces()].map(shape=>{
    const g=new T.InstancedBufferGeometry()
    g.index=shape.index
    g.setAttribute("position",shape.attributes.position)
    g.instanceCount=n
    g.boundingSphere=box.getBoundingSphere(new T.Sphere())
    g.boundingBox=box
    return g
  })
  for(const [name,data,k] of [["place",place,4],["who",who,4],["size",size,4]]){
    const each=new T.InstancedBufferAttribute(data,k)
    for(const g of shapes)g.setAttribute(name,each)
  }
  const each=new T.InstancedInterleavedBuffer(laid,8)
  shapes[1].setAttribute("slope",new T.InstancedBufferAttribute(slope,3))
  shapes[1].setAttribute("laidDay",new T.InterleavedBufferAttribute(each,4,0))
  shapes[1].setAttribute("laidLate",new T.InterleavedBufferAttribute(each,4,4))
  const far=new T.Mesh(shapes[0],distantMaterial(away)),shade=new T.Mesh(shapes[1],shadeMaterial(away))
  shade.renderOrder=1
  far.userData.pictured=true
  far.onBeforeRender=show
  return {far,shade}
}
/** Trees on hills too far off to come near: the same trees `forest` would plant there. `kinds` names what `kind` counts. */
export function woodland({kinds,kind,which,place,who,slope,laid}){
  const all=species(),group=new T.Group()
  if(!kind.length)return group
  const {far,shade}=cards(Array.from(kind,(k,i)=>{const list=all[kinds[k]];return list[which[i]%list.length]}),place,who,slope,laid,true)
  group.add(far,shade)
  return group
}
/**
 * Plants trees at the given places: {kind, which, x, y, z, scale, turn, tone, phase, slope: [x,y,z]}. `ground`
 * gives the height of a place, or NaN while it isn't known, and says where shadows end. `resettle` on what this returns
 * asks again for the trees that weren't sure.
 * Those near the camera are the whole tree; the rest are its picture. The set near the camera is
 * chosen again as the camera moves.
 */
export function forest(parent,places,ground){
  const all=species(),n=places.length
  if(!n)return null
  const trees=places.map(p=>all[p.kind][p.which%all[p.kind].length])
  const place=new Float32Array(n*4),who=new Float32Array(n*4),slope=new Float32Array(n*3),laid=new Float32Array(n*8)
  places.forEach((p,i)=>{
    const t=trees[i]
    place.set([p.x,p.y,p.z,p.scale],i*4)
    who.set([t.index,p.turn,p.tone,p.phase],i*4)
    slope.set(p.slope??[0,1,0],i*3)
  })
  const {far,shade}=cards(trees,place,who,slope,laid,false)
  const settle=list=>list.filter(i=>{
    const p=places[i]
    let sure=true
    laid.set(shadows(p.slope??[0,1,0],[p.x,p.y,p.z],trees[i].high*p.scale,ground&&((x,z)=>{
      const h=ground(x,z)
      sure&&=Number.isFinite(h)
      return h
    })),i*8)
    return !sure
  })
  let unsure=settle(places.map((_,i)=>i))
  // The renderer updates this for each camera, before it looks at what it holds.
  const stand=new T.Object3D()
  stand.isLOD=stand.autoUpdate=true
  stand.add(far,shade)
  parent.add(stand)
  let zoomed=0,narrow=0
  const near=new Map(),seen=V(1e9),gaze=V(),here=V(),facing=V(),m=new T.Matrix4(),q=new T.Quaternion(),tint=new T.Color()
  stand.update=camera=>{
    here.setFromMatrixPosition(camera.matrixWorld).sub(V().setFromMatrixPosition(far.matrixWorld))
    camera.getWorldDirection(facing)
    const cos=Math.cos(Math.min(1.5,Math.atan(Math.tan((camera.fov??50)*Math.PI/360)*Math.hypot(1,camera.aspect??1))+.3))
    // Another lens moves the distances where a tree and its picture change places.
    if(here.distanceToSquared(seen)<9&&facing.dot(gaze)>.985&&Math.abs(lens.value/zoomed-1)<.01&&Math.abs(cos-narrow)<.01)return
    seen.copy(here)
    gaze.copy(facing)
    zoomed=lens.value
    narrow=cos
    const chosen=new Map()
    places.forEach((p,i)=>{
      const t=trees[i],dx=p.x-here.x,dy=p.y+t.high*.5*p.scale-here.y,dz=p.z-here.z,d=Math.hypot(p.x-here.x,p.y-here.y,p.z-here.z)*lens.value
      if(d>t.far+4)return
      const l=Math.hypot(dx,dy,dz)
      // Trees behind the camera still cast shadows into the picture when they're close.
      if(l>40&&dx*facing.x+dy*facing.y+dz*facing.z<l*cos)return
      // Neighbouring levels overlap a little, and trade places pixel by pixel.
      for(let level=0;level<t.ends.length;level++)if(d<t.ends[level]+4&&(!level||d>t.ends[level-1]*.9-4)){
        const key=t.index*4+level
        if(!chosen.has(key))chosen.set(key,{t,level,list:[]})
        chosen.get(key).list.push(p)
      }
    })
    for(const [key,set] of near)if(!chosen.has(key))set.forEach(o=>o.visible=false)
    for(const [key,{t,level,list}] of chosen){
      let set=near.get(key)
      if(!set||set[0].instanceMatrix.count<list.length){
        set?.forEach(o=>{o.removeFromParent();o.dispose()})
        set=t.levels[level].map((geometry,i)=>{
          const o=new T.InstancedMesh(geometry,t.materials[level][i],Math.ceil(list.length*1.5)+1)
          o.instanceColor=new T.InstancedBufferAttribute(new Float32Array(o.instanceMatrix.count*3),3)
          o.castShadow=o.receiveShadow=true
          if(i&&t.shadow){o.customDepthMaterial=t.shadow;t.shadow.map=t.maps[1]}
          o.frustumCulled=false
          o.layers.mask=far.layers.mask
          stand.add(o)
          o.updateMatrixWorld(true)
          return o
        })
        near.set(key,set)
      }
      for(const o of set){
        // The shadow map only reaches the nearest trees.
        o.castShadow=!level||lens.value>1.1
        list.forEach((p,i)=>{
          o.setMatrixAt(i,m.compose(V(p.x,p.y,p.z),q.setFromAxisAngle(UP,p.turn),V(p.scale,p.scale,p.scale)))
          o.setColorAt(i,tint.setRGB(p.tone,p.phase,0))
        })
        o.count=list.length
        o.visible=true
        o.instanceMatrix.needsUpdate=o.instanceColor.needsUpdate=true
      }
    }
  }
  const resettle=()=>{
    if(!unsure.length)return
    unsure=settle(unsure)
    shade.geometry.attributes.laidDay.data.needsUpdate=true
  }
  return {far,shade,near,resettle}
}
