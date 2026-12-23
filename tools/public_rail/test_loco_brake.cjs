// Checks that the locomotive's brake linkage works as a machine.   node test_loco_brake.cjs
const assert=require("node:assert/strict")
const path=require("node:path")
const {pathToFileURL}=require("node:url")
async function main(){
  const {linkage,leverage,CLEAR,HEAD,HIGH}=await import(pathToFileURL(path.join(__dirname,"loco_brake.js")))
  const r=1.0922/2,between=4.0132/2,far=(a,b)=>Math.hypot(a[0]-b[0],a[1]-b[1])
  for(const apart of [null,between]){
    const home=linkage(r,{near:0,middle:0,between:apart})
    assert(Math.abs(home.travel)<1e-9,"pressed home, the rod still has "+home.travel+" m to go")
    // The shoe's head is where the shoe is drawn, on the tread.
    assert(Math.abs(Math.hypot(home.pin[0],home.pin[1]-r)-r-HEAD.out)<1e-9)
    // Pushing the rod out has to bring every shoe towards its wheel, all the way from worn out to pressed home.
    let last=Infinity
    for(let gap=.04;gap>=0;gap-=.002){
      const at=linkage(r,{near:gap,middle:gap,between:apart})
      assert(at.travel<last,`with ${gap} m left, the rod has ${at.travel} m to go, up from ${last}`)
      last=at.travel
      // Steel doesn't stretch: the levers, the strut and the hanger keep their lengths.
      for(const [name,a,b,c,d] of [["upper arm",at.top,at.pin,home.top,home.pin],["lower arm",at.pin,at.foot,home.pin,home.foot],["lever",at.top,at.foot,home.top,home.foot],
        ["hanger",at.hanger,at.pin,home.hanger,home.pin],["strut",at.strut.from,at.strut.to,home.strut.from,home.strut.to],
        ...(apart===null?[]:[["middle lever",at.second.top,at.second.foot,home.second.top,home.second.foot],["middle arm",at.second.pin,at.second.foot,home.second.pin,home.second.foot]])])
        assert(Math.abs(far(a,b)-far(c,d))<1e-9,`the ${name} went from ${far(c,d)} to ${far(a,b)} m`)
      if(apart!==null)assert.deepEqual(at.second.top,home.second.top)
      // The shoe closes along the track, not up or down the tread.
      assert(Math.abs(at.pin[1]-home.pin[1])<.25*gap+1e-9,`the shoe moves ${at.pin[1]-home.pin[1]} m along the tread`)
    }
  }
  // Statics by another road: moments about the pin that holds the shoe, and about the middle lever's top.
  const one=linkage(r,{near:0}),two=linkage(r,{near:0,middle:0,between}),arm=l=>(l.top[1]-l.pin[1])/(l.pin[1]-l.foot[1])
  const [single]=leverage(r),[near,middle]=leverage(r,between),flat=1+arm(two)
  assert(Math.abs(near-flat)<.002*flat,`the lever multiplies by ${near}, and its arms say ${flat}`)
  const second=arm(two)*(two.second.top[1]-two.second.foot[1])/(two.second.top[1]-two.second.pin[1])
  assert(Math.abs(middle-second)<.002*second,`the middle shoe gets ${middle}, and its arms say ${second}`)
  // Three wheels, one push.
  for(const [name,push] of [["far end",single],["middle",middle]])assert(Math.abs(push/near-1)<.03,`the ${name} shoe gets ${push}, against ${near}`)
  assert(one.strut.to[1]>.25&&one.top[1]===HIGH)
  const free=linkage(r),both=linkage(r,{between})
  console.log(`locomotive brake: rods travel ${(free.travel*1000).toFixed(1)} and ${(both.travel*1000).toFixed(1)} mm to close ${CLEAR*1000} mm, and each newton presses the shoes with ${[near,middle,single].map(v=>v.toFixed(3)).join(", ")}`)
}
main().catch(e=>{console.error(e);process.exit(1)})
