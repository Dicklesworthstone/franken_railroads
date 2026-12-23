// Verify the shared Shortline inputs, mechanical views and inventory separately from the 3D Mojave trial.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const stock=require("./sheet_stock.js")
const sheet=require("./sheet.js")
const line=require("./sheet_line.js")
const read=tag=>fs.readFileSync(join(__dirname,"../../crates/frr-gen/cards",tag+"-sl1-v1.toml"),"utf8")
const c=stock.cards(read("davis"),read("tedb"))
const earlier=require("../../fixtures/shortline/train-sheet-example.json")
const onlyTrack=process.argv.includes("--track-only")||process.argv.includes("--scene")
const duty=onlyTrack?null:require("../../fixtures/shortline/crew-sheet-example.json")

function performance({services:[east,west]}){
  const reserve=(s,v,p={})=>stock.balance(c,s.final,{...s.settings,...p},v)
  const crossing=(s,p={})=>stock.sustainable(c,s.final,{...s.settings,...p})
  assert.deepEqual([c.limit,crossing(east),crossing(west)],[29166,11080,29166])
  assert.deepEqual([0,1,4,8].map(notch=>crossing(east,{notch})),[null,1423,5642,11080])
  assert.equal(crossing(east,{rail:"low",grade:15000}),null)
  assert.equal(reserve(east,0).law,"Continuous force")
  for(const rail of ["wet","low"])assert.equal(reserve(east,0,{rail}).law,"Adhesion")
  assert.equal(reserve(east,0,{notch:0}).law,"Idle")
  assert.equal(reserve(east,11080).law,"Rail power")
  // Independent loads and per-car Davis terms in N. Compute the expected
  // effort from W and m/s at the accepted crossing and the next mm/s.
  const near=(raw,d,n)=>assert.ok(Math.abs(Number(raw)/Number(d)/1000-n)<1e-8,"expected "+n+" N")
  let checked=0
  for(const s of [east,west]){
    const full=s===east,count=full?10:9
    for(const v of [0,1000,4999,5000,11079,11080,11081,16000,29166]){
      const x=v/1000
      const drag=1800+35*x+6*x*x+count*(full?1100+20*x+1.6*x*x:450+6*x+2.4*x*x)
      for(const [rail,mu] of [["dry",.3],["wet",.2],["low",.12]])for(const grade of [0,12000,40000]){
        for(const notch of [0,1,4,8]){
          const z=reserve(s,v,{rail,grade,notch})
          const f=notch?Math.min(400000,mu*180000*9.80665,x?2000000*notch/(8*x):Infinity):0
          const slope=(full?1380000:450000)*9.80665*grade/1e6
          near(z.effort,z.den,f)
          near(z.davis,z.den,drag)
          near(z.slope,z.den,slope)
          near(z.net,z.den,f-drag-slope)
          checked++
        }
      }
    }
  }
  assert.ok(reserve(east,11080).net>0n&&reserve(east,11081).net<0n)
  assert.ok(reserve(west,16000).net>0n&&reserve(west,c.limit).net>0n)
  for(const p of [{grade:-1},{grade:40001},{notch:9},{notch:.2},{rail:"sand"}])assert.throws(()=>reserve(east,0,p))
  for(const v of [-1,3.5,c.limit+1])assert.throws(()=>reserve(west,v))
  console.log(checked,"independent resistance, traction and grade balances including idle, adhesion and the 11.080 m/s crossing")
}

function audit(raw){
  const plan=line.prepare(sheet.validate(raw)),data=stock.bind(c,plan)
  const {model:{events}}=plan
  const at=(i,j=0)=>stock.inspect(data,plan,line.project(plan,i),j)
  const when=(t,j=0)=>stock.inspect(data,plan,line.atTime(plan,t),j)
  const pickup=events.find(e=>e.action.kind==="switch").i
  const before=at(pickup-1),after=at(pickup),west=at(0,1)
  assert.deepEqual([before.stock.distance,before.stock.mass,before.cars.length],[190000,1140000n,9])
  assert.deepEqual([after.stock.distance,after.stock.mass,after.cars.length],[232000,1380000n,11])
  assert.deepEqual(after.cars.map(v=>v.vehicle.id),["101","1","2","3","4","5","6","7","8","18","19"])
  assert.deepEqual([west.stock.distance,west.stock.mass,west.cars.length],[211000,450000n,10])
  assert.deepEqual(west.cars.map(v=>v.vehicle.id),["201","9","10","11","12","13","14","15","16","17"])
  const loco=after.cars[0].vehicle,loaded=after.cars[1].vehicle,empty=west.cars[1].vehicle
  for(const [v,weight,side,above] of [[loco,30000n,450,800],[loaded,30000n,400,700],[empty,7500n,500,1200]]){
    assert.deepEqual(v.axles,v===loco?[1500,3000,4500,17500,19000,20500]:[1500,3500,17500,19500])
    assert.deepEqual([v.mass/BigInt(v.axles.length),v.side,v.above,v.tolerance],[weight,side,above,25])
    assert.ok(v.mass<=v.limit.normal_gross_kg&&weight<=v.limit.max_axle_kg)
  }
  const expected=new Map()
  let axleSamples=0
  function positions(s,j){
    let end=s.motion.advance
    for(const {vehicle:v,nose,tail,axles} of s.cars){
      assert.equal(nose,end)
      end-=BigInt(v.length)
      assert.equal(tail,end)
      for(const [a,key] of axles.entries()){
        const place=nose-BigInt(v.axles[a])
        if(key==="Origin")assert.ok(place<0n)
        else if(key==="Destination")assert.ok(place>=plan.trains[j].distance)
        else{
          const r=plan.trains[j].route.find(x=>x.unit===key)
          assert.ok(place>=r.start&&place<r.start+r.length)
          assert.ok(s.motion.blocks.some(b=>b.unit===key))
        }
        axleSamples++
      }
    }
    assert.equal(s.motion.advance-end,BigInt(s.stock.distance))
  }
  for(let i=0;i<=events.length;i++){
    const s=at(i),f=s.inventory
    assert.equal(f.initial,4750000n)
    for(const b of events[i-1]?.fuel??[])if(b.kind==="consumed"){
      assert.equal(b.notch,8)
      const ms=BigInt(b.to_ms)-BigInt(b.from_ms)
      expected.set(b.locomotive,(expected.get(b.locomotive)??0n)+ms*300001n)
    }
    for(const t of f.tanks){
      assert.equal(t.ml,t.opening+t.received-t.used)
      assert.equal(t.used*3600000n+t.remainder,expected.get(t.id)??0n)
      assert.ok(t.remainder>=0n&&t.remainder<3600000n)
    }
    assert.equal(f.total,f.initial+f.pads[0].received-f.tanks[1].used-f.tanks[3].used)
    assert.equal(f.pads[0].sent,f.tanks[2].received)
    assert.equal(f.pads[0].ml,100000n+f.pads[0].received-f.pads[0].sent)
    for(const j of [0,1]){
      positions(at(i,j),j)
      const a=events[i-1]?.t,b=events[i]?.t
      if(a!==undefined&&b!==undefined&&b-a>1n){
        positions(when(a+(b-a)/2n,j),j)
        positions(when(b-1n,j),j)
      }
    }
  }
  const charge=events.find(e=>e.action.kind==="refuel").i
  assert.deepEqual([at(charge-1).inventory.pads[0].ml,at(charge-1).inventory.tanks[2].ml],[500000n,200000n])
  assert.deepEqual([at(charge).inventory.pads[0].ml,at(charge).inventory.tanks[2].ml],[150000n,550000n])
  const f=data.stocks.at(-1)
  assert.deepEqual(f.tanks.map(r=>r.ml),[0n,1799567n,550000n,1861148n,200000n])
  assert.deepEqual(f.tanks.map(r=>r.remainder),[0n,2405196n,0n,766221n,0n])
  assert.equal(f.total,4810715n)
  assert.deepEqual(f.pads.map(r=>r.ml),[150000n,250000n])
  const start=raw.commits.some(e=>e.action.kind==="work")?300000n:0n
  assert.deepEqual(when(start+1000n).cars[0].axles,[8,8,8,"Origin","Origin","Origin"])
  assert.deepEqual(when(start+31375n,1).cars[0].axles,[4,1,1,1,1,1])
  assert.deepEqual(when(start+36300n).cars[0].axles,[5,8,8,8,8,8])
  assert.deepEqual(when(start+444258n,1).cars,when(start+1880970n,1).cars)
  for(const j of [0,1])assert.ok(at(events.length,j).cars.every(r=>r.axles.every(a=>a==="Destination")))
  let pulses=0
  for(const j of [0,1]){
    const points=stock.posts(data,plan,j)
    assert.equal(points.length,j?7:8)
    for(const p of points){
      const sample=t=>{
        const v=line.atTime(plan,t)
        return stock.passage(p,stock.inspect(data,plan,v,j),v)
      }
      const v=line.project(plan,p.exit)
      const arrival=stock.passage(p,at(p.exit,j),v)
      assert.equal(arrival.state,p.exit===p.entry?"passing":"held")
      assert.equal(arrival.count,0)
      assert.equal(arrival.nose,0n)
      assert.equal(p.wait,p.unit===7?1436713n:0n)
      assert.equal(p.first-p.leave,j?94n:136n)
      assert.equal(p.axle-p.leave,j?13094n:20804n)
      assert.equal(p.rear,j?13188n:20939n)
      // Derive the offsets independently in travel order. Audit the
      // millisecond before and the first millisecond after every wheelset.
      const offsets=[1500,3000,4500,17500,19000,20500]
      for(let k=0;k<(j?9:10);k++)for(const delta of [1500,3500,17500,19500]){
        offsets.push(22000+21000*k+delta)
      }
      for(const [i,mm] of offsets.entries()){
        const t=p.leave+BigInt(Math.ceil(mm*1000/(j?16000:11080)))
        assert.equal(sample(t-1n).count,i)
        assert.equal(sample(t).count,i+1)
        pulses++
      }
      const end=p.leave+p.rear,last=sample(p.axle)
      assert.equal(last.state,"passing")
      assert.equal(last.count,j?42:46)
      assert.equal(last.atPost.id,j?"17":"19")
      assert.ok(last.tail<0n)
      assert.equal(sample(end-1n).state,"passing")
      assert.equal(sample(end).state,"clear")
      assert.ok(line.atTime(plan,end-1n).frame.tracks.has(p.unit))
      assert.equal(events[p.clear-1].t,end)
      assert.ok(!line.project(plan,p.clear).frame.tracks.has(p.unit))
    }
  }
  assert.equal(pulses,662)
  const steps=require("./sheet_walk.js").tour(plan,data)
  const withWork=events.some(e=>e.action.kind==="work")
  assert.equal(steps.length,(withWork?12:10)+(plan.model.duties?3:0))
  assert.equal(new Set(steps.map(e=>e.id)).size,steps.length)
  for(const [i,u] of steps.entries()){
    const scene=line.project(plan,u.i,u.time)
    assert.ok(!i||u.i>=steps[i-1].i)
    if(u.id==="axles"){
      const x=stock.passage(stock.posts(data,plan,1)[2],stock.inspect(data,plan,scene,1),scene)
      assert.equal(x.count,42)
      assert.equal(x.state,"passing")
    }
    if(u.id==="partial")assert.equal(scene.frame.crew.total.released,2)
    if(u.id==="cost")assert.equal(scene.frame.crew.total.released,4)
  }
  assert.equal(steps.at(-1).i,events.length)
  console.log(steps.length,"chronological tour stops through the last key")
  console.log("15 boundaries,",pulses,"estimated axle passages, rear-clear keys and lead times")
  console.log(raw.schema,raw.events+1,"cuts,",axleSamples,"axle checks, pre-pickup length, leads, spares, pad transfers and exact fuel carry")
  return data
}
performance(audit(earlier.protected))
audit(earlier.control)
if(duty){
  audit(duty.protected)
  audit(duty.control)
}
for(const d of [read("davis")+"\nmass_kg = 3",read("davis").replace("120000","-120000"),"[loaded]\nmass_kg=2"]){
  assert.throws(()=>stock.cards(d,read("tedb")))
}
for(const change of [p=>p.model.source.seed="7",p=>p.model.source.pending=1,p=>p.trains[0].r.gross_kg="1",
  p=>p.model.events.find(e=>e.action.kind==="switch").action.pick_up.reverse(),
  p=>p.model.events.find(e=>e.action.kind==="refuel").fuel[0].locomotive="101",
  p=>p.model.events.find(e=>e.fuel[0]?.kind==="consumed").fuel[0].ml_per_hour="300000"]){
  const p=line.prepare(sheet.validate(structuredClone(earlier.protected)))
  change(p)
  assert.throws(()=>stock.bind(c,p),/Inconsistent bundled Shortline inputs/)
}
console.log("Rejected 3 invalid performance cards and 6 mismatched source, equipment and fuel inputs")

// Exercise the in-tree renderer against v1 even before a packaged page is
// available. The same paired cards and the installed studio dimensions apply.
async function sceneTest(){
  const esbuild=require(process.env.FRR_ESBUILD||"esbuild")
  const alias=JSON.parse(process.env.FRR_RENDER_ALIAS)
  const body=fs.readFileSync(process.env.FRR_STANDALONE,"utf8")
  const {engine}=JSON.parse(body.split('id="payload">')[1].split('</script>')[0])
  const pack=await esbuild.build({
    stdin:{resolveDir:__dirname,contents:[
      'import {stockScene} from "./sheet_stock_scene.js"',
      'import stock from "./sheet_stock.js"',
      'import line from "./sheet_line.js"',
      'import sheet from "./sheet.js"',
      'import pair from "../../fixtures/shortline/train-sheet-example.json"',
      'import davis from "../../crates/frr-gen/cards/davis-sl1-v1.toml"',
      'import effort from "../../crates/frr-gen/cards/tedb-sl1-v1.toml"',
      'const plan=line.prepare(sheet.validate(pair.protected)),data=stock.bind(stock.cards(davis,effort),plan)',
      'let scene',
      'window.start=engine=>{scene=stockScene(document.getElementById("stage"),engine,e=>console.error(e))}',
      'window.probe=(train,index,lens,visible=true,envelope=false)=>scene.paint(stock.inspect(data,plan,line.project(plan,40),train),plan.trains[train],{train,index,lens,visible,envelope})',
      'window.west=ms=>scene.paint(stock.inspect(data,plan,line.atTime(plan,BigInt(ms)),1),plan.trains[1],{train:1,index:0,lens:"passage",visible:true,post:stock.posts(data,plan,1)[2]})',
      'window.finish=()=>scene.dispose()'
    ].join("\n")},
    alias,bundle:true,write:false,minify:true,format:"iife",
    loader:{".wasm":"binary",".bin":"binary",".toml":"text"},define:{"import.meta.url":"undefined"}
  })
  const chromium=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core").chromium
  const browser=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await browser.newPage({offline:true,viewport:{width:950,height:460}})
    const errors=[]
    page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    await page.setContent('<style>html,body{margin:0}#stage,canvas{display:block;width:100vw;height:100vh}</style><div id="stage"></div>')
    await page.addScriptTag({content:pack.outputFiles[0].text})
    await page.evaluate(e=>window.start(e),engine)
    for(const [name,args,id] of [["east",[0,0,"vehicle"],"L101"],["gear",[0,0,"truck",false],"L101"],
      ["pickup",[0,9,"vehicle"],"C18"],["west",[1,1,"profile"],"C9"],["all",[0,8,"whole"],"C8"]]){
      await page.evaluate(a=>window.probe(...a),args)
      // Read in the same step: the scene draws again, and says so, when the last of its landscape has loaded.
      const info=await (await page.waitForFunction(()=>{
        const {dataset}=document.querySelector("canvas")
        return ["true","failed"].includes(dataset.ready)&&{...dataset}
      })).jsonValue()
      assert.deepEqual(errors,[])
      assert.equal(info.ready,"true")
      assert.equal(info.focus,id)
      assert.equal(info.lens,args[2])
      console.log(name,id,info.backend,info.poses,info.bodies,"bodies",info.axles)
      if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name+".png"),await page.screenshot(),{flag:"wx"})
    }
    const canvas=page.locator("canvas")
    let viewed=null
    for(const [name,ms,count] of [["approach",678000,0],["stopped",744258,10],
      ["atpost",2181971,10],["tail",2194065,10]]){
      await page.evaluate(t=>window.west(t),ms)
      await page.waitForFunction(()=>document.querySelector("canvas").dataset.ready==="true")
      assert.equal(await canvas.getAttribute("data-bodies"),String(count))
      assert.equal(await canvas.getAttribute("data-chain"),"7108125")
      const frame=await canvas.screenshot()
      if(viewed)assert.ok(!viewed.equals(frame),"stationary view failed to change at "+name)
      if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name+".png"),frame,{flag:"wx"})
      viewed=frame
    }
    console.log("Fixed trackside observer at 7,108.125 m · approach, stop, restart and tail")
    await page.evaluate(()=>window.finish())
    assert.equal(await page.locator("canvas").count(),0)
    assert.deepEqual(errors,[])
  }finally{await browser.close()}
}
if(process.argv.includes("--scene"))sceneTest().catch(e=>{console.error(e);process.exitCode=1})

async function installed(){
  assert.ok(duty,"Run the installed check with both native examples")
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  const m=sheet.validate(duty.protected),p=line.prepare(m)
  const data=stock.bind(c,p)
  const [crossing]=stock.posts(data,p,1).filter(v=>v.unit===7)
  const pickup=m.events.find(e=>e.action.kind==="switch").i
  const fill=m.events.find(e=>e.action.kind==="refuel").i
  const url=pathToFileURL(join(process.env.FRR_TWIN,"index.html")).href+"#sheet"
  const launch=process.env.FRR_LAUNCH?pathToFileURL(process.env.FRR_LAUNCH).href+"#sheet":url
  try{
    for(const cpu of [false,true]){
      const page=await b.newPage({offline:true,viewport:{width:1400,height:1020},hasTouch:true})
      page.setDefaultTimeout(90000)
      const errors=[]
      page.on("pageerror",e=>errors.push(e.stack))
      page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
      page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
      if(cpu)await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
      const el=id=>page.locator("#"+id),canvas=page.locator("#stockStage canvas")
      const text=id=>el(id).textContent(),choose=(id,value)=>el(id).selectOption(String(value))
      const click=id=>el(id).click(),jump=i=>choose("sheetJump",i)
      const check=async(name,expected)=>assert.equal(await text(name),expected,name)
      const open=id=>el(id).locator("summary").click()
      const frames=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
      const ready=async()=>{
        await frames()
        await page.waitForFunction(()=>["true","failed"].includes(document.querySelector("#stockStage canvas")?.dataset.ready)||
          !document.getElementById("stockError").hidden)
        assert.deepEqual(errors,[])
        assert.ok(await el("stockError").isHidden())
        assert.equal(await canvas.count(),1)
        const d=await canvas.evaluate(c=>({...c.dataset}))
        assert.equal(d.ready,"true")
        assert.equal(d.backend,cpu?"exact-webgl":"general-webgpu")
        assert.equal(d.poses,"FrankenThreeD Wasm")
        return d
      }
      const photo=async(name,locator=canvas)=>{
        const bytes=await locator.screenshot()
        if(!cpu&&process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,"stock-"+name+".png"),bytes,{flag:"wx"})
        return bytes
      }
      const layout=async(width,height)=>{
        await page.setViewportSize({width,height})
        await ready()
        for(const sel of ["sheet","stockStage","stockPanel","stockPosts","stockFuel","stockLab"]){
          assert.equal(await el(sel).evaluate(e=>e.scrollWidth-e.clientWidth),0,sel+" at "+width)
        }
      }
      await page.goto(launch)
      await page.waitForURL(url)
      await el("showStock").waitFor()
      // A shared id lets a national reporting-mark search overwrite the
      // axle counter in the train sheet (and vice versa).
      const ids=await page.locator("[id]").evaluateAll(nodes=>nodes.map(e=>e.id))
      assert.deepEqual(ids.filter((id,i)=>id&&ids.indexOf(id)!==i),[])
      if(!cpu&&await el("history").evaluate(e=>!e.hidden)){
        await click("sheetClose")
        await click("history")
        await el("evidence").filter({hasText:"GEORGIA"}).waitFor()
        await el("mark").fill("shpx201691")
        await el("evidence").filter({hasText:"MISSOURI"}).waitFor()
        await check("stockCount","1 matching report entries")
        await check("stockAxleCount","")
        await click("sheetButton")
        console.log("Two national Form 54 lookups left the axle counter untouched")
      }
      const marks=await text("stockCount")
      assert.equal(await canvas.count(),0)
      await click("showStock")
      assert.ok(await el("lineTwin").isHidden())
      const initial=await ready()
      assert.equal(initial.focus,"L101")
      assert.equal(initial.axles,"1500,3000,4500,17500,19000,20500")
      await check("stockLoad","232 m · 1,380 t · 46 axles")
      const body=await photo("locomotive")
      await choose("stockLens","truck")
      await click("stockShell")
      await ready()
      const gear=await photo("gear")
      assert.ok(!gear.equals(body))
      await click("stockShell")
      await choose("stockLens","whole")
      assert.equal((await ready()).bodies,"11")
      await photo("formation")
      await choose("stockFocus",10)
      await choose("stockLens","profile")
      const profile=await ready()
      assert.equal(profile.bodies,"1")
      assert.equal(profile.focus,"C19")
      assert.equal(profile.axles,"1500,3500,17500,19500")
      await check("stockMargin","400 mm each side · 700 mm above")
      await photo("profile")
      await jump(pickup-1)
      assert.equal((await ready()).focus,"C8")
      await check("stockLoad","190 m · 1,140 t · 38 axles")
      assert.equal(await el("stockCars").locator("button").count(),9)
      await jump(pickup)
      assert.equal(await el("stockCars").locator("button").count(),11)
      await choose("stockLens","vehicle")
      await el("stockCars").getByRole("button",{name:/Loaded car 18 /}).click()
      assert.equal((await ready()).focus,"C18")
      await open("stockLab")
      await el("stockMarginForce").filter({hasText:/\S/}).waitFor({timeout:5000})
      await check("stockMarginForce","2.630 N reserve")
      await el("stockProbe").focus()
      await page.keyboard.press("ArrowRight")
      assert.equal(await el("stockProbe").inputValue(),"11081")
      assert.match(await text("stockMarginForce"),/deficit/)
      await check("sheetCount",pickup+" / 67")
      await choose("stockRail","low")
      await el("stockGrade").fill("15000")
      assert.match(await text("stockEnergy"),/Insufficient starting force/)
      await click("stockRestore")
      await check("stockEnergy","11.080 m/s · force limit")
      await photo("force",el("stockLab"))
      await open("stockFuel")
      await jump(fill-1)
      const spare=el("stockBalances").locator("tr").filter({hasText:"L102"})
      assert.equal(await spare.locator("td").nth(3).textContent(),"200,000")
      await jump(fill)
      assert.equal(await spare.locator("td").nth(3).textContent(),"550,000")
      await click("lineEnd")
      await check("stockTotal","4,810,715 mL on hand")
      await check("dutyPay","$319.97")
      assert.match(await text("stockTankNote"),/L101 · 2,405,196 .* L201 · 766,221/)
      await photo("fuel",el("stockFuel"))
      await spare.getByRole("button").click()
      await check("sheetCount",fill+" / 67")
      await choose("stockTrain",1)
      await choose("stockLens","passage")
      await click("stockExit")
      const parked=await ready()
      assert.equal(parked.bodies,"10")
      assert.equal(parked.chain,"7108125")
      await check("stockAxleCount","0 / 42 axles past")
      await check("stockEvent","Section 7 · At boundary")
      await check("sheetCount",crossing.exit+" / 67")
      const paused=await photo("at-boundary")
      await click("stockEnter")
      await check("sheetCount",crossing.entry+" / 67")
      await click("stockLast")
      const tail=await ready()
      assert.equal(tail.chain,parked.chain)
      assert.equal(tail.focus,"C17")
      await check("lineNow",sheet.clock(crossing.axle))
      await check("stockAxleCount","42 / 42 axles past")
      await check("stockCount",marks)
      await check("stockEvent","Section 7 · Rear hold")
      assert.ok(!paused.equals(await photo("last-axle")))
      await click("stockClear")
      await check("stockEvent","Section 7 · Rear clear")
      assert.match(await text("stockTail"),/94 ms earlier/)
      await check("sheetCount",crossing.clear+" / 67")
      await layout(390,844)
      await photo("phone",el("stockPosts"))
      await layout(320,812)
      await layout(1440,1040)
      await click("stockExit")
      await ready()
      await canvas.scrollIntoViewIfNeeded()
      const pos=await canvas.boundingBox()
      const x=pos.x+pos.width/2,y=pos.y+pos.height/2
      const original=await canvas.screenshot()
      await page.mouse.move(x,y)
      await page.mouse.down()
      await page.mouse.move(x+80,y+30,{steps:6})
      await page.mouse.up()
      await ready()
      const moved=await canvas.screenshot()
      assert.ok(!moved.equals(original))
      await page.mouse.wheel(0,135)
      await ready()
      const zoomed=await canvas.screenshot()
      assert.ok(!zoomed.equals(moved))
      await click("stockReset")
      await ready()
      assert.ok(!zoomed.equals(await canvas.screenshot()))
      if(!cpu){
        await canvas.scrollIntoViewIfNeeded()
        const b=await canvas.boundingBox()
        const x=Math.floor(b.x+b.width/2),y=Math.floor(b.y+b.height/2)
        const cd=await page.context().newCDPSession(page)
        const points=d=>[x-d,x+d].map((x,id)=>({x,y,id}))
        const fingers=(type,touchPoints)=>cd.send("Input.dispatchTouchEvent",{type,touchPoints})
        const fixed=await canvas.screenshot()
        await fingers("touchStart",points(53))
        await fingers("touchMove",points(78))
        await fingers("touchEnd",[])
        await ready()
        const pinch=await canvas.screenshot()
        assert.ok(!fixed.equals(pinch))
        await page.touchscreen.tap(x,y)
        await page.touchscreen.tap(x,y)
        await ready()
        assert.ok(!pinch.equals(await canvas.screenshot()))
        await cd.detach()
      }
      await click("showLine")
      await open("lineWait")
      await click("lineWatch")
      await check("linePlay","Pause")
      await page.waitForFunction(()=>Number(document.querySelector("#stockPassed").dataset.count)>0)
      await page.waitForFunction(()=>document.getElementById("linePlay").getAttribute("aria-pressed")==="false")
      await check("sheetCount",crossing.clear+" / 67")
      await check("stockEvent","Section 7 · Rear clear")
      // A different train enters 2 at the exact time East clears 10.
      // Automatic playback must stop before that entry.
      await choose("stockTrain",0)
      await choose("stockPost",10)
      await click("stockWatch")
      await choose("lineSpeed",60)
      await page.waitForFunction(()=>document.getElementById("linePlay").getAttribute("aria-pressed")==="false")
      await check("sheetCount",(crossing.entry-1)+" / 67")
      await click("showLine")
      assert.equal(await el("lineMap").locator('[data-unit="2"]').getAttribute("data-state"),"Free")
      const stops=require("./sheet_walk.js").tour(p,data)
      await open("sheetWalk")
      for(const s of stops){
        await click("walkNext")
        await check("sheetCount",s.i+" / 67")
        assert.ok((await text("walkAt")).startsWith(s.title))
        if(s.lens){
          const info=await ready()
          assert.equal(info.lens,s.lens)
        }
        if(s.id==="axles")await check("stockEvent","Section 7 · Rear hold")
        if(s.id==="partial")assert.match(await text("dutyStatus"),/2 released/)
      }
      assert.equal(await el("sheetComponent").inputValue(),"activity:other_mandatory_service")
      await click("sheetPrev")
      assert.match(await text("walkAt"),/Guide paused/)
      await click("walkRepeat")
      await check("sheetCount","67 / 67")
      await open("sheetWalk")
      await click("showStock")
      await el("sheetFile").setInputFiles({name:"track.json",mimeType:"application/json",
        buffer:Buffer.from(JSON.stringify(earlier.protected))})
      await el("sheetStatus").filter({hasText:"Local file"}).waitFor()
      assert.ok(await el("stockPanel").isHidden())
      assert.ok(await el("showStock").isHidden())
      assert.ok(await el("sheetWalk").isHidden())
      assert.equal(await canvas.count(),0)
      await click("sheetTrack")
      await click("showStock")
      await ready()
      await click("sheetClose")
      await canvas.waitFor({state:"detached"})
      await click("sheetButton")
      await ready()
      await click("sheetClose")
      await canvas.waitFor({state:"detached"})
      assert.deepEqual(errors,[])
      console.log(initial.backend,"stock inspection, rolling gear, pickup rewind, force controls, all fuel reserves, trackside playback, mobile layout, camera, local isolation and cleanup")
      await page.close()
    }
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))installed().catch(e=>{console.error(e);process.exitCode=1})
