# ADR-TBA: Per-principal availability replaces a single availability time

- **Status:** accepted (BD-0020, 2026-12-04). It takes a number when it is filed (CV-2).
- **Binding:** MF-2. Settled before the M0 schema freeze (GATE-SRC-FREEZE, filed by BD-0031).

## Decision

The evidence schema records, beside the four clocks, when each principal could see each admitted
datum or immutable report version. A principal is a carrier, shipper, regulator, or a desk inside a
carrier. The record is a frozen visibility relation per datum, persisted by Waybill (§11) and
declared in `frr-src` by BD-0025.2. Gauge holds it only as the opaque `VisibilityRelationRef`. The
relation has two bases:

- **Cursor.** A delivery position `DeliveryCursor { principal, generation, revision }`. There is one
  cursor per principal. Its `revision` rises strictly on each delivery to that principal and never
  on another principal's delivery. `generation` is present exactly when deliveries are simulated.
  An actor cut admits a datum iff the datum was delivered to that principal, in that generation, at
  a revision at or before the actor's cursor. The relation must witness the actor's cursor.
- **Dated.** A non-simulation cut with no cursor admits a datum iff its dated visibility to that
  principal resolves by the cutoff.

A missing or mismatched basis establishes no eligibility. The cut is refused with RC-250
("Information cut ineligible") before any read. Equal timestamps are ordered by the committed
delivery position (`revision`), never by arrival order or a wall clock. A scoped grant that the
relation later withdraws is refused on warm and cold paths alike, so a cache hit cannot outlive the
withdrawal.

The predicate is `frr_claim::cut::actor_eligibility`. `resolve` calls it for every `Actor` cut
before any input or cache read. The field contract Waybill must meet is
`docs/contracts/mf2_visibility.md`.

## Why a single availability time does not transfer

Mining stores one `availability_time` per datum. A railroad company is many principals who see the
same datum at different times. One time per datum cannot represent any of these fixtures, and each
is a unit test in `crates/frr-claim/tests/actor_cut.rs`:

1. **A bilateral report delivered to two carriers at different positions.** One report reaches
   carrier X at revision 2 and carrier Y at revision 9. Y's cut at revision 8 must not see it
   (`actor_bilateral_report`).
2. **Same-tick ordered deliveries.** Two deliveries land at tick 1000 with revisions 4 and 5. A
   cursor at revision 4 admits the first and excludes the second (`actor_same_tick_order`).
3. **One correction dated visible to two desks at different times.** The twin admits the
   correction before the cutoff. It is dated visible to desk A an hour before the cutoff and to
   desk B an hour after. A's cut sees the corrected version; B's still sees the earlier one
   (`actor_dated_correction_desks_a_b`).
4. **A scoped grant later withdrawn.** A principal whose grant is withdrawn is refused on a warm
   cache hit as well as a cold read (`actor_withdrawn_grant_warm_hit`).

## Rejected alternative

**One `availability_time` per datum.** It fails the PO-EPI-2 mutants, each a registered potency
mutation that the tests kill:

- `mut-mf2-admit-at-publication`: the datum is admitted at publication instead of delivery.
- `mut-mf2-equal-ts-beyond-cursor`: rows at the cursor's tick are admitted whatever their revision.
- `mut-mf2-single-availability-time`: there is one time per datum, the earliest delivery or dated
  visibility to anyone.

Each mutation leaks information from the future into an actor's replay. That would make agent
scores on Shortline-1 (NS-1) and the onboarding run (NS-6) meaningless.

## What stays separate

The relation keeps the four clocks separate: valid time, first-known/record time, publication time
and simulation tick. The observation interval, count vintage, reporting period, retrieval timestamp
and principal delivery receipt are explicit metadata, and none of them replaces a clock. A claim's
first-known stamp comes from its own durable admission in Gauge, never from a retrieval timestamp.
Licence taint still joins the broader could-read set (LIC-3). It restricts where a claim may go and
never delays it.

## Ownership

- §11 (Waybill) persists the relation and its evidence-cut contract (GATE-SRC-FREEZE, PO-SRC-10).
- §27 owns the delivery cursor and the actor projection.
- Gauge (`frr-claim`) fixes the meaning and the eligibility rules.
