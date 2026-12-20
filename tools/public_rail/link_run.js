// BDX-0084. Single NARN feature, hypothetical constant grade, no guessed joins.
const {work,traverse}=require("./traction.js")
const rad=Math.PI/180
const e2=0.00669438002290

function project(row) {
  const [id,,net,,,miles,a,b,parts,source]=row
  if(![id,a,b].every(Number.isSafeInteger)||typeof net!=="string"||!net||
      !Number.isFinite(miles)||miles<0||!(/^[0-9a-f]{64}$/).test(source)) throw Error("Incomplete link")
  if(net==="F") throw Error("Marine connection")
  if(parts?.length!==1||!Array.isArray(parts[0])||parts[0].length<2) throw Error("Need one path")
  const path=[]
  let x=0,z=0,s=0,prev
  for(const p of parts[0]){
    if(!Array.isArray(p)||!Number.isFinite(p[0])||!Number.isFinite(p[1])||
        Math.abs(p[1])>85||Math.abs(p[0])>180) throw Error("Invalid plan position")
    // Integrate GRS80 local north/east increments at segment mid-latitude.
    // Coarse ground (p[2]) deliberately does not enter position or distance.
    if(prev){
      const lat=(prev[1]+p[1])*.5*rad
      const d=1-e2*Math.sin(lat)**2
      const dx=(p[0]-prev[0])*rad*6378137*Math.cos(lat)/Math.sqrt(d)
      const dz=(prev[1]-p[1])*rad*6378137*(1-e2)/d**1.5
      const length=Math.hypot(dx,dz)
      if(length===0) continue
      if(length>100000) throw Error("Discontinuous path")
      s+=length
      x+=dx
      z+=dz
    }
    prev=p
    path.push([s,x,z])
  }
  if(!s) throw Error("Zero length")
  return {id,net,miles,a,b,source,path,length:s}
}

// Grade is specified in source order. Reversal keeps the physical slope fixed.
function profile(link,reverse,grade){
  if(!Number.isFinite(grade)||Math.abs(grade)>.04) throw RangeError("Invalid assumed slope")
  const {a,b,length}=link
  const path=link.path.map(([s,x,z])=>[reverse?length-s:s,x,z,s*grade])
  if(reverse) path.reverse()
  return {path,grade:reverse?-grade:grade,from:reverse?b:a,to:reverse?a:b}
}

function experiment(link,reverse,engine,model,settings){
  const route=profile(link,reverse,settings.grade)
  const p={...settings,grade:route.grade}
  const k=work(engine,model,p)
  const start=k.length/Math.hypot(1,p.grade)
  const fits=start<link.length
  // Whole consist must be on the supplied geometry throughout the run.
  const total=fits&&k.feasible?traverse(p,k,start,link.length,Number.MAX_VALUE):null
  return {route,p,k,start,fits,total}
}

module.exports={project,profile,experiment}
