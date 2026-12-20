// BDX-0086. node test_motion.cjs [--archive] [--extremes] [--browser]
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {plan}=require("./motion.js")
const {orient,evaluate}=require("./pass_run.js")
const dir=process.env.FRR_TWIN
const defaults={engines:2,cars:18,load:.8,mph:18,rolling:.002,efficiency:.33}
const close=(x,y,error=1e-7)=>assert.ok(Math.abs(x-y)<=error,x+" vs "+y)

function motion(){
  const base={start:10,end:410,brakeLimit:50000,loads:[[10,0]],at:()=>({mass:100000})}
  const engine={kw:1000,continuous_kn:50,lhv_btu_per_gal:128488,usable_gal:4800}
  const p={...defaults,mph:10/.44704,engines:1}
  // a = 0.5 m/s². Accelerate for 20 s, hold for 20 s, brake for 20 s.
  const flat=plan(base,engine,p)
  close(flat.total.seconds,60)
  close(flat.total.traction_kWh,5000000/3600000)
  close(flat.total.brake_kWh,flat.total.traction_kWh)
  close(flat.total.traction_diesel_US_gal,5000000/(p.efficiency*128488*1055.05585262))
  assert.equal(flat.total.total_diesel_US_gal,null)
  for(const [t,s,v] of [[0,10,0],[10,35,5],[20,110,10],[40,310,10],[50,385,5],[60,410,0]]){
    const sample=flat.advance(10,t)
    close(sample.station,s)
    close(sample.current.speed,v)
    close(flat.at(s).clock,t)
  }
  const limited=plan(base,{...engine,kw:200},p)
  assert.ok(limited.total.seconds>60)
  audit(limited,100000)
  for(const [load,reason] of [[60000,"traction"],[-60000,"braking"]]){
    const bad=plan({...base,loads:[[10,load]]},engine,p)
    assert.equal(bad.failure.limit,reason)
    for(const value of [bad.total,bad.trace,bad.at(10).gph,bad.at(10).speed])assert.equal(value,null)
    assert.throws(()=>bad.advance(10,20),/Unavailable/)
  }
  assert.throws(()=>flat.at(9),/Outside/)
  assert.throws(()=>flat.advance(10,-1),/Invalid/)
  assert.throws(()=>plan(base,{...engine,kw:0},p),/limits/)
  console.log("motion: analytic flat run, speed, power, brake, launch, invalid and refusal cases")
  stops(base,engine,p)
}

function stops(base,engine,p){
  const stop={station_m:210,dwell_s:120}
  const run=plan(base,engine,p,stop)
  close(run.total.moving_s,80)
  close(run.total.seconds,200)
  const arrival=run.at(stop.station_m)
  close(arrival.clock,40)
  for(const elapsed of [0,1,98,119]){
    const x=run.advance(10,arrival.clock+elapsed)
    assert.equal(x.station,210)
    close(x.current.dwell,120-elapsed)
    for(const key of ["speed","accel","kw","demand"])assert.equal(x.current[key],0)
    close(x.gallons,run.total.traction_diesel_US_gal/2)
    assert.equal(run.advance(210,elapsed).gallons,null)
  }
  close(run.advance(210,130).station,235)
  close(run.advance(235,999).elapsed,30)
  const end=run.advance(10,999)
  assert.ok(end.complete)
  close(end.gallons,run.total.traction_diesel_US_gal)
  close(end.brake_kWh,run.total.brake_kWh)
  close(plan(base,engine,p,{...stop,dwell_s:0}).total.seconds,80)
  for(const patch of [{station_m:10},{station_m:410},{dwell_s:-1},{dwell_s:NaN}]){
    assert.throws(()=>plan(base,engine,p,{...stop,...patch}),/Invalid stop/)
  }
  console.log("stops: zero speed, dwell once, no work at rest, seek, complete and restart")
}

// Reconstruct work and timing solely from public trace columns and mass.
function audit(run,mass){
  const {limits:l,total,trace:{rows}}=run
  let seconds=0,traction=0,braking=0,stops=0
  assert.equal(rows[0][2],0)
  assert.equal(rows.at(-1)[2],0)
  for(let i=1;i<rows.length;i++){
    const [s,t,u,d,f,r]=rows[i-1],[end,arrival,v]=rows[i]
    const dx=end-s
    assert.ok(dx>0&&dx<=20+1e-9)
    assert.ok(u>=0&&u<=l.speed_cap_mps+1e-10)
    assert.ok(f>=-l.assumed_brake_N&&f<=l.traction_N)
    assert.ok(f*Math.max(u,v)<=l.power_W+1e-6)
    close((f-r)*dx,mass*(v*v-u*u)/2,1e-5)
    if(d){
      assert.equal(s,run.stop.station_m)
      assert.equal(u,0)
      stops++
    }
    const duration=2*dx/(u+v)+d
    close(arrival-t,duration)
    seconds+=duration
    if(f>0)traction+=dx*f
    else braking-=dx*f
  }
  assert.equal(stops,run.stop?.dwell_s?1:0)
  close(total.seconds,seconds)
  close(total.traction_kWh,traction/3600000)
  close(total.brake_kWh,braking/3600000)
}

// Independent of all grade events and integration steps. Each vehicle's
// weight acts through its own midpoint's changes of height and plan distance.
function balance(source,reverse){
  const points=reverse?[...source.path].reverse():source.path
  let s=0,x=0
  const path=points.map((p,i)=>{
    if(i){
      const q=points[i-1],dx=Math.hypot(p[1]-q[1],p[2]-q[2])
      s+=Math.hypot(dx,p[3]-q[3])
      x+=dx
    }
    return [s,x,p[3]]
  })
  function point(target){
    const i=path.findIndex(row=>row[0]>=target)
    const [a,x,h]=path[i-1],[b,y,k]=path[i]
    return [x+(y-x)*(target-a)/(b-a),h+(k-h)*(target-a)/(b-a)]
  }
  return (engine,model,p)=>{
    const {light_lb,limit_lb}=model.dimensions
    const train=Array.from({length:p.engines},()=>[engine.pulling_m,engine.nominal_lb])
    for(let i=0;i<p.cars;i++)train.push([model.size.length,light_lb+p.load*limit_lb])
    const start=train.reduce((a,b)=>a+b[0],0)
    let offset=0,energy=0,mass=0
    for(const [length,lb] of train){
      const [x,h]=point(start-offset-length/2),[y,k]=point(s-offset-length/2)
      energy+=lb*.45359237*9.80665*(k-h+p.rolling*(y-x))
      offset+=length
      mass+=lb*.45359237
    }
    return {mass,net:energy/3600000}
  }
}

function archive(){
  const html=fs.readFileSync(join(dir,"index.html"),"utf8")
  const data=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
  const {engine,models}=data("payload"),{route:source}=data("relief")
  assert.equal(new Set(models.map(m=>m.id)).size,64)
  let feasible=0,refused=0
  for(const reverse of [false,true]){
    const route=orient(source,reverse),independent=balance(source,reverse)
    const stop={station_m:route.cross[1],dwell_s:120}
    for(const model of models){
      const base=evaluate(route,engine,model,defaults)
      const {mass,net}=independent(engine,model,defaults)
      const trips=[null,stop].map(call=>plan(base,engine,defaults,call))
      for(const trip of trips){
        if(trip.failure){refused++;assert.equal(trip.total,null);continue}
        feasible++
        audit(trip,mass)
        close(trip.total.traction_kWh-trip.total.brake_kWh,net,1e-6)
        close(trip.advance(trip.start,1e6).gallons,trip.total.traction_diesel_US_gal)
      }
      if(model.id==="28600-gallon-crude-oil-tank-car"){
        const fast={...defaults,mph:45}
        const steady=evaluate(route,engine,model,fast)
        assert.equal(steady.failure.limit,"traction")
        const direct=plan(steady,engine,fast)
        const moving=plan(steady,engine,fast,stop)
        for(const run of [direct,moving]){
          audit(run,mass)
          close(run.total.traction_kWh-run.total.brake_kWh,net,1e-6)
        }
        assert.ok(trips[1].total.seconds>trips[0].total.seconds+120)
        console.log({reverse,through:trips[0].total,stop:trips[1].total,
          at45mph:{through:direct.total,stop:moving.total}})
      }
    }
  }
  console.log("balance: 64 models × 2 directions × 2 itineraries",{feasible,refused})
  assert.deepEqual({feasible,refused},{feasible:256,refused:0})
  if(process.argv.includes("--extremes"))extremes(engine,models,source)
}

function extremes(engine,models,source){
  // All 64 car types in both directions. Independently vary speed and
  // traction capacity, including a heavy consist that cannot stop in time.
  for(const [mph,engines,cars,load,rolling,expected] of [
    [2,1,1,0,.001,128],[60,6,1,0,.01,128],[60,6,60,1,.01,128],[60,1,60,1,.001,0]
  ]){
    const p={...defaults,mph,engines,cars,load,rolling}
    let valid=0,withheld=0,checks=0
    for(const reverse of [false,true]){
      const route=orient(source,reverse)
      for(const car of models){
        const base=evaluate(route,engine,car,p)
        const run=plan(base,engine,p,{station_m:route.cross[1],dwell_s:120})
        if(run.failure){
          assert.equal(run.failure.limit,"braking")
          assert.equal(run.total,null)
          assert.equal(run.trace,null)
          withheld++
          continue
        }
        valid++
        for(let j=1;j<=40;j++){
          const s=run.start+(run.end-run.start)*j/41
          const a=run.at(s),z=run.advance(run.start,a.clock)
          close(z.station,s,1e-6)
          close(z.current.speed,a.speed,1e-6)
          checks++
        }
      }
    }
    console.log("extremes: time and position agree",{mph,engines,cars,load,rolling,valid,withheld,checks})
    assert.deepEqual([valid,withheld,checks],[expected,128-expected,expected*40])
  }
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1440,height:960},offline:true})
    page.setDefaultTimeout(45000)
    const errors=[]
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.stack)})
    page.on("console",m=>{if(m.type()==="error")errors.push(m.text())})
    page.on("request",r=>{if(!/^(file|blob):/.test(r.url()))errors.push(r.url())})
    const loc=id=>page.locator("#"+id)
    const click=async id=>{await loc(id).click();assert.deepEqual(errors,[])}
    const text=id=>loc(id).textContent()
    const station=async()=>Number(await loc("station").inputValue())
    const report=()=>loc("savePass").evaluate(async a=>{
      if(!a.href.startsWith("blob:"))throw Error("Missing download")
      return (await fetch(a.href)).json()
    })
    async function snapshot(name){
      if(process.env.FRR_SHOTS){
        const shot=await page.screenshot()
        fs.writeFileSync(join(process.env.FRR_SHOTS,name+".png"),shot,{flag:"wx"})
      }
    }
    const url=pathToFileURL(join(dir,"index.html")).href
    await page.goto(url+(process.env.FRR_LINKED?"#motion":""))
    assert.equal(await loc("map").isVisible(),!!process.env.FRR_LINKED)
    assert.equal(await loc("mode").inputValue(),"call")
    assert.equal(await loc("close").getAttribute("aria-pressed"),"true")
    const original=await report()
    assert.equal(original.schema,"frr.mojave-motion/v1")
    assert.equal(original.constant_speed_failure.limit,"traction")
    assert.deepEqual(original.whole_train_run,original.comparison.stopping)
    assert.ok(original.comparison.extra_seconds>120)
    close(original.comparison.extra_traction_US_gal,original.whole_train_run.traction_diesel_US_gal-
      original.comparison.through.traction_diesel_US_gal)
    audit({total:original.whole_train_run,limits:original.limits,trace:original.trace,
      stop:original.comparison.stop},original.mass_kg)
    const stop=original.comparison.stop.station_m
    assert.ok(await station()<stop)
    await snapshot("approach")
    await click("approach")
    await page.waitForFunction(()=>document.getElementById("effort").textContent.includes("Braking"))
    await page.waitForFunction(()=>document.getElementById("effort").textContent.includes("Stopped"))
    await click("drive")
    assert.equal(await text("play"),"Resume")
    assert.equal(await text("velocity"),"0 mph")
    close(await station(),stop)
    assert.match(await text("numbers"),/Rolling force0 kNAssumed static hold/)
    const hold=await text("effort")
    await page.waitForTimeout(200)
    assert.equal(await text("effort"),hold)
    await click("raw")
    assert.equal(await text("effort"),hold)
    await click("raw")
    await page.evaluate(()=>window.scrollTo(0,0))
    await snapshot("dwell")
    await click("drive")
    await page.waitForFunction(s=>document.getElementById("station").valueAsNumber>s+1,stop)
    await click("drive")
    assert.ok(await station()>stop)
    assert.notEqual(await text("velocity"),"0 mph")
    await loc("dwell").selectOption("30")
    const shorter=await report()
    close(shorter.whole_train_run.seconds,original.whole_train_run.seconds-90)
    close(shorter.whole_train_run.traction_kWh,original.whole_train_run.traction_kWh)
    await loc("mode").selectOption("through")
    const through=await report()
    assert.deepEqual(through.whole_train_run,original.comparison.through)
    await click("upper")
    assert.notEqual(await text("velocity"),"0 mph")
    await click("reverse")
    const west=await report()
    assert.equal(west.reverse,true)
    assert.equal(west.arc_order[0].from,322751)
    close(west.comparison.stop.station_m+stop,west.whole_train_run.end_m)
    assert.ok(west.whole_train_run.seconds<through.whole_train_run.seconds)
    await loc("mode").selectOption("call")
    await click("upper")
    assert.equal(await text("velocity"),"0 mph")
    assert.match(await text("effort"),/30 s left/)
    await loc("speedChart").click({position:{x:120,y:30}})
    const width=await loc("speedChart").evaluate(el=>el.getBoundingClientRect().width)
    close(await station(),120*west.whole_train_run.end_m/width,west.whole_train_run.end_m/width)
    await loc("station").fill(String(west.whole_train_run.end_m-4))
    await click("drive")
    await page.waitForFunction(()=>document.getElementById("drive").textContent==="Run again")
    close(await station(),west.whole_train_run.end_m)
    assert.equal(await text("velocity"),"0 mph")
    await click("drive")
    await page.waitForFunction(s=>{
      const head=document.getElementById("station").valueAsNumber
      return head>s+1&&head<s+100
    },west.train_m)
    await click("drive")
    assert.ok(await station()>=west.train_m)
    await loc("engines").fill("1")
    await loc("cars").fill("60")
    const failed=await report()
    assert.ok(failed.first_failure)
    assert.equal(failed.trace,null)
    assert.equal(failed.whole_train_run,null)
    assert.equal(failed.comparison.extra_seconds,null)
    assert.ok(await loc("play").isDisabled())
    for(const id of ["motionReadout","speedPanel","drive"])assert.ok(await loc(id).isHidden())
    await loc("cars").fill("18")
    await loc("engines").fill("2")
    await loc("mode").selectOption("steady")
    assert.equal((await report()).schema,"frr.mojave-experiment/v1")
    assert.ok(await loc("play").isDisabled())
    await loc("mode").selectOption("through")
    assert.ok(await loc("play").isEnabled())
    await click("loop")
    for(const id of ["motionReadout","itinerary","drive","speedPanel"])assert.ok(await loc(id).isHidden())
    await click("pass")
    await loc("mph").fill("18")
    await click("close")
    await page.evaluate(()=>window.scrollTo(0,0))
    for(const width of [1440,768,375]){
      await page.setViewportSize({width,height:812})
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width)
      if(width===375)await snapshot("mobile")
    }
    assert.deepEqual(errors,[])
    console.log("browser: stopped, paused, resumed, reversed, changed dwell, traced, restarted, overloaded and switched modes offline at three widths")
  }finally{await b.close()}
}

motion()
if(process.argv.includes("--archive")||process.argv.includes("--extremes"))archive()
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
