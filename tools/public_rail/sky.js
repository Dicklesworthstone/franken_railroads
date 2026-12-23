// Daylight from the air itself: sunlight scattered by molecules (Rayleigh) and dust (Mie), dimmed by
// ozone, and scattered again. The sky, the sun's colour, the haze and the light in the shadows all
// come from this one calculation, so they agree. No three.js here, so tests can run it alone.
//
// Coefficients and the closed form for light scattered many times are from S. Hillaire, "A Scalable
// and Production Ready Sky and Atmosphere Rendering Technique", EGSR 2020. Metres, +Y up.
const GROUND=6360e3, TOP=6460e3
const AIR=[5.802e-6,13.558e-6,33.1e-6], OZONE=[.65e-6,1.881e-6,.085e-6]
const DUST=3.996e-6, DUST_LOST=4.44e-6, FORWARD=.8
const SOIL=[.27,.21,.13]
/** Metres from the camera up to the cirrus. */
const CIRRUS=8100
/**
 * Directions to the sun: over Tehachapi on November 10 at a quarter to two and a quarter past four by the
 * sun, 31 and 10 degrees up, and the light for a view indoors.
 */
export const SUNS={day:[-48,60,86],late:[-98,19,56],shop:[43,65,83]}

const clamp=(x,a,b)=>Math.min(b,Math.max(a,x))
/** How far a ray from radius r, at cosine m to the vertical, goes before it leaves the air or meets the ground. */
function reach(r,m){
  const b=r*m,down=b*b-(r*r-GROUND*GROUND)
  if(m<0&&down>=0)return [-b-Math.sqrt(down),true]
  return [-b+Math.sqrt(Math.max(0,b*b-(r*r-TOP*TOP))),false]
}
function thickness(h,haze,out){
  const air=Math.exp(-h/8000),dust=haze*Math.exp(-h/1200),ozone=Math.max(0,1-Math.abs(h-25000)/15000)
  for(let c=0;c<3;c++){
    out[c]=AIR[c]*air+DUST*dust
    out[c+3]=AIR[c]*air+DUST_LOST*dust+OZONE[c]*ozone
  }
  out[6]=air
  out[7]=dust
}

/**
 * The air as seen from `height` metres with the sun at `elevation` radians. `dust` is how
 * much of the light straight overhead the dust stops, as an optical depth from sea level. Returns light per steradian for sunlight of strength 1 above the air.
 */
export function air({elevation,height=900,dust=.07}){
  const haze=dust/(DUST_LOST*1200)
  // How much sunlight gets to each height, for each angle of the sun there.
  const H=28,M=64,through=new Float64Array(H*M*3),k=new Float64Array(8)
  const heightOf=i=>(i/(H-1))**2*(TOP-GROUND),slope=j=>{const x=2*j/(M-1)-1;return Math.sign(x)*x*x}
  for(let i=0;i<H;i++)for(let j=0;j<M;j++){
    const r=GROUND+heightOf(i)+1,m=slope(j),[far,hit]=reach(r,m),at=3*(i*M+j)
    if(hit)continue
    const depth=[0,0,0],N=24
    for(let n=0;n<N;n++){
      const a=(n/N)**2*far,b=((n+1)/N)**2*far,t=(a+b)/2
      thickness(Math.sqrt(r*r+t*t+2*r*m*t)-GROUND,haze,k)
      for(let c=0;c<3;c++)depth[c]+=k[c+3]*(b-a)
    }
    for(let c=0;c<3;c++)through[at+c]=Math.exp(-depth[c])
  }
  const sunlit=(h,m,c)=>{
    const u=Math.sqrt(clamp(h/(TOP-GROUND),0,1))*(H-1),v=(Math.sign(m)*Math.sqrt(Math.abs(m))+1)/2*(M-1)
    const i=Math.min(H-2,Math.floor(u)),j=Math.min(M-2,Math.floor(v)),a=u-i,b=v-j,g=(p,q)=>through[3*(p*M+q)+c]
    return (g(i,j)*(1-b)+g(i,j+1)*b)*(1-a)+(g(i+1,j)*(1-b)+g(i+1,j+1)*b)*a
  }
  /** Follows a ray and adds up what is scattered toward its start. `each` gives the light arriving at a point. */
  const march=(r,m,steps,each,loss)=>{
    const [far,hit]=reach(r,m)
    loss[0]=loss[1]=loss[2]=1
    for(let n=0;n<steps;n++){
      const a=(n/steps)**2*far,b=((n+1)/steps)**2*far,t=(a+b)/2,q=Math.sqrt(r*r+t*t+2*r*m*t)
      thickness(q-GROUND,haze,k)
      each(q,t,k,(source,c)=>{
        const lost=Math.exp(-k[c+3]*(b-a)),got=loss[c]*source*(1-lost)/k[c+3]
        return got
      })
      for(let c=0;c<3;c++)loss[c]*=Math.exp(-k[c+3]*(b-a))
    }
    return hit?far:0
  }
  // Light that has been scattered more than once arrives about evenly from everywhere.
  const A=10,B=16,again=new Float64Array(A*B*3),loss=[1,1,1]
  for(let i=0;i<A;i++)for(let j=0;j<B;j++){
    const r=GROUND+(i/(A-1))**2*60000+2,ms=slopeWide(j,B),second=[0,0,0],kept=[0,0,0],n=8
    for(let p=0;p<n;p++)for(let q=0;q<n;q++){
      const m=1-2*(p+.5)/n,az=Math.PI*(q+.5)/n,s=Math.sqrt(1-m*m)*Math.sqrt(1-ms*ms)*Math.cos(az)+m*ms
      const ground=march(r,m,8,(R,t,d,add)=>{
        const mu=clamp((r*ms+t*s)/R,-1,1)
        for(let c=0;c<3;c++){
          second[c]+=add(d[c]*sunlit(R-GROUND,mu,c)/(4*Math.PI),c)/(n*n)
          kept[c]+=add(d[c],c)/(n*n)
        }
      },loss)
      if(ground){
        const mu=clamp((r*ms+ground*s)/GROUND,-1,1)
        if(mu>0)for(let c=0;c<3;c++)second[c]+=loss[c]*SOIL[c]/Math.PI*mu*sunlit(1,mu,c)/(n*n)
      }
    }
    for(let c=0;c<3;c++)again[3*(i*B+j)+c]=second[c]/(1-kept[c])
  }
  const repeated=(h,m,c)=>{
    const u=Math.sqrt(clamp(h/60000,0,1))*(A-1),v=clamp((Math.sign(m)*Math.sqrt(Math.abs(m))+1)/2*(B-1),0,B-1.001)
    const i=Math.min(A-2,Math.floor(u)),j=Math.floor(v),a=u-i,b=v-j,g=(p,q)=>again[3*(p*B+q)+c]
    return (g(i,j)*(1-b)+g(i,j+1)*b)*(1-a)+(g(i+1,j)*(1-b)+g(i+1,j+1)*b)*a
  }
  const R0=GROUND+height,sy=Math.sin(elevation),sx=Math.cos(elevation)
  const sun=[0,1,2].map(c=>sunlit(height,sy,c)),aloft=[0,1,2].map(c=>sunlit(height+CIRRUS,sy,c))
  const sky=(x,y,z)=>{
    // x is toward the sun along the ground, y is up.
    const s=clamp(x*sx+y*sy,-1,1),out=[0,0,0]
    const rayleigh=3/(16*Math.PI)*(1+s*s)
    const g=FORWARD,mie=3/(8*Math.PI)*((1-g*g)*(1+s*s))/((2+g*g)*(1+g*g-2*g*s)**1.5)
    const ground=march(R0,y,20,(R,t,d,add)=>{
      const mu=clamp((R0*sy+t*s)/R,-1,1)
      for(let c=0;c<3;c++)
        out[c]+=add((AIR[c]*d[6]*rayleigh+DUST*d[7]*mie)*sunlit(R-GROUND,mu,c)+d[c]*repeated(R-GROUND,mu,c),c)
    },loss)
    if(ground)for(let c=0;c<3;c++)out[c]+=loss[c]*SOIL[c]/Math.PI*(sun[c]*Math.max(0,sy)+Math.PI*.5*repeated(height,sy,c))
    return out
  }
  // How much light the air straight overhead takes out: up to the cirrus, and all of it.
  const deep=AIR.map(v=>v*8000*Math.exp(-height/8000)),dim=haze*DUST_LOST*1200*Math.exp(-height/1200)
  const below=deep.map(v=>v*(1-Math.exp(-CIRRUS/8000))+dim),whole=deep.map(v=>v+dim)
  return {sun,aloft,below,whole,sky}
}
function slopeWide(j,n){const x=2*j/(n-1)-1;return clamp(Math.sign(x)*x*x,-.999,.999)}

/**
 * The sky as a picture: across is the angle round from the sun (0 to half a turn, both sides alike),
 * up is the elevation, packed close at the horizon where the sky changes fastest.
 */
export function chart(day,wide=32,high=64){
  const data=new Float32Array(wide*high*4)
  for(let j=0;j<high;j++){
    const v=2*(j+.5)/high-1,el=Math.sign(v)*v*v*Math.PI/2,y=Math.sin(el),r=Math.cos(el)
    for(let i=0;i<wide;i++){
      const a=Math.PI*i/(wide-1),c=day.sky(Math.cos(a)*r,y,Math.sin(a)*r)
      data.set([...c,1],4*(j*wide+i))
    }
  }
  return {data,wide,high}
}
/** Reads the picture back in a direction, with the sun at compass angle `toward` (atan2(z,x)). */
export function look({data,wide,high},x,y,z,toward){
  const el=Math.asin(clamp(y,-1,1)),v=(Math.sign(el)*Math.sqrt(Math.abs(el)/(Math.PI/2))+1)/2*high-.5
  let a=Math.abs(Math.atan2(z,x)-toward)%(2*Math.PI)
  if(a>Math.PI)a=2*Math.PI-a
  const u=a/Math.PI*(wide-1),i=Math.min(wide-2,Math.floor(u)),j=clamp(Math.floor(v),0,high-2),p=u-i,q=clamp(v-j,0,1)
  return [0,1,2].map(c=>{
    const g=(m,n)=>data[4*(n*wide+m)+c]
    return (g(i,j)*(1-p)+g(i+1,j)*p)*(1-q)+(g(i,j+1)*(1-p)+g(i+1,j+1)*p)*q
  })
}
