//! Generate Cab inputs and perform the two artifact reads for BD-0088.
#[path = "../tests/support/hos_ptc.rs"]
mod support;

use frr_regime::{
    Jurisdiction, RowId, RowLoadError,
    us::{Standing, UsBook, UsRule},
};
use serde_json::json;
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::Path,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let book = UsBook::load().map_err(|e| format!("load US readings {e:?}"))?;
    let output = match args.as_slice() {
        [action, dir] if action == "prepare" => {
            let path = Path::new(dir);
            fs::create_dir(path)?;
            fs::create_dir(path.join("blobs"))?;
            for (digest, bytes) in UsBook::blobs() {
                File::create_new(path.join("blobs").join(digest.to_string()))?.write_all(&bytes)?;
            }
            let (ev, key) = support::cut(&book, &[]);
            let archive = book.archive(key, true);
            // The example cut must be accepted by the same loader as a caller's cut.
            let register = archive.clone().open().map_err(|e| format!("{e:?}"))?;
            frr_regime::RuleBook::new(register, Default::default(), &ev)
                .map_err(|e| format!("{e:?}"))?;
            serde_json::to_writer(File::create_new(path.join("register.json"))?, &archive)?;
            return Ok(());
        }
        [action, dir, _] if action == "specs" => {
            let (cases, digest) = support::specs(Path::new(dir), &book)?;
            json!({"cases":cases.len(),"digest_blake3":digest,"laws":book.rows().laws().count(),
                   "cases_by_name":cases.iter().map(|c|c.name()).collect::<Vec<_>>()})
        }
        [action, scope, _] if action == "foreign" => {
            let country = match scope.as_str() {
                "mx" => Jurisdiction::Mx,
                "us" => Jurisdiction::Us,
                _ => return Err("expected mx or us".into()),
            };
            match support::foreign(&book, country, Standing::Hypothesis) {
                Err(RowLoadError::ForeignHosWithoutFact {
                    row: RowId::Law(id),
                    jurisdiction,
                }) => {
                    json!({"outcome":"ForeignHosWithoutFact","row":id,"jurisdiction":jurisdiction})
                }
                Ok(rows) => {
                    json!({"outcome":"loaded","row":rows.law(UsRule::A2.id()).map(|l|l.id),"jurisdiction":country})
                }
                Err(error) => return Err(error.into()),
            }
        }
        _ => {
            return Err(
                "prepare <new-dir> | specs <fixture-dir> <out> | foreign <mx|us> <out>".into(),
            );
        }
    };
    serde_json::to_writer(File::create_new(&args[2])?, &output)?;
    Ok(())
}
