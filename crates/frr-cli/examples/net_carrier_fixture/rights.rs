//! Test host for filing parity and dated operating requests. Each invocation starts
//! from the checked source bytes and an independent, fixture-only gate.
use crate::{cases, filing, operating, structural};
use frr_cli::{Context, RightsRead, run_with_rights_parity, run_with_rights_query};
use frr_core::{lane::Taint, time::UtcMillis};
use frr_net::rights::{
    HalfOpenCivil, When,
    parity::{Allocation, ParityRead, Release},
};
use std::{cell::Cell, process::ExitCode};

pub(super) fn serve(args: &[String], case: &str) -> ExitCode {
    let context = Context::from_process();
    let result = match case {
        "parity" => {
            let book = filing::Book::new();
            let (set, store) = structural::structural_for(filing::USES);
            let access = cases::Grant(Cell::new(true));
            let request = book.at(0);
            let (loaded, source) = operating::load(&set, &store, &access, &request);
            let prior = cases::pinned(&set, &access);
            let projector = loaded.projector(
                source,
                &access,
                prior.carrier.cut,
                prior.carrier.staleness.clone(),
            );
            run_with_rights_parity(
                args,
                &context,
                ParityRead {
                    filing: book.pin(),
                    roster: &book.roster,
                    allocation: &Allocation::default(),
                    releases: &[Release {
                        projector: &projector,
                        ledger: &cases::prior(),
                        request: &request,
                        assignments: &[],
                    }],
                    taint: &Taint::default(),
                },
            )
        }
        "grain" | "coal" | "superseded" => {
            operating::trial(operating::SCOPES, |bound, _, newer| {
                let mut service = bound.service.clone();
                if case == "coal" {
                    service.traffic = "coal".into();
                }
                let at = |day: i64| UtcMillis::new(cases::T0 + day * cases::DAY);
                run_with_rights_query(
                    args,
                    &context,
                    RightsRead {
                        service: &service,
                        ledger: if case == "superseded" {
                            newer
                        } else {
                            bound.ledger
                        },
                        when: When::During(HalfOpenCivil::new(at(1), at(2)).unwrap()),
                        ..bound
                    },
                )
            })
        }
        _ => panic!("unrecognized operating fixture"),
    };
    result.deliver().into()
}
