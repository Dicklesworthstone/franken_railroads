// BDX-0087. Exercise the actual offline WebGL export. The pixel probes
// detect blank/missing subjects and drift. Visual quality is for human review.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")

async function inspect(page){
  page.setDefaultTimeout(90000)
  const errors=[]
  page.on("pageerror",e=>errors.push(e.stack))
  page.on("console",m=>{if(m.type()==="error")errors.push(m.text())})
  page.on("request",r=>{if(!/^(blob|file|data):/.test(r.url()))errors.push(r.url())})
  const el=id=>page.locator("#"+id)
  const check=()=>assert.deepEqual(errors,[])
  const click=async id=>{await el(id).click();check()}
  const lens=async id=>{await el("lens").selectOption(id);check()}
  const station=async()=>Number(await el("station").inputValue())
  const save=(name,png)=>{
    if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name+".png"),png,{flag:"wx"})
  }
  const ready=async()=>{
    await page.locator('#stage canvas:is([data-ready="true"],[data-ready="failed"])').waitFor()
    check()
    assert.equal(await page.locator("#stage canvas").getAttribute("data-ready"),"true")
  }
  const shot=async name=>{
    await ready()
    const png=await el("stage").screenshot()
    check()
    if(name)save(name,png)
    return png
  }
  // Decode a compositor screenshot in the browser. A 2D readback of the
  // WebGL canvas after compositing could instead see an empty buffer.
  async function pixels(png){
    return page.evaluate(async b64=>{
      const img=new Image()
      img.src="data:image/png;base64,"+b64
      await img.decode()
      const canvas=document.createElement("canvas")
      canvas.width=img.width
      canvas.height=img.height
      const c=canvas.getContext("2d")
      c.drawImage(img,0,0)
      const {data}=c.getImageData(0,0,img.width,img.height)
      let red=0,dark=0,highlights=0,edges=0
      const colors=new Set()
      for(let i=4;i<data.length;i+=4){
        const r=data[i],g=data[i+1],b=data[i+2]
        if(r>90&&r>g*1.88&&r>b*1.78)red++
        if(Math.max(r,g,b)<66)dark++
        if(Math.min(r,g,b)>199)highlights++
        if(Math.abs(g-data[i-3])>40)edges++
        colors.add(((r>>4)<<8)|((g>>4)<<4)|(b>>4))
      }
      return {count:img.width*img.height,red,dark,highlights,edges,colors:colors.size}
    },png.toString("base64"))
  }
  async function scene(name,lead=false){
    const png=await shot(name)
    const a=await pixels(png)
    console.log("scene",name,a)
    assert.ok(a.colors>65&&a.edges>a.count*.001&&a.dark>100,name+" lacks detail or contrast")
    if(lead){
      assert.ok(a.red>a.count*.012,name+" lacks locomotive paint")
      assert.ok(a.highlights>60,name+" lacks illuminated details")
    }
    return png
  }
  async function repeat(){
    const original=await station()
    const src=await scene("lead",true)
    assert.ok(src.equals(await shot()),"idle frame drift")
    await el("station").fill(String(original+145))
    assert.ok(Math.abs(await station()-original)>140)
    assert.ok(!src.equals(await shot()),"seek left the scene frozen")
    await el("station").fill(String(original))
    assert.ok(src.equals(await shot()),"drift on return to station")
    await el("station").fill("92000")
    await el("station").fill(String(original))
    assert.ok(src.equals(await shot()),"drift after rebuilding relief and track")
    console.log("repeat: stable at rest and after two seeks including a tile change")
    return src
  }
  async function controls(){
    await page.keyboard.press("h")
    assert.ok(await el("drive").isVisible())
    const before=await station()
    await click("drive")
    await page.waitForFunction(x=>document.getElementById("station").valueAsNumber>x+5,before)
    save("moving",await page.screenshot())
    await click("drive")
    assert.ok(await station()>before)
    await click("reverse")
    const reverse=await station()
    await click("drive")
    await page.waitForFunction(x=>document.getElementById("station").valueAsNumber>x+5,reverse)
    await click("drive")
    await click("labels")
    await scene("return",true)
    await page.locator("#stage canvas").click()
    assert.ok(await el("tools").isVisible())
    for(const width of [768,390,375,320]){
      await page.setViewportSize({width,height:844})
      await page.evaluate(()=>window.scrollTo(0,0))
      await page.waitForFunction(w=>document.documentElement.scrollWidth===w,width)
      const fits=await page.evaluate(()=>{
        const rect=id=>document.getElementById(id).getBoundingClientRect()
        const tool=rect("tools"),speed=rect("motionReadout"),button=rect("drive"),title=rect("title")
        return (tool.left>=speed.right||tool.bottom<=speed.top)&&button.left>=title.right&&button.bottom<=window.innerHeight
      })
      assert.ok(fits,"overlapping readouts or inaccessible controls at "+width)
      if(width===390)save("phone",await page.screenshot())
    }
    check()
    console.log("controls: forward, reverse, full scene, restored HUD and four narrow widths")
  }
  async function fleet(){
    await page.setViewportSize({width:1700,height:1040})
    await click("shop")
    await click("engine")
    if(await el("envelope").isChecked())await click("envelope")
    await click("labels")
    await scene("locomotive",true)
    await click("car")
    const models=await el("model").evaluate(e=>Array.from(e.options,o=>o.value))
    const names=new Map([["28600-gallon-crude-oil-tank-car","tanker"],["5202-grain-covered-hopper","hopper"],
      ["50-plate-f-boxcar","boxcar"],["52-2791-mill-gondola","gondola"]])
    const seen=new Set()
    const incomplete=[],missing=[],conflict=[]
    for(const id of models){
      await el("model").selectOption(id)
      check()
      const note=await el("shopNotes").textContent()
      if(note.includes("Missing extreme"))incomplete.push(id)
      if(note.includes("Missing outside"))missing.push(id)
      if(note.includes("Conflicting tank"))conflict.push(id)
      if(names.has(id)){
        const img=await scene(names.get(id))
        seen.add(img.toString("base64"))
      }
    }
    assert.equal(models.length,64)
    assert.equal(seen.size,names.size)
    assert.deepEqual(incomplete.sort(),["53-all-purpose-double-stack-car","53-husky-stack-car","85-container-flat-car","tilt-flatcar"])
    assert.deepEqual(missing.sort().map(id=>id.split("-")[0]),["15000","15750","20800","21000","22480","23500","25390"])
    assert.deepEqual(conflict.sort(),["22000-gallon-co2-tank-car","33600-gallon-lpg-tank-car"])
    console.log("fleet: 64 selections, four distinct car views, 4 length only, 7 missing tank data, 2 conflicting")
  }
  const url=pathToFileURL(join(process.env.FRR_TWIN,"index.html")).href
  await page.goto(url+"#motion")
  check()
  await ready()
  const initial=await station()
  save("dashboard",await page.screenshot())
  await click("full")
  await page.waitForFunction(()=>document.fullscreenElement===document.getElementById("stage"))
  await click("labels")
  const lead=await repeat()
  await page.keyboard.press("h")
  await click("dusk")
  await click("labels")
  const dusk=await scene("dusk")
  assert.ok(!lead.equals(dusk),"dusk toggle did not change lighting")
  await page.keyboard.press("h")
  await lens("chase")
  await click("labels")
  await scene("headlight")
  await page.keyboard.press("h")
  await click("dusk")
  await lens("cab")
  await click("labels")
  assert.ok(lead.equals(await shot()),"daylight was not restored")
  for(const preset of ["track","chase","freight","air","wide"]){
    await page.keyboard.press("h")
    await lens(preset)
    await click("labels")
    assert.ok(!lead.equals(await scene(preset,preset==="track")),"unchanged camera "+preset)
    assert.equal(await station(),initial)
  }
  await page.keyboard.press("h")
  await lens("cab")
  await click("full")
  await page.waitForFunction(()=>!document.fullscreenElement)
  await click("labels")
  await controls()
  await fleet()
  check()
  console.log("No browser, shader or external request errors")
}

async function run(){
  const browser=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await browser.newPage({viewport:{width:1800,height:1050},offline:true})
    await inspect(page)
  }finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1})
