// A square metre of crushed stone, for the ballast and for loads of rock. It has no drawing in it, so a worker
// can do the sums. The stones are AREMA's No. 3 and 4A gradings, 25 to 60 mm.
export function dice(seed){
  let a=seed>>>0
  return ()=>{
    a=(a+0x6d2b79f5)>>>0
    let t=Math.imul(a^(a>>>15),1|a)
    t=(t+Math.imul(t^(t>>>7),61|t))^t
    return ((t^(t>>>14))>>>0)/4294967296
  }
}
/** How far the stones' tops stand above the level that half of the pile is below, in metres. */
export const RISE=.056
/** The flat faces of one crushed stone about a unit across its middle, as [x, y, z, distance], lying on its flat. */
export function broken(r){
  const long=1+.42*r(),wide=.78+.22*r(),high=.56+.24*r(),turn=r()*6.283,c=Math.cos(turn),s=Math.sin(turn),count=10+Math.floor(r()*4)
  return Array.from({length:count},(_,i)=>{
    const up=1-2*(i+.5)/count,a=i*2.39996+r()*1.2,flat=Math.sqrt(1-up*up)
    // Squeezing the stone tips its faces the other way.
    const x=(flat*Math.cos(a)+(r()-.5)*.5)/long,y=(flat*Math.sin(a)+(r()-.5)*.5)/wide,z=(up+(r()-.5)*.5)/high,size=Math.hypot(x,y,z)
    return [(x*c-y*s)/size,(x*s+y*c)/size,z/size,(.8+.2*r())/size]
  })
}
/**
 * A square metre of ballast seen from above. Every stone is dropped where the pile is lowest and settles
 * among the stones already there. Gives each point's height in metres, its slope, and which stone it is.
 */
function pile(n,seed=2024,stones=1750){
  const r=dice(seed),height=new Float32Array(n*n),nx=new Float32Array(n*n),ny=new Float32Array(n*n),tone=new Float32Array(n*n).fill(.3)
  const ax=new Float64Array(16),ay=new Float64Array(16),top=new Float64Array(16),px=new Float64Array(16),py=new Float64Array(16)
  for(let k=0;k<stones;k++){
    const size=.0155+.0165*r()**1.6,shade=r(),faces=broken(r)
    let cx=0,cy=0,low=Infinity,count=0
    for(let t=0;t<7;t++){
      const x=Math.floor(r()*n),y=Math.floor(r()*n),h=height[y*n+x]
      if(h<low){cx=x;cy=y;low=h}
    }
    // Only the faces that look up can be seen. Each is a plane over the picture.
    for(const [x,y,z,d] of faces)if(z>-.02){
      const up=Math.max(z,.03)
      ax[count]=-x/up/n;ay[count]=-y/up/n;top[count]=d*size/up;px[count]=x;py[count++]=y
    }
    const reach=Math.ceil(size*1.35*n),step=Math.max(2,reach>>3)
    let under=0,spots=0
    for(let j=-reach;j<=reach;j+=step)for(let i=-reach;i<=reach;i+=step)if(i*i+j*j<reach*reach*.5){
      under+=height[((cy+j+n)%n)*n+(cx+i+n)%n];spots++
    }
    const rest=under/spots+size*.12
    for(let j=-reach;j<=reach;j++){
      const row=((cy+j+n)%n)*n
      for(let i=-reach;i<=reach;i++){
        let z=1,face=0
        for(let f=0;f<count;f++){const h=top[f]+ax[f]*i+ay[f]*j;if(h<z){z=h;face=f}}
        const p=row+(cx+i+n)%n
        // Its lower half is among its neighbours.
        if(z<-size*.3||rest+z<=height[p])continue
        height[p]=rest+z;nx[p]=px[face];ny[p]=py[face];tone[p]=shade
      }
    }
  }
  return {n,height,nx,ny,tone}
}
/** Blurs a repeating square by a box `r` either side, both ways. */
function blurred(a,n,r){
  let from=a
  for(const [step,line] of [[1,n],[n,1]]){
    const to=new Float32Array(n*n)
    for(let l=0;l<n;l++){
      let sum=0
      for(let i=-r;i<=r;i++)sum+=from[l*line+((i+n)%n)*step]
      for(let i=0;i<n;i++){
        to[l*line+i*step]=sum/(2*r+1)
        sum+=from[l*line+((i+r+1)%n)*step]-from[l*line+((i-r+n)%n)*step]
      }
    }
    from=to
  }
  return from
}
/** Two pictures of the pile, `n` points to a side: colour with height, and slope with openness and which stone. */
export function pictures(n){
  const {height,nx,ny,tone}=pile(n),order=Float32Array.from(height).sort(),low=order[Math.floor(n*n*.5)]-RISE*.55
  const near=blurred(height,n,Math.round(n*.009)),wide=blurred(height,n,Math.round(n*.03))
  const look=new Uint8Array(n*n*4),shape=new Uint8Array(n*n*4),r=dice(5),byte=v=>Math.max(0,Math.min(255,Math.round(v*255)))
  const linear=v=>byte(v<=.0031308?v*12.92:1.055*v**(1/2.4)-.055)
  for(let p=0;p<n*n;p++){
    const t=tone[p],speck=1+(r()-.5)*.36+(r()<.06?.35:0)
    // Grey granite, some of it pinker, some nearly black.
    const v=(t<.1?.1:.17+.15*((t*7.13)%1))*speck,warm=(t*13.7)%1
    look.set([linear(v*(1+.1*warm)),linear(v),linear(v*(1-.1*warm)),byte((height[p]-low)/RISE)],p*4)
    const open=Math.max(.12,Math.min(1,1-Math.max(0,near[p]-height[p])*62-Math.max(0,wide[p]-height[p])*26))
    shape.set([byte(nx[p]*.5+.5),byte(ny[p]*.5+.5),byte(open),byte(t)],p*4)
  }
  return {n,look,shape}
}
