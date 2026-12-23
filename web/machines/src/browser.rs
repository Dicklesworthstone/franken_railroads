//! What JavaScript sees. When the solver refuses, its own words arrive as a thrown error.

use crate::{bearing, gears, tooth};
use wasm_bindgen::prelude::*;

fn numbers<const N: usize>(given: &[f64]) -> Result<[f64; N], JsError> {
    given.try_into().map_err(|_| {
        JsError::new(&format!(
            "Expected {N} numbers and was given {}",
            given.len()
        ))
    })
}
fn thrown(e: String) -> JsError {
    JsError::new(&e)
}

#[wasm_bindgen]
pub struct GearPair(gears::Gears);

#[wasm_bindgen]
impl GearPair {
    /// `sizes` is module, pressure angle in degrees, both profile shifts, face width and free play.
    #[wasm_bindgen(constructor)]
    pub fn new(
        pinion_teeth: usize,
        wheel_teeth: usize,
        sizes: &[f64],
    ) -> Result<GearPair, JsError> {
        let [
            module_m,
            pressure_deg,
            pinion_shift,
            wheel_shift,
            face_m,
            backlash_m,
        ] = numbers(sizes)?;
        let order = gears::Order {
            pinion_teeth,
            wheel_teeth,
            module_m,
            pressure_deg,
            pinion_shift,
            wheel_shift,
            face_m,
            backlash_m,
        };
        gears::Gears::new(order).map(GearPair).map_err(thrown)
    }
    /// Closed outline, x and y in turn, with a tooth centred on angle 0.
    pub fn outline(&self, wheel: bool, flank: usize, fillet: usize) -> Result<Vec<f64>, JsError> {
        self.0.outline(wheel, flank, fillet).map_err(thrown)
    }
    /// Five numbers for each pair in contact: x, y, newtons, how far through its engagement it is, and
    /// the pinion's tooth.
    pub fn contacts(&self, angle: f64, torque_nm: f64) -> Vec<f64> {
        let found = self.0.contacts(angle, torque_nm);
        found
            .iter()
            .flat_map(|c| [c.at[0], c.at[1], c.load_n, c.through, f64::from(c.tooth)])
            .collect()
    }
    /// Stress in one gear's teeth for one newton per metre of face at `places` along the flank.
    /// `cells` counts them across a tooth, up its fillet, up its flank and down through the rim.
    /// Only the places from `from` up to `to` are solved, so that threads can share them out.
    pub fn stress(
        &self,
        wheel: bool,
        cells: &[u32],
        inner_m: f64,
        places: usize,
        from: usize,
        to: usize,
    ) -> Result<ToothStress, JsError> {
        let &[across, fillet, flank, down] = cells else {
            return Err(JsError::new("Expected 4 cell counts"));
        };
        let [across, fillet, flank, down] = [across, fillet, flank, down].map(|n| n as usize);
        let grid = tooth::Grid {
            across,
            fillet,
            flank,
            down,
            inner_m,
            places,
        };
        self.0
            .tooth_fields(wheel, grid, from..to)
            .map(ToothStress)
            .map_err(thrown)
    }
    #[wasm_bindgen(getter)]
    pub fn centers_m(&self) -> f64 {
        self.0.mesh.working_center_distance_m
    }
    #[wasm_bindgen(getter)]
    pub fn contact_ratio(&self) -> f64 {
        self.0.mesh.transverse_contact_ratio
    }
}

#[wasm_bindgen]
pub struct ToothStress(tooth::Fields);

#[wasm_bindgen]
impl ToothStress {
    #[wasm_bindgen(getter)]
    pub fn columns(&self) -> usize {
        self.0.columns
    }
    #[wasm_bindgen(getter)]
    pub fn rows(&self) -> usize {
        self.0.rows
    }
    #[wasm_bindgen(getter)]
    pub fn floor(&self) -> usize {
        self.0.floor
    }
    #[wasm_bindgen(getter)]
    pub fn nodes(&self) -> Vec<f64> {
        self.0.nodes.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn stress(&self) -> Vec<f32> {
        self.0.stress.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn unbalanced(&self) -> f64 {
        self.0.unbalanced
    }
}

/// Newtons on every roller of one row. `row` is pitch diameter, roller diameter, roller length,
/// cone angle in degrees, clearance and load rating.
#[wasm_bindgen]
pub fn roller_loads(rollers: usize, row: &[f64], radial_n: f64) -> Result<Vec<f64>, JsError> {
    let [pitch_m, roller_m, length_m, cone_deg, clearance_m, rating_n] = numbers(row)?;
    let row = bearing::Row {
        rollers,
        pitch_m,
        roller_m,
        length_m,
        cone_deg,
        clearance_m,
        rating_n,
    };
    bearing::loads(row, radial_n).map_err(thrown)
}
