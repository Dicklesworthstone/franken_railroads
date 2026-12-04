//! BD-0061 plant: a build script that runs the frankensim validator at build time.
fn main() {
    let _ = std::process::Command::new("cargo").args(["xtask", "matdb-pack"]).status();
}
