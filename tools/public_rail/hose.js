// The shape a hose or a cable settles into under its own weight, held at a fitting and either hanging free or
// joined to its mirror image. It is a rod that bends but doesn't stretch (Euler's elastica), and it can rest on
// what is below it. In metres and newtons, in the upright plane it hangs in: x away from the fitting, y up.
// This file imports nothing, so that it can be checked by itself.
export const GRAVITY=9.80665
/** Bending stiffness and weight per metre of a rubber hose, from the radii of its wall. */
export function hose(outer,inner){
  // Rubber with a braid in it: about 6 MPa and 1200 kg/m3, for want of a maker's figures.
  return {stiffness:6e6*Math.PI/4*(outer**4-inner**4),weight:1200*GRAVITY*Math.PI*(outer**2-inner**2)}
}
/** Solves the symmetric system A x = b in place, or returns null if A isn't positive definite. */
function solve(A,b){
  const n=b.length
  for(let j=0;j<n;j++){
    const row=A[j]
    for(let i=0;i<=j;i++){
      let v=row[i]
      const other=A[i]
      for(let k=0;k<i;k++)v-=row[k]*other[k]
      if(i<j)row[i]=v/other[i]
      else if(v>0)row[i]=Math.sqrt(v)
      else return null
    }
  }
  for(let i=0;i<n;i++){let v=b[i];for(let k=0;k<i;k++)v-=A[i][k]*b[k];b[i]=v/A[i][i]}
  for(let i=n-1;i>=0;i--){let v=b[i];for(let k=i+1;k<n;k++)v-=A[k][i]*b[k];b[i]=v/A[i][i]}
  return b
}
/** How far a point is outside a wall, and which way is out. The wall is solid behind (below x) and under its top. */
function clear(wall,x,y){
  let near=Infinity,qx=0,qy=0
  for(let k=1;k<wall.length;k++){
    const [a,b]=wall[k-1],[c,d]=wall[k],u=c-a,v=d-b,f=Math.max(0,Math.min(1,((x-a)*u+(y-b)*v)/(u*u+v*v))),px=a+f*u,py=b+f*v,l=Math.hypot(x-px,y-py)
    if(l<near){near=l;qx=px;qy=py}
  }
  let inside=false
  if(y<wall[0][1])for(let k=1;k<wall.length;k++){
    const [a,b]=wall[k-1],[c,d]=wall[k]
    if(y<=b&&y>=d){inside=x<a+(c-a)*(b===d?0:(b-y)/(b-d));break}
  }
  const s=inside?-1:1
  return near<1e-9?{gap:0,nx:1,ny:0}:{gap:s*near,nx:s*(x-qx)/near,ny:s*(y-qy)/near}
}
/**
 * `parts` run from the fitting: {length, weight in N/m, stiffness in N m2}. `angle` is the way the fitting points,
 * in radians above level. With a `span`, the far end is the middle of a joined pair whose fittings are that far
 * apart, so it is level and halfway across. `wall` is the outline of what it may rest on, from its top down, and
 * `radius` the hose's. `start` is the answer for a nearby case, to begin from.
 * Gives the points along it, how steep each stretch is, and how far from balance the answer is, in N m.
 */
export function hang({parts,angle,span=null,wall=null,radius=0,start=null,step=.024}){
  const ds=[],W=[],B=[]
  for(const p of parts){
    const n=Math.max(1,Math.round(p.length/step))
    for(let i=0;i<n;i++){ds.push(p.length/n);W.push(p.weight*p.length/n);B.push(p.stiffness)}
  }
  const n=ds.length,total=ds.reduce((a,b)=>a+b,0),END=1e6,TOUCH=2e5
  /** Stiffness of the joint before each stretch. The last one is to the other half. */
  const joint=Array.from({length:n+1},(_,i)=>1/((i?ds[i-1]/2/B[i-1]:0)+(i<n?ds[i]/2/B[i]:0)))
  if(span===null)joint[n]=0
  let t=start?[...start]:[],s=0
  if(!start)for(let i=0;i<n;i++){
    // Out past what is in the way, down, and level again if it is joined.
    s+=ds[i]
    const out=wall?wall[0][0]+radius:.1,fall=Math.min(1,Math.max(0,(s-out)/.12)),back=span===null?0:Math.max(0,1-(total-s)/(.45*total))
    t.push(angle*(1-fall)-1.45*fall*(1-back))
  }
  const look=t=>{
    const x=new Float64Array(n),y=new Float64Array(n),fx=new Float64Array(n),fy=new Float64Array(n),press=[]
    let a=0,b=0,energy=0
    for(let i=0;i<n;i++){
      energy+=W[i]*(b+ds[i]*Math.sin(t[i])/2)
      a+=ds[i]*Math.cos(t[i]);b+=ds[i]*Math.sin(t[i])
      x[i]=a;y[i]=b
      fy[i]+=W[i]/2+(i+1<n?W[i+1]/2:0)
      energy+=joint[i]*(t[i]-(i?t[i-1]:angle))**2/2
      // Four places on every stretch press on the wall, so that a sharp edge can't slip in between two points.
      if(wall)for(let f=.25;f<=1;f+=.25){
        const g=1-f,{gap,nx,ny}=clear(wall,g*(i?x[i-1]:0)+f*a,g*(i?y[i-1]:0)+f*b),deep=radius-gap
        if(!(deep>0))continue
        const push=TOUCH*deep
        energy+=push*deep/2
        fx[i]-=f*push*nx;fy[i]-=f*push*ny
        if(i){fx[i-1]-=g*push*nx;fy[i-1]-=g*push*ny}
        press.push([i,TOUCH,nx,ny,f])
      }
    }
    energy+=joint[n]*t[n-1]**2/2
    if(span!==null){const e=a-span/2;energy+=END*e*e/2;fx[n-1]+=END*e;press.push([n-1,END,1,0,1])}
    return {x,y,fx,fy,press,energy}
  }
  let now=look(t),damp=1e-3,off=Infinity
  for(let turn=0;turn<400;turn++){
    const g=new Float64Array(n),H=Array.from({length:n},(_,i)=>new Float64Array(i+1))
    let X=0,Y=0
    for(let i=n-1;i>=0;i--){
      X+=now.fx[i];Y+=now.fy[i]
      const c=Math.cos(t[i]),k=Math.sin(t[i])
      // Half of a stretch's own weight hangs from its near end, which `fy` gives to the stretch before.
      g[i]=ds[i]*(c*Y-k*X)+joint[i]*(t[i]-(i?t[i-1]:angle))+joint[i+1]*(t[i]-(i+1<n?t[i+1]:0))
      H[i][i]=-ds[i]*(k*Y+c*X)+joint[i]+joint[i+1]
      if(i)H[i][i-1]=-joint[i]
    }
    off=Math.max(...g.map(Math.abs))
    if(off<1e-7)break
    for(const [j,k,nx,ny,f] of now.press){
      const J=Array.from({length:j+1},(_,i)=>(i<j?1:f)*ds[i]*(ny*Math.cos(t[i])-nx*Math.sin(t[i])))
      for(let a=0;a<=j;a++)for(let b=0;b<=a;b++)H[a][b]+=k*J[a]*J[b]
    }
    let moved=false
    for(let tries=0;tries<40&&!moved;tries++){
      const A=H.map((r,i)=>{const c=Float64Array.from(r);c[i]+=damp;return c}),d=solve(A,Float64Array.from(g,v=>-v))
      if(d){
        const most=Math.max(...d.map(Math.abs)),f=Math.min(1,.5/most),next=t.map((v,i)=>v+f*d[i]),there=look(next)
        if(there.energy<=now.energy+1e-13*Math.abs(now.energy)){t=next;now=there;damp=Math.max(1e-12,damp/6);moved=true}
      }
      if(!moved)damp=Math.max(1e-9,damp*8)
    }
    if(!moved)break
  }
  return {points:[[0,0],...Array.from(now.x,(v,i)=>[v,now.y[i]])],angles:t,off,ds,tension:span===null?0:-now.fx[n-1]}
}
/** A joined pair for fittings from `least` to `most` apart, as a table of half shapes to read in between. */
export function spans(what,least,most,count=25){
  const table=[]
  let start=null
  for(let k=count-1;k>=0;k--){
    const span=least+(most-least)*k/(count-1),shape=hang({...what,span,start})
    start=shape.angles
    table[k]=shape
  }
  return {least,most,count,table}
}
/** The half shape at a `span`: its points from the fitting to the middle, into `out`. */
export function between({least,most,count,table},span,out=[]){
  const f=Math.max(0,Math.min(count-1,(span-least)/(most-least)*(count-1))),k=Math.min(count-2,Math.floor(f)),w=f-k,a=table[k].points,b=table[k+1].points
  for(let i=0;i<a.length;i++){
    const p=out[i]??=[0,0]
    p[0]=a[i][0]+(b[i][0]-a[i][0])*w
    p[1]=a[i][1]+(b[i][1]-a[i][1])*w
  }
  return out
}
