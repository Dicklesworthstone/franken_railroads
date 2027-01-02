//! BD-0041.5. The Cab already has both Roadbed and Rule Book, so it can
//! exercise their shared schema without adding an edge in either direction.
//! Only the filing is an observation. No synthetic ruling goes into storage.
#[path = "net_m0_rights/canada.rs"]
mod canada;
#[path = "net_m0_rights/manifest.rs"]
mod manifest;
#[path = "net_m0_rights/parity.rs"]
mod parity;
#[path = "net_m0_rights/queries.rs"]
mod queries;
#[path = "net_m0_rights/railway.rs"]
mod railway;
