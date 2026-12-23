// Builds the well car and the autorack through carBody, as a train view would, and checks them against their
// records in web/data/national/fleet.json: length, width and height within 2%, every load, and what each costs in
// triangles.   node test_intermodal.cjs
const assert=require("node:assert/strict")
const fs=require("node:fs")
const path=require("node:path")
const {pathToFileURL}=require("node:url")
const {registerHooks}=require("node:module")
// three.js comes from the sibling franken_threed checkout, as twin.py bundles it. A JSON file imported by a module is read as one.
const three=pathToFileURL(process.env.FRR_THREE??path.join(__dirname,"../../../franken_threed/upstream/three.js/build/three.module.js")).href
registerHooks({
  resolve:(spec,context,next)=>spec==="three"?{url:three,shortCircuit:true}:next(spec,context),
  load:(url,context,next)=>url.endsWith(".json")&&context.conditions?.includes("import")?
    {format:"module",source:"export default "+fs.readFileSync(new URL(url),"utf8"),shortCircuit:true}:next(url,context)})
// There's no page: lettering goes onto canvases that take every stroke and keep none.
const pixels=(w,h)=>({data:new Uint8ClampedArray(w*h*4),width:w,height:h})
const pen=new Proxy({getImageData:(x,y,w,h)=>pixels(w,h),createImageData:pixels,measureText:()=>({width:0})},
  {get:(t,k)=>k in t?t[k]:typeof k==="string"&&k.startsWith("create")?()=>({addColorStop(){}}):()=>{},set:(t,k,v)=>(t[k]=v,true)})
globalThis.document={createElement:()=>({width:0,height:0,getContext:()=>pen})}

function measure(group){
  const low=[Infinity,Infinity,Infinity],high=[-Infinity,-Infinity,-Infinity]
  let triangles=0
  for(const mesh of group.children){
    const p=mesh.geometry.attributes.position.array
    for(let i=0;i<p.length;i++){const k=i%3;if(p[i]<low[k])low[k]=p[i];if(p[i]>high[k])high[k]=p[i]}
    triangles+=mesh.geometry.index.count/3
    for(const key of ["position","normal","color","uv"])assert(mesh.geometry.attributes[key].array.every(Number.isFinite),"a "+key+" isn't a number")
  }
  return {low,high,size:high.map((v,k)=>v-low[k]),triangles}
}
const within=(value,expected,label)=>assert(Math.abs(value/expected-1)<=.02,`${label} is ${value.toFixed(3)} m against ${expected.toFixed(3)} m`)

async function main(){
  const {carBody,SHIFT}=await import(pathToFileURL(path.join(__dirname,"cars.js")))
  const {WELL,RACK,BOX,LOADS,LEVELS,OWNERS,checkDigit,serialOf}=await import(pathToFileURL(path.join(__dirname,"intermodal.js")))
  const fleet=JSON.parse(fs.readFileSync(path.join(__dirname,"../../web/data/national/fleet.json"),"utf8"))
  // Records keep line.json's shape, and their lengths agree in metres and millimetres.
  const line=JSON.parse(fs.readFileSync(path.join(__dirname,"../../web/data/stage/line.json"),"utf8")).cars[0]
  const keys=o=>Object.keys(o).sort().join()
  for(const m of fleet){
    assert.equal(keys(m),keys(line));assert.equal(keys(m.size),keys(line.size));assert.equal(keys(m.dimensions),keys(line.dimensions))
    assert(Math.abs(m.size.length*1000-m.dimensions.length_mm)<=.5,m.id+": the two lengths differ")
    assert.equal(m.dimensions.light_lb+m.dimensions.limit_lb,m.dimensions.gross_lb)
    assert(/^https:\/\/www\.gbrx\.com\/railcars\//.test(m.source.url))
    assert(m.family in SHIFT,m.family+" has no brake cylinder place")
  }
  const well=fleet.find(m=>m.family==="well car"),rack=fleet.find(m=>m.family==="autorack")
  // The builder's figures, as the records carry them.
  assert(Math.abs(well.size.length-WELL.over)<1e-6&&Math.abs(well.size.width-WELL.extreme)<1e-6)
  assert(Math.abs(well.size.height-(WELL.seat+2*BOX.high))<1e-6,"the well car's height is two 9'6\" boxes on a 10-inch seat")
  assert(Math.abs(rack.size.length-RACK.over)<1e-6&&Math.abs(rack.size.width-RACK.extreme)<1e-6&&Math.abs(rack.size.height-RACK.high)<1e-6)
  // ISO 6346's own example, and every number the boxes carry.
  assert.equal(checkDigit("CSQU305438"),3)
  for(let k=0;k<OWNERS.length;k++){
    assert.match(OWNERS[k].code,/^[A-Z]{3}U$/)
    const all=Array.from({length:16},(_,i)=>serialOf(k,i))
    assert(all.every(s=>/^\d{6}$/.test(s))&&new Set(all).size===16,OWNERS[k].code+" repeats a number")
  }
  const report=[]
  const build=(m,load)=>{
    const t=Date.now(),car={...m,id:m.id+"-"+load,load},g=carBody({l:m.size.length,w:m.size.width,h:m.size.height},car),r=measure(g)
    report.push(`${m.family.padEnd(9)} ${load.padEnd(9)} ${String(r.triangles).padStart(7)} triangles  ${r.size.map(v=>v.toFixed(3)).join(" x ")} m  ${Date.now()-t} ms`)
    assert(r.triangles<250000,`${car.id} has ${r.triangles} triangles`)
    // A body stops `reach` short of where iron.js hangs each coupler, at half the record's length.
    within(r.size[0]+2*(m===well?WELL:RACK).reach,m.size.length,car.id+"'s length")
    assert(r.high[0]<m.size.length/2&&r.low[0]>-m.size.length/2,car.id+" reaches past its couplers")
    within(r.size[2],m.size.width,car.id+"'s width")
    assert(Math.abs(r.high[2]+r.low[2])<.03,car.id+" isn't centred")
    assert(r.low[1]>.1,car.id+" comes within "+r.low[1].toFixed(3)+" m of the rail")
    return r
  }
  const loads=Object.fromEntries(Object.keys(LOADS).map(load=>[load,build(well,load)]))
  within(loads["53/53"].high[1],well.size.height,"the stacked well car's height")
  within(loads["40/53"].high[1],well.size.height,"the well car's height over a 40")
  assert(loads["53"].high[1]<WELL.seat+BOX.high+.01&&loads.empty.high[1]<3,"a single box or none stands lower")
  assert(loads.empty.triangles<loads["53"].triangles&&loads["53"].triangles<loads["53/53"].triangles)
  for(const level of LEVELS)within(build(rack,level).high[1],rack.size.height,"the autorack's height")
  for(const [m,load] of [[well,"20/20"],[rack,"quad-level"]])assert.throws(()=>build(m,load),RangeError)
  console.log(report.join("\n"))
}
main().catch(e=>{console.error(e);process.exit(1)})
