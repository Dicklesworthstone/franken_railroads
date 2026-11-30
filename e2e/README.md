# e2e/

End-to-end scripts under the §45.2 contract.

## Contract

- Scripts run through the BD-0049 runner. At W0 that is `e2e/lib/week0_runner.sh` (BD-0007.3).
- Each run emits the runner's `artifact_step` and `runner_fault` records, with detailed logs.
- A step that the script cannot run is reported as a fault, never as a pass.
