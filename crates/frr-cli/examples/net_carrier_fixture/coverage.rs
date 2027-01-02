//! BD-0039. Both runs read the same admitted fixture, ledger and synthetic
//! allocations. The intervention removes one projected link, never a source
//! row, end node, admission, allocation or raw publisher feature.
use crate::cases;
use frr_cli::{Context, CoverageRead, run_with_coverage};
use frr_core::quantity::Mm;
use frr_net::{
    coverage::{Attribution, RespondentState},
    parity::NarnProjector,
    project::CarrierProjector,
    schema::{NativeKey, SourceKey, SourceMeasureRange},
};
use serde_json::Value;
use std::process::ExitCode;

pub(super) fn serve(args: &[String], source: NarnProjector<'_>, omit: bool) -> ExitCode {
    // Reuse the assignment cases from the public preview, but bind every
    // interval to the actual resolving slice, which has a distinct ID.
    let spec: Value =
        serde_json::from_str(include_str!("../../tests/fixtures/net_mx_omission.json")).unwrap();
    let mut assignments = Vec::new();
    for item in spec["fixture_allocations"].as_array().unwrap() {
        let key = item["arc"].as_i64().unwrap();
        let arc = source.pin.lines.rows.iter().find(|a| a.arc == key).unwrap();
        let state = arc.state.as_ref().unwrap();
        assert_eq!(item["state"].as_str(), Some(state.as_str()));
        let respondent = item["respondent"].as_str().unwrap();
        assert!(respondent.starts_with("fixture-"));
        let end = Mm::new(u64::try_from(arc.length_mm.unwrap()).unwrap());
        assignments.push(Attribution {
            to: RespondentState {
                respondent: respondent.into(),
                state: state.clone(),
            },
            key: SourceKey {
                release: source.carrier.lines.clone(),
                key: NativeKey::FraArc(u32::try_from(key).unwrap()),
            },
            range: SourceMeasureRange::new(Mm::new(0), end).unwrap(),
            unavailable: false,
        });
    }
    let mut carrier = source.carrier.carrier.clone();
    if omit {
        let removed = spec["omit_projected_arcs"].as_array().unwrap();
        assert_eq!(removed.len(), 1);
        let key = u32::try_from(removed[0].as_u64().unwrap()).unwrap();
        let n = carrier.links.len();
        carrier
            .links
            .retain(|link| !(link.arcs.len() == 1 && link.arcs[0].0 == key));
        assert_eq!(carrier.links.len() + 1, n);
    }
    let projector = NarnProjector {
        carrier: CarrierProjector {
            carrier: &carrier,
            ..source.carrier
        },
        ..source
    };
    run_with_coverage(
        args,
        &Context::from_process(),
        CoverageRead {
            projector: &projector,
            ledger: &cases::prior(),
            record: &cases::request(),
            parents: &[],
            assignments: &assignments,
        },
    )
    .deliver()
    .into()
}
