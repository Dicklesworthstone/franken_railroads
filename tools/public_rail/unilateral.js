// BDX-0098. Independent compliant stops on the same rolling wheelset.
// A signed compression includes static indentation. Negative means open.
// Integrate the spring by a potential secant, including partially loaded
// intervals. The dashpot acts only over the compressed part of the stroke.
// Clipping the *sum* on unloading prevents tension. Charge only the actual
// difference from conservative work as loss, including on clipped steps.
function supportForce(x,y,k,c,h){
  const a=Math.max(0,x),b=Math.max(0,y)
  const elastic=x>=0&&y>=0 ? .5*k*(x+y) : a===b ? 0 : .5*k*(b*b-a*a)/(y-x)
  return Math.max(0,elastic+c*(b-a)/h)
}
const vector=()=>new Float64Array(12)
const potential=(x,k)=>.5*k*Math.max(0,x)**2
const heave=[0,2,4,6,7,8,9,10,11]

// a.mid and a.roll.mid initially contain the free midpoint velocities
// (internal links and pitch forcing, no rails). At each iteration apply
// the wheel impulses through the same factored mass matrices. Converge
// both channels before offering the reactions to the longitudinal solve.
class WheelSupports{
  constructor(a,system,roll,report,backsolve){
    this.a=a
    this.system=system
    this.roll=roll
    this.report=report
    this.backsolve=backsolve
    this.mass=heave.reduce((total,i)=>total+system.M[i],0)
    this.free=vector()
    this.freeRoll=vector()
    this.compression=vector()
    this.next=vector()
    this.force=vector()
    this.open=Array(12).fill(null)
    this.reload=Array(12).fill(null)
    this.reading=Array(12).fill(null)
    this.stats=a.stats.support={preload_N:null,rail_work_J:0,preload_work_J:0,gravity_change_work_J:0,
      spring_change_J:0,damping_J:0,residual_J:0,peak_residual_J:0,peak_force_error_N:0}
  }

  solve(){
    const {a,system,roll,free,freeRoll,force,next,compression,stats}=this
    const {dt:h,arm}=system,r=a.roll
    const {stiffness_N_m:k,damping_Ns_m:c}=this.report
    const weight=a.u.normal/12
    // The initial grade fixes a reference indentation. Later changes in
    // weight projection do work, never silently reset the springs.
    if(stats.preload_N===null){
      stats.preload_N=weight
      compression.fill(weight/k)
      force.fill(weight)
    }
    const rest=stats.preload_N/k
    // The initial internal spring loads support the deck and trucks.
    // A change in projected gravity acts separately on every moving mass.
    this.deltaG=(stats.preload_N*12-a.u.normal)/this.mass
    free.set(a.mid)
    freeRoll.set(r.mid)
    for(let iteration=0;iteration<32;iteration++){
      a.mid.fill(0)
      r.mid.fill(0)
      for(const i of heave)a.mid[i]=.5*h*system.M[i]*this.deltaG
      for(let j=0;j<6;j++){
        const l=force[2*j],right=force[2*j+1]
        a.mid[6+j]+=.5*h*(l+right-2*stats.preload_N)
        r.mid[3+j]=.5*h*arm*(right-l)
      }
      this.backsolve(system,a.mid)
      this.backsolve(roll,r.mid)
      for(let i=0;i<12;i++)a.mid[i]+=free[i]
      for(let i=0;i<9;i++)r.mid[i]+=freeRoll[i]
      let error=0
      for(let j=0;j<6;j++){
        const mean=rest+a.next[j]-(a.q[6+j]+h*a.mid[6+j])
        const difference=r.next[j]-arm*(r.q[3+j]+h*r.mid[3+j])
        for(let i=2*j;i<2*j+2;i++){
          next[i]=mean+(i%2?difference:-difference)
          const f=supportForce(compression[i],next[i],k,c,h)
          error=Math.max(error,Math.abs(force[i]-f))
          force[i]=f
        }
        a.normal[j]=force[2*j]+force[2*j+1]
        r.normal[j]=force[2*j+1]-force[2*j]
      }
      if(error<=1e-7){
        this.error=error
        return
      }
    }
    throw Error("Wheel support impulse did not converge")
  }

  work(){
    const {a,system:{dt:h,arm}}=this
    this.railWork=0
    this.gravityWork=0
    for(const i of heave)this.gravityWork+=h*this.system.M[i]*this.deltaG*a.mid[i]
    a.work+=this.gravityWork
    for(let j=0;j<6;j++){
      // Transfer work to the two internal blocks, cancelling when
      // computing the combined balance with the contact stored energy.
      a.work+=h*a.mid[6+j]*(a.normal[j]-2*this.stats.preload_N)
      a.roll.work+=h*arm*a.roll.mid[3+j]*a.roll.normal[j]
      this.railWork+=a.normal[j]*(a.next[j]-a.rail[j])+
        a.roll.normal[j]*(a.roll.next[j]-a.roll.rail[j])
    }
  }

  // Only advance() publishes an event. Tentative forces can still be
  // rejected by the train integrator after all vertical solves succeed.
  advance(step){
    const {a,stats:s,report,system:{dt:h},next,compression,force}=this
    const k=report.stiffness_N_m
    s.rail_work_J+=this.railWork
    s.gravity_change_work_J+=this.gravityWork
    s.peak_force_error_N=Math.max(s.peak_force_error_N,this.error)
    let stored=0
    for(let i=0;i<12;i++){
      const j=i>>1,sign=i%2?1:-1,x=compression[i],y=next[i]
      const dz=h*a.mid[6+j]
      const change=potential(y,k)-potential(x,k)
      s.preload_work_J-=s.preload_N*dz
      s.damping_J+=force[i]*(y-x)-change
      stored+=potential(y,k)-potential(s.preload_N/k,k)
      if(force[i]===0)report.zero_force_steps++
      let until=step*h
      this.reading[i]=null
      if(y<0){
        report.open_steps++
        if(x>=0){
          until=(step-1+x/(x-y))*h
          const event={unit:a.u.i+1,slot:a.u.slot+1,axle:j+1,side:sign>0?"right":"left",
            open_step:step,open_s:until,peak_gap_m:0,peak_s:null,
            return_step:null,return_s:null,duration_s:null,closing_mps:null,
            return_step_Ns:null,reload_Ns:null,sampled_50Hz:false}
          this.open[i]=event
          report.events.push(event)
        }
        const e=this.open[i]
        if(-y>e.peak_gap_m){
          e.peak_gap_m=-y
          e.peak_s=step*h
        }
        if(step%Math.round(.02/h)===0)e.sampled_50Hz=true
      }else if(x<0){
        const e=this.open[i]
        e.return_step=step
        e.return_s=(step-1+x/(x-y))*h
        e.duration_s=e.return_s-e.open_s
        e.closing_mps=(y-x)/h
        e.return_step_Ns=h*force[i]
        this.reload[i]={event:e,impulse:0}
        this.open[i]=null
      }
      // Charge the closing step's full impulse. Only its compressed part
      // contributed. Prorate the last bin over its contacting duration,
      // including a reopening in the same bin as the end of the window.
      const pulse=this.reload[i]
      if(pulse){
        const e=pulse.event,end=e.return_s+report.reload_s
        const start=Math.max((step-1)*h,e.return_s)
        const fraction=end>=until?1:(end-start)/(until-start)
        const step_Ns=force[i]*h*fraction
        pulse.impulse+=step_Ns
        this.reading[i]={return_step:e.return_step,step,through_s:Math.min(until,end),
          mean_N:force[i],step_Ns,total_Ns:pulse.impulse}
        if(until>=end)e.reload_Ns=pulse.impulse
        if(until>=end||y<0)this.reload[i]=null
      }
    }
    compression.set(next)
    s.spring_change_J=stored
    const b=a.stats,r=b.roll
    s.residual_J=s.rail_work_J+s.preload_work_J+s.gravity_change_work_J+b.pitch_J-
      (b.energy_J+r.energy_J+stored+b.loss_J+r.loss_J+s.damping_J)
    s.peak_residual_J=Math.max(s.peak_residual_J,Math.abs(s.residual_J))
  }
}
module.exports={WheelSupports,supportForce}
