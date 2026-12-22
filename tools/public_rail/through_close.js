// An isolated live-run boundary experiment. The three inputs per seed
// differ only in the first car's initial service time, never in demand.
const {expect,minute,seeds}=require("./work_book.js")
const spec=require("./through_scenarios.js")
const {boarded}=require("./through_book.js")
const offsets=[-1,0,1]
const {cut,depart}=spec.services(0)[2]
const steps=["Before close","At close","One ms later","E1 departs","Before report","Report horizon","End of day"]
function points(offset){
  const receipt=cut+8*minute+Math.max(0,offset)
  return [cut-1,cut,cut+1,depart,receipt-1,receipt,spec.horizon]
}
function one(control,offset){
  expect(offsets.includes(offset),"No such cutoff observation")
  const start=spec.zero+control.trains[0].tailMs
  const scenario=spec.scenario(control,null,0)
  const job=scenario.physical.jobs[0]
  expect(job.car===1&&job.yard===2&&job.train==="east"&&start<cut-1,"Wrong test car or terminal")
  job.duration_ms=cut-start+offset
  return scenario
}
const key=(seed,offset)=>"s"+seed+"-"+["early","equal","late"][offset+1]
function validate(entries,controls){
  const sha=x=>typeof x==="string"&&/^[a-f0-9]{64}$/.test(x)
  const map=new Map(),inputs=new Set()
  for(const e of entries){
    const {seed,offset,shots}=e,id=key(seed,offset)
    expect(seeds.includes(seed)&&offsets.includes(offset)&&!map.has(id)&&
      sha(e.input)&&!inputs.has(e.input)&&shots.length===steps.length,"Wrong or repeated cutoff group")
    inputs.add(e.input)
    const start=spec.zero+controls.get(seed).trains[0].tailMs
    const available=cut+offset,made=boarded(available,cut,true)
    const times=points(offset),report=times[5]
    for(const [i,s] of shots.entries()){
      const until=times[i],known=until>=report&&!made
      expect(s.at===until&&sha(s.output)&&sha(s.checkpoint)&&
        s.ready===(until>=available?available:null)&&s.start===(s.ready?start:null)&&
        s.close===(until>=cut?(made?"eligible":"missed"):null)&&
        s.departed===(until>=depart)&&s.carried===(s.departed&&made)&&
        s.report===(known?report:null)&&s.revision===Number(known),
        "Backdated cutoff, departure or replacement")
      expect(s.route.join()===(known?"5,10":"1,3,9"),"Unexpected booked suffix")
      if(until===spec.horizon)expect(s.arrival!==null&&s.arrival<until&&
        s.status===(s.arrival<=spec.tick(148)?"arrived_on_time":"arrived_late"),
        "Missing boundary arrival")
      else expect(s.arrival===null&&s.status==="awaiting_arrival","Arrival leaked into the prefix")
    }
    expect(e.resume===shots.at(-1).output&&sha(e.prefix),"Resume did not reproduce final bytes")
    map.set(id,e)
  }
  expect(map.size===seeds.length*offsets.length,"Incomplete cutoff study")
  return map
}
module.exports={offsets,steps,cut,depart,one,key,points,validate}
