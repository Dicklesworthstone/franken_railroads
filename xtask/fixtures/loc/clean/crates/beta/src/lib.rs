pub mod generated;
pub mod lifted;

pub fn beta() -> u32 {
    lifted::philox() + generated::table::ROWS
}
