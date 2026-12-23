// Cast steel. A pattern maker's shapes run into one another through fillets, and their sides lean so that the
// pattern can be drawn from the sand. So a casting here is a distance field: for any point, how far outside the
// metal it is (negative inside). Fields are joined and cut with a fillet of a given radius, then meshed once.
// Metres. No DOM, so workers and plain scripts can use it.

const {abs,hypot,max,min,sqrt}=Math

/* ---------- Joining ---------- */
/** Two bodies run together with a fillet of about radius `r` where they meet. */
export const join=(r,...fields)=>p=>{
  let d=fields[0](p)
  for(let i=1;i<fields.length;i++){
    const e=fields[i](p),h=max(r-abs(d-e),0)/r
    d=min(d,e)-h*h*r*.25
  }
  return d
}
/** What is left of a body when others are cut from it, the new edges broken to about radius `r`. */
export const cut=(r,body,...tools)=>p=>{
  let d=body(p)
  for(const t of tools){
    const e=-t(p),h=max(r-abs(d-e),0)/r
    d=max(d,e)+h*h*r*.25
  }
  return d
}
/** The part two bodies share. */
export const both=(r,a,b)=>cut(r,a,p=>-b(p))
/** The same body on the other side of the plane where coordinate `k` is zero, as well as on this one. */
export const twin=(k,field)=>p=>{const q=[...p];q[k]=abs(q[k]);return field(q)}

/* ---------- Bodies ---------- */
/**
 * Distance to a closed outline [[u, v], …] in its plane, negative inside. Tiles of the plane remember which
 * edges can be nearest, so a long outline costs little more than a short one.
 */
export function plane(points,tile=.03){
  const n=points.length,edges=points.map(([x,y],i)=>{const [u,v]=points[(i+1)%n],l=hypot(u-x,v-y)||1e-9;return {x,y,dx:u-x,dy:v-y,l2:l*l,nx:(v-y)/l,ny:-(u-x)/l}})
  let area=0
  for(const e of edges)area+=e.x*(e.y+e.dy)-e.y*(e.x+e.dx)
  if(area<0)for(const e of edges){e.nx*=-1;e.ny*=-1}
  const away=(e,x,y)=>{const t=max(0,min(1,((x-e.x)*e.dx+(y-e.y)*e.dy)/e.l2));return hypot(x-e.x-t*e.dx,y-e.y-t*e.dy)}
  const tiles=new Map()
  const nearby=(i,j)=>{
    const key=i*65536+j
    let list=tiles.get(key)
    if(!list){
      const x=(i+.5)*tile,y=(j+.5)*tile,all=edges.map(e=>away(e,x,y)),reach=min(...all)+tile*1.42
      tiles.set(key,list=edges.map((_,k)=>k).filter(k=>all[k]<=reach))
    }
    return list
  }
  return (x,y)=>{
    let best=1e9,side=0
    for(const k of nearby(Math.floor(x/tile),Math.floor(y/tile))){
      const e=edges[k],raw=((x-e.x)*e.dx+(y-e.y)*e.dy)/e.l2,t=max(0,min(1,raw)),u=x-e.x-t*e.dx,v=y-e.y-t*e.dy,d=u*u+v*v
      if(d>best-1e-14&&d>best*(1-1e-9))continue
      // Nearest at a corner, which side it is on depends on both edges that meet there.
      const next=raw>=1?edges[(k+1)%n]:raw<=0?edges[(k+n-1)%n]:e
      best=d
      side=u*(e.nx+next.nx)+v*(e.ny+next.ny)
    }
    return sqrt(best)*(side<0?-1:1)
  }
}
/**
 * An outline seen along axis `k`, between `low` and `high` on it. Its sides lean in by `draft` for each metre away
 * from the parting plane at `part`, and its edges are rounded to `r`.
 */
export function pressed(points,{k=1,low,high,r=.006,draft=.04,part=(low+high)/2}){
  const flat=typeof points==="function"?points:plane(points),a=k===0?1:0,c=k===2?1:2,mid=(low+high)/2,half=(high-low)/2
  return p=>{
    const v=abs(p[k]-mid)-half+r
    // Well above or below, how far is enough to know: no fillet reaches that far.
    if(v>.06)return v-r
    const u=flat(p[a],p[c])+draft*abs(p[k]-part)+r
    return hypot(max(u,0),max(v,0))+min(max(u,v),0)-r
  }
}
/** A box with its corners rounded to `r`: its middle and its half sizes. */
export const block=([x,y,z],[a,b,c],r=.006)=>p=>{
  const u=abs(p[0]-x)-a+r,v=abs(p[1]-y)-b+r,w=abs(p[2]-z)-c+r
  return hypot(max(u,0),max(v,0),max(w,0))+min(max(u,v,w),0)-r
}
/** A round boss or bore along axis `k` through `at`, reaching from `low` to `high`. */
export const drum=(at,radius,{k=1,low,high,r=.003,draft=0})=>{
  const a=k===0?1:0,c=k===2?1:2,mid=(low+high)/2,half=(high-low)/2
  return p=>{
    const u=hypot(p[a]-at[a],p[c]-at[c])-radius+draft*abs(p[k]-mid)+r,v=abs(p[k]-mid)-half+r
    return hypot(max(u,0),max(v,0))+min(max(u,v),0)-r
  }
}
/** A round bar from `a` to `b`, tapering from radius `r` to `s`. */
export const bar=(a,b,r,s=r)=>{
  const d=[b[0]-a[0],b[1]-a[1],b[2]-a[2]],l=d[0]*d[0]+d[1]*d[1]+d[2]*d[2]
  return p=>{
    const x=p[0]-a[0],y=p[1]-a[1],z=p[2]-a[2],t=max(0,min(1,(x*d[0]+y*d[1]+z*d[2])/l))
    return hypot(x-t*d[0],y-t*d[1],z-t*d[2])-r-(s-r)*t
  }
}
/** Everything on the inner side of a plane, given by its outward normal and a point on it. */
export const behind=(n,at)=>{const l=hypot(...n),m=n.map(v=>v/l),o=m[0]*at[0]+m[1]*at[1]+m[2]*at[2];return p=>m[0]*p[0]+m[1]*p[1]+m[2]*p[2]-o}

/* ---------- Meshing ---------- */
/**
 * Turns a field into a surface: one corner in each cell the skin passes through (Gibson's surface nets, 1998),
 * then moved onto the skin itself. Normals come from the field, so fillets shade smoothly at any `cell` size.
 * `box` is [[x, y, z], [x, y, z]], which has to hold the whole body. `reach` is by how much joins may understate distance.
 */
export function skin(field,box,cell,reach=.012){
  const n=box[0].map((v,k)=>Math.ceil((box[1][k]-v)/cell)+3),o=box[0].map(v=>v-cell),[nx,ny]=n,B=4
  const value=new Float32Array(nx*ny*n[2]).fill(1),id=(i,j,k)=>i+nx*(j+ny*k),p=[0,0,0],blocks=[]
  const at=(i,j,k)=>{p[0]=o[0]+i*cell;p[1]=o[1]+j*cell;p[2]=o[2]+k*cell;return p}
  const known=new Uint8Array(value.length)
  // Blocks the skin can't reach are skipped: most of the space is far inside or outside.
  for(let k=0;k<n[2]-1;k+=B)for(let j=0;j<ny-1;j+=B)for(let i=0;i<nx-1;i+=B){
    if(abs(field(at(i+B/2,j+B/2,k+B/2)))>cell*B*.87+reach)continue
    blocks.push([i,j,k])
    for(let c=k;c<=min(k+B,n[2]-1);c++)for(let b=j;b<=min(j+B,ny-1);b++)for(let a=i;a<=min(i+B,nx-1);a++){
      const q=id(a,b,c)
      if(!known[q]){known[q]=1;value[q]=field(at(a,b,c))}
    }
  }
  const pos=[],norm=[],idx=[],corner=new Map(),e=cell*.12
  const slope=(x,y,z)=>{
    // Four samples at the corners of a tetrahedron give the gradient.
    const a=field([x+e,y-e,z-e]),b=field([x-e,y-e,z+e]),c=field([x-e,y+e,z-e]),d=field([x+e,y+e,z+e])
    return [(a-b-c+d)/(4*e),(-a-b+c+d)/(4*e),(-a+b-c+d)/(4*e),(a+b+c+d)/4]
  }
  const each=visit=>{for(const [i,j,k] of blocks)for(let c=k;c<min(k+B,n[2]-1);c++)for(let b=j;b<min(j+B,ny-1);b++)for(let a=i;a<min(i+B,nx-1);a++)visit(a,b,c)}
  each((a,b,c)=>{
    let x=0,y=0,z=0,count=0
    for(let q=0;q<8;q++)for(let w=1;w<8;w<<=1){
      if(q&w)continue
      const r=q|w,u=value[id(a+(q&1),b+(q>>1&1),c+(q>>2))],v=value[id(a+(r&1),b+(r>>1&1),c+(r>>2))]
      if(u<0===v<0)continue
      const t=u/(u-v)
      x+=(q&1)+(w===1?t:0);y+=(q>>1&1)+(w===2?t:0);z+=(q>>2)+(w===4?t:0)
      count++
    }
    if(!count)return
    x=o[0]+(a+x/count)*cell;y=o[1]+(b+y/count)*cell;z=o[2]+(c+z/count)*cell
    // One step along the slope the cell's own corners give, then one along the field's.
    const w=q=>value[id(a+(q&1),b+(q>>1&1),c+(q>>2))]
    const move=(g,d)=>{const s=max(-cell*.6,min(cell*.6,d))/max(.2,g[0]*g[0]+g[1]*g[1]+g[2]*g[2]);x-=g[0]*s;y-=g[1]*s;z-=g[2]*s}
    move([[1,3,5,7],[2,3,6,7],[4,5,6,7]].map((far,k)=>far.reduce((s,q)=>s+w(q)-w(q-(1<<k)),0)/(4*cell)),field([x,y,z]))
    const g=slope(x,y,z)
    move(g,g[3])
    const l=hypot(g[0],g[1],g[2])||1
    corner.set(id(a,b,c),pos.length/3)
    pos.push(x,y,z);norm.push(g[0]/l,g[1]/l,g[2]/l)
  })
  // Every grid edge the skin crosses gets a face between the four cells round it.
  const step=[1,nx,nx*ny]
  each((a,b,c)=>{
    const here=[a,b,c],q=id(a,b,c),inside=value[q]<0
    for(let k=0;k<3;k++){
      const u=(k+1)%3,v=(k+2)%3
      if(!here[u]||!here[v]||inside===value[q+step[k]]<0)continue
      const f=[q-step[u]-step[v],q-step[v],q,q-step[u]].map(m=>corner.get(m))
      if(f.some(m=>m===undefined))continue
      if(!inside)f.reverse()
      // Split along the shorter way across, which follows creases better.
      const far=(i,j)=>hypot(pos[3*i]-pos[3*j],pos[3*i+1]-pos[3*j+1],pos[3*i+2]-pos[3*j+2])
      if(far(f[0],f[2])<=far(f[1],f[3]))idx.push(f[0],f[1],f[2],f[0],f[2],f[3])
      else idx.push(f[1],f[2],f[3],f[1],f[3],f[0])
    }
  })
  return {pos,norm,idx}
}

/* ---------- Thinning ---------- */
/**
 * Leaves out corners a surface can do without: flat and straight stretches need few, fillets many. A corner moves
 * onto a neighbour when that keeps the skin within `error` metres (Garland and Heckbert's quadrics, 1997) and its
 * normal and shade close to what they were. `made` is {pos, norm, rgb, idx}; the corners left are its own.
 */
export function thin(made,error=.0004,rounds=14){
  const {pos,norm,rgb}=made,n=pos.length/3,q=new Float64Array(n*10),mass=new Float64Array(n),e2=error*error
  let idx=Int32Array.from(made.idx)
  const facing=(a,b,c)=>{
    const ux=pos[3*b]-pos[3*a],uy=pos[3*b+1]-pos[3*a+1],uz=pos[3*b+2]-pos[3*a+2],vx=pos[3*c]-pos[3*a],vy=pos[3*c+1]-pos[3*a+1],vz=pos[3*c+2]-pos[3*a+2]
    return [uy*vz-uz*vy,uz*vx-ux*vz,ux*vy-uy*vx]
  }
  for(let f=0;f<idx.length;f+=3){
    const [x,y,z]=facing(idx[f],idx[f+1],idx[f+2]),l=hypot(x,y,z)
    if(l<1e-14)continue
    const a=x/l,b=y/l,c=z/l,i=3*idx[f],d=-(a*pos[i]+b*pos[i+1]+c*pos[i+2]),m=[a*a,a*b,a*c,a*d,b*b,b*c,b*d,c*c,c*d,d*d]
    for(let k=0;k<3;k++){const v=idx[f+k];mass[v]+=l;for(let j=0;j<10;j++)q[10*v+j]+=m[j]*l}
  }
  const cost=(u,v)=>{
    const x=pos[3*v],y=pos[3*v+1],z=pos[3*v+2],o=10*u
    let d=(q[o]*x*x+2*q[o+1]*x*y+2*q[o+2]*x*z+2*q[o+3]*x+q[o+4]*y*y+2*q[o+5]*y*z+2*q[o+6]*y+q[o+7]*z*z+2*q[o+8]*z+q[o+9])/(mass[u]||1)
    let turn=0,shade=0,sum=1e-6
    for(let k=0;k<3;k++){turn+=(norm[3*u+k]-norm[3*v+k])**2;shade+=(rgb[3*u+k]-rgb[3*v+k])**2;sum+=rgb[3*u+k]+rgb[3*v+k]}
    return abs(d)+e2*(turn/.09+shade/(sum*sum)/.0012)
  }
  const start=new Int32Array(n+1),best=new Int32Array(n),price=new Float64Array(n),still=new Uint8Array(n),mark=new Int32Array(n)
  let stamp=0
  for(let round=0;round<rounds;round++){
    start.fill(0)
    for(const v of idx)start[v+1]++
    for(let v=0;v<n;v++)start[v+1]+=start[v]
    const fill=start.slice(),faces=new Int32Array(idx.length)
    for(let i=0;i<idx.length;i++)faces[fill[idx[i]]++]=i-i%3
    const order=[]
    for(let u=0;u<n;u++){
      price[u]=e2
      best[u]=-1
      for(let k=start[u];k<start[u+1];k++)for(let j=0;j<3;j++){
        const v=idx[faces[k]+j]
        if(v===u)continue
        const c=cost(u,v)
        if(c<price[u]){price[u]=c;best[u]=v}
      }
      if(best[u]>=0)order.push(u)
    }
    order.sort((a,b)=>price[a]-price[b])
    still.fill(0)
    let gone=0
    for(const u of order){
      const v=best[u]
      if(still[u]||still[v])continue
      // The two may share only the pair of corners beside their edge, or the skin would pinch.
      stamp++
      for(let k=start[v];k<start[v+1];k++)for(let j=0;j<3;j++)mark[idx[faces[k]+j]]=stamp
      const shared=new Set()
      let fine=true
      for(let k=start[u];k<start[u+1]&&fine;k++){
        const f=faces[k],t=[idx[f],idx[f+1],idx[f+2]]
        for(const w of t){if(w!==u&&w!==v&&mark[w]===stamp)shared.add(w);if(w!==u&&still[w]===2)fine=false}
        if(t.includes(v))continue
        const old=facing(...t),now=facing(...t.map(w=>w===u?v:w)),l=hypot(...old),m=hypot(...now)
        const nv=(now[0]*norm[3*v]+now[1]*norm[3*v+1]+now[2]*norm[3*v+2])
        if(m<1e-12||old[0]*now[0]+old[1]*now[1]+old[2]*now[2]<.6*l*m||nv<.3*m)fine=false
      }
      if(!fine||shared.size!==2)continue
      for(let k=start[u];k<start[u+1];k++)for(let j=0;j<3;j++){
        const i=faces[k]+j
        still[idx[i]]=max(still[idx[i]],1)
        if(idx[i]===u)idx[i]=v
      }
      still[u]=still[v]=2
      for(let j=0;j<10;j++)q[10*v+j]+=q[10*u+j]
      mass[v]+=mass[u]
      gone++
    }
    idx=idx.filter((_,i)=>{const f=i-i%3;return idx[f]!==idx[f+1]&&idx[f+1]!==idx[f+2]&&idx[f+2]!==idx[f]})
    if(gone<n*.004)break
  }
  const place=new Int32Array(n).fill(-1),out={pos:[],norm:[],rgb:[],idx:[]}
  for(const v of idx){
    if(place[v]<0){
      place[v]=out.pos.length/3
      for(const key of ["pos","norm","rgb"])out[key].push(made[key][3*v],made[key][3*v+1],made[key][3*v+2])
    }
    out.idx.push(place[v])
  }
  return out
}

/* ---------- Sawing ---------- */
/**
 * Saws a closed surface off flat where coordinate `k` is `at`, and keeps the side that `way` (1 or -1) points away
 * from. Gives back the surface and the outlines of the cut, each a ring of points on the plane.
 */
export function sawn(made,k,at,way){
  const {pos,norm,rgb}=made,out={pos:[],norm:[],rgb:[],idx:[]},kept=new Map(),split=new Map(),next=new Map()
  const past=v=>way*(pos[3*v+k]-at)
  const keep=v=>{
    if(!kept.has(v)){kept.set(v,out.pos.length/3);for(const key of ["pos","norm","rgb"])out[key].push(made[key][3*v],made[key][3*v+1],made[key][3*v+2])}
    return kept.get(v)
  }
  const cross=(u,v)=>{
    const key=u<v?u+"_"+v:v+"_"+u
    if(!split.has(key)){
      const t=past(u)/(past(u)-past(v)),mix=(a,j)=>a[3*u+j]*(1-t)+a[3*v+j]*t
      split.set(key,out.pos.length/3)
      out.pos.push(...[0,1,2].map(j=>j===k?at:mix(pos,j)));out.norm.push(...[0,1,2].map(j=>mix(norm,j)));out.rgb.push(...[0,1,2].map(j=>mix(rgb,j)))
    }
    return split.get(key)
  }
  for(let f=0;f<made.idx.length;f+=3){
    const t=[0,1,2].map(j=>made.idx[f+j]),ring=[]
    let from,to
    t.forEach((u,j)=>{
      const v=t[(j+1)%3],a=past(u)<=0,b=past(v)<=0
      if(a)ring.push(keep(u))
      if(a===b)return
      const c=cross(u,v)
      ring.push(c)
      if(a)from=c;else to=c
    })
    for(let j=2;j<ring.length;j++)out.idx.push(ring[0],ring[j-1],ring[j])
    if(from!==undefined&&from!==to)next.set(from,to)
  }
  const rings=[]
  while(next.size){
    const ring=[]
    let v=next.keys().next().value
    while(next.has(v)){ring.push(out.pos.slice(3*v,3*v+3));const w=next.get(v);next.delete(v);v=w}
    if(ring.length>2)rings.push(ring)
  }
  return {made:out,rings}
}
