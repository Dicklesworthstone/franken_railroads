"""Stage a private fs-time effort probe alongside the existing fs-tribo probe."""
import argparse
import json
from pathlib import Path
import subprocess

import contact

SOURCE = "crates/fs-time/src/lie/gyrostat/rotors"
# Only the error type is local. Scalar validation, the flank effort,
# potential change and double-double arithmetic are the pinned Rust code.
HEADER = """use fs_math::dd::Dd;
#[derive(Debug)]
enum LieStepError { InvalidParameter { context: &'static str } }
"""
TEST = """
#[test]
fn resolve_gap_effort() {
    let flank = BacklashFlank {
        stiffness_nm_per_rad: 7_500_000.,
        compression_damping_nms_per_rad: 640_000.,
    };
    let coupling = BacklashCoupling {
        first_rotor: 0, second_rotor: 1, ratio: 1., center_angle_rad: 0.,
        half_gap_rad: 0.006, positive_flank: flank, negative_flank: flank,
    };
    for (x, dx) in [
        (0., 0.), (0., 0.005), (0.006, 0.001), (0.005, 0.002),
        (0.052, 0.00003), (0.052, -0.00003), (0.052, 0.),
        (0.052, 1e-13), (0.007, -0.002), (0.011, -0.024),
        (-0.012, 0.021), (-0.0062, 0.0004), (-0.005, -0.002),
        (-0.064, 0.00001), (-0.064, -0.00001), (-0.064, 0.)
    ] {
        let dt = 0.00025;
        let f = coupling.effort(dd(x), dd(dx), dt).unwrap();
        let dv = coupling.potential_change(dd(x), dd(x) + dd(dx)).unwrap();
        let loss = (f.damping[0] - f.damping[1]) * dd(dx);
        println!("GEAR [{x},{dx},{dt},{},{},{}]", f.net().to_f64(), dv[0]+dv[1], loss.to_f64());
    }
}
"""


def stage(upstream, destination):
    def lines(name):
        return subprocess.check_output(
            ["git", "-C", str(upstream), "show", contact.REV+":"+SOURCE+name],
            timeout=60).decode().splitlines(keepends=True)

    contact.stage(upstream, destination)
    bank, law = lines(".rs"), lines("/backlash.rs")
    # Keep original methods verbatim. Exclude the SO(3) bank, stepping and
    # phase mapping. This probe only tests the constitutive scalar functions.
    src = (bank[739:745] + bank[751:758] + law[20:43] + law[125:129] +
           law[138:160] + law[171:208] + law[708:721] + law[730:733])
    tests = destination/"crates/rail-contact/tests"
    tests.mkdir()
    with (tests/"gap.rs").open("x") as out:
        out.write(HEADER+"".join(src)+TEST)


def extract(path):
    rows = [json.loads(line.split("GEAR ", 1)[1]) for line in path.read_text().splitlines() if "GEAR [" in line]
    if len(rows) != 16:
        raise ValueError("expected all 16 effort cases")
    print(json.dumps(dict(revision=contact.REV, source=SOURCE+"/backlash.rs", samples=rows), allow_nan=False))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    options = parser.add_mutually_exclusive_group(required=True)
    options.add_argument("--stage", type=Path)
    options.add_argument("--extract", type=Path)
    args = parser.parse_args()
    if args.stage:
        stage(contact.HERE.parents[2]/"frankensim", args.stage)
    else:
        extract(args.extract)
