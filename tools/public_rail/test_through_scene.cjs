// Full installed page. Use the actual Chromium GPU path first, then
// withdraw WebGPU to exercise the exact WebGL fallback in a fresh page.
const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
const assert=require("node:assert/strict")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const fs=require("node:fs")
const {book}=require("./test_through_freight.cjs")
const spec=require("./through_scenarios.js")
const {item}=require("./through_book.js")
const {build}=require("./through_timeline.js")
const sheet=require("./sheet.js")
const card=require("../../fixtures/shortline/replay-equipment.json")
const clock=t=>sheet.clock(BigInt(t))
const current=pathToFileURL(join(process.env.FRR_TWIN,"index.html")).href+"#freight"
const launch=process.env.FRR_LAUNCH?pathToFileURL(process.env.FRR_LAUNCH).href+"#freight":current
const world=book("central")
const plan=build(item(world,"42",15,8,0))
const roles=["fixed","follow","truck","whole"]
const save=(file,data)=>{
  if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,file),data,{flag:"wx"})
}
function stock({t}){
  let offset=0
  const axles=[],line=[spec.engine(t.id),...t.consist].map((id,i)=>{
    const type=i===0?"locomotive":id<=8||id>=18&&id<39?"loaded_car":"empty_car"
    const v=card[type],length=i?21000:22000,front=offset
    for(const a of v.axles_from_end_mm)axles.push(front+a,front+length-a)
    offset+=length
    return {front,length,id:String(id),pivot:v.truck_pivot_from_end_mm}
  })
  return {length:offset,axles:axles.sort((a,b)=>a-b),line}
}
async function exercise(browser,webgl){
  const page=await browser.newPage({offline:true,viewport:{width:1500,height:1020},hasTouch:true,reducedMotion:"reduce"})
  const errors=[]
  page.on("pageerror",e=>errors.push(e.stack))
  page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
  page.on("request",r=>{if(!/^(file|blob|data):/.test(r.url()))errors.push(r.url())})
  page.setDefaultTimeout(60000)
  if(webgl)await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
  const el=id=>page.locator("#tf"+id),txt=id=>el(id).textContent(),click=id=>el(id).click()
  const select=(id,v)=>el(id).selectOption(String(v))
  const raf=()=>page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done))))
  const canvas=page.locator("#tfStage canvas")
  const route=webgl?"exact-webgl":"general-webgpu"
  const shot=async(name,element=canvas)=>{
    const data=await element.screenshot()
    if(name)save((webgl?"gl-":"gpu-")+name+".png",data)
    return data
  }
  let n=0
  async function ready(){
    await raf()
    await page.waitForFunction(()=>document.querySelector("#tfStage canvas")?.dataset.ready==="true"||
      document.getElementById("tfPost").textContent.includes("unavailable"))
    assert.deepEqual(errors,[])
    assert.equal(await canvas.count(),1,await txt("Post"))
    const fields=await canvas.evaluate(e=>({...e.dataset}))
    assert.equal(fields.backend,route)
    assert.equal(fields.poses,"FrankenThreeD Wasm")
    return fields
  }
  async function verify(train,index,lens,at){
    const fields=await ready(),r=plan.routes[train-1],{t}=r
    const {axles,line,length}=stock(r)
    const v=line[index],last=r.path.at(-1)
    const distance=r.path.reduce((a,b)=>a+Number(plan.model.units.get(b.unit).length_mm),0)
    const nose=at<last.exit?Math.floor((at-last.enter)*t.speed/1000)-last.length:
      Math.min(length,Math.floor((at-last.exit)*t.speed/1000))
    const passed=axles.filter(a=>a<=nose).length
    const backward=train===2||r.s.to===3
    const center=n=>Number((backward?-1:1)*n/1000)||0
    const offset=center(nose-v.front-v.length/2)
    const x=lens==="fixed"?0:lens==="whole"?center(nose-length/2):
      lens==="truck"?center(nose-v.front-v.pivot):offset
    const expected={train,terminal:r.s.to,bodies:line.length,chain:distance,
      passed,axles:axles.length,lens,advance:distance+nose,center:x,vehicleOrigin:offset,
      focus:(index===0?"L":"C")+v.id}
    for(const [key,value] of Object.entries(expected))assert.equal(fields[key],String(value),key+" on "+spec.title(train))
    assert.equal(await txt("Clock"),clock(at))
    assert.equal(await txt("Axles"),passed+"/"+axles.length+" axles past post")
    assert.equal(await el("Time").inputValue(),String(at))
    assert.equal(await el("Passage").locator('[data-past="true"]').count(),passed)
    assert.equal(await el("Passage").locator("[data-segment]").count(),line.length)
    const active=await el("Passage").locator('[data-here="true"]').evaluateAll(items=>items.map(e=>Number(e.dataset.segment)))
    const current=line.findIndex(s=>s.front<=nose&&nose<s.front+s.length)
    assert.deepEqual(active,current<0?[]:[current])
    const crossing=d=>last.exit+Math.ceil(1000*d/t.speed)
    assert.equal(await txt("Pulse"),(passed===axles.length?"Last axle ":"Next axle ")+clock(crossing(axles[passed]??axles.at(-1))))
    assert.match(await txt("Aboard"),t.consist.includes(7)?/Car 7 aboard$/:/Car 7 absent$/)
    n++
  }
  const seek=async t=>el("Time").evaluate((range,ms)=>{
    range.value=ms
    range.dispatchEvent(new Event("input",{bubbles:true}))
  },t)
  try{
    await page.goto(launch)
    await page.waitForURL(current)
    await click("LimitMode")
    const first=plan.routes[0],head=first.path.at(-1).exit
    await verify(1,7,"fixed",head+Math.ceil(158500000/first.t.speed))
    // At clip start the selected last car's center is further back than
    // the train-sheet studio's fixed 245 m culling limit.
    await select("Vehicle",10)
    await select("Lens","follow")
    await el("Time").press("Home")
    await verify(1,10,"follow",head-3000)
    const last=await shot("early-car19")
    assert.equal((await ready()).center,"-254.733")
    await select("Lens","whole")
    await verify(1,10,"whole",head-3000)
    assert.ok(!last.equals(await shot("whole-east")))
    await select("Lens","truck")
    await verify(1,10,"truck",head-3000)
    const normal=await shot("underframe")
    const area=await canvas.boundingBox(),mx=area.x+area.width/2,my=area.y+area.height/2
    await page.mouse.move(mx,my)
    await page.mouse.down()
    await page.mouse.move(mx+78,my+23,{steps:4})
    await page.mouse.up()
    await ready()
    const turned=await shot()
    assert.ok(!turned.equals(normal),"Dragging the camera did not affect the frame")
    await click("ResetView")
    await ready()
    assert.ok(!turned.equals(await shot()),"Reset did not affect the frame")
    await select("Lens","fixed")
    for(const r of plan.routes){
      const {t,s}=r,{axles,line}=stock(r)
      const nose=r.path.at(-1).exit
      const when=d=>nose+Math.ceil(d*1000/t.speed)
      await select("Train",t.id)
      await click("Nose")
      const focus=t.id===1?7:0
      await verify(t.id,focus,"fixed",nose)
      const a=await shot("nose-"+t.id)
      await click("AxleAfter")
      await verify(t.id,focus,"fixed",when(axles[0]))
      assert.equal(await el("AxleBefore").isDisabled(),true)
      await click("AxleAfter")
      await verify(t.id,focus,"fixed",when(axles[1]))
      await click("AxleBefore")
      await verify(t.id,focus,"fixed",when(axles[0]))
      const i=line.length-1,vehicle=line[i]
      await el("Passage").locator('[data-segment="'+i+'"] text').click()
      await verify(t.id,i,"fixed",when(vehicle.front+vehicle.length/2))
      await seek(when(axles.at(-1))-1)
      await verify(t.id,i,"fixed",when(axles.at(-1))-1)
      await click("AxleAfter")
      await verify(t.id,i,"fixed",when(axles.at(-1)))
      assert.equal(await el("AxleAfter").isDisabled(),true)
      await click("RearClear")
      await verify(t.id,i,"fixed",t.tail)
      assert.equal(await txt("Crossing"),"Rear clear")
      const end=await shot()
      assert.ok(!a.equals(end),"Nose and rear frames of "+spec.title(t.id)+" match")
      console.log(route,spec.title(t.id),spec.yardNames[s.to],line.length,"vehicles,",axles.length,"axles")
    }
    await select("Train",10)
    const mill=plan.routes[9],center=mill.path.at(-1).exit+688
    await verify(10,0,"fixed",center)
    await shot("mill-stage",el("Stage"))
    await page.setViewportSize({width:1570,height:1310})
    await page.locator("#freight").evaluate(e=>{e.scrollTop=0})
    await verify(10,0,"fixed",center)
    save((webgl?"gl":"gpu")+"-mill.png",await page.screenshot())
    for(const [i,width] of [1030,720,390,320].entries()){
      await page.setViewportSize({width,height:850})
      await select("Lens",roles[i])
      await verify(10,0,roles[i],center)
      for(const id of ["Stage","Limit","SectionBar","Passage","CameraBar","WheelControls"]){
        assert.equal(await el(id).evaluate(e=>Math.max(0,e.scrollWidth-e.clientWidth)),0,id+" at "+width)
      }
    }
    await el("Passage").locator('[data-segment="1"] text').tap()
    await verify(10,1,"whole",mill.path.at(-1).exit+Math.ceil(32500/16))
    await select("Lens","fixed")
    await click("AxleAfter")
    await click("MapMode")
    assert.equal(await canvas.count(),0)
    await click("LimitMode")
    await ready()
    await click("ViewTrains")
    assert.equal(await canvas.count(),0)
    await click("ViewDay")
    await el("Map").waitFor()
    await click("LimitMode")
    await ready()
    await page.keyboard.press("Escape")
    await canvas.waitFor({state:"detached"})
    await raf()
    assert.deepEqual(errors,[])
    console.log(route,n,"checked frames, orbit and reset, 4 lenses, 11 runs, 5 destinations, touch, no external requests")
  }finally{
    await page.close()
  }
}
async function check(){
  const browser=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    for(const webgl of [false,true])await exercise(browser,webgl)
  }finally{
    await browser.close()
  }
}
check().catch(e=>{console.error(e);process.exitCode=1})
