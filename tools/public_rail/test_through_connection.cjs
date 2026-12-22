const assert=require("node:assert/strict")
const work=require("./work_book.js")
const spec=require("./through_scenarios.js")
const {item,tables}=require("./through_book.js")
const {book,deny,alter,data}=require("./test_through_freight.cjs")
const {match,analyze,compare}=require("./through_connection.js")

function central(grid){
  const get=mask=>item(grid,"42",15,8,mask)
  const a=get(8),b=get(12)
  const {attempts}=analyze(a,7)
  assert.equal(attempts.length,3)
  assert.equal(attempts[1].ready,attempts[0].ready+8*work.minute+1)
  const m=attempts[2],other=match(a,b,m)
  assert.equal(m.outgoing,11)
  assert.equal(m.margin,-165930)
  assert.equal(m.waiting,1255000)
  assert.deepEqual(m.teams[0].map(x=>x.car),[2,3,4,5,6])
  assert.equal(m.arrival,null)
  assert.equal(other.status,"matched")
  assert.equal(other.alternative.margin,565070)
  assert.equal(other.alternative.waiting,524000)
  assert.equal(other.alternative.arrival,40558997)
  assert.equal(other.gain,731000)
  assert.deepEqual(other.impact,{close:0,tail:0,waiting:731000,handling:0,standardWait:0,reportWait:0})
  const cut=other.alternative.teams[1].at(-1)
  assert.equal(cut.car,6)
  assert.equal(cut.last-cut.first,33000)
  assert.ok(cut.last<cut.done)
  assert.equal(match(a,get(0),m).status,"absent")
  assert.equal(match(b,a,other.alternative).gain,-other.gain)
  deny("unmatched car",()=>compare(m,analyze(b,6).attempts.at(-1)),/Different/)
  deny("different transfer",()=>compare(m,attempts[0]),/Different/)
  deny("wrong day",()=>match(a,item(grid,"7",15,8,12),m),/matched/)
  deny("multiple options changed",()=>match(a,get(7),m),/matched/)
  deny("different job",()=>match(a,item(grid,"42",15,3,12),m),/matched/)
  deny("fabricated gain",()=>compare(m,{...other.alternative,margin:m.margin}),/explain/)
  const mutate=f=>({...a,state:alter(a.state,state=>f(state.journeys[1].visits[1]))})
  deny("one missing millisecond",()=>analyze(mutate(v=>v.start++),7),/Gap/)
  deny("one double-counted millisecond",()=>analyze(mutate(v=>v.done++),7),/overlap/)
  deny("unstaffed task",()=>analyze(mutate(v=>v.server++),7),/Unstaffed/)
  console.log("At Junction, two teams gain 731 seconds. The last 33 seconds on the other team count once.")
}
function verify(sites){
  const counts={days:0,connections:0,segments:0,matched:0,absent:0,refused:0}
  for(const [i,site] of sites.entries()){
    const grid=book(site)
    if(site==="central")central(grid)
    for(const arm of grid.rows.values()){
      const {seed,start,work:job,mask}=arm.entry
      if(!arm.state||start===null&&i)continue
      counts.days++
      const table=tables[mask]
      const others=[1,2,4,8].map(bit=>item(grid,seed,start,job,mask^bit))
      if(start!==null)others.push(item(grid,seed,null,null,mask))
      for(const id of spec.cars){
        const {attempts,car}=analyze(arm,id)
        for(const [j,m] of attempts.entries()){
          counts.connections++
          const a=car.attempts[j]
          assert.equal(m.outgoing,a.train)
          assert.equal(m.made,!a.miss)
          assert.equal(m.margin,table[a.train-1].cut-m.ready)
          assert.equal(m.waiting,m.visit.start-arm.state.trains[m.incoming-1].tail)
          for(const [k,lane] of m.teams.entries()){
            let busy=0
            for(const segment of lane){
              const c=arm.state.journeys.find(c=>c.id===segment.car)
              const v=c.visits.find(v=>v.train===segment.train)
              assert.equal(table[v.train-1].to,m.yard)
              assert.equal(v.server,k)
              assert.equal(segment.first,Math.max(v.start,m.tail))
              assert.equal(segment.last,Math.min(v.done,m.visit.start))
              busy+=segment.last-segment.first
              counts.segments++
            }
            assert.equal(busy,m.waiting)
          }
          for(const other of others){
            const r=match(arm,other,m)
            const c=other.state?.journeys.find(c=>c.id===id)
            const alt=c?.attempts.find(a=>a.train===m.outgoing)
            counts[r.status]++
            assert.equal(r.status,!c?"refused":!alt?"absent":"matched")
            if(alt){
              assert.equal(r.alternative.made,!alt.miss)
              const d=r.alternative
              const from=m.close-m.ready,to=d.close-d.ready
              assert.equal(r.gain,to-from)
              assert.equal(r.impact.waiting,m.waiting-d.waiting)
              assert.equal(r.impact.tail,m.tail-d.tail)
            }
          }
        }
      }
    }
    console.log(site,"cumulative",counts)
  }
  return counts
}
if(require.main===module){
  const counts=verify(Object.keys(work.sites))
  const {stats}=data()
  assert.equal(counts.days,stats.completed)
  // Every post-inbound terminal job required one actual boarding.
  assert.equal(counts.connections,stats.handled-19*stats.completed+stats.misses)
  assert.ok(counts.refused>0&&counts.absent>0&&counts.matched>0)
}
