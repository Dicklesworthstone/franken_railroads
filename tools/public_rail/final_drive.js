// The final drive's sizes: the solver's tooth counts and centres, and the module that fits them. No drawing
// in here, so the solver thread can read it. Metres; `z` is the middle of the gears along the axle.
import teeth from "./gear_teeth.json"

export const FINAL={teeth:teeth.teeth,module_m:teeth.module_m,pressure_deg:teeth.pressure_deg,face_m:teeth.face_m,centers_m:teeth.centers_m,z:.52}
/** Where each gear's rim ends and its shaft or web begins. */
export const RIM={pinion:.046,bull:.3}
/** The motor's mass (GE's 5GEB20 and 5GEB22 AC motors weigh 2,812 and 2,948 kg), and where its middle and its
 * nose are from the axle's centre. Its shape is drawn to fit, not from a maker's drawing. */
export const MOTOR={kg:2900,radius_m:.28,long_m:.7,x:-FINAL.centers_m,z:-.15,nose_x:-FINAL.centers_m-.37}
/** The two tapered roller bearings that hang it on the axle: where they are along it, the radii of the inner
 * race, the rollers' circle, a roller and the outer race, and the rollers' tilt. Estimates, sized to fit the axle.
 * The rollers' axes and both races meet at one point on the axle's centre line. */
export const HANGER={at:[-.427,.275],cone:.119,pitch:.1312,roller:.0122,cup:.1434,long:.05,count:31,tilt:.21,clearance_m:6e-5}
