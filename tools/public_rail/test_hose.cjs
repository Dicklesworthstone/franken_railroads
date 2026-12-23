// Checks the hanging hose against shapes that are known.   node test_hose.cjs
const assert=require("node:assert/strict")
const path=require("node:path")
const {pathToFileURL}=require("node:url")
async function main(){
  const {hang,hose,spans,between}=await import(pathToFileURL(path.join(__dirname,"hose.js")))
  // With next to no stiffness it's a chain, whose sag follows from its length: a catenary.
  const length=1,span=1.4,limp={parts:[{length,weight:10,stiffness:1e-5}],angle:-.9,span,step:.01}
  let a=.1
  for(let i=0;i<200;i++){const f=a*Math.sinh(span/2/a)-length,g=Math.sinh(span/2/a)-span/2/a*Math.cosh(span/2/a);a-=f/g}
  const sag=a*(Math.cosh(span/2/a)-1),chain=hang(limp),low=-chain.points.at(-1)[1]
  assert(chain.off<1e-6,"the chain hasn't settled: "+chain.off)
  assert(Math.abs(low-sag)<.004*sag,`a chain sags ${low}, and the catenary ${sag}`)
  assert(Math.abs(chain.tension-10*a)<.01*10*a,`a chain pulls ${chain.tension} N at the bottom, and the catenary ${10*a}`)
  // A short stiff bar held at one end droops as a cantilever: w l^4 / 8 EI, and a weight on its tip P l^3 / 3 EI.
  const bar=hang({parts:[{length:.4,weight:2,stiffness:50}],angle:0,step:.004}),droop=2*.4**4/8/50
  assert(Math.abs(-bar.points.at(-1)[1]-droop)<.003*droop,`a bar droops ${-bar.points.at(-1)[1]}, and theory says ${droop}`)
  const tip=hang({parts:[{length:.4,weight:0,stiffness:50},{length:.0004,weight:5/.0004,stiffness:50}],angle:0,step:.004}),bend=5*.4**3/3/50
  assert(Math.abs(-tip.points.at(-1)[1]-bend)<.01*bend,`a weighted bar droops ${-tip.points.at(-1)[1]}, and theory says ${bend}`)
  // Weightless and turned back level, a clamped half is Euler's elastica. Its two quarters mirror each other.
  const loop=hang({parts:[{length:1,weight:0,stiffness:1}],angle:0,span:1.6,step:.01,start:Array.from({length:100},(_,i)=>-.6*Math.sin(i/99*Math.PI))})
  for(let i=0;i<50;i++)assert(Math.abs(loop.angles[i]-loop.angles[99-i])<1e-4,"the elastica isn't even")
  assert(Math.abs(loop.points.at(-1)[0]-.8)<1e-4)
  // Laid over an edge, it touches and never enters.
  const wall=[[-1,-.06],[.3,-.06],[.3,-1]],what={parts:[{length:.8,...hose(.0222,.0143)}],angle:0,wall,radius:.0222},over=hang(what)
  let touching=0
  const fine=over.points.slice(1).flatMap((p,i)=>[0,.25,.5,.75].map(f=>over.points[i].map((v,k)=>v+f*(p[k]-v))))
  for(const [x,y] of fine){
    const gap=y>-.06?Math.hypot(Math.max(0,x-.3),y+.06):x-.3
    assert(gap>.0222-2e-4,`the hose is ${gap} from the edge at ${x}, ${y}`)
    if(gap<.0223)touching++
  }
  assert(touching>0,"the hose doesn't reach the edge")
  // A table read in between agrees with solving there.
  const pair={parts:[{length:.7,...hose(.0222,.0143)},{length:.1,weight:90,stiffness:500}],angle:-.3},table=spans(pair,.7,1.3)
  let worst=0
  for(const s of [.713,.9375,1.1125,1.29]){
    const direct=hang({...pair,span:s}).points,read=between(table,s)
    direct.forEach((p,i)=>worst=Math.max(worst,Math.hypot(p[0]-read[i][0],p[1]-read[i][1])))
  }
  assert(worst<.001,"the table is off by "+worst)
  assert(table.table.every(t=>t.off<1e-5),"a shape in the table hasn't settled")
  console.log(`hose: catenary sag ${low.toFixed(4)} of ${sag.toFixed(4)} m, cantilever, elastica, ${touching} points on an edge, table within ${(worst*1000).toFixed(2)} mm`)
}
main().catch(e=>{console.error(e);process.exit(1)})
