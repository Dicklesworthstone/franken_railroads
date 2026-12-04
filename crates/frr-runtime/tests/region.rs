//! BD-0043.1 (`frr-wiw.1.1`) region tree, §33.4 `CapSet` ceilings, single
//! `open_child_region` call site, dispatch & native-I/O mask enforcement,
//! `WorldRunner` cancellation, and `EvalCap` boundary tests (Cases 1, 3, 4).

use std::fs;
use std::path::Path;

use asupersync::Cx;
use asupersync::cx::ChildRegionSpec;
use asupersync::runtime::RuntimeBuilder;
use frr_core::Digest;
use frr_core::ids::{CellId, PrincipalId};
use frr_runtime::region::{
    CellWriterRegion, CompartmentId, DaemonRegion, EvaluatorBootstrapGrant, FetchRegion,
    FinanceBridgeRegion, ObjectStoreRegion, ProjectionRegion, RegionCapError, RegionCeiling,
    RegionKind, SessionChannelKind, SessionRegion, SweepRegion, VerificationPoint, WorldCompute,
    WorldRunner, WorldSliceInput, open_child_region_checked,
};

fn with_root_cx<F: FnOnce(&Cx)>(f: F) {
    let rt = RuntimeBuilder::current_thread()
        .build()
        .expect("build current-thread asupersync runtime");
    rt.block_on(async {
        let cx = Cx::current().expect("root Cx bound inside Runtime::block_on");
        f(&cx);
    });
}

// ------------------------------------------------------------ Case 1: region_ceiling_<kind>

#[test]
fn region_ceiling_daemon() {
    with_root_cx(|root| {
        let r = DaemonRegion::new(root).expect("DaemonRegion constructs");
        let got = r.ceiling().as_tuple();
        eprintln!("region_ceiling_daemon: {got:?}");
        assert_eq!(got, (true, true, false, true, false));
    });
}

#[test]
fn region_ceiling_session() {
    let expected = (true, true, false, true, false);
    let declared = RegionKind::Session.ceiling();
    eprintln!("region_ceiling_session: declared={:?}", declared.as_tuple());
    assert_eq!(
        declared.as_tuple(),
        expected,
        "SessionRegion ceiling must equal §33.4 (1,1,0,1,0) with REMOTE=0"
    );
    assert!(!declared.remote, "SessionRegion must never enable REMOTE");
    with_root_cx(|root| {
        let r = SessionRegion::new(root).expect("SessionRegion constructs");
        assert_eq!(r.ceiling().as_tuple(), expected);
    });
}

#[test]
fn region_ceiling_sweep() {
    with_root_cx(|root| {
        let r = SweepRegion::new(root).expect("SweepRegion constructs");
        let got = r.ceiling().as_tuple();
        eprintln!("region_ceiling_sweep: {got:?}");
        assert_eq!(got, (true, true, false, false, false));
    });
}

#[test]
fn region_ceiling_world() {
    let w = WorldCompute::new(42);
    let got = w.ceiling().as_tuple();
    eprintln!("region_ceiling_world: {got:?}");
    assert_eq!(got, (false, false, false, false, false));
}

#[test]
fn region_ceiling_cell_writer() {
    with_root_cx(|root| {
        let r = CellWriterRegion::new(root).expect("CellWriterRegion constructs");
        let got = r.ceiling().as_tuple();
        eprintln!("region_ceiling_cell_writer: {got:?}");
        assert_eq!(got, (false, false, false, true, false));
    });
}

#[test]
fn region_ceiling_object_store() {
    with_root_cx(|root| {
        let r = ObjectStoreRegion::new(root).expect("ObjectStoreRegion constructs");
        let got = r.ceiling().as_tuple();
        eprintln!("region_ceiling_object_store: {got:?}");
        assert_eq!(got, (false, false, false, true, false));
    });
}

#[test]
fn region_ceiling_projection() {
    with_root_cx(|root| {
        let r = ProjectionRegion::new(root).expect("ProjectionRegion constructs");
        let got = r.ceiling().as_tuple();
        eprintln!("region_ceiling_projection: {got:?}");
        assert_eq!(got, (true, false, false, true, false));
    });
}

#[test]
fn region_ceiling_fetch() {
    with_root_cx(|root| {
        let r = FetchRegion::new(root).expect("FetchRegion constructs");
        let got = r.ceiling().as_tuple();
        eprintln!("region_ceiling_fetch: {got:?}");
        assert_eq!(got, (true, true, false, true, false));
    });
}

#[test]
fn region_ceiling_finance_bridge() {
    with_root_cx(|root| {
        let r = FinanceBridgeRegion::new(root).expect("FinanceBridgeRegion constructs");
        let got = r.ceiling().as_tuple();
        eprintln!("region_ceiling_finance_bridge: {got:?}");
        assert_eq!(got, (true, true, false, true, false));
    });
}

// ------------------------------------------------------------ Case 3: single open_child_region call site

fn collect_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn open_child_region_single_site() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");
    let crates_dir = workspace.join("crates");
    let mut rs_files = Vec::new();
    for entry in fs::read_dir(&crates_dir)
        .expect("read crates/")
        .filter_map(Result::ok)
    {
        let src = entry.path().join("src");
        if src.is_dir() {
            collect_rs_files(&src, &mut rs_files);
        }
    }
    rs_files.sort();

    let mut sites = Vec::new();
    for file in rs_files {
        let text = fs::read_to_string(&file).expect("read source file");
        let rel = file
            .strip_prefix(workspace)
            .expect("relative path")
            .to_string_lossy()
            .replace('\\', "/");
        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.contains(".open_child_region(") {
                sites.push(format!("{rel}:{}", idx + 1));
            }
        }
    }
    eprintln!("open_child_region_single_site: sites={sites:?}");
    assert_eq!(
        sites.len(),
        1,
        "workspace must contain exactly one non-comment .open_child_region( call site, found {sites:?}"
    );
    assert!(
        sites[0].starts_with("crates/frr-runtime/src/region.rs:"),
        "the single open_child_region call site must live in crates/frr-runtime/src/region.rs, found {:?}",
        sites[0]
    );
}

#[test]
fn open_child_region_enforces_parent_ceiling_attenuation() {
    with_root_cx(|root| {
        let daemon = DaemonRegion::new(root).expect("DaemonRegion constructs");
        // Daemon (1,1,0,1,0) can open a Sweep (1,1,0,0,0) child region through the single wrapper.
        let _opening = daemon
            .open_child(RegionKind::Sweep, ChildRegionSpec::inherit())
            .expect("DaemonRegion permits Sweep child region");

        // Sweep (1,1,0,0,0, IO=0) CANNOT open a CellWriter (0,0,0,1,0, IO=1) child region.
        let sweep = SweepRegion::new(root).expect("SweepRegion constructs");
        let err = match open_child_region_checked(
            sweep.cx(),
            RegionKind::CellWriter,
            ChildRegionSpec::inherit(),
        ) {
            Err(err) => err,
            Ok(_) => panic!("SweepRegion (IO=0) must not open CellWriterRegion (IO=1)"),
        };
        eprintln!("open_child_region_enforces_parent_ceiling_attenuation: {err}");
        assert!(matches!(
            err,
            RegionCapError::CeilingExceeded {
                region: RegionKind::CellWriter,
                at: VerificationPoint::ChildRegionOpen,
                ..
            }
        ));
    });
}

// ------------------------------------------------------------ Case 4: child_mask_verified_at_dispatch

#[test]
fn child_mask_verified_at_dispatch() {
    with_root_cx(|root| {
        let writer = CellWriterRegion::new(root).expect("CellWriterRegion constructs");
        let cell = CellId::from_digest(Digest::hash(b"bd0043.1-cell-1"));
        let scoped = writer.scoped_cell(cell);

        // Within ceiling (0,0,0,1,0): passes at both dispatch and native I/O boundary.
        let valid_mask = RegionCeiling::new(false, false, false, true, false);
        assert!(writer.verify_dispatch(valid_mask).is_ok());
        assert!(scoped.verify_io(valid_mask).is_ok());

        // Exceeds ceiling (gains SPAWN=1 and TIME=1 above CellWriterRegion's 0,0,0,1,0):
        // MUST be refused at dispatch AND at the native I/O boundary.
        let widened_mask = RegionCeiling::new(true, true, false, true, false);
        let dispatch_err = writer
            .verify_dispatch(widened_mask)
            .expect_err("widened child mask must be refused at dispatch");
        eprintln!("child_mask_verified_at_dispatch (dispatch): {dispatch_err}");
        assert!(matches!(
            dispatch_err,
            RegionCapError::CeilingExceeded {
                region: RegionKind::CellWriter,
                at: VerificationPoint::Dispatch,
                ..
            }
        ));

        let io_err = scoped
            .verify_io(widened_mask)
            .expect_err("widened child mask must be refused at native I/O boundary");
        eprintln!("child_mask_verified_at_dispatch (io): {io_err}");
        assert!(matches!(
            io_err,
            RegionCapError::CeilingExceeded {
                region: RegionKind::CellWriter,
                at: VerificationPoint::NativeIoBoundary,
                ..
            }
        ));

        // REMOTE=1 is rejected everywhere at both dispatch and I/O boundaries.
        let remote_mask = RegionCeiling::new(false, false, false, true, true);
        let remote_dispatch = writer
            .verify_dispatch(remote_mask)
            .expect_err("REMOTE=1 must fail at dispatch");
        assert!(matches!(
            remote_dispatch,
            RegionCapError::RemoteForbidden {
                at: VerificationPoint::Dispatch,
                ..
            }
        ));
        let remote_io = scoped
            .verify_io(remote_mask)
            .expect_err("REMOTE=1 must fail at native I/O boundary");
        assert!(matches!(
            remote_io,
            RegionCapError::RemoteForbidden {
                at: VerificationPoint::NativeIoBoundary,
                ..
            }
        ));
    });
}

// ------------------------------------------------------------ EvalCap and WorldRunner boundaries

#[test]
fn eval_cap_enforces_evaluator_compartment_and_refuses_rc_603() {
    with_root_cx(|root| {
        let session = SessionRegion::new(root).expect("SessionRegion constructs");
        let principal = PrincipalId::new(7);
        let comp_a = CompartmentId::new("arena-eval-a").unwrap();
        let comp_b = CompartmentId::new("arena-eval-b").unwrap();

        // Authorized evaluator on matching compartment succeeds.
        let ok_grant = EvaluatorBootstrapGrant {
            principal,
            compartment: comp_a.clone(),
            channel: SessionChannelKind::Evaluator,
            evaluator_authorized: true,
        };
        let cap = session
            .mint_eval_cap(&ok_grant, &comp_a)
            .expect("authorized evaluator mints EvalCap");
        assert_eq!(cap.compartment(), &comp_a);

        // Mismatched compartment refuses RC-603.
        let wrong_comp = session
            .mint_eval_cap(&ok_grant, &comp_b)
            .expect_err("compartment mismatch must refuse RC-603");
        assert_eq!(wrong_comp.code.raw(), 603);

        // Actor, Trainer, and EmbeddedPython channels all refuse RC-603.
        for channel in [
            SessionChannelKind::Actor,
            SessionChannelKind::Trainer,
            SessionChannelKind::EmbeddedPython,
        ] {
            let bad = EvaluatorBootstrapGrant {
                principal,
                compartment: comp_a.clone(),
                channel,
                evaluator_authorized: true,
            };
            let err = session
                .mint_eval_cap(&bad, &comp_a)
                .expect_err("non-evaluator channel must refuse RC-603");
            assert_eq!(err.code.raw(), 603);
        }

        // Unauthorized evaluator channel also refuses RC-603.
        let unauth = EvaluatorBootstrapGrant {
            principal,
            compartment: comp_a.clone(),
            channel: SessionChannelKind::Evaluator,
            evaluator_authorized: false,
        };
        let unauth_err = session
            .mint_eval_cap(&unauth, &comp_a)
            .expect_err("unauthorized evaluator must refuse RC-603");
        assert_eq!(unauth_err.code.raw(), 603);
    });
}

#[test]
fn world_runner_polls_cancellation_without_cx() {
    let runner = WorldRunner::new(WorldCompute::new(11));
    let mut polls = 0u64;
    let res = runner.run_slice(
        WorldSliceInput {
            world_id: 11,
            max_steps: 100,
            seed: 55,
        },
        &mut || {
            polls += 1;
            polls > 5
        },
    );
    assert!(res.cancelled);
    assert_eq!(res.steps_executed, 5);
}
