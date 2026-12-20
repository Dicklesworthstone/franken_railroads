// BDX-0090. Translational reduction of FrankenSim fs-time
// lie/gyrostat/rotors/backlash.rs, BacklashCoupling::effort, ratio 1.
// Positive force pulls the trailing body forward. Negative force is buff.
// This is an effective link, not a manufacturer load/unload curve.
const {forces,pound}=require("./traction.js")
const {source,revision}=require("./gear_reference.json")

const reference={
  url:"https://www.wabteccorp.com/freight-car/end-of-car-systems/draft-gears/mark-50",
  sha256:"6f410c884409896399b5f2815666d48780384643f8c8f5d6459be4fd52699e54",
  travel_in:3.25,rated_ft_lbf:38940
}
const travel=2*reference.travel_in*.0254
const scale_J=2*reference.rated_ft_lbf*.3048*pound*9.80665
function settings(options={}){
  const {slack_m=.012,damping_Ns_m=640000,stiffness_factor=1}=options
  if(![slack_m,damping_Ns_m,stiffness_factor].every(Number.isFinite)||
    slack_m<0||slack_m>.05||damping_Ns_m<0||damping_Ns_m>2e6||
    stiffness_factor<.5||stiffness_factor>2)throw RangeError("Invalid coupling assumptions")
  return {slack_m,half_gap_m:slack_m/2,damping_Ns_m,stiffness_factor,
    stiffness_N_m:stiffness_factor*2*scale_J/travel**2,travel_m:travel,
    scale_J,reference,source,revision,force_validation:null,
    assumption:"Centered slack. Two identical ends in series. Rated capacity sets an energy scale only. Compression damping only while loading either flank. No hard stop or failure model."}
}

// Potential secant over the engaged part of the step, including transitions
// across zero, plus the path-averaged loading dashpot. Never difference two
// large energies to recover the force from a small displacement.
function effort(g,x,dx,dt,out={}){
  const k=g.stiffness_N_m,h=g.half_gap_m
  let f=0,d=0
  for(let sign=-1;sign<=1;sign+=2){
    const a=sign*x-h,delta=sign*dx,b=a+delta
    if(a<=0&&b<=0)continue
    const compressed=a>=0&&b>=0
    const u=compressed?delta:Math.max(0,b)-Math.max(0,a)
    f+=compressed?sign*k*(a+.5*delta):.5*k*(Math.max(0,a)+Math.max(0,b))*u/dx
    if(u>0)d+=sign*g.damping_Ns_m*u/dt
  }
  out.mean=f+d
  out.loss=d*dx
  out.stroke=Math.sign(x+dx)*Math.max(0,Math.abs(x+dx)-h)
  out.stored=.5*k*out.stroke**2
  return out
}

class Chain{
  constructor(options,units,order,p,mass,origin,grades){
    this.gear=settings(options)
    this.bodies=[]
    this.links=[]
    this.origin=origin
    this.peak={draft_N:0,buff_N:0,stroke_m:0,draft_link:null,buff_link:null,draft_s:null,buff_s:null}
    for(const {unit,kg,length,offset} of order){
      const b={kg,offset,length,v:p.mph*.44704,distance:0,draw:0,section:0,air_N:0}
      if(unit!==null)units[unit].body=b
      if(this.bodies.length)this.links.push({x:0,force:0,stroke:0,stored:0,loss:0})
      this.bodies.push(b)
    }
    const total=this.bodies.reduce((n,b)=>n+b.kg,0)
    if(Math.abs(total-mass)>1e-6)throw Error("Body mass mismatch")
    this.loads=grades.map(([s,grade])=>{
      const load=forces(1,grade,p.rolling)
      return [s,load.gravity+load.resistance]
    })
  }
  kinetic(){
    let energy=0
    for(const b of this.bodies)energy+=.5*b.kg*b.v*b.v
    return energy
  }
  sample(){
    return {distance_m:this.bodies.map(b=>b.distance),speed_mps:this.bodies.map(b=>b.v),
      force_N:this.links.map(l=>l.force),stroke_m:this.links.map(l=>l.stroke)}
  }
  // Fixed point in all midpoint velocities. Update wheel reactions and
  // opposing drawbar impulses together. Refuse an unresolved step.
  solve(dt,contact){
    const {bodies,links,gear,loads}=this
    for(const b of bodies){
      const station=this.origin+b.distance-b.offset-b.length/2
      while(b.section+1<loads.length&&loads[b.section+1][0]<=station)b.section++
      b.drag=b.kg*loads[b.section][1]
      b.mid=b.v
    }
    for(let pass=0;pass<24;pass++){
      for(const b of bodies)b.net=-b.drag-b.air_N
      contact()
      for(let j=0;j<links.length;j++){
        const a=bodies[j],b=bodies[j+1],link=links[j]
        link.dx=(a.mid-b.mid)*dt
        effort(gear,link.x,link.dx,dt,link)
        a.net-=link.mean
        b.net+=link.mean
      }
      let error=0
      for(const b of bodies){
        b.accel=b.net/b.kg
        const mid=b.v+.5*dt*b.accel
        error=Math.max(error,Math.abs(b.mid-mid))
        b.mid=mid
      }
      if(error<=2e-14){
        for(const b of bodies)if(b.v+dt*b.accel<=0)return "End of forward motion"
        for(const link of links)if(Math.abs(link.stroke)>gear.travel_m)return "Draft gear travel exceeded"
        return null
      }
    }
    throw Error("Unresolved coupled impulse")
  }
  advance(dt,ledger,seconds){
    ledger.gear_stored_J=0
    for(const b of this.bodies){
      b.v+=dt*b.accel
      b.distance+=dt*b.mid
      ledger.external_J+=dt*b.drag*b.mid
      b.draw=0
    }
    this.links.forEach((l,i)=>{
      l.x+=l.dx
      l.force=l.mean
      this.bodies[i].draw+=l.force
      this.bodies[i+1].draw-=l.force
      ledger.gear_stored_J+=l.stored
      ledger.gear_loss_J+=l.loss
      if(l.force>this.peak.draft_N){
        this.peak.draft_N=l.force
        this.peak.draft_link=i+1
        this.peak.draft_s=seconds
      }
      if(-l.force>this.peak.buff_N){
        this.peak.buff_N=-l.force
        this.peak.buff_link=i+1
        this.peak.buff_s=seconds
      }
      this.peak.stroke_m=Math.max(this.peak.stroke_m,Math.abs(l.stroke))
    })
  }
}

module.exports={Chain,settings,effort}
