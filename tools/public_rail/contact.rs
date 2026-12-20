// BDX-0088. External FrankenSim constitutive reduction, isolated from Ballast.
// The two channels have independent memory. With equal static and kinetic
// friction, no twist or lateral motion, each normalized channel is a stop
// operator. Probe the full law to recover both stops and the unloading slope.
mod partial_slip;
use partial_slip::*;

fn main() -> Result<(), PartialSlipError> {
    let patch = |load| {
        NormalPatchView::new(
            "wheel",
            "nominal",
            "assumption",
            NormalPatchAuthority::Estimated,
            load,
            0.008,
            0.006,
            0.00002,
        )
    };
    let interface = PartialSlipInterface::new(
        "wheel-on-rail",
        "trial",
        "assumption",
        NormalPatchAuthority::Estimated,
    )?;
    let frame = TangentFrame::new([0., 0., 1.], [1., 0., 0.])?;
    // These parameters exercise the model, they are not fitted steel data.
    let law = PartialSlipLaw::new(
        PARTIAL_SLIP_MODEL_ID,
        "design",
        PartialSlipParameters {
            static_mu: 0.3,
            kinetic_mu: 0.3,
            tangential_stiffness_n_per_m: 300_000_000.,
            torsional_stiffness_nm_per_rad: 1000.,
            torsional_capacity_factor: 0.5,
            partial_slip_onset_fraction: 0.4,
            partial_slip_hardening_fraction: 0.25,
        },
    )?;
    let mut state = PartialSlipState::zero();
    let mut branches = [false; 3];
    let mut limits = [0.; 2];
    let mut hard = 0.;
    let mut samples = Vec::new();
    // First three trials at 100 kN identify the reduced operator. The
    // remainder test it with retained history and changing normal load.
    for (i, (microns, kn)) in [
        (50., 100.),
        (50., 100.),
        (400., 100.),
        (0., 100.),
        (-10., 100.),
        (-93., 115.),
        (-10., 60.),
        (-400., 105.),
        (0., 22.),
        (1., 130.),
        (77., 155.),
        (193., 171.),
        (-133., 120.),
        (-22., 120.),
        (500., 185.),
    ]
    .into_iter()
    .enumerate()
    {
        let owner = GeneralizedWorkOwnership::new(
            "wheel",
            i.to_string(),
            "longitudinal",
            "lateral",
            "twist",
        )?;
        let step = law.advance(
            &patch(kn * 1000.)?,
            &interface,
            frame,
            PartialSlipKinematics {
                creepage: [microns * 0.0001, 0.],
                rolling_speed_mps: 10.,
                torsional_spin_rad_per_s: 0.,
                contact_spin_rad_per_s: 0.,
                dt_s: 0.001,
            },
            &owner,
            &state,
        )?;
        let f = step.tangent_force_n[0];
        let stored = step.stored_energy_j;
        let heat = step.dissipation.heat_j;
        let num = step.generalized_work.numerical_dissipation_j;
        assert!(step.generalized_work.closure_residual_j.abs() < 1e-8);
        assert!(heat >= 0. && num >= 0. && f.abs() <= 300. * kn + 1e-7);
        branches[match step.state {
            PartialSlipStateKind::Sticking => 0,
            PartialSlipStateKind::PartialSlip => 1,
            PartialSlipStateKind::GrossSlide => 2,
        }] = true;
        if i == 1 {
            let weak = step.next_state.region_elastic_displacement_m()[0][0] * 1e4;
            hard = (-f / 30000. - weak) / (1. - weak);
        }
        state = step.next_state;
        if i == 2 {
            limits = state.region_elastic_displacement_m().map(|v| v[0] * 1e4);
        }
        samples.push(format!("[{microns},{kn},{f},{stored},{heat},{num}]"));
    }
    assert!(branches.into_iter().all(|seen| seen));
    assert!((limits[0] * (1. - hard) + limits[1] * hard - 1.).abs() < 1e-10);
    println!(
        "FRR_CONTACT {} {} {} {} [{}]",
        PARTIAL_SLIP_MODEL_ID,
        hard,
        limits[0],
        limits[1],
        samples.join(",")
    );
    Ok(())
}

#[test]
fn resolve_longitudinal_memory() -> Result<(), PartialSlipError> {
    main()
}
