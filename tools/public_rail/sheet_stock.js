// Shortline Mini only. The two supplied examples share these authored source
// cards. Arbitrary imports have no such binding and never use this module.
const freight=require("../../fixtures/shortline/retimed-freight.json")
const equipment=require("../../fixtures/shortline/replay-equipment.json")
const power=require("../../fixtures/shortline/power-pool.json")
const fuel=require("../../fixtures/shortline/replay-fuel.json")

function requireCard(ok){
  if(!ok)throw Error("Inconsistent bundled Shortline inputs")
}

// Read just the unsigned integer fields and headings of the two pinned
// performance cards. A new syntax must be reviewed before display.
function integers(text){
  const result=Object.create(null)
  let group=result
  for(const raw of text.split("\n")){
    const line=raw.split("#")[0].trim()
    if(!line)continue
    const section=/^\[(\w+)\]$/.exec(line)
    if(section){
      requireCard(!Object.hasOwn(result,section[1]))
      group=result[section[1]]=Object.create(null)
      continue
    }
    const prop=/^(\w+)\s*=\s*(\d+)$/.exec(line)
    requireCard(prop&&!Object.hasOwn(group,prop[1]))
    group[prop[1]]=BigInt(prop[2])
  }
  return result
}
function cards(davis,effort){
  const vehicles=integers(davis),tedb=integers(effort)
  for(const name of ["locomotive","empty","loaded"]){
    requireCard(vehicles[name]?.mass_kg>0n)
    for(const term of ["a_mn","b_mn_s_m","c_mn_s2_m2"])requireCard(vehicles[name][term]>=0n)
  }
  for(const name of ["rail_power_w","continuous_force_n","max_speed_kmh","dry_adhesion_permille",
    "wet_adhesion_permille","low_adhesion_permille"])requireCard(tedb[name]>0n)
  const limit=Number(tedb.max_speed_kmh*10000n/36n)
  requireCard(limit>0&&limit<1000000)
  return {vehicles,tedb,limit}
}

// Integer port of ShortlinePerformance::balance, retaining the exact sign at
// the power crossing. All raw force numerators share a denominator in mN.
const scale=100000000n,gravity=980665n
function balance(card,service,setting,speed){
  const {tedb,limit}=card,{rail,grade,notch}=setting
  requireCard(Number.isInteger(grade)&&grade>=0&&grade<=40000&&
    Number.isInteger(notch)&&notch>=0&&notch<=8&&["dry","wet","low"].includes(rail)&&
    Number.isInteger(speed)&&speed>=0&&speed<=limit)
  const v=BigInt(speed),through=v?8n*v:1n,den=scale*through
  const adhesion=tedb[rail+"_adhesion_permille"]*card.vehicles.locomotive.mass_kg*gravity*1000n*through
  const continuous=tedb.continuous_force_n*1000n*den
  const power=BigInt(notch)*tedb.rail_power_w*1000000n*scale
  const law=!notch?"Idle":v&&power<=continuous&&power<=adhesion?"Rail power":
    adhesion<continuous?"Adhesion":"Continuous force"
  const effort=law==="Idle"?0n:(law==="Rail power"?power:law==="Adhesion"?adhesion:continuous)*service.powered
  const rolling=service.coeff.a*1000000n+service.coeff.b*1000n*v+service.coeff.c*v*v
  const davis=rolling*100n*through
  const slope=service.mass*gravity*BigInt(grade)*through
  const net=effort-davis-slope
  return {den,effort,davis,slope,net,law}
}
function sustainable(card,service,setting){
  const feasible=v=>balance(card,service,setting,v).net>=0n
  if(!feasible(0))return null
  let a=0,b=card.limit
  while(a<b){
    const m=Math.ceil((a+b)/2)
    if(feasible(m))a=m
    else b=m-1
  }
  return a
}

function equipmentFor(card,id,type,length,offset){
  const locomotive=type==="locomotive"
  const rule=equipment[locomotive?type:type+"_car"]
  const outline=rule.loaded_outline_mm,free=equipment.route.clearance.free_outline_mm
  const half=outline[1][0],height=outline[2][1]
  const offsets=rule.axles_from_end_mm
  const axles=[...offsets,...offsets.toReversed().map(d=>length-d)]
  const rows=equipment.route.rating[locomotive?"locomotive_rows":"car_rows"]
  const limit=rows.find(r=>length>=r.length_mm[0]&&length<r.length_mm[1])
  const pivot=rule.truck_pivot_from_end_mm
  requireCard(limit&&pivot*2===offsets[0]+offsets.at(-1)&&
    axles.every((v,i)=>v>0&&v<length&&(!i||v>axles[i-1])))
  return {type,id:String(id),length,offset,locomotive,axles,pivot,half,height,outline,free,
    tolerance:equipment.route.clearance.tolerance_mm,
    side:free[1][0]-half,above:free[2][1]-height,limit,mass:card.vehicles[type].mass_kg}
}

function formation(card,r,ids){
  const cars=[]
  let distance=0
  const add=v=>{cars.push(v);distance+=v.length}
  for(const engine of r.power){
    requireCard(power.units.some(u=>String(u.id)===engine.locomotive&&u.serviceable&&u.carrier===r.carrier))
    add(equipmentFor(card,engine.locomotive,"locomotive",power.unit_length_mm,distance))
  }
  for(const id of ids){
    const c=freight.cars.find(v=>v.id===id)
    requireCard(c)
    add(equipmentFor(card,id,c.loaded?"loaded":"empty",c.length_mm,distance))
  }
  const coeff={a:0n,b:0n,c:0n}
  for(const item of cars){
    const {a_mn,b_mn_s_m,c_mn_s2_m2}=card.vehicles[item.type]
    coeff.a+=a_mn
    coeff.b+=b_mn_s_m
    coeff.c+=c_mn_s2_m2
  }
  return {cars,distance,mass:cars.reduce((n,c)=>n+c.mass,0n),coeff,powered:BigInt(r.power.filter(v=>v.powered).length)}
}

function bind(card,plan){
  const m=plan.model
  // The two bundled worlds have the same equipment inputs but different
  // section identities. Merely changing the seed must never rebind a sheet.
  const {layout}=require("./work_book.js")
  requireCard(Object.hasOwn(layout,m.source.seed)&&layout[m.source.seed]===m.source.topology_digest&&
    m.source.card==="gen:shortline-mini/v1"&&!m.source.pending&&
    m.source.operation==="haulage"&&m.source.fuel_enabled)
  const services=plan.trains.map(({r})=>{
    const name=r.dir.toLowerCase(),terms=freight[name],ids=terms.cars.slice()
    requireCard(terms.locomotives===r.power.length&&power.unit_length_mm===terms.locomotive_length_mm)
    const changes=[{i:0,stock:formation(card,r,ids)}]
    const switches=freight.switches.filter(s=>s.train===name)
    for(const e of m.events)if(e.action.kind==="switch"&&e.action.train===r.train){
      const sw=switches.shift(),a=e.action
      requireCard(sw&&BigInt(sw.at_ms)===e.t&&a.pick_up.join()===sw.pick_up.join()&&a.set_out.join()===sw.set_out.join())
      for(const id of sw.set_out){
        requireCard(ids.includes(id))
        ids.splice(ids.indexOf(id),1)
      }
      const after=sw.after===null?0:ids.indexOf(sw.after)+1
      requireCard(sw.after===null||after>0)
      ids.splice(after,0,...sw.pick_up)
      requireCard(new Set(ids).size===ids.length)
      changes.push({i:e.i,stock:formation(card,r,ids)})
    }
    requireCard(!switches.length)
    const final=changes.at(-1).stock
    const settings={grade:terms.ruling_grade_ppm,notch:terms.notch,rail:terms.rail}
    const governing=sustainable(card,final,settings)
    requireCard(final.distance===Number(r.length_mm)&&final.mass===BigInt(r.gross_kg)&&
      final.powered===BigInt(terms.powered)&&ids.length===r.cars&&
      governing!==null&&Math.min(governing,terms.speed_limit_mm_s)===Number(r.speed_mm_per_s))
    return {changes,final,settings,governing,limit:terms.speed_limit_mm_s}
  })
  const stocks=inventory(m)
  return {services,stocks}
}

function inventory(m){
  const opening=items=>items.map(({id,locomotive,capacity_ml,opening_ml})=>({
    id:String(id??locomotive),capacity:BigInt(capacity_ml),opening:BigInt(opening_ml),ml:BigInt(opening_ml),
    used:0n,received:0n,sent:0n,remainder:0n,last:null
  }))
  let tanks=opening(fuel.tanks),pads=opening(fuel.pads)
  const total=rows=>rows.reduce((n,r)=>n+r.ml,0n)
  const initial=total(tanks)+total(pads)
  const cards=[{tanks,pads,initial,total:initial}]
  for(const e of m.events){
    if(!e.fuel.length){cards.push(cards.at(-1));continue}
    tanks=tanks.map(r=>({...r}))
    pads=pads.map(r=>({...r}))
    for(const f of e.fuel){
      const ml=BigInt(f.millilitres)
      const engine=tanks.find(r=>r.id===f.locomotive),pad=pads.find(r=>r.id===String(f.pad))
      if(f.kind==="consumed"){
        requireCard(engine&&BigInt(f.ml_per_hour)===BigInt(fuel.rates.ml_per_hour[f.notch]))
        const units=BigInt(f.ml_per_hour)*(BigInt(f.to_ms)-BigInt(f.from_ms))+engine.remainder
        requireCard(units/3600000n===ml)
        engine.remainder=units%3600000n
        engine.ml-=ml
        engine.used+=ml
        engine.last=e.i
      }else{
        const source=(f.kind==="acquired"?fuel.supplies:fuel.refuels).find(a=>String(a.id)===(f.supply??f.refuel))
        requireCard(source&&pad&&BigInt(source.millilitres)===ml&&BigInt(source.at_ms)===e.t&&source.pad===f.pad)
        if(f.kind==="acquired"){
          pad.received+=ml
          pad.ml+=ml
        }else{
          requireCard(engine&&String(source.locomotive)===engine.id)
          engine.received+=ml
          engine.ml+=ml
          engine.last=e.i
          pad.ml-=ml
          pad.sent+=ml
        }
        pad.last=e.i
      }
    }
    const current=total(tanks)+total(pads),all=m.totals[e.i]
    requireCard(current===initial+all.acquired-all.consumed&&[...tanks,...pads].every(r=>r.ml>=0n&&r.ml<=r.capacity))
    cards.push({tanks,pads,initial,total:current})
  }
  return cards
}

// The origin is the near end of the first section, increasing in the direction
// of travel. Positions interpolate the rigid consist. No axle can clear track.
function inspect(data,plan,view,j){
  const service=data.services[j],motion=view.trains[j],index=view.frame.index
  const stock=service.changes.findLast(c=>c.i<=index).stock
  const track=plan.trains[j]
  const on=mm=>{
    if(mm<0n)return "Origin"
    if(mm>=track.distance)return "Destination"
    const step=track.route.find(r=>mm<r.start+r.length)
    return step.unit
  }
  const cars=stock.cars.map(c=>{
    const nose=motion.advance-BigInt(c.offset),tail=nose-BigInt(c.length)
    const axles=c.axles.map(mm=>on(nose-BigInt(mm)))
    return {vehicle:c,nose,tail,axles}
  })
  return {stock,cars,motion,inventory:data.stocks[index],service}
}

// A fixed observer on the far end of each visited section. From the far
// boundary, train distance to a given axle is exact in the rigid model.
// An estimate of the last axle passing is never a clearance event.
function posts(data,plan,j){
  const track=plan.trains[j],{route,speed}=track
  const {final}=data.services[j],last=final.cars.at(-1)
  const at=i=>plan.model.events[i-1].t
  const after=mm=>(BigInt(mm)*1000n+speed-1n)/speed
  return route.map(({start,length,unit,span},i)=>{
    const next=route[i+1],entry=next?.span.enter??span.exit
    const leave=at(entry),first=leave+after(final.cars[0].axles[0])
    const axle=leave+after(last.offset+last.axles.at(-1))
    const wait=leave-at(span.exit),rear=at(span.clear)-leave
    // The examples are longer in every section than either consist.
    requireCard(length>track.length&&wait>=0n&&rear===after(final.distance)&&
      first<axle&&axle<at(span.clear))
    return {unit,next:next?.unit,at:start+length,exit:span.exit,entry,clear:span.clear,
      leave,first,axle,wait,rear}
  })
}

function passage(post,s,view){
  const i=view.frame.index
  const nose=s.motion.advance-post.at
  let count=0,total=0,atPost=null
  for(const {vehicle:v} of s.cars){
    const front=nose-BigInt(v.offset)
    if(front>=0n&&front<BigInt(v.length))atPost=v
    for(const a of v.axles){
      total++
      if(front>=BigInt(a))count++
    }
  }
  const state=i>=post.clear?"clear":i>=post.entry?"passing":i>=post.exit?"held":"approach"
  return {state,count,total,atPost,nose,tail:nose-BigInt(s.stock.distance)}
}

module.exports={cards,balance,sustainable,bind,inspect,posts,passage,equipmentFor}
