// Observations here belong to isolated native inputs. Changing this view
// cannot mutate the operating day or the selected policy.
import study from "./through_close.js"
import work from "./work_book.js"
import {el,text,node,button,press,table,option,clock,duration,route,sha256,download} from "./through_dialog.js"

const names=["1 ms before","At close","1 ms after"]
const why=[
  "Only the first job has finished. E1 has yet to close in all three runs.",
  "At the same tick the close runs in yard round 0. A handling completion reaches the booking decision in round 1. Only the earlier job gets a place.",
  "All three jobs are now complete. Later readiness cannot reopen E1.",
  "E1 has left. Only one car 1 is on board across the three runs. The planner still has the original itinerary in all three.",
  "The two missed connections are awaiting a report. Each column stops one millisecond before its own report horizon.",
  "The misses reach the planner eight minutes after readiness and close. E2 and M2 replace the remaining legs. An itinerary still has to become a physical trip.",
  "The first case reaches the Mill on M1. Both other cases arrive on M2 after the original promise."
]
export function experiment(data){
  let chosen=1,map,world,version=0
  option("TestSeed",work.seeds.map(s=>[s,"Seed "+s]))
  option("Variant",study.offsets.map((v,i)=>[v,names[i]]))
  el("Variant").value="0"
  const steps=study.steps.map((label,i)=>{
    const b=button(label,()=>{chosen=i;display()})
    b.dataset.horizon=i
    el("Steps").append(b)
    return b
  })
  const selected=()=>map.get(study.key(world.model.source.seed,Number(el("Variant").value)))
  function proof(){
    version++
    const e=selected(),s=e.shots[chosen]
    text("ReadAgain","target/debug/xtask run-freight --scenario cutoff-"+study.key(e.seed,e.offset)+
      ".json --until-ms "+s.at)
    text("Proof",["Scenario SHA-256",e.input,"Native response SHA-256",s.output,
      "Native checkpoint BLAKE3",s.checkpoint,"Pre-report checkpoint SHA-256",e.prefix,
      "Resumed final response SHA-256",e.resume].join("\n"))
  }
  function display(){
    const entries=study.offsets.map(o=>map.get(study.key(world.model.source.seed,o)))
    const row=(label,show)=>[label,...entries.map(e=>show(e.shots[chosen]))]
    const pending="Pending"
    const v=table(["Car 1",...names],[
      row("Clock",s=>clock(s.at)),row("Ready",s=>s.ready?clock(s.ready):pending),
      row("E1 close",s=>s.close?node("span",s.close==="eligible"?"Eligible":"Missed",
        s.close==="eligible"?"tfGood":"tfBad"):pending),
      row("E1 carried car",s=>s.departed?s.carried?"Yes":"No":pending),
      row("Report seen",s=>s.report?clock(s.report):"—"),
      row("Itinerary",s=>route(s.route)),
      row("Revision",s=>s.revision),
      row("Mill arrival",s=>s.arrival?clock(s.arrival):pending)])
    el("Experiment").replaceChildren(v)
    text("Finding",why[chosen])
    for(const [i,b] of steps.entries())press(b,i===chosen)
    const end=entries.map(e=>e.shots.at(-1).arrival)
    el("Answer").replaceChildren(node("span","End of day · both later finishes miss the promise","kicker"),
      node("h3",duration(end[1]-end[0])+" later at the Mill"),
      node("p","Finishing one millisecond before close gives a "+clock(end[0])+" arrival. "+
        "Finishing at close gives "+clock(end[1])+". The quick Work windows estimate accepts equality. "+
        "This native run has separate close and readiness events."))
    proof()
  }
  el("Variant").onchange=proof
  el("Input").onclick=async()=>{
    const ticket=version,e=selected()
    try{
      const input=study.one(world,e.offset),bytes=new TextEncoder().encode(JSON.stringify(input)+"\n")
      work.expect(e.input===await sha256(bytes),"Different cutoff input")
      if(ticket===version)download("cutoff-"+study.key(e.seed,e.offset),bytes)
    }catch(e){
      if(ticket===version)text("ReadAgain","Download refused. "+e.message)
    }
  }
  return (controls,seed)=>{
    map=study.validate(data.cutoff,controls)
    el("TestSeed").value=seed
    el("TestSeed").onchange=()=>{
      world=controls.get(el("TestSeed").value)
      display()
    }
    el("TestSeed").onchange()
  }
}
