const assert=require("node:assert/strict")
const s=require("./through_scenarios.js")
const b=require("./through_book.js")
const w=require("./work_book.js")
const pricing=require("./through_plan.js")
const {book,data,deny,alter}=require("./test_through_freight.cjs")
const {base,defaults,limits,evaluate,recipe,restore,value}=pricing
const {minute,hour}=w
const signature=p=>p?[p.start,p.mask,p.minOnTime,p.maxCost,p.by]:null
// Separate BigInt accounting oracle. Compute pay in closed intervals and
// the penalty by customer destination, without calling the UI cost routine.
function half(num,den){
  const n=BigInt(num),d=BigInt(den),q=n/d,left=n%d
  const low=left<d-left||left===d-left&&q%2n===0n
  return Number(low?q:q+1n)
}
function prices(day,terms){
  const {state,entry}=day
  if(!state)return null
  const actual=state.journeys
  if(actual.some(x=>x.status==="overdue_without_arrival"))return null
  const paid=(ms,rate)=>half(BigInt(ms)*BigInt(rate),hour)
  let payroll=0
  for(const duty of state.trains){
    const prep=duty.go-duty.report,run=duty.tail-duty.go
    // Two fixed terms, each including 10 minutes securing and 5 handing over.
    payroll+=300+paid(prep,5400)+paid(run,7200)+1000+400
    payroll+=200+paid(prep,4200)+paid(run,5400)+900+300
  }
  const requests=s.demand()
  const late=actual.reduce((cents,event)=>{
    const demand=requests.find(x=>x.release.car===event.id)
    const rate=demand.release.destination===4?terms.empty:terms.loaded
    return cents+BigInt(Math.max(0,event.arrival-demand.promised_delivery_ms))*BigInt(rate)
  },0n)
  const slots=entry.mask>=8?5:0
  const teams=(entry.mask%2?2:0)+Math.floor(entry.mask/4)%2
  const ml=state.trains.flatMap(t=>t.path).reduce((m,p)=>m+p[3],0)
  return payroll+half(late,hour)+half(ml*terms.diesel,1000)+teams*terms.team+slots*terms.slot
}
function allChoices(grid,terms,scope,aim){
  const choice={...base,site:grid.site,terms,scope,aim}
  const result=evaluate(grid,choice),costs=new Map()
  for(const seed of w.seeds)costs.set(seed,prices(b.item(grid,seed,null,null,0),terms))
  const best=[]
  const n=scope==="all"?6:2
  for(const p of result.choices){
    const keys=new Set(),deltas=[],early=[],ends=[]
    let fail=0
    assert.equal(p.cases.length,n)
    for(const roll of p.cases){
      const {state,entry:e}=roll.arm
      const day=prices(roll.arm,terms)
      assert.equal(day,roll.total)
      assert.equal(e.mask,p.mask)
      assert.equal(e.start,p.start)
      keys.add(e.seed+"-"+e.work)
      if(day===null){
        fail++
        assert.equal(roll.extra,null)
        assert.equal(roll.eligible,false)
        continue
      }
      const punctual=state.journeys.filter(c=>c.status==="arrived_on_time").length
      assert.equal(punctual,roll.onTime)
      ends.push(Math.max(...state.journeys.map(c=>c.visits.at(-1).done)))
      early.push(punctual)
      deltas.push(day-costs.get(e.seed))
    }
    assert.deepEqual(keys,new Set(w.seeds.flatMap(seed=>(scope==="all"?w.normal:[choice.work]).map(t=>seed+"-"+t))))
    const release=p.start+2+(scope==="all"?18:choice.work)
    assert.equal(p.by,release)
    if(fail){
      assert.equal(p.eligible,false)
      assert.equal(p.maxCost,null)
      assert.equal(p.worstEnd,null)
      continue
    }
    const service=Math.min(...early),extra=Math.max(...deltas)
    assert.equal(service,p.minOnTime)
    assert.equal(extra,p.maxCost)
    assert.equal(p.worstEnd,Math.max(...ends))
    const qualified=release<=terms.by&&service>=terms.minimum
    assert.equal(p.eligible,qualified)
    if(qualified)best.push({p,key:[...(aim==="service"?[-service,extra]:[extra,-service]),Math.max(...ends),p.start,p.mask]})
  }
  const winners=best.reduce((a,t)=>a.filter(item=>item.key[0]<=t.key[0]),best)
  const floor=winners.reduce((a,t)=>a.filter(item=>item.key[1]<=t.key[1]),winners)
  const fastest=floor.reduce((a,t)=>a.filter(item=>item.key[2]<=t.key[2]),floor)
  // choices themselves are chronological, with mask ascending at equal start.
  assert.equal(result.best,fastest[0]?.p??null)
  assert.equal(result.feasible.length,best.length)
  assert.equal(result.choices.length,256)
  return result
}
function specific(grid){
  const a=evaluate(grid,base)
  const pick=mask=>a.current(a.plans[mask])
  const c=(mask,id)=>pick(mask).arm.state.journeys.find(c=>c.id===id)
  const missed=mask=>pick(mask).arm.state.journeys.flatMap(c=>c.attempts.filter(k=>k.miss))
  assert.equal(a.feasible.length,84)
  assert.deepEqual(signature(a.best),[22,5,19,3945,42])
  assert.deepEqual(signature(a.here),[15,3,8,33429,35])
  assert.deepEqual(signature(a.selected),[15,0,6,null,35])
  const {result:r}=a
  assert.deepEqual([r.onTime,r.late,r.missing,r.misses,r.rebooked,r.total],[8,9,2,11,9,null])
  assert.deepEqual(c(0,7).attempts[0].miss.blocked,{train:5,owners:[1,8,18,19]})
  assert.deepEqual(c(0,7).visits.map(v=>v.train),[1])
  assert.deepEqual([pick(1).onTime,pick(1).missing],[10,2])
  assert.equal(pick(2).missing,0)
  assert.deepEqual(missed(3).map(a=>a.train),[9,9,9,9,9])
  assert.equal(pick(7).misses,3)
  assert.equal(c(8,7).arrival,null)
  assert.deepEqual(c(8,7).visits.map(v=>v.train),[1,7])
  assert.deepEqual(c(8,7).attempts[0].miss.replace,[7,11])
  assert.equal(c(8,7).attempts.at(-1).miss.ready-s.tick(232),165930)
  assert.equal(pick(8).reserve,2500)
  const options=terms=>evaluate(grid,{...base,terms:{...defaults,...terms}})
  const tight=options({minimum:19,by:41})
  assert.equal(tight.best,null)
  assert.equal(tight.ceiling.minOnTime,16)
  assert.equal(tight.first.by,42)
  assert.equal(options({minimum:19,by:42}).best.start,22)
  assert.equal(options({by:0}).ceiling,null)
  assert.equal(options({minimum:19}).feasible.length,4)
  assert.equal(options({team:100000}).best.maxCost,293445)
  assert.deepEqual(signature(evaluate(grid,{...base,aim:"cost"}).best),[22,0,16,1479,42])
  const pair=evaluate(grid,{...base,scope:"pair"})
  assert.equal(pair.feasible.length,158)
  assert.deepEqual(signature(pair.best),[22,5,19,3187,32])
  assert.deepEqual(pricing.limiting(a.best,"cost"),{seed:"42",work:18,mask:5,start:22})
  deny("incomplete plan wins",()=>pricing.limiting(a.selected,"cost"),/incomplete/)
  const cheap={...defaults,loaded:0,empty:0,team:0,diesel:0,slot:0}
  assert.equal(value(r.arm,cheap).total,null)
  assert.ok(!evaluate(grid,{...base,terms:cheap,aim:"cost"}).selected.eligible)
  console.log("Central at 15 · 11 misses, 9 replacements, 2 held. At 22 · P5 keeps 19/19 on six days.")
}
function recipes(grid){
  const block=data().blocks[grid.site]
  const choice={...base,site:grid.site}
  const saved=recipe(grid,choice,7,block.sha256)
  const reverse=obj=>Object.fromEntries(Object.entries(obj).reverse())
  const reordered={...reverse(choice),terms:reverse(choice.terms)}
  assert.equal(JSON.stringify(recipe(grid,reordered,7,block.sha256)),JSON.stringify(saved))
  const restored=restore(grid,JSON.parse(JSON.stringify(saved)),block.sha256)
  assert.deepEqual(restored,{choice,focus:7})
  if(grid.site!=="central")return
  for(const [label,change] of [
    ["noncanonical order",r=>r.choice=reverse(r.choice)],
    ["different site",r=>r.choice.site="east"],
    ["different duration",r=>r.choice.work=400],
    ["altered edition",r=>r.edition="BDX-0105"],
    ["removed car",r=>r.service.cars.pop()],
    ["different commitment",r=>r.native.checkpoint="d".repeat(64)],
    ["fabricated delivery",r=>r.service.cars[6].arrival_ms=s.horizon],
    ["fabricated winner",r=>r.decision.best.max_cost_cents=-1],
    ["missing mask",r=>{r.choice.mask=undefined}],
    ["inflated estimate",r=>r.estimated_cents=170],
    ["different policy",r=>r.choice.mask=15],
    ["out of range car",r=>r.focus=20],
    ["unpriced day",r=>r.choice.scope="some"],
    ["invented terms",r=>r.choice.terms.guaranteed=1],
    ["different source",r=>r.source_sha256="c".repeat(64)]
  ])deny(label,()=>restore(grid,alter(saved,change),block.sha256),/changed|Unknown|Wrong|current/)
  for(const [name,[,lo,hi]] of Object.entries(limits))for(const n of [NaN,"",lo-.01,lo-1,hi+1,hi-.5]){
    const bad={...choice,terms:{...choice.terms,[name]:n}}
    assert.throws(()=>pricing.valid(bad),/Expected/)
  }
  for(const [num,den,want] of [[5,2,2],[7,2,4],[500,1000,0],[1500,1000,2],
    [5999999,3600000,2],[9000001,3600000,3]])assert.equal(b.round(num,den),want)
  console.log("verified plans recomputed, all seven limits checked, half-even cases checked")
}
function refusal(grid){
  const p={...base,site:"all",start:45,work:18,seed:"7",mask:15,terms:{...defaults,by:120}}
  const result=evaluate(grid,p)
  const {selected,result:r}=result
  assert.equal(r.arm.entry.refusal,"boarding")
  assert.ok(selected.refused>=1)
  assert.equal(r.total,null)
  assert.equal(selected.maxCost,null)
  assert.equal(selected.minOnTime,null)
  assert.equal(selected.eligible,false)
  const pin=data().blocks.all.sha256
  const saved=recipe(grid,p,7,pin)
  assert.equal(saved.service,null)
  assert.equal(saved.estimated_cents,null)
  assert.deepEqual(restore(grid,saved,pin),{choice:p,focus:7})
  console.log("refused job preserved, all its outcomes absent, excluded even with a relaxed deadline")
}
function contrasts(grid){
  let pairs=0,refused=0
  for(const arm of grid.rows.values()){
    const {seed,start,mask,work}=arm.entry
    if(start===null)continue
    for(const bit of [1,2,4,8]){
      if(bit&mask)continue
      const alt=b.item(grid,seed,start,work,mask+bit)
      const l=value(arm,defaults),r=value(alt,defaults)
      const forward=pricing.contrast(l,r,bit),back=pricing.contrast(r,l,bit)
      pairs++
      if(!alt.state||!arm.state){
        assert.equal(forward,null)
        assert.equal(back,null)
        refused++
        continue
      }
      const keys=forward.changed
      assert.deepEqual(keys.earlier,back.changed.later)
      assert.deepEqual(keys.later,back.changed.earlier)
      assert.deepEqual(keys.restored,back.changed.lost)
      assert.deepEqual(keys.lost,back.changed.restored)
      assert.deepEqual(keys.unchanged,back.changed.unchanged)
      assert.equal(keys.lost.length-keys.restored.length,r.missing-l.missing)
      assert.deepEqual(Object.values(keys).flat().sort((x,y)=>x-y),Array.from({length:19},(_,i)=>i+1))
      assert.equal(forward.missedBefore.reduce((x,y)=>x+y),l.misses)
      assert.equal(forward.missedAfter.reduce((x,y)=>x+y),r.misses)
      assert.equal(forward.deltaCents,l.missing||r.missing?null:r.total-l.total)
    }
  }
  assert.equal(pairs,3072)
  console.log(grid.site,pairs,"single-option pairs in both directions,",refused,"unavailable")
  if(grid.site!=="central")return
  const price=(mask,start=15)=>value(b.item(grid,"42",start,8,mask),defaults)
  const space=pricing.contrast(price(0),price(8),8)
  assert.deepEqual(space.missedAfter,[4,7,1])
  assert.deepEqual(space.changed.restored,[6])
  assert.deepEqual(space.changed.later,[2,3,4,5,12,13,14])
  const extra=pricing.contrast(price(8),price(12),4)
  assert.deepEqual(extra.changed.restored,[7])
  assert.equal(extra.deltaCents,null)
  assert.equal(pricing.contrast(price(3),price(7),4).deltaCents,-7931)
  deny("two interventions",()=>pricing.contrast(price(3),price(0),3),/one change/)
  deny("different start",()=>pricing.contrast(price(0),price(8,22),8),/one change/)
  const changed=price(8)
  changed.arm={...changed.arm,state:alter(changed.arm.state,x=>x.journeys[9].due++)}
  deny("different customer promise",()=>pricing.contrast(price(0),changed,8),/demand/)
}
function siteTests(site){
  const grid=book(site)
  contrasts(grid)
  recipes(grid)
  if(site==="central")specific(grid)
  if(site==="all")refusal(grid)
  const first=allChoices(grid,defaults,"all","service")
  allChoices(grid,defaults,"all","cost")
  allChoices(grid,{...defaults,by:31,minimum:8,diesel:73,loaded:900,empty:710,team:0,slot:80},"pair","cost")
  allChoices(grid,{...defaults,by:120,minimum:0,team:100000,loaded:100000,slot:50000,diesel:1000},"all","service")
  console.log(site,"default",first.feasible.length,"eligible, best",signature(first.best))
}
if(require.main===module){
  for(const site of Object.keys(w.sites))siteTests(site)
  console.log("5 sites × 4 objectives and rate sets × 256 plans · independent integer cost, policy and eligibility checks")
}
