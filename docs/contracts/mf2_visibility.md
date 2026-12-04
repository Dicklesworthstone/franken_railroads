# MF-2 visibility contract: what Waybill's v1 evidence schema must carry

Consumer: BD-0025 (`SourceEntry` / `AdmissionReceipt` v1) and its child BD-0025.2, which declares
the type in `frr-src` (CV-14). Producer of the rules: BD-0020 (`frr_claim::cut::actor`). Decision:
`docs/adr/ADR-TBA-per-principal-availability.md`. This contract must hold before BD-0031 files
GATE-SRC-FREEZE; check it at that filing.

## The field

Each admitted datum or immutable report version carries the frozen visibility relation that an
evidence cut resolves. Its shape is §11.3's, as reproduced in BD-0025:

```rust
pub struct VisibilityRelation {         // VisibilityRelationRef: the frozen MF-2 relation an evidence cut resolves
    principal: PrincipalRef,
    basis: VisibilityBasis,             // Cursor(DeliveryCursor) | Dated(Vec<(AdmissionId, CivilInstant)>)
    grants: Vec<ScopeGrantRef>,         // scoped grants and withdrawals, so a withdrawn principal is refused on warm hits
    supersedes: Option<ContentHash>,    // a new relation never rewrites an old one (PO-SRC-10)
}
```

`frr-claim` sits below `frr-src`, so it neither declares nor imports this type. Gauge holds only the
opaque `VisibilityRelationRef` inside `InformationCut::Actor`. Waybill's adapter supplies Gauge
with three answers through `frr_claim::provenance::EvidenceRead`:

| `EvidenceRead` method | Waybill answers |
|---|---|
| `actor_visibility_basis(principal, relation, offered_cursor)` | The basis projected for that principal: `Cursor { witnessed, tick }`, the delivery position the relation witnesses and the tick it was reached, or `Dated(..)`, each datum's dated visibility already resolved to a UTC instant. `None` if the relation gives the principal no basis. |
| `replay_generation(world)` | The generation of the simulated world a replay targets. |
| `actor_grant_withdrawn(principal, cut)` | Whether the relation behind the cut has withdrawn the principal's scoped grant. |

## Rules the relation must support

- **One cursor per principal.** `revision` rises strictly on each delivery to that principal and
  never on another principal's delivery. `generation` is present exactly when the deliveries are
  simulated.
- **Per-datum deliveries.** Each datum records every delivery to every principal as a
  (`DeliveryCursor`, tick) pair, beside its publication time. A publication time is a clock, never
  a delivery.
- **Per-principal dated visibility.** A non-simulation, cursor-free cut uses the datum's dated
  visibility to that principal.
- **Shared public eligibility** is represented once and shared across principals. An absent
  visibility witness leaves eligibility unproved, so the datum is excluded.
- **Immutability.** A new relation supersedes and never rewrites an old one, so earlier pinned
  results stay unchanged (PO-SRC-10).

## Conformance cases

Waybill's adapter must pass each case below against `frr_claim::cut::actor_eligibility` and
`ActorEligible::admits`. They are the fixtures of `crates/frr-claim/tests/actor_cut.rs`.

| # | Test | Expected |
|---|---|---|
| 1 | `actor_cursor_same_principal_generation` | Delivered at revision 7: a cursor at 7 admits it; a cursor at 6 excludes it. |
| 2 | `actor_cursor_foreign_principal` | P2's cursor on P1's cut is refused with RC-250. |
| 3 | `actor_cursor_foreign_generation` | A generation-3 cursor in a generation-4 replay is refused with RC-250. |
| 4 | `actor_cursor_not_witnessed` | A cursor beyond the witnessed position is refused with RC-250. |
| 5 | `actor_dated_with_cursor_refused` | A Dated basis with a cursor offered is refused with RC-250. |
| 6 | `actor_dated_in_simulation_refused` | A Dated basis in a simulation cut is refused with RC-250. |
| 7 | `actor_no_basis_refused` | A cut with neither basis is refused with RC-250. |
| 8 | `actor_dated_correction_desks_a_b` | A correction dated cutoff − 1 h for A and cutoff + 1 h for B: A sees the corrected version, B the earlier one. |
| 9 | `actor_same_tick_order` | At tick 1000, revisions 4 and 5: a cursor at 4 admits only the first. |
| 10 | `actor_bilateral_report` | Delivered to X at revision 2 and to Y at revision 9: Y at 8 excludes it, X at 2 includes it. |
| 11 | `actor_withdrawn_grant_warm_hit` | After the grant is withdrawn, the warm and cold paths are both refused (RC-302, Authority family). |
