# One source for effect authority

**BD-0122 · DESIGN · Pending verification under CV-2**

Earlier tables gave conflicting answers for an R3 release and an R5 binding contract.
A caller could get a different answer by asking a different component. The constructor,
router, Cab envelope and receipt planner now consult `PolicyMatrix::decide` in
`frr-authz`. The source is [policy_matrix.toml](../../registries/policy_matrix.toml).
The [generated tables](../authz/matrix.md) show the conditional paths for each cell.

## How to change a rule

Change the registry, then run `rch exec -- cargo xtask gen-authz` and review the
resulting decisions. The generator validates the input independently of the installed
table. CI runs `gen-authz --check` and compares all six outputs byte for byte.
A missing cell is an error. A new authority dimension needs a schema change and
new vectors before any request depending on it can be admitted.

## Where the decision stops

The query describes a cell. At intake the matrix decodes canonical bytes and binds
the operation, slot and route. A simulation selector names a kernel candidate.
An advice document has no connector. A movement or safety act has no effect class.
The M1 registry contains no external connector operations.

An admission carries outstanding requirements. A draft is unsigned. At R3 a named
human may approve via AP-HUMAN, and Cab still reports `execution_authorized: false`.
Above R3 a matching reply from the registered release socket is necessary. The decoder
checks scope only. Authentication, settlement and durable transactions belong to
the separate release service. The OD-02 ceiling remains R3 and OD-03 remains off.

## Verification boundary

A generated vector catches disagreements between consumers. An independently
written expectation can catch a mistake they all share. BD-0123 exercises both.
Retire this decision when the four consumers no longer share the §29 authority
contract or a successor decision replaces it.
