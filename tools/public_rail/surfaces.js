// BDX-0089. Resolve shared planes in each rigid opaque fabrication before
// upload. Later faces (trim, hardware) own the paint where they overlap.
// Opposing faces of adjoining solids are internal. Never weld by distance
// across different parts of the moving gear, glass, markings or light cards.
const epsilon=1e-11
const axes=[[1,2],[2,0],[0,1]]

function faces({pos,idx}){
  const planes=new Map()
  for(let i=0;i<idx.length;i+=3){
    const a=idx[i]*3,b=idx[i+1]*3,c=idx[i+2]*3
    const x=pos[b]-pos[a],y=pos[b+1]-pos[a+1],z=pos[b+2]-pos[a+2]
    const u=pos[c]-pos[a],v=pos[c+1]-pos[a+1],w=pos[c+2]-pos[a+2]
    const n=[y*w-z*v,z*u-x*w,x*v-y*u]
    const scale=Math.max(Math.abs(n[0]),Math.abs(n[1]),Math.abs(n[2]))
    if(scale<epsilon)continue
    const k=n.findIndex(t=>Math.abs(t)===scale)
    const [r,s]=axes[k],p=n[r]/n[k],q=n[s]/n[k],d=pos[a+k]+p*pos[a+r]+q*pos[a+s]
    // Dominant-axis projection, same key under a winding reversal.
    const key=k+"/"+Math.round(p*1e7)+"/"+Math.round(q*1e7)+"/"+Math.round(d*1e7)
    const group=planes.get(key)
    if(group)group.push(i)
    else planes.set(key,[i])
  }
  return planes
}

const side=(a,b,c)=>(b.x-a.x)*(c.y-a.y)-(b.y-a.y)*(c.x-a.x)
function area(poly){
  let total=0
  for(let i=2;i<poly.length;i++)total+=side(poly[0],poly[i-1],poly[i])
  return Math.abs(total)*.5
}

// Intersect a convex piece with each edge in turn. Outside fragments
// are disjoint and convex, so no triangulation across holes is needed.
function cut(piece,mask){
  let inside=piece
  const outside=[]
  for(let i=0;i<3;i++){
    const a=mask.tri[i],b=mask.tri[(i+1)%3],keep=[],drop=[]
    let prev=inside.at(-1),d0=side(a,b,prev)*mask.sign
    for(const point of inside){
      const d1=side(a,b,point)*mask.sign
      if(d0*d1<0){
        const t=d0/(d0-d1)
        const cross={x:prev.x+(point.x-prev.x)*t,y:prev.y+(point.y-prev.y)*t}
        keep.push(cross)
        drop.push(cross)
      }
      if(d1>=0)keep.push(point)
      if(d1<=0)drop.push(point)
      prev=point
      d0=d1
    }
    if(area(keep)<=epsilon)return null
    if(area(drop)>epsilon)outside.push(drop)
    inside=keep
  }
  return outside
}

function vertex(v,f,p){
  if(p.id!==undefined)return p.id
  const [a,b,c]=f.tri
  const u=side(b,c,p)/f.cross,w=side(c,a,p)/f.cross
  p.id=v.pos.length/3
  for(const [values,stride] of [[v.pos,3],[v.norm,3],[v.rgb,3],[v.uv,2]]){
    for(let i=0;i<stride;i++){
      const sample=t=>values[t.id*stride+i]
      values.push(u*sample(a)+w*sample(b)+(1-u-w)*sample(c))
    }
  }
  return p.id
}

function resolve(v){
  const {pos,idx}=v,changed=new Map()
  let overlaps=0,interfaces=0
  for(const [key,group] of faces(v)){
    if(group.length===1)continue
    const [x,y]=axes[Number(key[0])]
    const patches=group.map(i=>{
      const tri=idx.slice(i,i+3).map(id=>({id,x:pos[3*id+x],y:pos[3*id+y]}))
      const [a,b,c]=tri,cross=side(a,b,c)
      return {i,tri,cross,sign:Math.sign(cross),lo:Math.min(a.x,b.x,c.x),hi:Math.max(a.x,b.x,c.x),
        bottom:Math.min(a.y,b.y,c.y),top:Math.max(a.y,b.y,c.y)}
    }).sort((a,b)=>a.lo-b.lo)
    function trim(f,g){
      const pieces=f.left??[f.tri],out=[]
      let hit=false
      for(const p of pieces){
        const rest=cut(p,g)
        if(rest){hit=true;out.push(...rest)}
        else out.push(p)
      }
      if(hit)f.left=out
      return hit
    }
    for(let i=0;i<patches.length;i++){
      const a=patches[i]
      for(let j=i+1;j<patches.length;j++){
        const b=patches[j]
        if(b.lo>=a.hi)break
        if(b.bottom>=a.top||a.bottom>=b.top)continue
        if(a.sign!==b.sign){
          const first=trim(a,b)
          if(trim(b,a)||first)interfaces++
        }else if(a.i<b.i?trim(a,b):trim(b,a))overlaps++
      }
      if(!a.left)continue
      const result=[]
      for(const poly of a.left){
        for(let j=2;j<poly.length;j++){
          if(Math.abs(side(poly[0],poly[j-1],poly[j]))<=epsilon)continue
          for(const point of [poly[0],poly[j-1],poly[j]])result.push(vertex(v,a,point))
        }
      }
      changed.set(a.i,result)
    }
  }
  if(changed.size){
    const out=[]
    for(let i=0;i<idx.length;i+=3){
      if(changed.has(i))out.push(...changed.get(i))
      else out.push(idx[i],idx[i+1],idx[i+2])
    }
    v.idx=out
  }
  return {overlaps,interfaces}
}

module.exports={resolve}
