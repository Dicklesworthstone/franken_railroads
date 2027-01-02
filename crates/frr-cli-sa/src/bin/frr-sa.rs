//! Non-Open fixture profile. The caller selects a provisioned scratch
//! root, never a store path, principal, input manifest or grant.
#![forbid(unsafe_code)]

use asupersync::{Budget, runtime::RuntimeBuilder};
use frr_cli::{Context, MesoProjection};
use frr_cli_sa::Session;
use frr_core::lane::LicenceLane;
use frr_net::{
    project::{CarrierProjector, ProjectFault},
    schema::{Graph, Ledger, ProjectionReceipt, ProjectionRequest},
};
use frr_runtime::region::DaemonRegion;
use frr_src::{
    Registry,
    taint::{InputManifest, Principal, Readable, Store},
};
use std::{env, path::PathBuf, process::ExitCode};

struct Fixture;
impl MesoProjection for Fixture {
    fn project(
        &self,
        projector: CarrierProjector<'_>,
        ledger: &Ledger,
        request: &ProjectionRequest,
    ) -> Result<(Graph, ProjectionReceipt), ProjectFault> {
        // A missing store is a failed grant, never an Open fallback.
        let root = env::var_os("FRR_SA_FIXTURE_ROOT")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or(ProjectFault::AccessDenied)?;
        let principal = Principal::Recipe {
            lane: LicenceLane::ShareAlike,
            manifest: InputManifest {
                inputs: vec![
                    Readable::Store(Store::Open),
                    Readable::Store(Store::ShareAlike),
                ],
            },
        };
        let runtime = RuntimeBuilder::current_thread()
            .blocking_threads(1, 4)
            .build()
            .map_err(|_| ProjectFault::AccessDenied)?;
        let daemon = DaemonRegion::new(&runtime.handle().request_cx_with_budget(Budget::INFINITE))
            .map_err(|_| ProjectFault::AccessDenied)?;
        let session = runtime
            .block_on(Session::reopen(
                &daemon,
                &root,
                &principal,
                &Registry::default(),
            ))
            .map_err(|_| ProjectFault::AccessDenied)?;
        // The physical grant is live, but this meso read requests no OSM row.
        session.project(projector, ledger, request)
    }
}
fn main() -> ExitCode {
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    frr_cli::run_with_network(&args, &Context::from_process(), &Fixture)
        .deliver()
        .into()
}
