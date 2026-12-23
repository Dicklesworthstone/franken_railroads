// The ground as the railroad's builders left it: a level formation under the ballast, ditches and sloping
// sides where it was cut into the hill, banks where it was built up, and tunnels with their portals.
// Metres, east +X, up +Y, south +Z; heights in a section are from the top of the rail.
//
// The land comes from the survey, so an earthwork only shows where the rails leave it. Cut slopes are one to
// one and banks one and a half to one, which are ordinary slopes for weathered granite and for fill. The bore
// is as wide and high as AREMA's for a single track, as a post at cs.trains.com/trn/f/111/t/3919.aspx quotes
// it: 9 ft to each side, 23 ft high, a 12 ft radius on top. The portals are plain concrete headwalls of the
// usual kind, not drawings of the ones that stand there.
/** How far below the rail the formation is, and how far out it stays level. */
export const DEEP=.81,LEVEL=4.4
/** A ditch, only in cuts: it falls to its floor, and past the floor the side of the cut rises. */
export const DITCH=[5.2,5.8,.45]
/** No side of a cut or bank is followed farther out than this. */
export const REACH=36
/** The bore: half its width, the height of its crown and the radius of its arch. */
export const BORE={half:2.743,crown:7.01,radius:3.658}
export const WALL={half:5.2,top:8.4,fall:.7,thick:.7}
/** The longest a wing gets. Where the hill falls away beside a portal, fill spills round the end of it from there. */
const WING=13
/** How far into the hill the ground behind a portal is made up. */
export const BACK=34

/** The highest a cut leaves the ground, and the lowest a bank does, `d` metres from the middle. */
const cut=d=>-DEEP-DITCH[2]*Math.min(1,Math.max(0,(d-LEVEL)/(DITCH[0]-LEVEL)))+Math.max(0,d-DITCH[1])
const bank=d=>-DEEP-Math.max(0,d-LEVEL)/1.5

export class Earthworks{
  /**
   * `path` holds [station, east, south, height] rows, `tunnels` {number, from, to} in stations, and `natural`
   * gives the surveyed height of a place, or NaN where there's no survey.
   */
  constructor(path,tunnels,natural){
    this.natural=natural
    this.tunnels=tunnels
    this.open=new Map()
    this.bored=new Map()
    const pose=s=>{
      let a=0,b=path.length-1
      while(b-a>1){const m=a+b>>1;path[m][0]<=s?a=m:b=m}
      const t=(s-path[a][0])/(path[b][0]-path[a][0])
      return path[a].map((v,i)=>v+(path[b][i]-v)*t)
    }
    const put=(cells,reach,one)=>{
      const [x,z,,u,w]=one
      for(let i=Math.floor((Math.min(x,u)-reach)/50);i<=(Math.max(x,u)+reach)/50;i++)
        for(let j=Math.floor((Math.min(z,w)-reach)/50);j<=(Math.max(z,w)+reach)/50;j++){
          const key=i+","+j
          if(!cells.has(key))cells.set(key,[])
          cells.get(key).push(one)
        }
    }
    const ends=new Set(tunnels.flatMap(t=>[t.from,t.to]))
    const rows=[...path,...[...ends].map(pose)].sort((a,b)=>a[0]-b[0])
    for(let k=1;k<rows.length;k++){
      const [[s,x,z,h],[t,u,w,y]]=[rows[k-1],rows[k]]
      if(t-s<1e-6)continue
      const under=tunnels.some(q=>s>=q.from-1e-6&&t<=q.to+1e-6)
      // `true` for an end that a portal closes.
      put(under?this.bored:this.open,under?10:REACH,[x,z,h,u,w,y,ends.has(s),ends.has(t),s])
    }
    /** Each end of each tunnel, with the way into the hill. */
    this.portals=tunnels.flatMap(({number,from,to})=>[[from,1],[to,-1]].map(([s,way])=>{
      const [,x,z,y]=pose(s),[,u,w]=pose(s+2*way),l=Math.hypot(u-x,w-z)
      return {number,s,way,x,y,z,dx:(u-x)/l,dz:(w-z)/l,wings:{}}
    }))
    this.mouths=new Set()
    for(const {x,z} of this.portals)for(let i=Math.floor((x-60)/50);i<=(x+60)/50;i++)for(let j=Math.floor((z-60)/50);j<=(z+60)/50;j++)this.mouths.add(i+","+j)
  }
  /**
   * The open track by a place: how far off it is, the height of its rail and its station, for each time the
   * line comes by. Track whose nearest point is a portal isn't beside the place but in front of it, give or
   * take what a curve turns the portal.
   */
  beside(x,z){
    const near=but=>{
      let found=null
      for(const [a,b,h,c,e,y,first,last,s] of this.open.get(Math.floor(x/50)+","+Math.floor(z/50))??[]){
        if(Math.abs(s-but)<200)continue
        const u=c-a,v=e-b,t=((x-a)*u+(z-b)*v)/(u*u+v*v),f=Math.max(0,Math.min(1,t)),off=Math.hypot(x-a-f*u,z-b-f*v)
        if(off<=REACH&&!(found&&found.off<=off))found={off,rail:h+(y-h)*f,s,past:(first&&t<0||last&&t>1)&&Math.abs(t-f)*Math.hypot(u,v)>.3+.06*off}
      }
      return found
    }
    const one=near(-Infinity),two=one&&near(one.s)
    return [one,two].filter(v=>v&&!v.past)
  }
  /** What ground of height `n` becomes beside open track, other than the track through a portal at station `but`. */
  graded(x,z,n=this.natural(x,z),but=-Infinity){
    let low=-Infinity,high=Infinity
    for(const {off,rail,s} of this.beside(x,z)){
      if(Math.abs(s-but)<200)continue
      low=Math.max(low,rail+bank(off))
      high=Math.min(high,rail+cut(off))
    }
    return Math.min(Math.max(n,low),high)
  }
  /** Where a place is, seen from a portal: metres into the hill, and metres to the side. */
  static within(p,x,z){
    return [(x-p.x)*p.dx+(z-p.z)*p.dz,(z-p.z)*p.dx-(x-p.x)*p.dz]
  }
  static from(p,into,side){
    return [p.x+into*p.dx-side*p.dz,p.z+into*p.dz+side*p.dx]
  }
  /** The top of a portal's headwall and wings. */
  static wall(p,side){
    return p.y+WALL.top-WALL.fall*Math.max(0,Math.abs(side)-WALL.half)
  }
  /** How far to one side a portal's wing goes: to where the top of the wall comes down to the ground, unless fill meets it. */
  wing(p,way){
    if(p.wings[way])return p.wings[way]
    let end=WALL.half,known=true
    for(;end<WING;end+=.25){
      const y=this.front(p,way*end)
      if(Number.isNaN(y))known=false
      if(Earthworks.wall(p,way*end)<=y+.1)break
    }
    const wing={end,spills:end>=WING}
    // It may be asked for before the survey has come.
    if(known)p.wings[way]=wing
    return wing
  }
  /** The ground in front of a portal's wall, before any fill spills round it. */
  front(p,side){
    return this.graded(...Earthworks.from(p,-.02,side))
  }
  /** The hill behind a portal, made up to the top of the wall and rising from there no steeper than one to one. */
  behind(p,into,side,n){
    const wall=Earthworks.wall(p,side)-.3,lip=Math.max(wall,this.front(p,side))
    return Math.min(Math.max(n,wall-.6*Math.max(0,into-10)),lip+into)
  }
  /** The height of the ground anywhere. */
  shape(x,z){
    const n=this.natural(x,z),cell=Math.floor(x/50)+","+Math.floor(z/50)
    if(!this.open.has(cell)&&!this.mouths.has(cell))return n
    for(const p of this.portals){
      if(Math.abs(p.x-x)>60||Math.abs(p.z-z)>60)continue
      const [into,side]=Earthworks.within(p,x,z)
      if(Math.abs(into)>=BACK||Math.abs(side)>=REACH+4)continue
      if(into>=0)return this.graded(x,z,this.behind(p,into,side,n),p.s)
      const way=side<0?-1:1,{end,spills}=this.wing(p,way),out=Math.max(Math.abs(side),end)
      if(spills)return Math.max(this.graded(x,z,n),Earthworks.wall(p,out)-.3-Math.hypot(into,out-Math.abs(side))/1.5)
    }
    return this.graded(x,z,n)
  }
  /** Whether a place is so near open track that only the earthworks are drawn there, and no coarser ground. */
  covers(x,z){
    return (this.open.get(Math.floor(x/50)+","+Math.floor(z/50))??[]).some(([a,b,,c,e])=>{
      const u=c-a,v=e-b,f=Math.max(0,Math.min(1,((x-a)*u+(z-b)*v)/(u*u+v*v)))
      return Math.hypot(x-a-f*u,z-b-f*v)<19
    })
  }
  /** The height of the rail in a tunnel within `best` metres to the side of a place, or null. */
  under(x,z,best){
    let rail=null
    for(const [a,b,h,c,e,y] of this.bored.get(Math.floor(x/50)+","+Math.floor(z/50))??[]){
      const u=c-a,v=e-b,f=Math.max(0,Math.min(1,((x-a)*u+(z-b)*v)/(u*u+v*v))),d=Math.hypot(x-a-f*u,z-b-f*v)
      if(d<best){best=d;rail=h+(y-h)*f}
    }
    return rail
  }
}
