// Verify the site's actual static files, serve them through the local
// Bun server, and open every home-page simulator entry with Chromium.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const path=require("node:path")
const {spawn}=require("node:child_process")
const {once}=require("node:events")
const {createHash}=require("node:crypto")
const {edition}=require("./formation.js")
const web=path.resolve(__dirname,"../../web")
const out=path.resolve(web,process.env.OUT_DIR||"out")
const network="/simulator/",train=network+"train/"
const old=["#suspension","#crosslevel","#brakes","#freight"]
const sha=bytes=>createHash("sha256").update(bytes).digest("hex")
// Expected states read from the standalone BDX-0109 edition. A URL alone
// cannot tell us whether the right physics controls actually opened.
const cab={pass:"true",lens:"cab",close:"true",rideDepth:"5",mode:"call"}
const axles={axles:"true",individualCars:true,rideDepth:"5"}
const spring={...axles,lens:"ride",rideEnabled:true,driveEnabled:true}
const views={
  "#motion":cab,"#mojave":{pass:"true",lens:"wide",close:"false"},
  "#axles":{axles:"true",lens:"cab",individualCars:false},
  "#coupled":{...axles,lens:"cab",midUnits:"0",rearUnits:"0"},
  "#distributed":{...axles,lens:"cab",midUnits:"1",rearUnits:"1",engines:"3"},
  "#brakes":{...axles,lens:"brake",airEnabled:true},"#slide":{...axles,lens:"tread",resolveWheels:true},
  "#suspension":{...spring,dipSide:"both"},"#crosslevel":{...spring,dipSide:"right",rideDepth:"8"},
  "#separation":{...spring,rideDepth:"10",unilateral:true},"#geared":{...axles,lens:"motor",driveEnabled:true},
  "#freight":{dialog:"freight"},"#sheet":{dialog:"sheet"},"#work":{dialog:"work"}
}
function files(dir=out,read=name=>fs.readFileSync(path.join(dir,name))){
  const input=fs.readFileSync(process.env.SIMULATOR||path.join(web,"data/simulator.html"))
  assert.equal(input.length,26153114,"train input size")
  assert.equal(sha(input),"8bba5cce78e6cb285e9bbf8eda532975bbc03f8d7f27acb786a030e5fd73b4a5","train input SHA-256")
  const hashes=[...input.toString().matchAll(/location\.hash\s*===\s*"(#[^"]+)"/g)].map(x=>x[1])
  assert.deepEqual(hashes.sort(),Object.keys(views).sort(),"train view inventory including duplicates")
  const served=read(train+"index.html"),at=input.indexOf("</title>")+8
  const added=served.length-input.length
  assert.ok(at>=8&&added>0,"train head insertion")
  assert.ok(served.subarray(0,at).equals(input.subarray(0,at)),"train bytes before head insertion")
  assert.ok(served.subarray(at+added).equals(input.subarray(at)),"train bytes after head insertion")
  const head=served.subarray(at,at+added)
  assert.match(head.toString(),/og:image/)
  assert.equal(sha(head),"467a77f9f39119d14f65711cedfe3d9d676e7e0bd69d70fa11fc55a532413c2e","exact train head insertion")
  const map=read(network+"index.html").toString()
  assert.match(map,/data-national/,"network page")
  assert.ok(map.includes('href="'+train+'"'),"network link to train")
  const images={}
  for(const [url,page,card] of [[network,map,"network"],[train,head.toString(),"train"]]){
    const target="https://franken-railroads.com"+url
    assert.ok(page.includes('<link rel="canonical" href="'+target+'">'),url+" canonical")
    assert.ok(page.includes('<meta property="og:url" content="'+target+'">'),url+" og:url")
    for(const [key,suffix] of [["og:image",""],["twitter:image","-wide"]]){
      const asset="/media/share-"+card+suffix+".jpg"
      assert.ok(page.includes('"'+key+'" content="https://franken-railroads.com'+asset+'?v='),url+" "+key)
      const bytes=read(asset)
      assert.ok(bytes.equals(fs.readFileSync(path.join(web,asset))),url+" preview bytes "+asset)
      images[asset]=sha(bytes)
    }
  }
  assert.equal(new Set(Object.values(images)).size,4,"distinct share images")
  const home=read("index.html").toString()
  const client=home.match(/<script type="module" src="([^"]+)"/)?.[1]
  assert.ok(client)
  const stage=read(client).toString().match(/import\("\.\/(stage-[A-Za-z0-9_-]+\.js)"\)/)?.[1]
  assert.ok(stage,"Expected the home page to load the stage on demand")
  const line=read(path.join(path.dirname(client),stage)).toString().match(/\/assets\/line\.[A-Za-z0-9_-]+\.json/)?.[0]
  assert.ok(line)
  assert.equal(sha(read(line)),"0733d4cbaddbba66f4d2b44c141ba29f9d038b6d37e4211b54ad79d1c3f57f76","stage line SHA-256")
  assert.equal(JSON.parse(read(line)).edition,edition)
  assert.ok(read(line).equals(fs.readFileSync(path.join(web,"data/stage/line.json"))))
  const links=new Set([...home.matchAll(/href="(\/simulator\/[^"]*)"/g)].map(x=>x[1]))
  assert.deepEqual(links,new Set([network,train,...old.map(hash=>train+hash)]),"home simulator links")
  const app=map.match(/<script type="module" src="(\/assets\/app-[^"]+\.js)"/)?.[1]
  assert.ok(app,"network client")
  const code=read(app).toString()
  const names=[...code.matchAll(/["'](\/assets\/(?:lines\.bin|facts\.bin|routes|service|terminals|frr)\.[a-f0-9]{10}\.(?:gz|json|wasm))["']/g)]
  const data={}
  for(const [,name] of names){
    const file=path.basename(name).replace(/\.[a-f0-9]{10}\./,".")
    const expected=file==="frr.wasm"?"engine/dist/frr.wasm":"data/national/"+file
    assert.ok(read(name).equals(fs.readFileSync(path.join(web,expected))),"network bytes "+name)
    data[file]=name
  }
  assert.deepEqual(Object.keys(data).sort(),["facts.bin.gz","frr.wasm","lines.bin.gz","routes.json","service.json","terminals.json"],"network client inputs")
  const tiles=code.match(/["'](\/assets\/national-[a-f0-9]{10})["']/)?.[1]
  assert.ok(tiles,"network detail directory")
  const namesOnDisk=fs.readdirSync(path.join(web,"data/national/tiles")).filter(s=>s.endsWith(".bin.gz")).sort()
  assert.deepEqual(fs.readdirSync(path.join(dir,tiles)).sort(),namesOnDisk,"detail tile inventory")
  for(const name of namesOnDisk)
    assert.ok(read(tiles+"/"+name).equals(fs.readFileSync(path.join(web,"data/national/tiles",name))),"network tile "+name)
  console.log("Stage",line,edition,"and intact simulator bytes around",added,"bytes of share metadata")
  return {links:[...links],line,edition,images,data,tiles,details:namesOnDisk.length,insert:sha(head),train:sha(served)}
}
function trainState(expected){
  const byId=id=>document.getElementById(id)
  const fields=(ids,read)=>Object.fromEntries(ids.split(" ").map(id=>[id,read(byId(id))]))
  const state={
    ...fields("loop pass axles close",s=>s?.ariaPressed),
    ...fields("mode lens rideDepth dipSide midUnits rearUnits engines",s=>s?.value),
    ...fields("individualCars driveEnabled airEnabled rideEnabled unilateral resolveWheels",s=>s?.checked),
    dialog:document.querySelector("dialog[open]")?.id??null,
    edition:byId("edition")?.textContent,
    canvases:[...document.querySelectorAll("canvas")].filter(n=>n.checkVisibility()&&n.width&&n.height).length
  }
  if(expected)return state.canvases>0&&Object.entries(expected).every(([key,want])=>state[key]===want)
  return state
}
function checkView(hash,state){
  assert.equal(state.edition,edition,hash+" edition")
  assert.ok(state.canvases>0,hash+" rendered canvas")
  const expected=hash?views[hash]:cab
  for(const [key,want] of Object.entries({dialog:null,...expected}))
    assert.equal(state[key],want,(hash||"default")+" "+key)
}
async function inspectView(page,url){
  const hash=new URL(url).hash
  await page.waitForURL(url,{waitUntil:"domcontentloaded"})
  const expected=hash?views[hash]:cab
  // A hash change can expose the new URL and default form values while
  // BDX-0109 is still starting up. Wait for the actual buttons as well.
  await page.waitForFunction(trainState,{edition,dialog:null,...expected})
  await page.evaluate(()=>new Promise(ok=>requestAnimationFrame(()=>requestAnimationFrame(()=>ok()))))
  assert.equal(page.url(),url)
  const state=await page.evaluate(trainState)
  checkView(hash,state)
  return state
}
async function freight(page){
  await page.locator("#freight[open] #tfClock").waitFor()
  const head=page.locator("#tfCarHead"),error=page.locator("#tfError")
  const start=await head.innerText()
  assert.match(await head.textContent(),/Car 7.*No arrival/)
  assert.match(start,/Mill due 09:38\s+Pending at 13:40\s+Overdue by 242 min at 13:40/)
  assert.equal(await error.textContent(),"")
  await page.locator('#tfChanges [data-bit="8"]').click()
  const first=await head.innerText()
  assert.match(first,/No arrival/)
  await page.locator('#tfChanges [data-bit="4"]').click()
  const changed=await head.innerText()
  assert.match(changed,/Car 7[\s\S]*Mill due 09:38\s+11:15:58\.997\s+97 min 58\.997 s late/)
  assert.equal(await error.textContent(),"")
  return {start,first,changed}
}
async function inspectMap(page,base){
  await page.locator("[data-national] [data-week]:enabled").waitFor()
  await page.waitForFunction(()=>document.querySelector("[data-board]:enabled")||document.querySelector("[data-engine=failed]"))
  const state=await page.evaluate(()=>({
    week:document.querySelector("[data-week-label]").innerText,
    renderer:!!document.querySelector(".nt-map")?.getContext("webgl2"),
    state:document.querySelector("[data-engine]").dataset.engine,
    train:!!document.querySelector("#edition")
  }))
  assert.equal(new URL(page.url()).pathname,network,"network path")
  assert.equal(new URL(page.url()).origin,new URL(base).origin)
  assert.ok(state.renderer&&!state.train&&["done","busy"].includes(state.state),"network WebGL2 and engine")
  return state
}

// The same checks run from the standalone Bun-server test and from the artifact runner.
function visits(context,base,record){
  const query="?scene=7&source=a%2Fb&n=1&n=2"
  const url=path=>new URL(path,base).href
  async function visit(key,act){
    const p=await context.newPage()
    p.setDefaultTimeout(45000)
    try{record(key,await act(p))}
    catch(e){throw Error(key+" at "+p.url()+": "+e.message,{cause:e})}
    finally{await p.close()}
  }
  const home=link=>visit("home"+link,async p=>{
      await p.goto(url(link.endsWith("#freight")?"/#desk":"/"))
      const options=p.locator('a[href="'+link+'"]:visible')
      const target=link.endsWith("#freight")?p.locator('#desk a[href="'+link+'"]'):options.first()
      if(link.endsWith("#freight"))assert.match(await target.textContent(),/Follow car 7/)
      await target.click()
      await p.waitForURL(url(link))
      if(link===network)return inspectMap(p,base)
      const view=await inspectView(p,url(link))
      if(link.endsWith("#freight"))view.car=await freight(p)
      return view
    })
  const saved=hash=>visit("saved"+hash,async p=>{
      const traffic=[]
      p.on("request",r=>traffic.push(new URL(r.url()).pathname))
      await p.goto(url(network+query+hash),{waitUntil:"commit"})
      const view=await inspectView(p,url(train+query+hash))
      if(hash==="#freight")view.car=await freight(p)
      assert.equal(traffic.filter(k=>k===train).length,1,"one viewer navigation")
      assert.ok(!traffic.some(k=>/\/assets\/(lines|service)\./.test(k)),"map started for "+hash)
      return {view,url:p.url(),traffic}
    })
  return {visit,home,saved,url,query}
}
async function carSeven(context,base,record){
  const {home,saved}=visits(context,base,record)
  await home(train+"#freight")
  await saved("#freight")
}
async function entrances(context,base,links,record){
  const {visit,home,saved,url,query}=visits(context,base,record)
  for(const link of links)await home(link)
  for(const hash of Object.keys(views))await saved(hash)
  for(const hash of ["","#unlisted","#ride","#freight-other","#//elsewhere"]){
    await visit("map"+hash,async p=>{
      await p.goto(url(network+query+hash))
      const map=await inspectMap(p,base)
      assert.equal(p.url(),url(network+query+(hash==="#ride"?"":hash)))
      return {map,url:p.url()}
    })
  }
  await visit("history",async p=>{
    const first=url(network+query+"#network")
    await p.goto(first)
    const start=await inspectMap(p,base)
    const set=hash=>p.evaluate(h=>{location.hash=h},hash)
    await set("#brakes")
    const brake=url(train+query+"#brakes"),ride=url(train+query+"#suspension")
    const a=await inspectView(p,brake)
    await set("#suspension")
    const b=await inspectView(p,ride)
    const length=await p.evaluate(()=>history.length)
    await set("#suspension")
    await inspectView(p,ride)
    assert.equal(await p.evaluate(()=>history.length),length,"repeated request")
    await p.goBack()
    const c=await inspectView(p,brake)
    await p.goBack()
    await p.waitForURL(first)
    const back=await inspectMap(p,base)
    await p.goForward()
    const d=await inspectView(p,brake)
    await p.goForward()
    const e=await inspectView(p,ride)
    await set("")
    const bare=await inspectView(p,url(train+query)+"#")
    return {start,a,b,c,back,d,e,bare}
  })
}
async function through(context,base,record){
  for(const hash of ["",...Object.keys(views)]){
    const p=await context.newPage()
    try{
      const direct=new URL(train+hash,base).href
      await p.goto(direct)
      const view=await inspectView(p,direct)
      record("train"+hash,{view,car:hash==="#freight"?await freight(p):undefined})
    }finally{await p.close()}
  }
  const p=await context.newPage()
  try{
    await p.goto(new URL(network,base).href)
    const map=await inspectMap(p,base)
    await p.locator("[data-tab=about]").click()
    await p.locator('.nt-about a[href="/simulator/train/"]').click()
    record("map-to-train",{map,view:await inspectView(p,new URL(train,base).href)})
  }finally{await p.close()}
}
async function browse(base,{links}){
  assert.equal(new URL(base).hostname,"127.0.0.1")
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const browser=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const errors=[]
    const context=await browser.newContext({reducedMotion:"reduce",viewport:{width:1410,height:1024},serviceWorkers:"block"})
    context.on("page",page=>page.on("pageerror",e=>errors.push(e.message)))
    context.on("response",r=>{if(r.status()>=400)errors.push(r.status()+" "+r.url())})
    await context.route(/^https?:/,async r=>{
      if(new URL(r.request().url()).origin===new URL(base).origin)return r.continue()
      errors.push("External URL "+r.request().url())
      await r.abort()
    })
    const record=key=>{assert.deepEqual(errors,[]);console.log("Opened",key,edition)}
    await entrances(context,base,links,record)
    await through(context,base,record)
    assert.deepEqual(errors,[])
  }finally{await browser.close()}
}
async function test(){
  const links=files()
  const server=spawn("bun",["src/serve.ts"],{cwd:web,env:{...process.env,PORT:"0",OUT_DIR:out},
    stdio:["ignore","pipe","inherit"]})
  const exit=once(server,"exit")
  console.log("Loopback server PID",server.pid)
  try{
    const base=await new Promise((resolve,reject)=>{
      const timer=setTimeout(()=>reject(Error("Local site did not start")),30000)
      server.once("error",reject)
      server.once("exit",()=>{clearTimeout(timer);reject(Error("Local site ended"))})
      let log=""
      server.stdout.on("data",bytes=>{
        log+=bytes
        const match=log.match(/http:\/\/127\.0\.0\.1:\d+\//)
        if(match){clearTimeout(timer);resolve(match[0])}
      })
    })
    await browse(base,links)
  }finally{
    if(server.pid&&server.exitCode===null&&server.signalCode===null)server.kill("SIGTERM")
    if(server.pid)await exit
  }
}
module.exports={files,views,checkView,entrances,carSeven,through}
if(require.main===module)test().catch(e=>{console.error(e);process.exitCode=1})
