// BDX-0085. node test_mojave.cjs [--archive] [--browser]
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {orient,evaluate}=require("./pass_run.js")
const close=(a,b,eps=1e-7)=>assert.ok(Math.abs(a-b)<eps,a+" vs "+b)

function dynamics(){
  const engine={nominal_lb:20000,pulling_m:20,kw:1000,continuous_kn:100,brake_kn:100,lhv_btu_per_gal:128488}
  const car={size:{length:10},dimensions:{light_lb:10000,limit_lb:10000,gross_lb:20000}}
  const p={engines:1,cars:1,load:0,mph:20,rolling:.002,efficiency:.3}
  const knots=[[0,0],[100,2],[200,0]]
  const source={knots,grade_limit:.024,path:knots.map(([s,h])=>[s,s,0,h,h]),
    cross:[50,150],arcs:[{source_nodes:[1,2],id:10,reverse:false,end_m:200}]}
  const route=orient(source,false)
  const run=evaluate(route,engine,car,p)
  const pitch=Math.hypot(100,2)
  const normal=10000*.45359237*9.80665*Math.cos(Math.atan(.02))
  // Engine midpoint goes over the crest at pitch+10. The lighter car is
  // still ascending until pitch+25. The nose alone would be wrong twice.
  close(run.at(pitch+5).demand,normal*.066)
  close(run.at(pitch+15).demand,-normal*.014)
  close(run.at(pitch+26).demand,-normal*.054)
  const positive=normal*.066*(pitch+10-30)
  const negative=normal*(.014*15+.054*(pitch-25))
  close(run.total.traction_kWh*3600000,positive)
  close(run.total.brake_kWh*3600000,negative)
  close(run.total.traction_diesel_US_gal,positive/(.3*128488*1055.05585262))
  assert.equal(run.total.total_diesel_US_gal,null)
  const all=run.advance(30,1e6)
  close(all.elapsed,(2*pitch-30)/(20*.44704))
  close(all.gallons,run.total.traction_diesel_US_gal)
  assert.equal(all.station,run.end)
  assert.equal(run.advance(pitch+30,1e5).gallons,null)
  assert.equal(run.at(pitch+30).gph,null)
  const back=orient(source,true)
  assert.deepEqual(back.arcs[0].from,2)
  close(back.path[0][1],200)
  close(back.cross[0]+route.cross[0],run.end)
  close(evaluate(back,engine,car,p).total.brake_kWh,run.total.brake_kWh)
  console.log("dynamics: finite consist over a crest, independent work integral, elapsed time, reverse and downhill fuel")
  assert.throws(()=>run.at(29.99),/whole-train/)
  assert.throws(()=>run.advance(run.end+1,1),/whole-train/)
  assert.throws(()=>evaluate(route,engine,car,{...p,cars:20}),/fit/)
  assert.throws(()=>orient({...source,grade_limit:.01},false),/alignment/)
  for(const [change,limit] of [[{kw:1},"traction"],[{brake_kn:.01},"braking"]]){
    const bad=evaluate(route,{...engine,...change},car,p)
    assert.equal(bad.failure.limit,limit)
    assert.equal(bad.total,null)
    assert.throws(()=>bad.advance(30,1),/Unavailable/)
  }
  console.log("limits: partial train, endpoint, slope, traction and braking refusals")
}

const dir=process.env.FRR_TWIN
// Independent integral. The change in each vehicle's potential energy plus
// rolling work over its own horizontal travel must equal net wheel work.
// Reconstruct distance from the exported 3D polyline, without grade events.
function balance(source,reverse){
  const points=reverse?[...source.path].reverse():source.path
  let rail=0,ground=0
  const path=points.map((p,i)=>{
    if(i){
      const q=points[i-1]
      const dx=Math.hypot(p[1]-q[1],p[2]-q[2])
      ground+=dx
      rail+=Math.hypot(dx,p[3]-q[3])
    }
    return [rail,ground,p[3]]
  })
  function location(s){
    const i=path.findIndex(p=>p[0]>=s)
    const [a,x,y]=path[i-1], [b,u,v]=path[i]
    return [x+(u-x)*(s-a)/(b-a),y+(v-y)*(s-a)/(b-a)]
  }
  return (engine,model,p,run)=>{
    const cars=Array.from({length:p.engines},()=>[engine.pulling_m,engine.nominal_lb])
    const {light_lb,limit_lb}=model.dimensions
    for(let i=0;i<p.cars;i++)cars.push([model.size.length,light_lb+p.load*limit_lb])
    const start=cars.reduce((m,row)=>m+row[0],0)
    let offset=0,work=0
    for(const [length,lb] of cars){
      const [x,y]=location(start-offset-length/2)
      const [u,v]=location(rail-offset-length/2)
      work+=lb*.45359237*9.80665*((v-y)+p.rolling*(u-x))
      offset+=length
    }
    close(run.total.traction_kWh-run.total.brake_kWh,work/3600000,1e-6)
    close(run.total.seconds,(rail-start)/(.44704*p.mph),1e-6)
  }
}

function archive(){
  const page=fs.readFileSync(join(dir,"index.html"),"utf8")
  const {engine,models}=JSON.parse(page.split('id="payload">')[1].split("</script>")[0])
  const {route:source}=JSON.parse(page.split('id="relief">')[1].split("</script>")[0])
  const p={engines:2,cars:18,load:.8,mph:18,rolling:.002,efficiency:.33}
  let feasible=0,refused=0
  for(const reverse of [false,true]){
    const route=orient(source,reverse)
    const verify=balance(source,reverse)
    assert.equal(route.arcs.length,44)
    assert.equal(route.arcs[0].from,reverse?322751:319653)
    for(let i=1;i<route.arcs.length;i++){
      assert.equal(route.arcs[i-1].to,route.arcs[i].from)
      assert.equal(route.arcs[i-1].end,route.arcs[i].start)
    }
    for(const model of models){
      const run=evaluate(route,engine,model,p)
      if(run.failure){refused++;assert.equal(run.total,null);continue}
      feasible++
      verify(engine,model,p,run)
      assert.ok(run.total.traction_kWh>0&&run.total.brake_kWh>0)
      const result=run.advance(run.start,1e8)
      close(result.gallons,run.total.traction_diesel_US_gal)
      assert.equal(result.station,route.end)
      if(model.id==="28600-gallon-crude-oil-tank-car"){
        console.log({reverse,peak:run.peak,peakBrake:run.peakBrake,total:run.total})
        for(const arc of route.arcs){
          const mid=(arc.start+arc.end)/2
          if(mid<run.start)assert.throws(()=>run.at(mid),/whole-train/)
          if(arc.end<=run.start){
            assert.throws(()=>run.at(arc.end-.001),/whole-train/)
            assert.ok(arc.end<=run.at(run.start).arc.start)
          }else assert.equal(run.at(Math.max(mid,run.start)).arc.id,arc.id)
        }
      }
    }
  }
  assert.deepEqual({feasible,refused},{feasible:128,refused:0})
  console.log("64 models in each direction, independent net work and timing",{feasible,refused})
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1440,height:960},offline:true})
    page.setDefaultTimeout(120000)
    const errors=[]
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.stack)})
    page.on("console",msg=>{if(msg.type()==="error")errors.push(msg.text())})
    page.on("request",r=>{if(!/^(blob|file):/.test(r.url()))errors.push(r.url())})
    const loc=id=>page.locator("#"+id)
    const click=async id=>{await loc(id).click();assert.deepEqual(errors,[])}
    const station=async()=>Number(await loc("station").inputValue())
    const json=id=>loc(id).evaluate(async a=>{
      if(!a.href.startsWith("blob:"))throw Error("Missing download")
      return (await fetch(a.href)).json()
    })
    const snapshot=async name=>{
      if(!process.env.FRR_SHOTS)return
      const data=await page.screenshot({fullPage:true})
      fs.writeFileSync(join(process.env.FRR_SHOTS,name+".png"),data,{flag:"wx"})
    }
    await page.goto(pathToFileURL(join(dir,"index.html")).href+"#mojave")
    assert.deepEqual(errors,[])
    const first=await json("savePass")
    assert.equal(first.arc_order.length,44)
    assert.equal(first.measured_grade,null)
    const profile=await json("saveProfile")
    assert.equal(profile.rail_elevation_m,null)
    assert.equal(profile.layer_sha256,first.layer_sha256)
    assert.equal(first.whole_train_run.total_diesel_US_gal,null)
    assert.ok(first.whole_train_run.traction_diesel_US_gal>0)
    assert.ok(first.whole_train_run.brake_kWh>0)
    const initial=await station()
    await snapshot("overview")
    await click("lower")
    close(initial-await station(),Math.hypot(profile.cross[1]-profile.cross[0],profile.rise),.001)
    await click("upper")
    await click("close")
    await snapshot("cab")
    await click("raw")
    await click("xray")
    await click("xray")
    await click("raw")
    await click("reverse")
    const reverse=await json("savePass")
    assert.equal(reverse.arc_order[0].from,322751)
    close(initial+await station(),first.whole_train_run.end_m+first.train_m,.001)
    assert.ok(reverse.whole_train_run.traction_diesel_US_gal<first.whole_train_run.traction_diesel_US_gal)
    await click("reverse")
    await loc("load").fill("10")
    assert.ok((await json("savePass")).mass_kg<first.mass_kg)
    await loc("load").fill("80")
    await loc("cars").fill("60")
    await loc("mph").fill("60")
    const over=await json("savePass")
    assert.equal(over.whole_train_run,null)
    assert.ok(over.first_failure&&await loc("play").isDisabled())
    await loc("cars").fill("18")
    await loc("mph").fill("18")
    await click("startRun")
    close(await station(),first.train_m)
    await click("close")
    assert.equal(await loc("close").getAttribute("aria-pressed"),"false")
    await loc("rate").selectOption("20")
    await click("play")
    await page.waitForFunction(s=>Number(document.querySelector("#station").value)>s,first.train_m)
    await click("play")
    assert.equal(await loc("play").textContent(),"Resume")
    const paused=await station()
    await page.waitForTimeout(100)
    assert.equal(await station(),paused)
    await loc("arc").selectOption("324420")
    assert.equal(await loc("arc").inputValue(),"324420")
    await loc("profile").click({position:{x:100,y:35}})
    const width=await loc("profile").evaluate(el=>el.getBoundingClientRect().width)
    close(await station(),100*first.whole_train_run.end_m/width,first.whole_train_run.end_m/width)
    await click("summit")
    assert.match(await loc("distance").textContent(),/1,229/)
    await click("endRun")
    await loc("rate").selectOption("1")
    const end=first.whole_train_run.end_m
    close(await station(),end)
    await loc("station").fill(String(end-4))
    await click("play")
    await page.waitForFunction(()=>document.querySelector("#play").textContent==="Run again")
    close(await station(),end)
    await click("play")
    await page.waitForFunction(s=>Number(document.querySelector("#station").value)<s+50,first.train_m)
    await click("play")
    await click("upper")
    for(const width of [1440,768,375]){
      await page.setViewportSize({width,height:900})
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width)
      if(width===375)await snapshot("phone")
    }
    await click("loop")
    assert.match(await loc("title").textContent(),/Tehachapi/)
    assert.ok(await loc("passDetails").isHidden())
    await click("pass")
    close(await station(),initial)
    assert.deepEqual(errors,[])
    console.log("Offline WebGL: downloads, both passes, reverse, load, overload, arc, summit, endpoint/restart, pause, 3 widths and return.")
  }finally{await b.close()}
}

dynamics()
if(process.argv.includes("--archive"))archive()
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
