# PART V — SUBSTRATE, SUITE AND ENGINEERING
<!-- Drafter D9 · 2026-11-27. Sources read: PLAN_SPINE, B8, R4, R1, R3, B2 runtime and numerics, B3 surfaces and authority, B7, MOR_CASE with errata, mining Part IV, and targeted passages in B1, B4, B6 and R5. Model checks used asupersync v0.7.0, fastmcp_rust, frankensearch, frankensqlite, frankenscipy, franken_networkx, frankensim, franken_accounting, franken_mining and the FrankenRobotics plan. -->

## 32. Units, money, time and coordinate reference systems

### 32.1 Doctrine and verdicts

- **DESIGN.** `frr-core` owns the representations and conversions shared by the model crates. A quantity carries its dimension and, where it matters, its measurement basis. Ingest preserves the source's unit and precision alongside the normalized value.
- **DESIGN.** Train Sheet commits integer state. Paymaster uses integer minor units. Conversions that can round are explicit, versioned operations with receipts.
- **DESIGN.** Gauge owns the four clocks and their epistemic meaning. The substrate supplies instant, duration, calendar and scenario-epoch arithmetic.
- **DESIGN.** A coordinate carries its frame. A milepost identifies a query on a calibrated route. A stochastic draw identifies an enduring modeled entity and occurrence.
- **DESIGN.** One refusal registry supplies outward codes for all Cab surfaces. Private kernel validation and actor-visible validation have separate types and disclosure paths.

| Ruling | State | Consequence |
|---|---|---|
| CF-03 | **DESIGN**, adopted in B8 §2 | Fix the scenario epoch and `i64` ms tick in one contract. Accumulate kg·mm in `i128`. Convert at the reporting boundary. |
| CF-01 and DR-1 | **DESIGN**, adopted in B8 §§1.1, 2–3 | Preserve source keys and mileposts as references. Roadbed owns network identity and physical spans. Section Gang and Train Sheet own their respective asset and resource mappings. Internal IDs ship before the external identity contract freezes. |
| C-B2-03 | **DESIGN**, adopted in B8 §1.2 | Keep arena identity and stochastic identity distinct. An unrelated extra draw must leave the paired common draw unchanged. |
| CF-07 and CF-02 | **DESIGN**, adopted in B8 §2 | One outward vocabulary serves protocol, evidence and actor-visible safety checks. Private actuation outcomes reach actors only through authorized reports. |

### 32.2 Quantities and reporting

**DESIGN.** Use checked constructors and operations. The usual physical quantities have nonnegative representations. Signed differences, directed offsets and corrections have separate types. Money allows signed values, with posting and reporting laws specifying the sign convention. Narrowing and rounding use named methods. A failed check yields a refusal before a state commit.

```rust
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Kg(u64);
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Mm(u64);
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct DurationMs(u64);
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub struct Tick(i64);       // frr-core::time; ms since the ScenarioEpoch (CF-03). The one definition (r4, CO4-I1-1 (c)):
                            // D5 §15.4's `pub type Tick = i64` becomes a use of this type, so a bare i64 never
                            // stands for a tick; `epoch + tick` stays checked (§32.4). Wire form: the i64 value
pub struct TickInterval { pub start: Tick, pub end: Tick } // frr-core::time; half-open [start, end), checked start ≤ end
                            // (r5, CO5-I5-8 (a): was defined only in D8 §27.8; D5, D6 and D8 use it. D2 §6's
                            // `TickWindow` adds the world and scenario epoch to the same half-open window)
pub struct Rational { pub num: i128, pub den: NonZeroU128 } // frr-core; exact, reduced, canonical zero, checked
                            // arithmetic; encoding per §36 (r5, CO5-I5-8 (a): was defined only in D8 §27.8)
pub struct KgMm(i128);
pub struct CarMm(i128);
pub struct Gross;
pub struct Payload;

pub struct MassDistance<B> {
    exact: KgMm,
    basis: core::marker::PhantomData<B>,
}
pub enum Rounding { ExactRequired, HalfEven, TowardZero, Floor, Ceiling }
pub struct ReportScale {
    decimal_places: u8,
    rounding: Rounding,
    law: ConversionLawId,
}
pub struct ReportedQuantity {
    scaled_integer: i128,
    unit: ReportUnit,
    scale: ReportScale,
    source_total: Digest,
    residual: RationalReceipt,
}
// Supporting declarations (round 3 type lint, §44.4 rule R15; DESIGN sketches).
pub struct ReportUnit(MeasureUnitId); // the registered unit of the reported quantity (r5, CO5-I3-2 (c): was `ReportUnit(UnitId)`,
                                      // which collided with the kernel's authority-unit `UnitId` in `frr-core::key`, D5 §15.6)
pub struct MeasureUnitId(u16);        // opaque; one registered measurement unit with its dimension and scale (§31 schema registry)
pub struct RationalReceipt {          // the exact residual that scaling and rounding left
    numerator: i128,
    denominator: core::num::NonZeroU128,
    law: ConversionLawId,
}
```

**DESIGN (`ExactSpeed`; round 2, I1 hand-off; registered here, sketched in D3 §13.5).** A legal or rule speed threshold keeps its native unit and exact value, because a converted float cannot reproduce a threshold such as a km/h row of Mexico's NOM-003 table at the boundary:

```rust
pub enum SpeedUnit { Mph, Kmh }
pub struct ExactSpeed {
    numerator: u32,                       // canonical reduced nonnegative rational in `unit`; never a converted float
    denominator: core::num::NonZeroU32,   // (was `value: Ratio<u32>`, round 3)
    unit: SpeedUnit,                      // the unit the instrument states
}
```

- **Comparison (round 3; R3 review F item 10).** The two rationals are compared in checked `u128` cross-products, and no converted `ExactSpeed` is ever built. The law is exact: 1 mi = 1.609344 km, so mph × 1609344/1000000 = km/h, which reduces to mph × 25146/15625. **FACT** (NIST Handbook 133 Appendix E; the international mile). For `a/b` mph against `c/d` km/h, compare `a × 25146 × d` with `c × 15625 × b`, and swap the sides for the inverse comparison. Same-unit comparisons use the ordinary cross-product `a × d` against `c × b`. Every factor is below 2³², so each product is below 2⁷⁹ and fits `u128`. A `u32` intermediate would not: 60.12345 mph is 1,202,469/20,000, and 1,202,469 × 25,146 = 30,237,285,474 exceeds `u32::MAX` (4,294,967,295). Eligibility therefore never depends on the unit or the spelling an instrument uses. Constructors reduce values, canonicalize zero and refuse fractions outside the wire range. Two `ExactSpeed` values in different units compare only through this law.
- Quantization to §15's runtime speed unit happens only after the comparison, through a registered `ConversionLawId` with its `Rounding`. An executable upper speed limit rounds downward unless the value is exact, so the runtime cap never exceeds the legal maximum. The receipt keeps the native value and the residual. A report converts through its own reporting law.
- `ExactSpeed` is an `frr-core` type. D3 §13.5 (`HcKind`, `AuthSpeed`), §26 rule rows and §15 cite it; none redefines it.

**DESIGN.** Multiply and sum with checks in the widened domain. A value product can overflow signed `i128` even when both operands fit in `u64`. Mission limits bound totals before admission where the bound is known. The same checks guard each commit and report. An overflow is an invalid computation and has no successful quantity receipt.

| View | Exact input and conversion | Basis and rounding |
|---|---|---|
| Short-ton-miles | **DESIGN.** Divide kg·mm by the exact product of `907.18474 kg/short ton` and `1,609,344 mm/statute mile`. Use a rational conversion law. | Record the mass basis. B6:733 supplies the short-ton relation. The statute-mile convention follows B1:872. |
| Gross ton-miles (GTM) | **DESIGN.** Apply the same conversion to the gross kg·mm accumulator. | Register the equipment, tare and load inclusions for the output series. Apply any further scale, such as thousands, only in the output law. |
| Car-miles | **DESIGN.** Divide car·mm by `1,609,344 mm/statute mile`. | Add the distance for each eligible car. The report rule identifies loaded, empty and other included movement classes (§23 Paymaster, E087). |
| Tonnes and tonne-km | **DESIGN.** Convert from the corresponding exact mass and mass-distance accumulators. | Preserve the reporting series' basis and precision. Use the metric law for the ATTRAPI series (E090). |

**DESIGN.** Commit conservation residuals before display rounding. Split an eligible movement into consecutive legs, or regroup the same legs by yard, carrier or day, and its exact total is invariant for the same inclusion rule. Numeric display can vary with aggregation level. Publish the exact-total anchor, scale and lawful rounding for each display. An allocation whose parts must sum exactly to a rounded control total uses an explicit residual-allocation law with a stable tie key.

**DESIGN — Why.** A short ton times a mile generally fails to land on an integer when the operands are kg and mm. Rounding each event makes the answer depend on how the route was partitioned. The B6 usage counters and Paymaster reports consume the same exact ledger slice, while their eligibility and reporting conventions remain separately versioned (CF-03 and CF-06).

**DESIGN (`AmountResult<T>`; r7, DR E07 and EX-04).** A computed amount that may be supported only by bounds carries that fact in its type, so no consumer can coerce an interval into a point. `T` is any checked quantity of this section or `Money` (§32.3); the home is `frr-core`, beside `Money` and `Ratio` (§35.1). D7 §24.3 and §25.3 (`TerminalReport`, `ValueDecomp`, capital cards) and D8 §28.7 (terminal values and paired deltas) use it and do not redefine it.

```rust
pub enum AmountResult<T> {
    Point { value: T, bounds: Option<(T, T)> },               // an identified value; `bounds` encloses it when present
    Bounded { lo: T, hi: T },                                 // only the enclosure is supported; there is no point
    Unresolved { bounds: Option<(T, T)>, reason: UnresolvedReason }, // not resolved; partial bounds only if proved
}
pub enum UnresolvedReason {
    Unpaired,                      // a difference was requested of operands with no common pairing witness
    OutsideSupport,                // the request lies outside the admitted support or sensitivity domain
    Overflow,                      // a checked operation overflowed (MoneyFault::Overflow, §32.3)
    MissingEvidence(RefusalCode),  // a required input was refused or unavailable (§32.6)
}
pub struct PairingWitness { pub scenario_set: ContentHash, pub draws: ContentHash, pub support: ContentHash }
```

- **Bounds semantics.** `bounds`, `lo` and `hi` are deterministic enclosures (D2 §8.3 `GuaranteeKind::DeterministicEnclosure`) unless the producing receipt states another guarantee kind. A statistical interval of an amount travels as a D2 §8 `ConfidenceRegion` beside the result, never inside `bounds`, so interval arithmetic below is never applied to a coverage claim. Constructors check `lo ≤ hi` and `lo ≤ value ≤ hi`.
- **Paired-difference rule.** A difference `a − b` of two results is a `Point` only when both operands are `Point`s computed under one `PairingWitness` (the same scenario set, keyed draws and support; §24.5, §36.3); its value is `a.value − b.value`, and its bounds come from the paired-difference enclosure, never from the marginal bounds. Otherwise: (1) two deterministic enclosures give `Bounded { lo: a.lo − b.hi, hi: a.hi − b.lo }`, where a `Point` without bounds counts as the degenerate enclosure `[value, value]` only if both operands share the pairing witness; (2) any `Bounded` operand yields at best `Bounded`, never a `Point`, and no midpoint is ever taken; (3) any `Unresolved` operand yields `Unresolved`, keeping bounds only when rule (1) applies to proved partial bounds; (4) unpaired points with no enclosure yield `Unresolved { reason: Unpaired }`; (5) every subtraction is checked, and overflow yields `Unresolved { reason: Overflow }`. Sums follow the same rules with `lo_a + lo_b` and `hi_a + hi_b`.
- **Counterexample, control and mutant (DR suite case 13, BD-0344).** With `a = Bounded { lo: 0, hi: 10 }` and `b = Point { value: 3, bounds: None }` under one pairing witness, the difference is `Bounded { lo: −3, hi: 7 }` (control). A mutant `mut-dr-13-midpoint` that returns `Point { value: 2 }` from the midpoint 5 must fail. For `a = Point { value: 100, bounds: Some((90, 110)) }` and `b = Point { value: 95, bounds: Some((85, 105)) }` with no pairing witness, rule (1) gives the valid but wide `Bounded { lo: −15, hi: 25 }` (110 − 105 = 5 would be a point only under pairing); the same arms under one pairing witness give `Point { value: 5, .. }` with the paired-difference enclosure. A mutant that labels the unpaired `[−15, 25]` as the paired result, or reports the paired `Point` from marginal subtraction, must fail.
- **Typed equations (r7, DR EX-04; DR suite case 14, BD-0344).** A registered equation or reference function names its operand and result units, its value perimeter and its domain assumptions, and compiles against the newtypes above, so a dimension error is a compile error rather than a review finding. The plant: comparing a block shadow price in dollars with a delay in car-hours. Control: `Money` per car-hour times `CarHours` gives `Money`, and the comparison is made between two `Money` values. Mutant `mut-dr-14-units`, which compares the `Money` value with the `CarHours` count through their raw integers, must fail to compile, and the §44.4 plan-check equation lint must reject the same comparison written in a registered equation (§35.2).

### 32.3 Money and dated FX

```rust
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Currency { Usd, Cad, Mxn }

pub struct Money {
    minor: i128,
    currency: Currency,
}
pub struct FxRate {
    from: Currency,
    to: Currency,
    // Quoted target minor units per source minor unit.
    numerator: u128,
    denominator: core::num::NonZeroU128,
    observation_date: CivilDate,
    rate_kind: FxRateKind,
    evidence: ClaimRef, // opaque reference defined in frr-core; Gauge resolves it under §8; for a synthetic
                        // world's rate it resolves to the world card's FxPathCard series (D4 §14.3; r6b, CO6-I2-8 (b))
    conversion_law: ConversionLawId,
    selection: Digest,  // Paymaster selection witness, verified by the caller before pure arithmetic (r4)
}
pub trait MonetaryArithmetic {
    fn checked_add(&self, lhs: Money, rhs: Money) -> Result<Money, MoneyFault>;
    fn translate(
        &self, amount: Money, rate: &FxRate, policy: ReportScale,
    ) -> Result<(Money, FxReceipt), MoneyFault>;
}
// Supporting declarations (round 3 type lint; DESIGN sketches).
pub enum FxRateKind { DailyReference, PeriodAverage, PeriodEnd, OtherRegistered(RateKindId) }
pub struct FxReceipt {          // r6, R6 review F item 5: binds the amounts it certifies (was rate, unrounded, policy)
    rate: Digest,               // canonical FxRate, including its direction, vintage and selection witness
    input: Money,
    output: Money,
    residual: RationalReceipt,  // exact translated amount less `output`, in target minor units
    policy: ReportScale,
}
pub enum MoneyFault { Overflow, CurrencyMismatch, RateDirectionMismatch, MissingRate,
                       RegistryAlias, InexactRounding } // r7 (DR EX-03): the money-core adapter's two refusals
// Money-core adapter binding (r7, DR EX-03; §34.2 "Money core reuse"). Bounds-only money is
// AmountResult<Money> (§32.2), never a Money with an invented point.
pub struct MoneyRegistryBinding {
    registry: ContentHash,      // the unit registry whose index `unit` is; an index alone names nothing
    unit: u32,                  // FA's registry-local UnitId
    currency: Currency,
    scale: u8,                  // minor-unit decimal places; supplied to FA from here, never by the caller
}
```

**DESIGN — Why integer minor units, and why `i128` (round 3; fresh-eyes J7).** Money is an integer count of a currency's minor unit, because a binary float cannot represent most cent values and FA certifies to the cent (§23). The width is set by intermediate products, not by stored balances. `i64::MAX` is 9,223,372,036,854,775,807 (about 9.2×10¹⁸), which is about 9.2×10¹⁶ dollars in cents. That is ample for any one balance. `i128::MAX` is about 1.7×10³⁸. Three products that the plan computes exactly overflow `i64` long before any balance does:
- **Quantity-priced charges.** The mass-distance accumulator already exceeds `i64`: BNSF's 2025 gross ton-miles are about 1.64×10²¹ kg·mm (§15). One short-ton-mile is 4,562,413,494,408/3,125 kg·mm (about 1.46×10⁹). A charge is quantity × rate ÷ that constant, kept as an exact rational until the one registered rounding. Take a rate of 4 cents per short-ton-mile, stated to 10⁻⁴ cent. On that accumulator the numerator is 1.64×10²¹ × 4×10⁴ × 10⁵ ≈ 6.6×10³⁰. That is about 7×10¹¹ times `i64::MAX` and about 4×10⁻⁸ of `i128::MAX`.
- **FX translation.** `FxRate` carries `numerator / denominator` in target minor units per source minor unit. Take an illustrative book total of 2.5×10¹² cents (25 billion dollars) translated at a rate quoted to eight decimal places, a numerator of order 1.37×10⁸. The product before division is about 3.4×10²⁰, which already exceeds `i64`.
- **Exact sums across currencies.** A consolidated total sums several translated terms exactly before its single rounding, so that the result does not depend on how the terms were grouped (§32.2). The terms share the product of their rate denominators. With two eight-decimal rates that is 10¹⁶, so the 2.5×10¹²-cent term above carries about 2.5×10²⁸.

With `i64`, each of these either refuses as an overflow or must round early. Early rounding makes a total depend on how a route or a book was partitioned, which §32.2 forbids. A bignum would fit the values, but it allocates in hot pricing and posting loops and has no fixed record size. `i128` is the narrowest native fixed-width integer with the headroom. Its cost is 16 bytes per amount and a canonical decimal string at boundaries that lack 128-bit integers: JSON, and SQLite's 64-bit `INTEGER` behind the fsqlite store. It does not remove the need for checks, because a product of two operands that each fit in `u64` can still exceed `i128` (§32.2), so every product and sum stays checked. The same reasoning sets the `i128` width of `ReportedQuantity.scaled_integer` and of the `KgMm` accumulator (§32.2).

**DESIGN (r4, R4 review F item 6; was one paragraph binding source, vintage, direction and window, with `observation_date` the only date).** Preserve the functional-currency amount through accrual and settlement. Paymaster binds each rate selection to the translation purpose, observation date or averaging window, applicability date or window, source release and the principal's eligible information cut. Record the exact source series and field, publication or official notice, and source and target unit scales. Distinguish spot, closing, period average, indicative analytical reference and any contractually or legally specified payment convention. Rule Book supplies the applicability predicate where required. A missing eligible value refuses unless the purpose expressly admits a bounded carry-forward with its own age and provenance.

**DESIGN.** A derived cross-rate binds the ordered legs and each leg's admission and publication cut, uses the exact rational through composition, and rounds once under the registered law. The conversion receipt binds the selection witness, rate vintage, direction, effective window, input amount, output amount, residual and rounding law. A currency mismatch refuses. A reversal identifies its original and follows the registered reversal law. Cross-currency arithmetic checks intermediate and final bounds, and boundary formats without exact `i128` use a canonical decimal string.

**DESIGN.** App. J.5 lists the public indicative candidate (SRC-CA-023, Bank of Canada) and the Mexican FIX and payment candidate (SRC-MX-012, Banco de México). Select them only under an admitted purpose; Waybill reviews use and redistribution. A calendar date on a source row does not establish that its value was published or delivered by a study's cut. Inside a sealed synthetic world neither series is used: each rate is an `FxRate` from the world card's `FxPathCard` series (D4 §14.3; `DailyReference`, one per world day, under the series' registered `ConversionLawId`), whose `evidence` resolves to the card, and a world day with no rate gives `MoneyFault::MissingRate` (D7 §23.6; r6b, R6 fresh-eyes #9, CO6-I2-8 (b)).

**FACT (publisher pages read 2026-11-28).** The Bank of Canada publishes indicative daily exchange rates once each business day by 16:30 ET, quoted in Canadian dollars per unit of foreign currency (series include FXUSDCAD and FXMXNCAD), and publishes monthly averages separately. Its Valet API documentation says data can appear in the API later than on the website, and its terms require attribution and describe the rates as for statistical and analytical purposes. Banco de México's exchange-rate table has separate columns for the date, the FIX, its publication in the DOF and the rate "para pagos": the rate published in the DOF is the FIX determined on the previous banking day, and the payment rate for USD obligations payable in Mexico is the rate published in the DOF on the previous banking day. Selecting one of these to satisfy a rail contract or accounting purpose remains §22/§23's, with §26 where applicable.

**FACT.** In the FA survey pin, USD and CAD are registered units, MXN is absent, and cross-book consolidation and translation posting are outstanding. FA separates effective dating from recorded commit sequence. R3:44–50, 77–86 and 234–238. At the r7 re-read (`f32c64a6`), FA's README still lists consolidation across books, with translation and CTA, as not available yet, and FA now carries a separate pure `fa-money-core` crate; §34.2 evaluates it as the arithmetic engine under `MoneyRegistryBinding` (r7, DR EX-03, DR §4). `MoneyFault::RegistryAlias` maps to RC-532 (App. B.6).

**DESIGN.** An FA capability failure narrows the certification claim in the affected accounting lane. MXN remains a first-class simulation currency. Retain its amount and intended book identity in a pending intent. Paymaster owns real-book certification, translation claims, two-book pending pairs and reconciliation (§23, CF-06, C-B5-03). An analytical translation does not confer an FA receipt.

### 32.4 The four clocks and operating calendars

```rust
pub struct UtcMillis(i64);            // r7 (DR P-12): POSIX milliseconds since 1970-01-01T00:00:00Z on the
                                      // TimeScale::PosixMs profile below (86,400,000 ms per UTC day, no leap
                                      // seconds); was an unqualified "UTC" count. Elapsed time across a leap
                                      // second is not exact on this scale (see "Time scale and conversion")
pub struct ScenarioEpoch {
    origin: UtcMillis,
    calendar_rules: Digest,
}
pub struct OperatingCalendar {
    zone_rules: ZoneRulesId,
    rule_revision: Digest,
    local_day_boundary: LocalTime,
    boundary_resolution: LocalResolution,
}
pub enum LocalResolution {
    RequireOffset,
    EarlierOccurrence,
    LaterOccurrence,
    FirstValidInstantAfterGap,
}
pub struct ZoneRulesId(String);       // an IANA time-zone identifier, e.g. "America/Chicago"; its rules
                                      // are pinned by OperatingCalendar.rule_revision (a tzdata digest).
                                      // Round 3: was SmolStr, a third-party type with no §34 admission
                                      // row; an interned or inline form is an implementation choice
                                      // that would need GATE-SUITE-1 admission (R15 type lint)
pub struct CivilDate {                // proleptic Gregorian date, no zone
    year: i32,
    month: u8,                        // 1..=12
    day: u8,                          // 1..=31, validated against month and year
}
pub struct LocalTime {                // wall-clock time of day, no zone
    hour: u8,                         // 0..=23
    minute: u8,                       // 0..=59
    second: u8,                       // 0..=59; a source label with second 60 is staged as
                                      // TimeLabelEvidence::LeapSecond and never becomes a LocalTime (r7, DR P-12)
    millis: u16,                      // 0..=999
}
pub struct LocalDateTime {            // a civil date-time as stated, before any zone resolution
    date: CivilDate,
    time: LocalTime,
}
pub enum LocalTimeEvidence {          // what the source says beyond the local label
    None,                             // unambiguous label; refused if the pinned rules make it ambiguous or nonexistent
    StatedOffset { minutes_east: i16 }, // the source states the UTC offset
    Occurrence(LocalResolution),      // the source or the calendar policy names the occurrence
}
pub trait CalendarArithmetic {
    fn operating_day(
        &self, at: UtcMillis, calendar: &OperatingCalendar,
    ) -> Result<CivilDate, CalendarFault>;
    fn resolve_local(
        &self, local: LocalDateTime, calendar: &OperatingCalendar,
        evidence: LocalTimeEvidence,
    ) -> Result<UtcMillis, CalendarFault>;
}
// Supporting declaration (round 3 type lint; DESIGN sketch).
pub enum CalendarFault { UnknownZoneRules, AmbiguousLocalTime, NonexistentLocalTime, OutsideRuleRevision,
                         LeapSecondLabel, UndeclaredScale } // r7 (DR P-12): the two scale refusals below
// Time scale and conversion (r7, DR P-12). Every instant source and clock witness declares both.
pub enum TimeScale {
    PosixMs,                                   // UtcMillis: UTC labels with every day 86,400 s; leap seconds not representable
    Utc,                                       // UTC with leap seconds, as a source states it (RFC 3339 second 60)
    Smeared { function: SmearFunctionId },     // a provider clock that spreads a leap second over a declared window
    Tai,                                       // a continuous atomic scale, admitted only with its offset table
}
pub enum ConversionPolicy {
    LeapTable { table: ContentHash },          // convert under a registered leap-second table (IERS), pinned by digest
    RefuseLeapLabels,                          // stage a second-60 label as evidence and refuse its conversion, scoped
    SmearInverse { function: SmearFunctionId, table: ContentHash }, // invert a declared smear, with its bound
    NoLeapInSupport { from: UtcMillis, to: UtcMillis }, // exactness claimed only on a support with no leap second
}
pub enum TimeLabelEvidence { Ordinary, LeapSecond { label: LocalDateTime } } // a staged label and what it states
pub struct SmearFunctionId(u16);               // opaque; a registered smear law (window, shape, sign)
```

| Clock | Substrate use |
|---|---|
| Valid time | **DESIGN.** Preserve intervals, open bounds and unknowns in Gauge's form. Use an effective instrument or a bounded-lag observation interval to constrain the physical or legal change. |
| Record or first-known time | **DESIGN.** Preserve the committed anchor and provenance of first knowledge. A release diff can constrain discovery. Hindcasts apply the relevant knowledge and delivery cuts. |
| Publication time | **DESIGN.** Preserve the source's release time and its precision. A date-only release stays date precision. |
| Simulation tick | **DESIGN.** Use checked `epoch + tick` for calendar lookup. A decision point carries a tick. Runtime deadlines, workstation time and lab virtual time have their own representations in Ballast. |

**DESIGN (r4, R4 review F item 7; was "Pin zone rules in the scenario manifest", with the source-to-zone assignment unspecified).** The operating day is the interval between successive occurrences of a configured local boundary. Pin the zone rules and the effective-dated assignment of an operating location and purpose to its calendar in the scenario manifest. Use the publisher's declared time basis for a report, the instrument's governing time basis for a legal or contractual date, and the carrier's declared calendar for an operating day. Preserve the assignment evidence alongside the original label, zone and resolution evidence. An ambiguous local time needs an offset or an allowed occurrence under the applicable calendar policy. A nonexistent local time refuses unless the versioned rule supplies its resolution. An unresolved assignment requires an explicit scenario choice or a scoped refusal. Resolve boundaries to instants before computing elapsed time. HOS uses actual duty intervals and the applicable Rule Book jurisdiction. Train Plan calendars, Crew rules and FA close calendars declare their own cuts (§§16, 20, 23, 26).

**FACT (read 2026-11-28).** Mexico's *Ley de los Husos Horarios en los Estados Unidos Mexicanos* (DOF 2022-10-28) distinguishes the standard zones from the northern border municipalities that keep seasonal time with the United States; Nuevo Laredo is among those listed in article 5, section I, and Monterrey is not. IANA tzdata 2026f places Nuevo Laredo in `America/Matamoros` (seasonal time, UTC−6/−5) and Monterrey in `America/Monterrey` (UTC−6 year-round). **DESIGN.** Pin the legal vintage and the zone-data revision for an admitted Mexican mapping. In the post-amendment fixture, 2026-11-01 01:30 in Nuevo Laredo resolves to 06:30 UTC or 07:30 UTC with the correct occurrence evidence and refuses without it. Monterrey's same civil label resolves once, to 07:30 UTC. A planted country-level assignment must fail. These are civil-clock fixtures; Mexican crew-rule applicability is governed separately by ID-10. ([LHHEUM](https://www.diputados.gob.mx/LeyesBiblio/pdf/LHHEUM.pdf); [IANA Time Zone Database](https://www.iana.org/time-zones).)

**DESIGN (types; round 2, I1 hand-off).** `ZoneRulesId`, `CivilDate`, `LocalTime`, `LocalDateTime` and `LocalTimeEvidence` above are `frr-core` wire types owned here. `resolve_local` refuses `LocalTimeEvidence::None` on an ambiguous or nonexistent label rather than guessing, and a `StatedOffset` that the pinned rules do not allow at that label is a `CalendarFault`. Gauge's `CivilInstant` (D2 §6.3) is the stated valid-time instant built from these types: a `LocalDateTime` in a named `ZoneRulesId` with pinned rules and its evidence. It converts to `UtcMillis` only through `resolve_local`; a date-only instrument is a date interval, not a `CivilInstant`. This section does not restate that definition.

**DESIGN — Why.** During a fall-back, two reports with one local clock label can differ in delivery order. During spring-forward, a civil period can span fewer elapsed hours than its clock labels suggest. The tagged instant plus calendar policy preserves both readings. A publication time used as an effective date can also exclude the actual change from a backtest (C-B1-01). The same law governs an elapsed-time tariff: the M1 demurrage instrument counts elapsed milliseconds between the resolved placement and release instants, and a civil-day tariff is a separately registered instrument with its own boundary rules (D7 §22.8.1; r7, DR P-11). Placing at 2026-03-07 08:00 and releasing at 2026-03-10 08:30 in `America/New_York` resolves to 13:00Z and 12:30Z, 71.5 elapsed hours, while subtracting the civil labels gives 72.5 (recomputed r7).

**DESIGN (time scale and conversion; r7, DR P-12; was "UtcMillis has none", with no scale contract).** `UtcMillis` is a POSIX-millisecond profile, which is a valid representation choice that cannot name an inserted leap second. Every instant source and every `ClockWitness` therefore declares its `TimeScale` and `ConversionPolicy`:
- **POSIX profile.** An instant on `PosixMs` is exact only on a support that contains no leap second (`NoLeapInSupport`), or after conversion under a pinned `LeapTable`. Across the 2016-12-31 leap second, `2016-12-31T23:59:59Z` to `2017-01-01T00:00:01Z` is 2 s of POSIX difference and 3 SI seconds; an exact elapsed claim across it needs `LeapTable` or is refused with `CalendarFault::UndeclaredScale`.
- **Leap-second labels.** A source label `2016-12-31T23:59:60Z` is preserved in staging as `TimeLabelEvidence::LeapSecond` and converted only under a registered `LeapTable`; otherwise it is refused with `CalendarFault::LeapSecondLabel`, scoped to that record. It is never silently clamped to `23:59:59` or rolled to `00:00:00`.
- **Smeared sources.** A smeared provider clock carries its registered smear function, and its readings convert only through `SmearInverse` with the inverse's bound added to the witness uncertainty. An undeclared smear makes the reading's scale unknown: a commitment near a cutoff resolves `Unresolved`, never "exact UTC", early or late.
- **Witness bound.** `ClockWitness.uncertainty_bound_ms` includes the conversion uncertainty of its scale as well as synchronization error. Exact elapsed-time claims, such as HOS duty intervals or a demurrage clock, need an admitted continuous scale or an explicit support restriction; for railroad operating work the restriction `NoLeapInSupport` normally holds and is recorded, not assumed.
- **Refusals.** `CalendarFault::UndeclaredScale` maps to RC-530 and `CalendarFault::LeapSecondLabel` to RC-531, both in the 5xx integrity family (App. B.6; D8 §31.7). Each is scoped to the record or claim that needs the exact instant; the rest of the run continues.
- **Fixtures (BD-0345; PO-DET-7).** (1) The historical leap-second label above, refused without a table; with the pinned IERS table it converts to the `Tai` instant one SI second before that of `2017-01-01T00:00:00Z`, so elapsed SI durations across it are exact, while its `PosixMs` rendering stays flagged as ambiguous. (2) A positive 24-hour linear smear from 2016-12-31T12:00Z to 2017-01-01T12:00Z (an illustrative registered smear law, 86,400 labelled seconds over 86,401 SI seconds): a commitment stamped `2017-01-01T00:00:00.300` on the smeared clock is at UTC `2016-12-31T23:59:60.800`, 0.2 s before a `2017-01-01T00:00:00Z` cutoff, though read as plain UTC it looks 0.3 s late; with the smear declared the receipt resolves "before" within the inverse's bound, and with the smear undeclared it stays unresolved. (3) A no-leap ordinary interval on `PosixMs`, exact under `NoLeapInSupport`. A mutant `mut-dr-p12-clamp` that clamps second 60 to 59, and a mutant `mut-dr-p12-smear-as-utc` that reads a smeared stamp as UTC, must each fail. The smear arithmetic is recomputed in the r7 log.

**FACT (read 2026-11-28).** RFC 3339 §5.6 allows `time-second` values 00–60 "based on leap second", and §5.7 says the value "60" may occur at the end of months in which a leap second occurs and that a subtracted leap second makes "58" the maximum. RFC 9557 updates RFC 3339 so that the offset `Z` is "no longer understood to 'imply that UTC is the preferred reference point for the specified time'", and defines UTC as maintained with leap seconds as announced by the IERS. The IERS `Leap_Second.dat` table (updated through Bulletin C 72, July 2026; expires 2027-06-28) gives TAI−UTC = 37 s from 2017-01-01, so a leap second was inserted at the end of 2016-12-31, and lists none since. ([RFC 3339](https://www.rfc-editor.org/rfc/rfc3339.txt); [RFC 9557](https://www.rfc-editor.org/rfc/rfc9557.txt); [IERS table](https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat).)

**DESIGN (clock witness; round 2, I1 hand-off for D2 §10.2).** Gauge's forecast ledger stamps every forecast commitment itself; the caller supplies no timestamp. Its `ForecastCommitWitness.clock: ClockWitnessRef` (D2 §10.2; was `ForecastRegistration.clock`, round 3) names a registered clock witness, defined here:

```rust
pub struct ClockWitness {
    id: ClockWitnessId,             // registered in registries/clock_witnesses.toml
    revision: Digest,               // the registry row's revision; a changed source or bound is a new revision
    source: ClockSource,
    scale: TimeScale,               // r7 (DR P-12): the scale the source's readings are on
    conversion: ConversionPolicy,   // r7 (DR P-12): how readings convert to UtcMillis, or refuse
    precision_ms: u32,              // declared reading granularity
    uncertainty_bound_ms: u32,      // declared bound on |reading − UTC| while the evidence below holds, including
                                    // the scale-conversion uncertainty (r7, DR P-12; was synchronization error only)
}
pub enum ClockSource {
    HostRealtime { sync_policy: SyncPolicyRef },     // host clock under a registered synchronization policy
    ExternalTimestamp { authority: TimestampAuthorityRef }, // a registered third-party timestamp token
    SimulatedEpoch { epoch: ScenarioEpoch },         // sealed or gym worlds: epoch + tick, no host clock
}
pub struct ClockReading {             // immutable evidence, appended for the named durable commit
    witness: ClockWitnessId,
    witness_revision: Digest,
    commit: CommitAnchor,             // the ledger commit it binds (cell, head, sequence); the equality check on attachment
    earliest: Option<UtcMillis>,      // lower bound on the durable commit, only when the observation proves one
    latest: UtcMillis,                // conservative upper bound on the durable commit
    evidence: ContentHash,            // sync record or timestamp token, as captured
    status: ReadingStatus,            // Within | BoundExceeded | EvidenceMissing
}
pub enum ReadingStatus { Within, BoundExceeded, EvidenceMissing }
pub struct CommitAnchor { cell: CellId, head: CellCommitRef, sequence: u64 } // round 3 type lint; from the comment above
```

- **What it attests (round 3; R3 review F item 3).** A bound on when the ledger commit at `commit` became durable, on the UTC timescale, from the named source under its declared bound. Each source proves a different side:
  - `HostRealtime`: the trusted writer samples the clock before the write and again after durable publication (§33.4). It widens each endpoint outward by the precision and the synchronization bound, which gives both `earliest` and `latest`. A sample taken before the write alone bounds nothing, because the commit can become durable after the cutoff.
  - `ExternalTimestamp`: proves an upper bound only. The trusted writer submits a domain-separated digest of the verified **committed** prefix after durability, then validates the returned imprint, the authority and the time bound. `earliest` stays `None`. **FACT** (RFC 3161 §1 and §2.4.2, read 2026-11-28): "A time-stamping service supports assertions of proof that a datum existed before a particular time", and `genTime` "is the time at which the time-stamp token has been created by the TSA", so a token gives no lower bound on the commit. A token over a prepared but uncommitted root, or over the wrong root, is ineligible.
  - `SimulatedEpoch`: witnesses the simulated commit only.

  A reading attests nothing about a source's valid time, publication time or first knowledge (the other three clocks above), and nothing about the ledger's internal order, which the commit anchor already fixes. Those stay separate evidence.
- **Use in D2 §10.2.** Each candidate and baseline commitment needs its own eligible reading whose `latest` precedes the target period's start instant, resolved under the operating calendar above. A lower bound at or after the start establishes lateness. An upper bound at or after the start without such a lower bound leaves precedence unresolved. A reading with status `BoundExceeded` or `EvidenceMissing` confers no prospective eligibility. The ledger stores the immutable forecast and its commit anchor first, makes them durable, then appends the `ForecastCommitWitness` for that exact anchor; an idempotent retry recovers a witness already appended for the same anchor (D2 §10.2). The committed prefix that the witness covers excludes the attachment itself. If recovery finds the attachment absent, the forecast stays unqualified until an eligible bound exists. D2 cites the witness as `ClockWitnessRef` (resolved to `ClockWitness` plus the attached `ClockReading`) and this section as its registry owner. BD-0022 builds the ledger with an injectable witness and controlled fixtures, and BD-0159 exercises the adverse cases. Which source runs live (host synchronization under a registered policy, or a registered third-party authority) is a measured admission choice before live enrollment (BD-0156). The first implementation may run only the local and simulated profiles.
- **Pinned for replay.** The reading is a recorded input. Replay and audit read the stored `ClockReading` and its captured evidence by content hash, on the fixed-input path; they never query a host clock. A witness revision is pinned in the run manifest like any registry revision. In sealed or gym worlds the source is `SimulatedEpoch`, so the reading is a pure function of epoch and tick and replays at D0. Runtime deadlines, workstation time and lab virtual time stay separate representations in Ballast (§33) and can never produce a reading.
- **Registry.** `registries/clock_witnesses.toml` lists each witness with its source kind, time scale, conversion policy (with the pinned leap table or smear function, r7, DR P-12), synchronization policy or timestamp authority, precision and uncertainty bound. A source whose evidence at the commit cannot show the declared bound yields `BoundExceeded`, never a tighter interval. No synchronization method or timestamp authority is chosen yet; the bound is whatever the registered evidence supports (OPEN-RT-1 covers the crew-window clocks, not this witness).


### 32.5 CRS, elevation and linear references

**FACT.** The surveyed geospatial pieces are `fsqlite-ext-rtree` for R-tree/geopoly, `fsci-spatial` for `KDTree`, `fmine-crs` for UTM and Helmert, and `fdop-types::geo` for WGS84, ECEF and ENU. The survey found no PROJ/EPSG layer. R4:274–280 and E044. `KDTree` is present in `frankenscipy/crates/fsci-spatial/src/lib.rs:3108`.

```rust
pub enum HorizontalFrame {
    Wgs84,
    Nad83_2011,
    Nad83Csrs,
    Itrf2008,
    OtherRegistered(FrameId),
    Unregistered,
}
pub struct GeoPoint {
    lon_e7: i32,
    lat_e7: i32,
    frame: HorizontalFrame,
    realization: Option<RealizationId>,
    coordinate_epoch: Option<CoordinateEpoch>,
}
pub struct ProjectedSourcePoint {      // r4, R4 review F item 5: staging form for projected ordinates
    raw_object: Digest,
    ordinate_locator: String,          // feature and vertex locator in the immutable source object
    crs_definition: Digest,            // exact source CRS declaration, including projected axes and units
    coordinate_epoch: Option<CoordinateEpoch>,
}
pub struct HorizontalTransformReceipt {
    source_crs: Digest,
    admission: TransformId,
    normalized: GeoPoint,
}
pub struct Height {
    mm: i64,
    vertical_datum: VerticalDatumId,
    reference: HeightReference, // ellipsoidal or orthometric, as declared
}
pub struct TransformAdmission {
    horizontal: TransformId,
    vertical: Option<TransformId>,
    area: SupportRef,
    error_bound_mm: u64,
    controls: Digest,
}
pub struct MilepostQuery {
    route: LrsRouteRef, // owned by §12
    route_revision: Digest,
    marker: LinearReferenceValue,
    equation_side: Option<MilepostEquationSide>,
}
// Supporting declarations (round 3 type lint; DESIGN sketches; §12 owns the LRS semantics).
pub struct CoordinateEpoch { decimal_year_milli: u32 } // a dynamic-frame epoch, e.g. 2010.0 is 2_010_000
pub enum HeightReference { Ellipsoidal, Orthometric }
pub struct LinearReferenceValue { marker: String, offset_mm: i64 } // posted marker label and measured offset from it
pub enum MilepostEquationSide { Back, Ahead } // the side of a milepost equation the value is read on
```

- **DESIGN.** These are accepted frame *tags*. A specific source declares its realization, coordinate epoch where relevant, axis order, units and support. ITRF2008 is in scope for Mexican sources that declare it. Country alone supplies no datum. Preserve unknown frame values in staging and refuse quantitative joins until supported.
- **DESIGN (r4, R4 review F item 5).** `GeoPoint` contains angular longitude and latitude only. Stage projected ordinates through `ProjectedSourcePoint` and decode them using the source CRS, axis order and units. Preserve the original bytes, realization, coordinate epoch where declared and source support. Apply the registered inverse projection and frame operation for that exact source declaration before quantizing the admitted result to E7. The transform admission's area, controls and error budget include the output quantization. Check independent forward control points as well as round trips, because a forward and inverse pair with the same mistaken projection round-trips. An unknown source frame, projection or required epoch stays staged and quantitative joins refuse until supported. No runtime GIS dependency is added (§34).
- **FACT.** App. J's pinned SRC-MX-001 declaration uses `Mexico_ITRF2008_LCC` in metres and states no EPSG code (D3 §12.6, App. J.1); matching it to EPSG:6372 is an inference from the parameters. EPSG:6372 ("Mexico ITRF2008 / LCC"), read through the EPSG registry API on 2026-11-28 (the epsg.org web pages refused automated access with HTTP 403, so they were not read), is a Lambert conformal conic with latitude of false origin 12° N, longitude of false origin 102° W, standard parallels 17.5° N and 29.5° N, false easting 2,500,000 m and false northing 0 m, on the Mexico ITRF2008 datum (GRS 1980 ellipsoid, coordinate epoch 2010.0), with axes listed northing then easting. INEGI publishes the same origin and false easting ([INEGI EPSG:6372 reference](https://www.inegi.org.mx/contenidos/productos/prod_serv/contenidos/espanol/bvinegi/productos/nueva_estruc/889463923299.pdf)). SRC-US-014 illustrates a different projected unit, US survey feet (EPSG:2264). Preserve the declaration from each observed source release and record any interpretation of its authority identifier as such.
- **DESIGN.** A Z ordinate without admitted vertical reference evidence stays in the source object. A qualifying horizontal transformation can support an admitted geometry slice while the corresponding grade remains unresolved.
- **DESIGN.** B1's 2 m allowance is a coarse-use hypothesis to check over actual source support. Use a tagged approximation only when the full error bound is inside the decision budget. A tight track match, a local curve or a grade calculation takes a registered transform or refuses. The coarse allowance supplies no universal conversion accuracy (B1:574–580, 860–872).
- **DESIGN.** Use the Roadbed geodesic length and ENU conventions for admitted geometry, publishing integer-mm lengths and a transform receipt. Use R-tree or nearest-neighbor results as candidate indexes. Confirm geometry and identity separately. A horizontal agreement supplies no vertical datum evidence.
- **DESIGN.** Derive grade from elevation difference over a defined horizontal run on consistent vertical support. Record DEM or survey vintage, vertical datum, resolution, interpolation, transform or geoid grid identity and uncertainty. Break a profile where the datum or coverage is unresolved. Boundary grades passed to Timetable are signed scaled ratios or intervals. Elevation data cannot supply superelevation (E091).
- **DESIGN.** Resolve a milepost by carrier, subdivision, route vintage, mileage unit and the applicable equation or discontinuity. Return versioned physical-span candidates with uncertainty. Ambiguous ties and route gaps remain visible. Persist link and offset in the twin and bind scenario resources to their span versions. A reset, duplicate post or numbering direction change preserves the identity already assigned under CF-01.

### 32.6 Runtime IDs, draw identity and refusal codes

```rust
pub struct EntityId<K> {
    slot: u32,
    generation: u32,
    kind: core::marker::PhantomData<K>,
}
pub struct StableEntityKey {
    kind: EntityKind,
    lineage: LogicalLineageId, // world identity assigns it independent of arena allocation
}
// DrawKey is the §15.10 contract implemented in frr-core::rng (ID-46): (world, stream, stable entity key, ordinal).
// §15.10 also owns the Philox counter packing and the u32 extraction; this part does not redefine either.
// The former D9 sketch `DrawAddress { world, stream, entity, ordinal }` is retired in favour of DrawKey.
pub struct PublicRefusal {
    code: RefusalCode,
    binding_rule: RuleRef,
    visible_as_of: ActorAnchor,
    repairs: Vec<RankedRepair>,
}
// Supporting declarations (round 3 type lint; DESIGN sketches; D8 §31.7 owns the registry and the full Repair).
pub struct RefusalCode(u16);          // RC-nnn; the hundreds digit is the family
pub struct ActorAnchor { anchor: AnchorRef, delivered_at: UtcMillis } // the actor-visible cut the check used
pub struct RankedRepair { reference: RepairRef, rank: u8, proposal: Digest, why: String }
// r5 (CO5-I5-7 (a)): `reference` matches D8 §31.12's `Repair.reference`, the opaque authenticated handle that
// `decide.propose` resolves; `rank` is display order only (two rank-1 repairs can coexist on one cut).
```

**DESIGN.** Validate the kind on decode and the generation on use. A generation that would wrap retires the slot. Snapshots preserve allocator state, live IDs and the stable draw mapping. A genuine replacement can mint a new stochastic identity when its physical interpretation warrants one. Moving an existing car to another slot, restoring, or changing worker count preserves the specified identity. §36 owns counter mapping and paired-stream tests.

**DESIGN.** `frr-core::refusal` consumes `registries/refusals.toml`. Generate `RC-nnn` encodings, allowed contexts, disclosure classes, exits and repair schema references. Map typed native errors at explicit adapters. Keep audit-only reasons and raw upstream errors out of the actor envelope. Repairs may use only the caller's delivered information. Registry tombstones reserve retired numbers. Crosswalk the conflicting B2 ended-episode and HOS examples to the B3 protocol and actor-safety families (`RC-601` and `RC-402` respectively). Assign any unresolved evidence and CRS numbers in the same registry review, with legacy strings recorded as source references (B3:559–578, B7:178, B8 CF-07).

### 32.7 Proof, gates and open work

| ID | **DESIGN** obligation or gate | Discriminating test |
|---|---|---|
| PO-DET-1 | Exact quantity and money arithmetic preserves basis and detects overflow. | Split and recombine movements. Plant leg rounding, a unit substitution, mixed-currency addition, a stale rate and widened-product overflow. Exercise both signs at rounding ties. In the FX fixture, 1.35 CAD/USD and 0.075 CAD/MXN imply exactly 18 MXN/USD before rounding (USD 10 translates to MXN 180); delay the MXN leg past the information cut and refuse the cross-rate. Give the three FIX date/column roles distinct values and verify the registered payment selection and a late-publication refusal. All fixture values are illustrative (r4, R4 review F item 6). |
| PO-DET-2 | Replay distinguishes physical validity, first knowledge, publication and tick. | Delay a report of a dated rights change. Add a spring gap, both fall-back occurrences and an operating-day cut. On a synthetic CA–US duty crossing, independently verify that the Canadian maximum-duty calculation retains duty from both countries and uses the duty-start time basis (rules 7.4 and 7.11). At M1 this case runs on a `RegimeScope::Synthetic { shaped_on: Some(Ca) }` regime (D7 §26.3's `Jurisdiction { Us, Ca, Mx }`; r5, CO5-I4-5 (d)), labelled synthetic, with no legal claim; the same case on the admitted Canadian rows runs under GATE-CREW-4 at M3, after BD-0233 (r5, D5 §20.4 "M1 runs no Canadian law"; CO5-I3-2 (d)). Plant border reset, destination-zone substitution, publication-as-valid and elapsed-local-time mutations. An MX assignment with the same measured intervals takes the applicable declared scenario profile or refuses under ID-10. For the clock witness (§32.4): a forecast commit whose reading straddles the period start stays unresolved, a `BoundExceeded` reading establishes no precedence, a caller-supplied stamp is refused, and replay reproduces each stamp from the stored reading with the host clock disabled. ([Transport Canada rules 7.4 and 7.11](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees), read 2026-11-27.) |
| PO-NET-20 | Transform and milepost lookups preserve uncertainty, support and versioned identity. | Counterexample with near-parallel tracks, repeated posts at an equation and mismatched vertical datums. Use independent controls before accepting a tight grade. For the registered Mexican Lambert definition, the manufactured projection origin maps from easting 2,500,000 m and northing 0 m to 102° W and 12° N in the declared geographic frame before any frame conversion. A second independently anchored non-origin point is required for admission. Plant a geographic-tag-only decode, axis swap, metre/US-survey-foot substitution and datum inference from a Z ordinate. The accepted horizontal control leaves grade unresolved when vertical evidence is absent (r4, R4 review F item 5). |
| PO-CAB-20 | Every emitted refusal belongs to the registry, its valid context and its disclosure class. | Round-trip each row through all surfaces. Plant an unregistered code and a truth-dependent repair. Extend Twin A/Twin B checks to reasons, timing and repair metadata (§27). |
| PO-DET-7 (new, r7, DR P-12) | Every instant and clock reading declares its time scale and conversion policy; no reading of unknown scale yields an exact instant or elapsed duration. | §32.4's three fixtures: the 2016-12-31T23:59:60Z label (refused without a table, converted with the pinned IERS table), the smeared stamp 0.2 s before a cutoff that reads 0.3 s late as plain UTC, and a no-leap ordinary interval. Mutants `mut-dr-p12-clamp` and `mut-dr-p12-smear-as-utc` must fail; a witness bound that omits the conversion uncertainty must fail its BD-0159 cutoff case. |
| PO-DET-8 (new, r7, DR E07, EX-04) | An `AmountResult<T>` never becomes a point its evidence does not support: a difference is a `Point` only under one `PairingWitness`, bounds stay deterministic enclosures, a sign-crossing or overflowing result is `Unresolved`, and a registered equation compiles only when its operand and result units agree. | §32.2's fixtures (BD-0344, DR suite cases 13 and 14): unpaired `Point{100,(90,110)}` − `Point{95,(85,105)}` gives `Bounded{−15,25}` and under a witness `Point{5}`; `Bounded{0,10}` − `Point{3}` gives `Bounded{−3,7}`. Mutants `mut-dr-13-midpoint` and `mut-dr-14-units` (a dollars-versus-car-hours comparison) must fail. |
| PO-DET-9 (new, r7, DR EX-03) | Money crossing the `fa-money-core` adapter keeps its registry unit binding: a mantissa is combined only with one whose `MoneyRegistryBinding` matches, a bare `UnitId` never crosses, and `ExactRequired` is checked before FA is called. | §34.2 "Money core reuse" battery (BD-0346, DR suite case 16) against the pinned revision and `frr-core`'s own `Money`: equal results on every case; the aliasing case is refused with RC-532. Mutant `mut-dr-ex03-bare-unit` must fail. |
| GATE-DET-INPUTS | **TARGET.** All frozen quantity, clock, ID and conversion fixtures pass on both reference ISAs before M1 exit. Unsupported CRS, FX and calendar cases take their declared refusal path. | Publish fixture denominators, law versions and mutation outcomes through Geometry Car (§39). The M1 receipt certifies no Canadian legal case: PO-DET-2's CA–US crossing runs on a synthetic CA-shaped regime, and its admitted-row run is GATE-CREW-4's at M3 (r5, CO5-I3-2 (d)). Pass: inputs certified. Fail: no M1 exit for the affected inputs (round 3: moved here from the §40.3 register row, which is now an index). |

| ID | **OPEN** decision or **DESIGN** assumption | Owner, test and default |
|---|---|---|
| A-NET-20 | **HYPOTHESIS.** Coarse source geometry can tolerate the budgeted frame approximation. | Roadbed compares independent control points within each source footprint. A wrong snap or bound violation removes the approximation for that use. |
| OPEN-NET-20 | **OPEN.** Which vertical transformations can support cross-border grades? | Roadbed and Rail Mill admit a grid or transform after datum, epoch, rights and control checks. Default to separate profiles with an unresolved seam. |
| OPEN-RT-1 | **OPEN.** Which clock and cut governs each crew accounting window and carrier operating day? | Extra Board and Rule Book qualify each calendar against source examples, including a cross-zone assignment. Unresolved rules restrict real applications to the supported scope. |

## 33. Ballast: the runtime

### 33.1 Doctrine and verdicts

- **DESIGN.** A world is the parallel work unit. The kernel is a pure caller-driven state machine. It sees explicit time, seeds, budgets and actions.
- **DESIGN.** A region has a named owner, admission limits and a drain contract. A request timeout and proof of quiescence are different outcomes.
- **DESIGN.** Durable state has a scoped writer and a committed anchor. Recoverable pending obligations survive process failure.
- **DESIGN.** Keep one Cab schema. Run real-effect release in `frr-release`, a distinct process and capability domain from the first real connection (DR-3).
- **DESIGN (r7, DR P-12).** Ballast's clocks keep separate jobs. A monotonic clock measures runtime deadlines, leases and drain budgets and never produces an instant. A host realtime reading enters evidence only as a §32.4 `ClockReading` from a registered witness, whose `TimeScale` and `ConversionPolicy` name the host's synchronization profile; an NTP step or a repeated second during the reading widens its bound or sets `BoundExceeded`, and a host clock that smears leap seconds is registered as `TimeScale::Smeared` with its function. Lab virtual time is neither.

| Item | Verdict and basis |
|---|---|
| Meso DES with replication parallelism | **DESIGN.** Confirmed-provisional with B8's causal, safety, RNG and runtime amendments (B8 §1.2). |
| Trains, crews or cars as runtime tasks | **DESIGN.** Refuted for the baseline (B2 H-004). The binding reasons are causal ordering, D0 determinism and replay (MF-3, ID-11). The E042 cost figures (with the ERR-1 correction) refute only the task tier; the fiber tier would cost about 2.7–6.9 s per 10⁷ children at the cited rates. Lab virtual time serves protocol tests. Train Sheet owns the simulated clock. |
| Sweeps | **DESIGN.** Bounded CPU, queue, retained results and working memory. Cancel-to-drain and responsiveness are separate exits of the same saturation test (C-B2-04). |
| Real effects | **DESIGN.** Preserve the exhaustive policy matrix. R3 is drafts. A separately named human approval path and standing releases use Interlocking's gates (C-B3-01, DR-3, OD-02/03). |

### 33.2 What is present in the pinned runtime

| Primitive | Checked evidence | Railroad use |
|---|---|---|
| Regions and narrowing | **FACT.** `CapSet` uses five Boolean parameters. `Cx::restrict` takes a narrowing type. `open_child_region` returns `ChildRegionOpening<Caps>` and checks spawn authority. `asupersync@v0.7.0:src/cx/cap.rs:76–102`, `src/cx/cx.rs:1573,4883–4905`. | **DESIGN.** Ballast owns construction and verifies child masks. Models take no `Cx`. |
| Cancellation, budget and obligations | **FACT.** The survey records cooperative request, drain and finalize, budget `meet`, two-phase obligations and advisory production budgets. `Budget::meet` is in `asupersync@v0.7.0:src/types/budget.rs:592`. R4:37–63. | **DESIGN.** Enforce hard admission, event, byte and authority limits in FrankenRailroads' own counters and transactions. Use runtime budgets for scheduling and cooperative cancellation. |
| Ordered sweep reduction | **FACT.** `Scope::map_reduce` bounds active maps and separately bounds retained work, reduces in input order and joins admitted children before terminal return. `asupersync@v0.7.0:src/cx/scope.rs:321–350`. | **DESIGN.** Preorder jobs by stable world address, and publish complete manifests from ordered results. |
| CPU fork/join | **FACT.** `Cx::scoped_cpu` is a blocking join. A spawn beyond `worker_cap` is refused and never queued. `asupersync@v0.7.0:src/cx/scoped_cpu.rs:323–339,353–396`. | **DESIGN.** Invoke on admitted blocking or dedicated compute capacity, with one admitted unit of execution per world. Reserve capacity for the joining thread as well as the child workers. |
| Blocking ownership | **FACT.** `Cx::spawn_blocking_drained` owns queued or running work through retirement. Saturation can delay even the retirement of cancelled queued work. `asupersync@v0.7.0:src/cx/cx.rs:5939–5964`. | **DESIGN.** Acquire budget before submission, hold it through actual retirement, and leave capacity for interactive work and finalizers. |
| Spork, sessions and watch | **FACT.** The tag has Spork, `AppSpec`, `CompiledSupervisor::bind_managed`, and session and watch modules. `asupersync@v0.7.0:src/lib.rs:241`, `src/app.rs:4032`, `src/supervision.rs:2253`, `src/channel/mod.rs:102–103`. | **DESIGN.** Isolate failed sessions, supervise dependencies of writers and projections, and use authorized watch snapshots for Cab. |
| Lab and DPOR | **FACT.** The tag exposes `run_until_quiescent_with_report` and `ScenarioRunner::explore_schedules`. Bounded deterministic exploration has the coverage limits in R4:71–79,160–165. `asupersync@v0.7.0:src/lab/runtime.rs:3741`, `src/lab/scenario_runner.rs:5737`. | **DESIGN.** Explore small protocol schedules, retain failing seeds and trace digests, and run separate native saturation tests. |
| Macaroons | **FACT.** The tag contains `MacaroonToken` and a separate protected third-party caveat API, alongside the legacy API. `asupersync@v0.7.0:src/cx/macaroon.rs:661,854–894,931`. | **DESIGN.** Admit first-party caveats only. Scope capability and authorization tests independently (§37). |

**FACT.** E042's tagged README reports 4.4–10.7 µs for spawn plus join from a task with four workers, 12–23× the reported Tokio comparison, 1.37–2.13 µs for the reported four-worker mpsc round trip, and 0.27–0.69 µs for the current-thread fiber comparison. At the illustrative `10⁷` events per simulated day, a spawn plus join for each event costs about 44–107 wall seconds per sim-day in overhead alone. At B2's illustrative `5.9×10⁶`, the same multiplication gives about 26–63 seconds. These are benchmark rates and conditional arithmetic, with Railroad workload measurements still due (ERR-1, C-B2-04, B7 §10, `asupersync@v0.7.0:README.md:1232–1239`).

**DESIGN (MF-3, ID-11).** Causal ordering, D0 determinism and replay decide the entity/task boundary. The fiber figure implies about 2.7–6.9 seconds per 10⁷ children under the cited benchmark rates, so cost alone would not exclude a fiber tier. The task-tier cost result above applies to the task tier only.

### 33.3 Admission, session mechanics and cancellation

```rust
pub struct SweepLimits {
    active_worlds: core::num::NonZeroUsize,
    queued_worlds: usize,
    retained_results: usize,
    working_bytes: u64,
    events_per_world: u64,
    wall_limit_ms: u64,
}
pub struct WorldWork {
    address: WorldAddr,
    input_root: Digest,
    resume: Option<SnapshotRef>, // owned by §15
    grant: WorldSliceGrant,       // Ballast admission, stripped before invoking Train Sheet (r4)
}
pub struct WorldSliceGrant {      // r4, R4 review F item 4
    run: Digest,                  // logical run, bound to principal, compartment, world and input root
    generation: u64,              // fenced, increasing slice number within the run
    resume: Option<SnapshotRef>,  // only this checkpoint may spend the grant
    reserved_events: u64,         // upper bound on event attempts for the slice
}
pub enum JobReceipt {
    Complete { artifact: Digest, anchor: CommitRef },
    Cancelled { last_safe_snapshot: Option<SnapshotRef> },
    Failed { diagnostic: AuditRef },
    Draining { audit: AuditRef },
}
pub trait WorldRunner {
    fn run_slice(
        &self, work: WorldWork, event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome;
}
// Supporting declarations (round 3 type lint; DESIGN sketches; §15 and §28 own the address components).
pub struct WorldAddr(WorldId);
pub enum WorldSliceOutcome {
    Yielded { events: u64, resume: SnapshotRef },  // event limit reached
    Stopped { events: u64, resume: SnapshotRef },  // `stop` returned true; drained at an event boundary
    Finished { events: u64, output_root: Digest },
    Failed { code: RefusalCode, events: Option<u64> }, // attempted count if verified; otherwise charge the grant (r4)
}
```

1. **DESIGN.** On each request, bind the principal, provider lane, mode, read set and versioned verb. Take a rate token and a per-principal inflight or queue permit before allocating world state. Budget input bytes, projected output, active worlds and retained results individually. Apply the same quotas across MCP, CLI and TUI sessions.
2. **DESIGN.** Interactive steps, cancellation and writer finalization receive protected capacity. Batch uses lower-priority admission with a bounded share when interactive demand permits. A bulkhead limits each agent and deployment lane. A cap denial returns a typed retryable or terminal outcome according to the verb, with no inline compute fallback: RC-617 (admission refused; exit 4, retry `after { ms }`), or a terminal code where the verb's registry row says so (D8 §31.6–§31.7; r4, CO4-I5-1 (c)). Report queue age, occupancy, refusal counts and time to first response.
3. **DESIGN.** A sweep owns one region and admits world jobs in bounded chunks. An active world runs a serial sequence of complete events. The default compute path uses a drained blocking job per admitted world. A separately measured `scoped_cpu` path may lend read-only inputs to a team from the compute lane. Keep one worker pool budget across simultaneous sweeps. Ban nesting teams or runtimes and holding engine or writer locks across compute joins (B2:352–359,991–998).
4. **DESIGN.** The initial B2 cancellation polling quantum is at most 4,096 events, shortened at decision points and where an expensive handler would exceed the wall budget. Measure the longest noninterruptible work and apply tighter admissions or checked bounded slices there. Cancel stops new reservations. The current transaction reaches an event commit or abort boundary. Drain accounts for queued captures and live work. Finalize writes a terminal receipt and releases leases only when the owned work retires. A client timeout during drain retains a `Draining` status that another authorized connection can read.
   **DESIGN.** Cancellation has two measured clocks: time to stop scheduling new work, and time until owned work actually retires. Keep cancellable queued jobs in Ballast's own bounded queue until a worker permit is available, so a cancel removes them without touching the shared blocking pool. Reserve finalizer capacity independently of the sweep's worker share. A non-cooperative tool, such as an unresponsive external solver, runs in an admitted isolated process with a termination and reap contract, or in an offline profile that makes no interactive drain claim.
   **HYPOTHESIS.** `Scope::map_reduce` bounds retained results behind an earlier input (§33.2), so one slow early world can stall admission after its neighbours finish. A skewed batch may then gain throughput by staging completed per-world results out of order, keyed by world address and compartment, under a hard byte cap. Measure the default ordered path on a skewed batch first, and compare the two at identical memory, data and core allocation. Final reduction and manifest order stay canonical, with every enrolled world accounted for, so D0 reduction and ensemble denominators are unchanged.
5. **DESIGN.** Session actors serialize mutations of their own session or batch. Reserve each admitted request before work starts. After authorization, resolve `(principal, compartment, session, world generation, verb, idempotency key)` against the canonical request digest (r4: world generation added, matching D8 §31.8's key scope; R3 fresh-eyes Cab #13) before applying new-write preconditions such as the fence and predecessor checks. A matching committed retry returns the original outcome under current disclosure policy, even after the head has advanced, so a lost reply never turns into a spurious stale-predecessor rejection. A matching in-progress retry returns its durable disposition. A retry with the same key and a different digest conflicts. Publish the new state, the idempotency row and the reply reference atomically with the applicable state transition, and acknowledge only after commit. Reconnect retrieves a previously committed reply by key. Session records are durable in the same store and transaction scope as the idempotency rows, so a resumed session survives an `frrd` restart. `op.status` resolves a key or request reference across sessions for the same principal and compartment under current entitlement and never mutates (D8 §31.4, §31.9; r4, CO4-I5-1 (c)). Only the original durable writer issues `FinalNoMutation { witness }`: from a recorded definitive rejection with zero mutations, or after it fences and drains the old scope and the retained journal proves no mutation for the exact request. Otherwise `op.status` answers `Unresolved`, still read-only, no replacement is admitted, and a late original arriving after the fence cannot commit. BD-0167's lost-reply race exercises this rule (D8 §31.9, §31.12; r6, CO6-I5-3). Before adopting a new policy action, Train Sheet checks the committed frontier. Apply decision-originated effects in the next round or tick per §15. A resumed session or a fork obeys that same rule.
6. **DESIGN.** `frr-tui` watches immutable, authorized summary projections scoped by principal, lane and anchor. Coalescing may skip intermediate display updates. A client that detects a gap resynchronizes by the current cursor or requests the durable event view. A watch subscription has no route to propose or execute an effect.
7. **DESIGN (r4, R4 review F item 4).** A yield, reconnect or supervised retry spends the same logical run's remaining allowance. Before dispatch, durably reserve the slice against the remaining event cap and check the fixed run expiry. The shell gives Train Sheet the lesser of the slice quantum and reserved events. On retirement, atomically settle the reservation against verified attempts, publish the next checkpoint or terminal disposition, and fence the old slice generation. An indeterminate slice consumes its reservation in full before recovery can continue from a verified checkpoint; this can exhaust an interrupted run earlier, and the disposition says so. An exact retry retrieves the disposition. A caller-supplied checkpoint or a stale slice return cannot spend a second grant. A process monotonic clock enforces the local remaining wall allowance. On recovery with an unprovable remainder, end that admission and retain its checkpoint for separately budgeted continuation. Hold working bytes until retirement and transfer result bytes atomically to the retained-result account before releasing the worker-side charge (`spawn_blocking_drained` keeps ownership through retirement, §33.2). Persist once per admitted slice or slice group with the same reservation semantics, never once per simulated event.

**DESIGN — Why.** A priority label on an executor cannot recover a poll thread held in a blocking join. Admission must leave actual compute and I/O capacity for an interactive request to advance. A returned handle describes ownership, while a completion receipt establishes that ownership has drained. Both distinctions are observable under C-B2-04.

### 33.4 Authority cells, anchors and region limits

**DESIGN.** Adapt mining §26.1–§26.7 to a single-node baseline. An authority cell is a writer scope over a context, owner and licence or partner compartment. Grant it one fenced writer. Use `frr-store`'s versioned contract and Ballast's synchronous fsqlite driver for durable metadata (§34). Keep objects immutable and content-addressed. A successful object reference becomes visible only after all constituent bytes and digests verify, and the cell transaction publishes the root. This design borrows the root-last and single-writer properties without taking mining's distributed topology or storage formats as requirements.

**DESIGN (durable publication).** A read-back hash verifies bytes as the process saw them; it does not establish persistence after power loss. Verify and durably stage external objects in the authorized compartment before publishing their roots. Pin the backend's persistence semantics for both object installation and, where applicable, directory metadata. Small objects may instead be stored inline and commit in the metadata transaction. Publish the fence, predecessor, head and request disposition (§33.3 item 5) in that same transaction. A crash before publication may leave an unreachable staged object, which garbage collection may remove; it never leaves a durable head that references a non-durable object. A verified published prefix must survive reopen with all reachable objects. Where the durability guarantee of a backend is unresolved, the receipt is limited to the profile actually demonstrated (PO-RT-2).

**DESIGN (object lifetime; round 2).** Use the compartment's writer and maintenance fence to serialize reclamation with publication and new reader pins. Reserve the planned object roots durably before installing external bytes. The publish transaction converts the reservation to reachable roots. Abort or fenced recovery resolves a reservation explicitly. Protect the transitive closure of promised historical anchors, active reader pins, retry and replay receipts, and pending external obligations for their registered retention period. Begin with an exclusive maintenance pass after readers and writers drain, using only the compartment's authorized retention policy. A partial root census leaves reclamation closed. Any later concurrent collector must prove the same lifetime invariant. **Why.** An object hash authenticates bytes, and neither the hash nor the head fence establishes lifetime: a collector can see an object as unreachable after it is durable but before its root is published, and a collector that walks only current heads can remove a root that an authorized retry, an in-flight snapshot, a pending posting or a supported historical query still references. A cache or retention policy that cannot preserve a receipt's closure for its lifetime cannot stand behind a durable receipt.

```rust
pub struct CellCommit {
    cell: CellId,
    writer_epoch: u64,
    seq: u64,
    previous: Digest,
    read_anchor: AnchorRef,
    object_roots: Vec<Digest>,
}
pub struct CellWrite {
    expected: CellCommitRef,
    proposal: CanonicalBatch,
    key: IdempotencyKey,
}
pub trait CellWriter {
    fn commit(&mut self, write: CellWrite) -> Result<CellCommitRef, CellFault>;
}
// Supporting declarations (round 3 type lint; DESIGN sketches).
pub struct CanonicalBatch { records: Vec<Digest>, root: Digest } // canonical-order records proposed for one commit
pub enum CellFault {
    StaleExpected { current: CellCommitRef },     // compare-and-set lost; re-read and re-propose
    KeyConflict,                                  // same IdempotencyKey, different proposal
    RegionLimit,
    Durability,
}
```

| Cell context | Writer and committed facts | Derived views |
|---|---|---|
| Source and network claims | **DESIGN.** Waybill commits source vintages. Roadbed commits claim and span lineage in its own scope. | Geometry candidates, freshness views and rights projections with high-water marks. |
| World, run and qualification | **DESIGN.** One world writer commits transitions and snapshots. A campaign writer commits requests and authorized qualification receipts. | Actor observations, TUI watch state, job summaries and public scorecards. Sealed truth remains evaluator-scoped. |
| Decision, quarantine and export | **DESIGN.** A proposal, staged import or disclosure has its own adopted or refused record. The owning authority validates adoption against the cited anchor. | Search, explanatory views and admissible export bundles. |
| Posting and release | **DESIGN.** Paymaster records intent and verified FA receipts. Interlocking's release process has its separate journal and reconciles real requests under the same key. | Scoped status and audit views. FA is the real book of record (§23). |

**DESIGN (Gauge evidence port; r5, CO5-I1-6 (c), D2 §8.2 dependency heads).** The store adapter that implements D2 §8.3's `EvidenceRead` resolves `CurrentUseView.dependency_heads` for current use at a trusted committed anchor: the last verified commit of each cell that holds a required input, never an anchor the caller supplies. It resolves them under the current principal's delivery projection, so an actor-side evaluation sees only delivered corrections, withdrawals and supersessions (CF-02), and an undelivered correction leaves the actor's projection byte-equal. Historical replay keeps its recorded cut and inputs. `verify_gate_use` reads the committed §40.2 `GateUseDecision` in the same custody and view as its evidence: at the replayed assessment's qualification-ledger position, or at the trusted current-use view, never at the newest head (D10a §40.2; r6, R6 review F item 1). PO-EPI-10's dependency-head fixture runs on the pure port in BD-0023, and BD-0319 builds this adapter on the native store driver (r6, CO5-I6-6 (a)).

**DESIGN.** Commit checks include the current fence, predecessor, idempotency key, preconditions and resolvable cross-cell references at the declared read anchor. Same-epoch conflicting successors and lower-epoch writes fail closed. Transfer a lease by durably advancing its fencing coordinate and invalidating the prior writer. After an ambiguous restart, read from the last verified anchor and keep disputed writes closed. Projections can rebuild from the committed prefix. Rerunning a downstream projection cannot renew its upstream knowledge or admit an unavailable input.

**DESIGN.** Capability rows below use `SPAWN,TIME,RANDOM,IO,REMOTE` order, with zero and one denoting the Boolean settings. They are ceilings within a process. Scoped handles and process-level resources further limit what a region actually reaches.

| Region | `CapSet` ceiling | Boundary |
|---|---|---|
| `DaemonRegion` | `1,1,0,1,0` | Creates authorized child scopes. Configuration pins deployment and licence lane. |
| `SessionRegion` | `1,1,0,1,0` | Authenticated local RPC, per-agent bulkhead and session handles. Never holds raw store handles or release credentials. |
| `SweepRegion` | `1,1,0,0,0` | Dispatch wrapper admits bounded blocking work. Caps and hard counters travel separately from world inputs. |
| `World` compute | `0,0,0,0,0` effective | Pass integers, immutable inputs and a cancellation query. No `Cx` enters the core. |
| `CellWriterRegion` / `ObjectStoreRegion` | `0,0,0,1,0` | Store handles scoped by cell and lane. Any applicable time evidence comes in the request. |
| `ProjectionRegion` | `1,0,0,1,0` | Reads a pinned committed prefix, writes only its authorized derived views. |
| `FetchRegion` | `1,1,0,1,0` | Optional Waybill source allow-list. Staging receives bytes and a fetch receipt. |
| `FinanceBridgeRegion` | `1,1,0,1,0` | Accounting lane with local subprocess control. Training has no route here. |
| `ReleaseRegion` | `1,1,0,1,0` | Rooted in `frr-release`. Process grants and endpoint allow-list implement the approved non-safety commercial domain. |

**DESIGN (`EvalCap`; r5, CO5-I5-8 (b), D8 §27.8).** `frrd` mints D8's `EvalCap` only inside the `SessionRegion` of a session whose bootstrap grant names an evaluator principal and compartment (D8 §31.4). It is an unforgeable, non-serializable handle: it never crosses the socket, never enters a `World` compute scope, and is never held by a process that Python code can inspect (D8 §27). A truth fork runs in that session's scope. Any other session, a trainer or actor channel, or an embedded Python caller receives RC-603 (PO-GYM-5). A restart mints nothing; a resumed evaluator session receives a fresh capability after re-admission.

**DESIGN.** Spork uses one-for-one supervision for independent sessions and rest-for-one for a writer and its dependent projections. A scope restart checks the last committed anchor and unresolved obligations before reopening writes. An escalated writer leaves a read-only degraded service. Use a narrow typed spawn wrapper around scope creation, and verify actual masks at dispatch and at native I/O boundaries. `REMOTE` stays off in the initial topology. A distributed world farm is an independently gated extension.

**DESIGN.** Durable obligations include publication of a verified root or a recorded abort, session reply or durable outcome by key, posting receipt or preserved pending state, and release reconciliation after an indeterminate result. The runtime ledger observes in-process obligations. Ballast commits durable reservations and resolutions itself. A cancelled sweep can retain safe snapshots and audit receipts in their lane. Its incomplete aggregate has no successful run root.

### 33.5 Runtime experiments and gates

**DESIGN.** Use identical event mixes, outputs and run manifests for T1, T1 with selected point-mass calculations, and the longitudinal challenger. Measure kernel and wall time separately, including queue memory, solve work, wait time, serialization and publication. Report startup, warm and sustained phases. At the illustrative `5.9×10⁶` daily events, `2 µs/event` costs about 72 core-minutes per 365 sim-days before shell work. A 40-minute budget at that event count needs about `1.11 µs/event` or less before other costs. Keep the M1 per-event exit and the later annual target distinct (C-B2-04, B2:1025–1056).

**DESIGN (MF-5; owner per ID-48: §33 Ballast with §15 Train Sheet).** Tracing is bounded by default. **HYPOTHESIS (C049).** The full-trace projection is about 0.7–5.4 TB per 100-pair campaign under its assumed event and byte rates. **DESIGN.** Every run retains a run manifest instead of a full trace:
- world seed, scoped input and registry roots, logged actions and delivered inputs, the starting checkpoint and committed frontier, the build, and the fixed-input replay class;
- a bounded trace sample drawn by a versioned selector under a declared per-run byte budget, which Ballast meters together with the E2E runner's own diagnostic output (§45.2).

A replay check runs the same versioned selector over the replayed trace and compares canonical bytes at the sampled positions at the run's declared class. A full trace and its sample normally have different digests, so sampled-projection and full-trace digests are distinct artifacts. A D4 or external producer is replayed from its captured outputs on the fixed-input path; it cannot be reconstituted from the seed alone. A full trace is generated on demand only for an authorized target, scope and byte budget. On a mismatch, retain the last verified checkpoint, the first divergent sampled key where available and the ordinary replay entry point. The co-owned rule for §39 is §39.11; the register row is GATE-RT-3.

**DESIGN (exact-trajectory commitment; round 2).** Exact-trajectory receipts also bind the versioned complete canonical trace commitment and event count. Extend §15.11's `trace_digest` over every committed record of the declared projection, online and without persisting the full trace. Compare the same projection on replay across stop, resume and batch changes. Actor-visible and evaluator-side trace commitments remain scoped to their allowed readers: a D2 Cab claim uses the actor-visible trace in its authorized envelope, and the private kernel trace commitment stays in its own custody. Report the digest work in the named replay profile's benchmark. The sampled receipt retains its own scope and stays useful for triage when no exact comparison is available. **Why.** A changed state transition between sampled positions can be reversed before the next sample, leaving the sampled projection and the endpoint unchanged; only a commitment over every committed record detects it (§39.11's fixture).

**DESIGN (T-KERN-17 measurement; round 3, R3 review F item 8).** T-KERN-17 is a finite-workload test with an explicit order statistic and fixed lifecycle endpoints, so two implementers get the same verdict from one run:
- **Strata.** Freeze the queued-cancel, active-cancel and interactive-under-sweep strata before the daemon runs. The strata include the skewed batch and the longest admitted handler.
- **Denominator.** Each stratum has at least 100 enrolled probes for the initial finite-workload p99 check. This engineering minimum is a design choice. The 50 ms drain default is GATE-KERN-5's.
- **Endpoints.** An interactive step is measured from client request issue to an eligible response. A drain is measured from client cancel issue to the observed retirement of the owned work and its durable disposition. Request arrival, cancel acceptance and finalizer timing are recorded for diagnosis only.
- **Verdict.** At each threshold, a stratum passes when at least `ceil(0.99 × enrolled)` probes meet the threshold. An unfinished, timed-out or invalid probe counts as exceeding it. Report the nearest-rank p95 and p99 by stratum, or a censored bound when probes are unfinished.
- **Separate checks.** GATE-RT-1's resource-cap check records any overrun and the owned-work census independently of the latency verdicts.
- **Scope of the claim.** A pass describes this finite benchmark. A statistical tail claim about a workload population needs independent workload repetitions and its own predeclared inference rule. For scale: with a true 1% exceedance rate, the chance of zero exceedances in 299 independent trials is 0.99²⁹⁹ ≈ 0.0495, whereas 100 probes against one saturated queue share one congestion episode and support no such statement.

| ID | **DESIGN** obligation or **TARGET** gate | Evidence and failure action |
|---|---|---|
| PO-RT-1 | Admitted work stays charged through drain and across slices, with no event, worker, queue or retained-result overrun. | Saturate each bound in turn. Cancel a queued job and a running job. With an illustrative event cap of 5 and slice quantum of 2, the run can spend at most 2 + 2 + 1 attempts, including after reconnect. Crash after the second grant, replay that request and return a stale-generation result. Exercise expiry recovery and buffer charging after worker retirement. Plant a per-slice cap reset, premature permit release and an inline fallback (r4, R4 review F item 4). |
| PO-RT-2 | A cell has one next commit per predecessor, with verified and durable root-last publication and the lifetime guarantees in §33.4. | Inject crashes at object staging, persistence, the transactional fence check, metadata commit and acknowledgement. Reopen with competing writer epochs (old and equal-epoch conflicting writers), an abandoned staged blob, a missing referenced blob and a stale cross-cell reference. Race reclamation against installation and publication, resume a retained reader and exact retry after the head advances, and verify an explicitly abandoned unreferenced blob becomes eligible. Plant a collector that walks only current heads. Exercise process failure and the native storage fault model separately, on the actual store backend. |
| PO-RT-3 | Every admitted request has a stable committed result, explicit abort or durable pending disposition. | DPOR and native restart over duplicate, disconnect, cancel, reply loss and supervisor restart. Check receipt, pending resources and quiescence, including the withheld-reply mutation. Replay the original key after an intervening commit and a lease transfer. Plant an early acknowledgement, a retry check that tests the stale head before the idempotency record, and key reuse across principals. |
| PO-RT-4 | Runtime and lab clocks cannot advance Train Sheet. | Replay fixed inputs under different lab schedules, daemon deadlines and watch subscriptions. Verify strict committed-key growth independently of world-digest equality (C-B2-01). |
| GATE-RT-1 | **TARGET.** Before M1 exit, on the actual daemon build (filed by BD-0168 from the same T-KERN-17 run as GATE-KERN-5; Ballast's BD-0081 battery supplies the workload and fixtures), bounded saturation preserves the frozen interactive budget, the GATE-KERN-5 default of 50 ms p99 cancel-to-drain (until OPEN-RT-2 decides), and all configured resource caps on the admitted daemon profile. | T-KERN-17 freezes the reference host allocation, job strata, p95/p99 limits and tail denominators before execution, under the T-KERN-17 measurement rule above (at least 100 enrolled probes per stratum; a stratum passes at `ceil(0.99 × enrolled)`; unfinished, timed-out or invalid probes exceed the threshold). Probe interactive steps and cancellation with a full queue and with a saturated pool, including skewed job durations and a slow first input. Report queue-cancel, active-handler, finalizer and total drain times, and unfinished work, in each stratum. An unfinished drain stays in the denominator as an explicitly reported failure: 100 requests with only the fastest 98 retired earn no tail pass. |
| GATE-RT-2 | **TARGET.** No lost obligations, orphan publications or fence violations in the declared LabRuntime schedule suite and native restart battery. | Record seeds, bounds, DPOR trace classes, tested crash cuts and mutations separately. Retain failing replay bundles. **DESIGN timing and consequence (round 3; moved from the §40.3 register, which placed them):** run nightly and at every milestone exit, first before M1 exit with GATE-RT-1 (BD-0168). Pass: `frrd` admitted. Fail: KILL-RT-2 for the failing scope. |
| GATE-RT-3 | **TARGET (MF-5).** Default trace and diagnostic output stay within the declared per-run byte budget, and authorized fixed-input replay reproduces the registered sampled projection at its declared class from the run manifest above. An exact-trajectory claim additionally reproduces the complete canonical trace commitment and event count (round 2). | Nightly sampled replay and byte-meter fixtures. On a mismatch, hold the replay claim. Full tracing needs a separately approved budget for that campaign. |
| KILL-RT-1 | The lending team fails `GATE-RT-1` under the same work and capacity as the drained path. | Disable the team path. Keep bounded world jobs and reduce the batch cap until demonstrated headroom exists. |
| KILL-RT-2 | A writer cannot prove its committed prefix or a commitment has an ambiguous outcome. | Freeze that scope's writes. Serve verified reads and reconcile by the original key before resuming (receipt-based recovery, ID-40 case (b); r4 wording check). |

| ID | Assumption or decision | Owner and rule |
|---|---|---|
| A-RT-1 | **HYPOTHESIS.** Bounded event slices and isolated finalizers make cancellation latency controllable at each admitted fidelity. | Ballast measures the slowest slices under saturation. An offending fidelity gets a smaller slice, its own compute pool or an offline run lane. |
| OPEN-RT-2 | **OPEN.** Reference interactive and drain latency budgets. | In BD-0165, Ballast and Cab file the numeric interactive budget and the frozen T-KERN-17 workload manifest from the measured T-KERN-1 reference (was the spine's T-001, ID-23) and representative dispatcher and agent sessions, before the qualification run. Pin the profile, allocation, strata, probe counts and thresholds. The registered default is 50 ms p99 cancel-to-drain per GATE-KERN-5. If the interactive threshold remains open, the manifest records that, and the interactive check is filed `NotRun` with its cause (§40.1). A later budget change versions both gate uses and requires a new run. Deadline M1; blocks GATE-RT-1 (r5, R5 review F item 7; was "before BD-0168 starts", which let BD-0165 close on a threshold nobody had frozen). |
| OPEN-RT-3 | **OPEN.** Need for off-host compute and replication. | Ballast tests one-world latency and sweep throughput against named studies. Default to local world execution and sealed artifacts. Any off-host pilot needs equivalent receipts, wall enforcement and restart behavior. |

## 34. Suite consumption: what FrankenRailroads takes from its siblings, and how

### 34.1 Doctrine and binding verdicts

- **DESIGN.** Each foundation gets a posture, pin, owner, gate and fallback in Appendix F. A survey version is an admission candidate until its selected package, feature closure and provenance pass.
- **DESIGN.** Direct dependencies have locked source identities. Lifts carry licence and upstream file and commit provenance plus independent tests. Tools and subprocesses exchange versioned data.
- **DESIGN.** Keep M0–M2 operations available through standalone model crates and qualified baselines. Rail Mill's first consumer-led pack and the three-country aggregate scenario keep their B8 delivery lanes.
- **DESIGN.** Gate performance and correctness at the actual call site. An upstream feature name or passing upstream test supplies evidence for a narrower proposition than a railroad consumer receipt.
- **DESIGN (consumer admission record; r7, DR §4).** Reuse is admitted per capability, never per repository. Each reused sibling function carries a `ConsumerAdmission` (§34.4): the exact package identity, the resolved feature and build closure, the mathematical problem class, the arithmetic and determinism class, the supported size, the independent fixtures and the unresolved limitations. A similarly named crate is not an interchangeable capability, and "both use asupersync" does not establish one compatible runtime. `GATE-SUITE-1` now requires the record at every admission, and a call outside the admitted problem class, size or arithmetic class is refused with RC-533; the §34.2 rows below name the capability each record admits.

**FACT.** `fastmcp-rust` 0.14.0 declares exact `=0.6.2`. The checked frankensearch manifest declares `0.6.2`, a semver requirement within the 0.6 series, rather than an exact `=` constraint. `fastmcp_rust/Cargo.toml:18,44`, `frankensearch/Cargo.toml:72`, E041 and B7 §10. Re-read r7 (2026-11-28) at the local `fastmcp_rust` HEAD `83e91863`: `Cargo.toml:44` reads `asupersync = { version = "=0.6.2" }`, with the comment that a `Cx` from one asupersync version is not a `Cx` of another, and `:18` gives the workspace version 0.14.0. The review's inspected commit `b560b529` is not in the local clone, so its statement that the pin still holds there is the review's observation; it agrees with HEAD.

**DESIGN.** B8 §5 keeps `frr-mcp` outside `frrd`, sharing only a versioned Cab protocol. B8 §§1.5–1.6 keep FA out of the training loop and frankensim off the production Cargo graph. The new `frr-maxplus` owns the integer T0 algorithm. §19 owns the pack-by-pack Rail Mill statuses.

### 34.2 Foundation ledger

**DESIGN.** The versions below are exact candidate versions for the indicated consumers, with revision pins for source and pattern work. Verify the selected crate's published or source identity before locking it. Record all enabled features and transitive package IDs. `GATE-SUITE-1` applies to every admitted row, including a tool's manifest and output contract. Upstream runtime requirements in this table describe the surveyed or checked projects, not broader compatibility guarantees.

| Foundation and pin | Posture and confinement | Reason, specific gate and fallback |
|---|---|---|
| asupersync `=0.7.0`, source reference `v0.7.0` at `d4e24e82e22d0d87efab0534d2de9dc39d4cb282` (E040, §33) | **DESIGN. Depend.** Runtime and effect-shell closures. MCP has its scoped older closure below. | Structured session and job ownership. `GATE-SUITE-ONEASUP`, `GATE-RT-1/2`. Disable optional execution paths that fail load gates. |
| asupersync `franken-decision` and `franken-evidence` 0.7.0, re-read r7 at `3b67788057ca9c5577d3885f727f2d4a74fac6a3` (the review's commit; the local HEAD `76ad00d6` changes neither file) | **DESIGN. Defer** linkage into Gauge or the decision layer; **Lift** an audit-record or ledger pattern only through a `ConsumerAdmission`. | **FACT** (r7, local clone): `Posterior { probs: Vec<f64> }` is "a discrete probability distribution over states", `LossMatrix` is dense, row-major and nonnegative, the action is the expected-loss minimum, and evidence entries carry a scalar `calibration_score: f64` in [0, 1]; there are no credal sets, intervals or partial-identification constructs. **DESIGN.** These are generic primitives for a narrower problem class than Gauge's: a scalar calibration field never substitutes for an evidence role, a reality scope, a partial-identification bound or a `GuaranteeKind` (D2 §8.3). `GATE-SUITE-1` with its `ConsumerAdmission`; fallback: Gauge's own types (r7, DR §4). |
| frankensim survey revision `fa79f7eb0550e5c0a3af63df5df5819113806056`, R4 version 0.0.1 (R1:7,150–155,425–505, E021) | **DESIGN. Lift** selected laws, integer Philox core and known answers. **Tool** for the pinned pack compiler. Defer a Cargo edge. | Toolchain, path and runtime drift. Check lifts and downstream fixtures. Compile and independently check each `rail-v1` pack. An unavailable tool or pack leaves qualified empirical cards in use. |
| franken_accounting `86f817fab0f15aa6b086f5cb4069df31dfa699c9` candidate (R3:7,146–160) | **DESIGN. Subprocess**, `frr-fa-bridge` alone. | One book of record, separate binary and toolchain, no per-event posts. §23 certification by jurisdiction, scale, currency and pending-pair recovery. Keep signed intents and analytical projection when certification is unavailable. **FACT** (r7, re-read at `f32c64a6`, the review's commit, and at the local HEAD `1a8b673b`): the README says `fa consolidate` consolidates one multi-entity book's legal entities, and that "consolidation across books, with translation and CTA, is not available yet". Consolidation helpers therefore do not deliver FD-FA-RAIL-9; the cross-book fallback and the ask stay (App. F.2; r7, DR §4). |
| franken_accounting `fa-money-core` 0.0.1 at `f32c64a610fc1a3ab19f950d4f98057927ee29f9` (r7, DR EX-03) | **DESIGN. Evaluate** a git-revision `Depend` with default features off (`alloc` only where allocation is used) or a licensed **Lift**, confined to `frr-core`'s money arithmetic behind the unit-registry adapter below. FA's writer, runtime, graph store and authorization never enter any `frr` closure. | **FACT** (r7, read in the local clone at that commit): a `no_std`, `#![forbid(unsafe_code)]` crate with no dependencies, `publish = false`, `license-file = "LICENSE"`, features `default = []` and `alloc = []`, 730 lines in all; `Amount { unit: UnitId, mantissa: i128 }`, `UnitId(pub u32)` documented as an index into the book's unit registry, `SignedRate { numerator: i128, denominator: NonZeroU128 }` reduced by gcd, `U256`-widened products, a nine-variant `RoundingLaw`, `convert_signed_rate(…, from_scale: u8, to_scale: u8, rate, law)` with scale capped at 38, and `largest_remainder` behind `alloc`. The commit is on `origin/main` only: the local `main` split from it at `20392953` (2026-11-25), and the crate was added at `cacf0c94` (2026-11-27), so the pin is a source revision, not a published package. **DESIGN.** See "Money core reuse" below. `GATE-SUITE-1` (BD-0347) with its `ConsumerAdmission`; fallback: the in-repo `frr-core` money arithmetic of §32.3, which stays the reference oracle either way. |
| fastmcp_rust `fastmcp-rust =0.14.0`, asupersync `=0.6.2` (manifest above) | **DESIGN. Depend** inside `frr-mcp` only. **Subprocess** boundary to `frrd`. | Adapter reachability and D2 action-log parity through Cab. `GATE-SUITE-ONEASUP` and `GATE-SUITE-2`. CLI and daemon remain available independently. |
| frankensqlite `fsqlite =0.5.1`, asupersync 0.7.0 requirement in the checked workspace (E045, `frankensqlite/Cargo.toml:216`) | **DESIGN. Depend** in Ballast's native synchronous store driver. `frr-store` defines the synchronous contract and reference implementation. | Replay, power-loss and concurrent read evidence under `GATE-SUITE-3`. Reference fixture backend for tests. Production waits on qualified storage for its scope. The `ConsumerAdmission` names the resolved closure, not the optional declaration (FACT below; r7, DR §4). |
| franken_networkx `fnx-algorithms =0.4.1` (R4:203,258–268, manifest-local version, `src/network_simplex_int.rs:799`) | **DESIGN. Depend** on selected Rust graph algorithms, with runtime and Python integration features off. | Integer minimum-cost flow and topology checks with canonical tie keys. `GATE-SUITE-4` compares independently computed feasibility and cost. Reference small graph solver and bounded studies remain available. **FACT** (r7, re-read at `dfc2aab0`, the review's commit and the local HEAD): `network_simplex_int(node_demands: &[i64], src, tgt, cap: &[i64], wt: &[i64])` keeps `i128` internals with an explicit `NetworkSimplexStatus::Overflow`; inputs are checked on entry and outputs on exit via `i64::try_from`, and the pivot loop uses unchecked `i128` operations justified by the entry bound (`:660`). So the review's "checked arithmetic" holds at the boundary, not per operation; the admission record states the entry bound and includes an overflow-status fixture. It is an exact reference for integer minimum-cost flow only, never a stochastic operating-plan optimizer. |
| frankenscipy selected `fsci-* =0.5.1`, surveyed runtime requirement 0.7.0 (R4:208,250–280) | **DESIGN. Depend** on gated pure subsets in offline solvers and generators, or run them as isolated tools if the feature closure requires it. Trip Plan consumes `fsci-opt` only from `frr-plan-solve` (ID-57); `frr-plan` and `frr-kernel` never do. Yard Check's `frr-recon::ident` is the one other consumer, behind the same offline boundary (§35.2 solver admission; r4, BD-0153). | `linprog` and `milp` for bounded models. `KDTree` for candidate generation. `GATE-SUITE-4` checks sizing, parity, certificate and closure. Keep heuristics and exact small cases. **FACT** (r7, re-read at `620d9a77`, the review's commit and the local HEAD): `fsci-opt` is version 0.5.2 there; `LinprogMethod { Highs, HighsDs, HighsIpm }` exists while the source says HiGHS is not linked; the basis is a dense LU refactorized every 50 updates, the constraint rows are dense, there is no presolve, and its simplex is primal where HiGHS's `highs-ds` is dual. A HiGHS-like method name is not the HiGHS implementation, and the admission record pins whichever version GATE-SUITE-1 selects (the `=0.5.1` above or the inspected 0.5.2), with measured scale strata. |
| franken_numpy `0.6.0`, declared asupersync `=0.7.0` (R4:209, `franken_numpy/Cargo.toml:28,50`) | **DESIGN. Tool** for selected offline array checks. Defer runtime linkage. | Competing array and RNG semantics add an unnecessary online dependency. `GATE-SUITE-5` compares layout, dtype and values against rail fixtures. Retain typed Rust arrays. |
| frankenpandas `0.7.1`, optional 0.7.0 in the survey (R4:210,282–287) | **DESIGN. Tool** for public-table and KPI cross-checks. | Independent table checks help find alignment errors. `GATE-SUITE-5` checks effective dating, missing values and deterministic output, with no float money in the interchange. Baseline parsers and exact aggregates stand alone. |
| frankentui selected `ftui-* =0.11.1`, optional 0.7.0 (E045, `frankentui/crates/ftui-runtime/Cargo.toml:3,57,82`) | **DESIGN. Depend** in `frr-tui`. | String-line charts and dispatcher console over Cab. `GATE-SUITE-2` covers watch lag, reconnect, redaction and verb parity. CLI remains the text surface. |
| frankensearch selected search libraries `0.5.0` as cataloged in R4:206, with per-package versions from the chosen revision | **DESIGN. Defer** linkage. Optional isolated search indexer first. | 0.6.2 requirement and sealed-corpus risk. `GATE-SUITE-6` checks retrieval value, access walls and reproducible anchors. Start with authorized SQL lookups. Converge via `FD-SUITE-2`. |
| franken_ocr `0.10.0` at `8af3e325dcfa`, observed 0.5.0 declaration plus path patch (`franken_ocr/Cargo.toml:3,57,225`, R4:218) | **DESIGN. Tool** in isolated document extraction. | Image and PDF text is untrusted evidence. `GATE-SUITE-6` requires field accuracy, custody and injection resistance for the actual document class. Manual review remains valid. |
| franken_nlp `0.1.0` at `09a6684ffe57`, optional surveyed git runtime pin (`franken_nlp/Cargo.toml:3,43`, R4:225) | **DESIGN. Tool** for extracted text. | Named numerics profiles, provenance and matched adversarial tests (R4:369–375). `GATE-SUITE-6`. Manual review for unresolved or consequential fields. |
| franken_lean `0.0.0` at `7206b57bef73` candidate (R4:223) | **DESIGN. Tool** for simulated interlocking proofs. | Check finite transition and conflict invariants against a frozen model and test refinement with code traces. `GATE-SUITE-7`. Finite exhaustive checking stays available. |
| frankensympy `0.1.0` at `62d3fbbca16d` candidate (R4:224, `frankensympy/Cargo.toml:3,99`) | **DESIGN. Tool** at design and fixture generation time. | Derive resistance, braking or dimension checks independently of production code. `GATE-SUITE-7` compares equations and known answers. Direct analytic fixtures remain available. |
| frankenmermaid `=0.6.1` candidate (R4:217, `frankenmermaid/Cargo.toml:17`) | **DESIGN. Tool**, pure-Rust rendering profile. | Export reviewed logical diagrams from authorized views. `GATE-SUITE-5` compares stable declarations and prohibits native solver features in the supported profile. Preserve plain diagram source. |
| franken_markdown `0.9.0` at `4405893df39c` candidate, optional 0.6.2 (`franken_markdown/Cargo.toml:28,145`, R4:226) | **DESIGN. Tool** for reports. | Approved projection enters renderer, with no fetch or execution of embedded content. `GATE-SUITE-5` checks deterministic output and the wall. Markdown is the baseline artifact. |
| frankengit `0.0.1` at `cec316431f86`, observed asupersync 0.5.0 requirement (R4:228, `frankengit/Cargo.toml:29`) | **DESIGN. Defer.** | A forge would add a second submission and policy boundary. `GATE-SUITE-6` requires immutable imports and branch isolation before any pilot. Versioned bundles suffice. |
| frankengraphdb `0.0.1` at `2be9e1312ada`, `fgdb-types` git `=0.6.0` requirement (R4:204, `frankengraphdb/crates/fgdb-types/Cargo.toml:3,15`) | **DESIGN. Defer**, with a kill-gated projection trial. | `GATE-SUITE-8` demands parity and measurable benefit over fsqlite and in-memory fnx. Its use inside FA belongs to FA's separate closure. |
| frankenredis `0.3.0` at `da76345084c3` candidate, no asupersync pin in R4:215 | **DESIGN. Defer.** | Watch cursors and durable run receipts meet the baseline need. `GATE-SUITE-3` would require a measured session benefit in a nonauthoritative cache or feed. |
| franken_agent_detection `0.4.1` at `d42184d2515a`, optional 0.6.2 (R4:231, `franken_agent_detection/Cargo.toml:3,57`) | **DESIGN. Tool**, opt-in provenance normalization for authorized evaluation logs. | `GATE-SUITE-6` tests false attribution and sensitive-field stripping. Session identity comes from authenticated Cab manifests. Restrict reads to explicitly submitted files. |
| franken_alignment `0.2.0` at `3f77f4639c63` (R4:232, `franken_alignment/Cargo.toml:6`) | **DESIGN. Lift** review and evidence patterns only. | One Interlocking matrix owns decisions. `GATE-SUITE-7` tests the adapted evidence rules against the railroad policy matrix. |
| `fmine-lp` at mining `1ea859e774ba` candidate (R4:253, `franken_mining/crates/fmine-lp/Cargo.toml`) | **DESIGN. Lift** the sparse PDLP and certificate subset after rights and dependency review. | LP relaxation and outward-rounded bounds. `GATE-SUITE-4` checks primal feasibility and the dual bound independently. A failed bound remains unknown. **FACT** (r7, re-read at `ab68ce2d`, the review's commit; the local HEAD `3457e05a` leaves these files unchanged): restarted PDHG (PDLP) on CSR in `f64`, marked `DeterministicPerIsa`; `certified_bound` and `certified_infeasibility` (a Farkas ray) use dual repair with outward rounding and are marked `BitwisePortable`; the source states "no presolve, feasibility polishing or unboundedness detection", that the 1e-4 tolerance "does not bound the certified bound's distance", and that MILP, QP and decomposition are later slices. The admission record therefore admits an LP-relaxation bound with its certificate, at `DeterministicPerIsa` for the iterate and `BitwisePortable` for the bound, never a general rail MILP or a D0 kernel dependency (r7, DR §4). |
| `fmine-optimize` at the same mining candidate (R4:254 and its crate manifest) | **DESIGN. Lift** the pseudoflow closure kernel and checker where a rail problem reduces to maximum-weight precedence closure. | Small exhaustive reference, order permutations and checked `i64` capacity bounds under `GATE-SUITE-4`. Bundles outside closure structure go to the applicable §16 or §25 solver. **FACT** (r7, same re-read): Hochbaum pseudoflow on an `i64` CSR graph, `BitwisePortable`, integers only, with an O(n + m) `verify` of its certificate and an input cap `ABS_VALUE_SUM_LIMIT = 1 << 62`. Its problem class is maximum-weight closure; the admission record carries that cap as the supported size (r7, DR §4). |
| `fmine-crs` at the same mining candidate (R4:277 and its crate manifest) | **DESIGN. Lift** UTM and Helmert kernels when a registered dialect needs them. | `GATE-DET-INPUTS` and `GATE-SUITE-5` check control points, axis order and quantization. A failed transform stays unsupported. |
| `fmine-gen` at the same mining candidate (R4:309 and its crate manifest) | **DESIGN. Lift** sealed-world, disclosure-mirror and scoring patterns. | §14 owns independently generated truth families, rights and collision checks. `GATE-SUITE-7` checks separation of generator, observer and qualification reader. |

**DESIGN.** For `rail-v1`, record the tool binary and toolchain digest, compile licence-checked sources with the upstream `matdb-pack` tool and query the intended consumer. Run an out-of-domain refusal and a numerics reproduction before testing an independent reference. Track acquired, queryable, reproduced and independently checked as four statuses. `frr-maxplus` supplies its own deterministic integer implementation and small-case oracle checks. Upstream materials contribution precedes law contributions under the Component contract. E022–E026, E028–E030, C-B6-03 and B8 §§1.6, 4–5. The compiler entry is documented in `frankensim/xtask/src/main.rs:43–44`.

**FACT.** In the inspected fsqlite source, native fsqlite enables asupersync, and `fsqlite-core` independently declares it even when defaults are disabled at the facade. `frankensqlite/crates/fsqlite/Cargo.toml:9–16,41–65`, `crates/fsqlite-core/Cargo.toml:88–100`. Re-read r7 at `b6586d7a` (the review's commit and the local HEAD): the facade's `default` includes `native`, `native` enables `dep:asupersync`, and the required `fsqlite-core` dependency declares asupersync unconditionally for both native and `wasm32` targets, so even a default-features-off build links it. The review's observation that an optional declaration does not prove a runtime-free native build is confirmed and understated; FD-SUITE-3 stays the only path inward (r7, DR §4).

**FACT (r7, DR §4; frankensim).** At `986403454878a41ae315d4b88664c863264c00d8` (on `origin/main`, not an ancestor of the local HEAD `3d50103d`, with the file identical in both), `fs-tropical` 0.0.1 holds every value as `f64` with `NEG_INF = f64::NEG_INFINITY`, takes dense `&[Vec<f64>]` matrices, and caps Karp's cubic algorithm at `MAX_TROPICAL_MATRIX_NODES = 256`. The integer `frr-maxplus` and its small-case cross-check (App. E.8, FD-FSIM-RAIL-13) stay, and frankensim stays off the production graph.

**DESIGN (money core reuse; r7, DR EX-03).** Exact money arithmetic exists once, in `frr-core` (§32.3), and `fa-money-core` is evaluated as its arithmetic engine so that training projections and certified books can be differentially tested against one core. The adapter keeps everything railroad-specific on the `frr` side: the `Money` and `Currency` newtypes (§32.3), the currency registry, dated `FxRate` receipts, price bases, rounding-policy identities and business semantics.
- **Unit identity.** FA's `UnitId(u32)` is registry-local: the integer 1 in one book's registry is no evidence that another registry's unit 1 has the same currency or scale. Every amount that crosses the adapter binds a `MoneyRegistryBinding { registry: ContentHash, unit: u32, currency: Currency, scale: u8 }`, and the adapter refuses a mantissa whose binding differs from the one its counterpart uses (RC-532, App. B.6). FA's scale arguments are always supplied from the binding, never from the caller.
- **Rounding.** `frr`'s `Rounding` maps onto FA's `RoundingLaw` by a declared injective table (`HalfEven`, `TowardZero`, `Floor`, `Ceiling` to their namesakes). `ExactRequired` has no FA variant: the adapter computes the exact rational and refuses a nonzero remainder before calling FA.
- **Acceptance battery (BD-0346).** Run from the minimal portable build, each case against the in-repo reference and, when admitted, through the adapter: positive and negative half ties under each mapped law; `i128::MIN` (negation overflows) and multiplication overflow, each a `MoneyFault::Overflow`; mixed currencies refused; conversion between unequal scales (2 to 4 decimal places and back) with the residual receipted; a zero rate refused unless the purpose admits it; one cent allocated over three equal uses as [1, 0, 0] with a stable tie key and an exact sum; conservation when an allocation is partitioned and replayed; and registry-ID aliasing, where `UnitId(1)` means USD at scale 2 in one registry and CAD at scale 2 in another, refused. The mutant `mut-dr-ex03-bare-unit`, an adapter that forwards a bare `UnitId`, must fail the aliasing case.
- **Decision.** The `ConsumerAdmission` pins the inspected revision and its resolved features, and BD-0347 files it under GATE-SUITE-1 in M0. Adopt only if every case agrees; otherwise keep the in-repo core and record the disagreeing case. Either way the in-repo core stays the reference. An upstream ask for a published, versioned money core is FD-FA-RAIL-17 (App. F.2). This changes no FA posture: the book of record stays behind `frr-fa-bridge`, and cross-book translation and CTA keep their fallback (FD-FA-RAIL-9).

**DESIGN — Why.** Synchronous calls solve the scheduling interface question. The manifests decide linkage. Keep transaction logic and native connection construction together in the Ballast driver, run via bounded blocking I/O, and pass only the asupersync-free store contract across the inner edge. Check reopen, rollback, write conflicts, competing lease recovery, reader snapshots and index rebuild against the pinned native binary before permitting a persisted production claim.

### 34.3 Gaps the railroad owns

- **FACT.** The inspected `fsci-opt` has dense `linprog` constraints and no presolve in the surveyed path, with small-to-medium `milp` branching over LP relaxations. `fmine-lp` is sparse LP and `fmine-optimize` is closure, with different contracts. `frankenscipy/crates/fsci-opt/src/linprog.rs:208`, `src/lib.rs:1686`, R4:250–256 and E043.
- **DESIGN.** At Class I scale, own decomposition in Trip Plan and AFE. Prototype priced columns for crew duties or blocking paths and geographically or scenario-decomposed master problems where the problem permits. Put `fsci-opt` or lifted `fmine-lp` behind an offline solver boundary; for Trip Plan that boundary is the `frr-plan-solve` package (ID-57), so the kernel's closure never reaches `fsci-opt`. Track restricted-master bound, certified full-pricing bound when available, final feasibility, incumbent value and unresolved gap separately. An independent integer checker validates each candidate over whole duties, resource windows and boundary connections. If the solver overruns, return the feasible baseline or the best independently checked candidate with an unresolved gap.
- **DESIGN.** Own a small CRS and dialect registry. Record supported transformations and failures per purpose. A spatial index narrows candidates. Independent control points and declared datums determine eligibility (§32).
- **FACT.** R4:282–287 found no dedicated time-series database. **DESIGN.** Use bounded immutable report segments and a relational index by source, anchor, scope, valid and known time. Version rollup operators and preserve holes or downsampling receipts. Commit actual events separately from sampled observations. Start with public and synthetic traces, with authorized partner segments confined to their lane. Compression and replication require workload evidence.

### 34.4 Compatibility gate, asks and kill gates

**DESIGN.** `GATE-SUITE-ONEASUP` counts resolved Cargo **package IDs** by version and source per supported binary closure and target, including all feature-resolved paths. Pure model closures require zero. `frrd` and a runtime-enabled `frr-cli`, `frr-tui` or `frr-release` require one at `0.7.0`. The isolated `frr-mcp` closure requires one at `0.6.2` during the exception. The workspace may resolve both versions for separate binaries. No closure can contain both. Tool and subprocess graphs have their own manifests and receipts. Dan­gling build-time and test feature edges are checked in their own profiles.

```rust
pub enum Consumption { Depend, Lift, Tool, Subprocess, Defer, Refuse }
pub struct FoundationPin {
    project: FoundationId,
    posture: Consumption,
    artifact: Option<PinnedArtifact>, // package ID, source revision, or executable digest
    features: Vec<FeatureName>,
    owner: CrateOwner,
    gate: GateId,
    fallback: FallbackId,
}
// Supporting declarations (round 3 type lint; DESIGN sketches).
pub enum PinnedArtifact { Package { id: PackageId, version: String }, SourceRevision { repo: String, rev: Digest }, Executable { digest: Digest } }
pub struct FeatureName(String);       // a Cargo feature
pub struct CrateOwner { crate_name: String, section: String } // the consuming crate and its owning section
// Consumer admission record (r7, DR §4): one per reused capability, not per repository. GATE-SUITE-1
// requires it at every admission; a call outside its problem class, size or arithmetic class is RC-533.
pub struct ConsumerAdmission {
    pin: FoundationPin,                 // exact package identity, posture, features, owner, gate and fallback
    closure: ContentHash,               // the resolved feature and build closure for the consuming target
    capability: String,                 // the function or module admitted, e.g. "fnx_algorithms::network_simplex_int"
    problem_class: ProblemClassId,      // the mathematical problem it solves (e.g. integer min-cost flow, LP bound)
    arithmetic: ArithmeticClass,
    determinism: DeterminismClassId,    // §36.1 class at the call site (D0 exact, BitwisePortable, per-ISA, ...)
    supported_size: String,             // the admitted size stratum and input caps, stated in the callee's units
    fixtures: Vec<ContentHash>,         // independent consumer fixtures, including the overflow and refusal cases
    limitations: Vec<String>,           // unresolved limits copied from the callee's own documentation
}
pub enum ArithmeticClass { ExactInteger, ExactRational, CertifiedOutwardRounded, FloatPerIsa, FloatPortable }
pub struct ProblemClassId(u16);         // opaque; registered in registries/problem_classes.toml
pub struct DeterminismClassId(u8);      // opaque; one of §36.1's classes
```

| Ask | **DESIGN** acceptance |
|---|---|
| FD-ASUP-1 | Preserve bounded work admission and add or document queue, retirement and saturation evidence suitable for separate interactive and sweep budgets. Re-run C-B2-04 native workloads against the candidate pin. |
| FD-ASUP-2 | Maintain child-mask attenuation, capability-aware I/O and first-party macaroon verification. Verify documented checks at the supported API boundaries and keep the railroad's process isolation. |
| FD-SUITE-1 | fastmcp_rust reconverges to the canonical runtime package ID. Replay the same protocol, cancellation and authority corpus on the split service. One-package compliance can close the dependency exception while the process boundary remains available. |
| FD-SUITE-2 | frankensearch reconverges on the same package ID with the exact selected offline or indexing features and scope-isolated caches. Require `GATE-SUITE-6` before live use. |
| FD-SUITE-3 | frankensqlite supplies a verified synchronous closure with zero asupersync if one is offered upstream. Run the native and pure closure checks and persistence battery before moving the driver edge inward. |
| FD-SUITE-4 | Re-check solver sparsity and portable solver profiles on candidate fsci and mining revisions. Require independent bound and feasibility tests before relying on a new API. |

| ID | **DESIGN** gate or kill | Deciding evidence |
|---|---|---|
| GATE-SUITE-1 | Pin, feature, provenance and admission manifest, with one `ConsumerAdmission` per reused capability (r7, DR §4). | Reproducible supported closure, explicit licence decision, API and consumer fixtures, fallback exercise. Lift headers and source hashes agree. Each record states package identity, resolved closure, problem class, arithmetic and determinism class, supported size, independent fixtures and limitations; a record with a missing field, or a capability used outside its record, fails (planted: `fsci_opt::linprog` admitted as "HiGHS", and `fmine_lp` admitted as a MILP solver, must each fail). M0 filers: BD-0062 for the M0 foundations, BD-0347 for the `fa-money-core` evaluation. |
| GATE-SUITE-2 | Surface compatibility. | Registry and refusal parity, local socket authentication, backpressure, reconnect and D2 replay at the consumer (§31). |
| GATE-SUITE-3 | Store and stream fitness. | Same semantic suite against memory and native drivers, crash recovery at every publication cut, isolation, reopen and measured backlog under concurrent append and queries. |
| GATE-SUITE-4 | Numerical and combinatorial admission. | Independently check feasibility, bounds and output class on small exact examples. Freeze larger size strata and decision-quality thresholds before scale runs. |
| GATE-SUITE-5 | Offline data, numeric and render tools. | Pinned inputs, expected semantics, rights-safe outputs and replay or tolerance evidence. Compare independent controls for CRS and quantities. |
| GATE-SUITE-6 | External tool custody. | Equal authorized views across hidden-input pairs, field accuracy by task, adversarial fixtures, bounded resources and separate output adoption. |
| GATE-SUITE-7 | Proof and pattern admission. | Checked specification, explicit abstraction limits, counterexample fixtures and trace agreement with executable transitions. |
| GATE-SUITE-8 | Graph projection benefit. | Compare dated rights traversal, split/renewal lineage reconstruction and a cross-claim dependency query against indexed SQL plus fnx at one anchor. Require parity, wall compliance and a predeclared improvement inclusive of rebuild and memory cost. |
| GATE-SUITE-ONEASUP (ID-17; B8 §5; round 3: defined here, moved from the §40.3 register) | **TARGET.** Every CI run, per binary closure and target. Target-linked asupersync package IDs: pure closures 0; `frrd` and runtime-enabled `frr-cli`, `frr-tui` and `frr-release` exactly 1 at 0.7.0; the isolated `frr-mcp` exactly 1 at 0.6.2 during the exception; no closure holds both. Host and test paths are checked under §35.2's own rules. Pass: when `frr-mcp` reaches 0.7.0 it may fold into `frrd`, only if GATE-CAB-2 and PO-AUTH-10 still pass (PO-AUTH-10 is that fold's trigger condition, not an input of the M2 exception record). Fail: block that binary's release; `frr-mcp` stays a separate binary. | Resolved package IDs and the feature-specific compilation-unit receipt for the actual binary (§35.2 `BuildClosure.unit_evidence`; PO-SUITE-1, PO-CAB-11) [INT]. Round 1 measured with Cargo metadata over feature-resolved graphs. Metadata cannot assign features per dependency kind where one package builds in several units, so it now validates only declared edges and package identities. |
| KILL-SUITE-1 | Graph projection misses `GATE-SUITE-8` (adapted from mining KILL-2). | Keep SQL and in-memory graph projections. Retain the benchmark and postpone the graph service. |
| KILL-SUITE-2 | An optional integration breaks the closure or fails its consumer gate. | Keep its tool or process boundary where useful. Retain an owned baseline and mark the dependent capability unqualified. |

**OPEN — OPEN-SUITE-1.** Suite maintainers and Ballast choose the exact released-artifact sources and toolchains as the first lock resolves. A checked revision is an inspection reference, not a build receipt. Default to the recorded isolated tools and selected zero-runtime subsets. A dependency with unresolved closure, rights or receipts remains outside the supported profile.

**HYPOTHESIS — A-SUITE-1.** Sparse relaxation and bounded pricing can improve candidate plans under a useful deadline. Compare objective regret, unpriced-column bounds and total cost against a feasible heuristic and a small enumerated oracle. Failure narrows the qualifying decision class without removing the full-company operating scope.

### 34.5 The industrial scenario contract: mine, railroad and books (r7, DR A-07)

**DESIGN — Purpose.** The suite can pose questions no single repository can: how a mine's production and stockpiles, a railroad's service and car cycle, and both firms' commercial and financial consequences interact. `IndustrialScenarioContract` is the shared, versioned contract for such experiments. It begins as a contract plus pure adapters; a live distributed co-simulation is not required to show the value, and the rail kernel never depends on an industry implementation. The same contract later admits terminals, energy or manufacturing as further firms.

```rust
pub struct IndustrialScenarioContract {
    id: ScenarioContractId,
    version: u16,
    epoch: ScenarioEpoch,                // one event time base; adapters convert at the boundary (§32.4)
    firms: Vec<FirmScope>,
    commodities: Vec<CommoditySpec>,
    interfaces: Vec<CustodyInterface>,   // loadout, interchange and receiving points where mass and custody cross
    terms: Vec<CommitmentTerm>,          // contracted volumes, windows, quality bands and remedies
    reports: Vec<ReportChannel>,         // what each firm delivers to which other firm, and when
}
pub struct FirmScope {
    firm: FirmId,
    perimeter: EntityPerimeterRef,       // D7 §23.4.1's entity perimeter for this firm's books
    cut: InformationCutRef,              // the firm's own delivery cursor (MF-2); no shared omniscience
    book: Option<BookRef>,               // an FA book when certified; otherwise the analytical ledger
}
pub struct CommoditySpec {
    commodity: CommodityId,
    quality: Vec<QualityAttrId>,         // e.g. grade, moisture; each with its unit (§32.2)
    blending: BlendingLawId,             // mass-weighted for additive attributes; a declared law otherwise
}
pub struct CustodyInterface {
    id: InterfaceId,
    from: FirmId,
    to: FirmId,
    site: SiteKey,
    capacity: CapacityRef,               // loadout or receiving rate and window
    measurement: MeasurementRuleId,      // scale, sampling and the registered transit-loss rule
}
pub enum TransferEvent {
    Committed { term: TermId, mass: Kg, window: TickInterval },         // a promise; moves no mass or custody
    Realized { interface: InterfaceId, mass: Kg, quality: Vec<(QualityAttrId, Rational)>, at: Tick,
               custody: CustodyReceiptRef },                             // a measured physical transfer
    Settled { term: TermId, amount: Money, basis: PriceBasisRef, fx: Option<FxReceiptRef> }, // a payment
}
pub struct CommitmentTerm { id: TermId, interface: InterfaceId, commodity: CommodityId, remedy: RemedyRef }
pub struct ReportChannel { from: FirmId, to: FirmId, kind: ReportKindId, delay: DurationMs,
                           operator: ObservationOperatorRef } // a mine forecast is a report, not truth
pub struct ScenarioContractId(u32);      // opaque registry key
pub struct CommodityId(u16);             // opaque
pub struct QualityAttrId(u16);           // opaque
pub struct BlendingLawId(u16);           // opaque
```

**DESIGN — Laws (each a fixture in BD-0355; PO-SUITE-2).**
1. **Mass.** At each interface, realized mass leaving one firm equals realized mass entering the other, less a measured loss under the interface's registered rule. No commercial or settlement event creates or removes mass.
2. **Custody.** Each lot has exactly one custodian at every tick. A `Committed` event never moves custody, and a payment never stands in for a transfer.
3. **Quality.** A blended quality follows the commodity's registered law; a quality claim at receiving needs a measurement under the interface's rule, and an additive law applied to a non-additive attribute is refused.
4. **Money.** Each `Settled` event carries its currency, price basis and FX receipt (§32.3). Payments and revenue divisions stay separate from physical transfers, and each firm values them under its own D7 §23.4.1 `ValueBasis`.
5. **Information.** Each firm acts on its own state and its delivered reports only. A mine's uncertain production forecast reaches the railroad through a `ReportChannel` with its delay and observation operator, never as shared truth.
6. **Authority.** The railroad's capacity promise constrains the commercial term, never the mine's physical output by fiat; curtailment happens only through the stockpile and loadout physics.

**DESIGN — Adapters and placement.** The module `frr-interchange::industry` (§35.1) holds the contract and pure adapters, because Tariff's `frr-interchange` already owns commitments, divisions and settlement between firms and the kernel does not depend on it; the module is defined here and changes on Tariff's review. A separate `frr-industry` package, once terminals or energy join, would add to spine §8's crate list and needs an owner ruling (r7 log). The mine adapter reads a versioned, digest-pinned export of a mining scenario (production, stockpile and loadout series with their uncertainty), which franken_mining produces as a tool or data artifact: there is no Cargo edge to any `fmine-*` crate, and any later lift goes through a §34.2 row and its `ConsumerAdmission`. The rail side uses the existing kernel, Trip Plan and Tariff contracts through their public schemas. The books side emits pending intents to `frr-ledger` and, when certified, through `frr-fa-bridge` (§23). No package below `frr-interchange` in §35.2's layers depends on the module, and the module adds no new package edge: it uses `interchange`'s existing edges (including `interchange` → `ledger`), and joint studies reach it through `frr-capital`'s owned study-oracle contracts (§35.2). Hand-off: Tariff confirms the module placement (r7 log).

**DESIGN — Decision enabled.** Joint and contracted investment and service decisions that neither firm can rank alone: an extra train set against more stockpile or a longer loadout window; a take-or-pay volume and its remedy against reliability; a receiving-capacity expansion that only pays if rail service can use it. The comparison is joint optimum against each firm's isolated optimum under the same scenario set, reported per firm and in total, with the native-unit flip boundary (D7 §24.3) where the ranking changes.

**DESIGN — First demonstration (BD-0355; M5).** A small mine with variable production feeds a fixed rail fleet through a loadout window and a stockpile of bounded capacity. A rail delay fills the stockpile and curtails production; extra rail service has value only when loading and receiving capacity can use it; and on the exhaustively enumerated small case a joint investment outperforms either firm's isolated choice, or the case reports that it does not. The conservation control: a lot of 10,000 t loaded at the loadout and measured at 9,980 t on receipt books 20 t under the registered transit-loss rule. Mutants that invoice 10,000 t delivered without a receiving measurement, create mass at receiving, move custody on a `Committed` event, or give the railroad the mine's unreported production state must each fail. Values are illustrative.

| ID | **DESIGN** obligation, gate or kill | Evidence and action |
|---|---|---|
| PO-SUITE-2 (new, r7, DR A-07) | The six laws above hold for every adapter and every event sequence of an admitted contract. | BD-0355's fixtures and mutants; an adapter that fails a law is not admitted. |
| GATE-SUITE-10 (new, r7, DR A-07) | **TARGET.** At M5, the contract and its adapters pass PO-SUITE-2, and the small joint case reproduces from its manifest with per-firm and total values, the isolated optima and the flip boundary. | BD-0356 files it. Pass: the contract is admitted for joint studies. Fail: KILL-SUITE-3 is evaluated. |
| KILL-SUITE-3 (new, r7, DR A-07) | The adapters cannot conserve mass and custody exactly, or no admitted small case changes a ranking between the joint and the isolated optimum in either direction. | The contract stays a data-exchange schema between the firms' separate studies, with no joint-decision product; the failing case is published. |

**OPEN — OPEN-SUITE-3 (new, r7, DR A-07).** Which mining export format and version, and whether each firm keeps its own FA book in the first joint study. Owner: Suite maintainers with Paymaster, by M5. Default: a digest-pinned CSV-plus-manifest export and analytical ledgers only, so no FA certification is claimed for the mine.

## 35. Workspace, crate map and budgets

### 35.1 Doctrine and crate map

- **DESIGN.** Dependency direction follows ownership. Engines return typed records, never service handles. Contracts used by several engines live at the lowest owner already responsible for the type.
- **DESIGN.** A lane is a resolved binary and runtime configuration, with separate roots for compute capability, data licence and real authority.
- **DESIGN.** Crate budgets cap maintained code. Tools and sibling dependencies require evidence that they reduce the controlled surface at the consumer.
- **DESIGN.** Cargo builds use `rch`. Large scratch uses the build SSD. Agents preserve concurrent work and do not delete files or directories.

**DESIGN (decomposition principle; round 2, fresh-eyes fix 9).** The crate names are binding from spine §8; B8 §2 and DR-3 fix the ownership and dependency direction they serve. A responsibility gets its own package only when one of these holds, and otherwise it is a module of an existing package (for example `frr-core::rng`, `::key` and `::service`, or `frr-crew::verify`):
1. **One owner.** Each package belongs to one subsystem codename (§0.3) and changes on that owner's review.
2. **A dependency rule that only a package boundary can enforce.** Rust modules share their package's resolved dependencies, and Cargo unifies features across a resolved graph (§35.2), so a rule of the form "this code never reaches X" holds only between packages. This is why `frr-plan` and `frr-plan-solve` are two packages (ID-57), why `frr-assets`, `frr-degrade` and `frr-mow` are three (§35.2 lets `degrade` use asset cards and only `mow` use regime; in one package, degradation code could import the regime through `mow`'s dependency), why `frr-yard` and `frr-crew` are pure leaves that the kernel calls rather than kernel modules, and why `frr-store` keeps its synchronous contract while the native driver sits in `frr-runtime` (paragraph below).
3. **A separate data or authority lane.** ShareAlike data lives in a physically separate store (`frr-net-sa`; §11.6, LIC-2), and `frr-release` is a separately linked binary with no inbound Cargo edge (§29).
4. **A separate binary or runtime identity.** A binary may hold one asupersync package identity (PO-CAB-11), so `frr-mcp` (exact 0.6.2 via fastmcp_rust) is its own binary; `frr-daemon`, `frr-cli`, `frr-tui` and `frr-bench` are shells over pure crates.
5. **An estimator kept apart from what judges it.** `frr-flow` (ID-36) returns posterior flow ensembles to its caller and has no shell edge; `frr-recon` consumes them for identifiability, calibration, parity, holdouts and prospective scoring. The split lets the estimator be built and tested without the scoring code, and lets the layer check show that it reaches no runtime.

**FACT (provenance of the LOC caps).** Spine §8 states each LOC figure as a cap ("LOC budgets are caps, refine in §35") and records no derivation. ID-36 set `frr-flow` at about 12k. The Trip Plan figures (12k solver-free, 15k engines) replace round 1's single 25k package under the ID-57 split. **DESIGN (how caps are used).** A cap is a budget on hand-maintained production Rust, including lifted code, not a size forecast; `xtask loc` counts it and tracks generated code, tests and fixtures separately (§35.2). A change to a cap is reviewed with the new responsibility and verification burden it buys; splitting a package instead needs one of the five reasons above.

**DESIGN.** The map adds to spine §8 what ID-31, ID-36 and ID-57 require: `frr-core::rng`, the `frr-crew` and `frr-yard` module splits, the other modules the drafts introduce (including `frr-core::key` and `frr-core::service`, round 2), `frr-flow`, and the package split of Trip Plan into the solver-free `frr-plan` and the engine package `frr-plan-solve` (ID-57 amends spine §8 by addition; r1 cited it as ID-52, which now means only the HOS limbo reading; was one 25k `frr-plan` package with modules `::schema`, `::check`, `::solve`, `::dispatch` and `::decomp`, r1). The storage row states the synchronous contract and the transitive manifest finding from §34. Each LOC entry is the spine cap, in thousands of lines. Modules live inside their crate's LOC cap. (r2: was "The map implements spine §8, B8 §2 and DR-3", which gave no reason for any boundary.)

**DESIGN (registered refinement of spine §8; H.2.3 row 41).** Spine §8 lists `frr-store` as "no (sync fsqlite)". The checked manifests show that native fsqlite links asupersync transitively (§34.2 FACT). So `frr-store` keeps the pure synchronous contract, snapshots, object semantics and the reference backend, with no asupersync, and the native fsqlite driver lives in `frr-runtime` behind the `native-store` feature (§35.3, BD-0044). The driver can move inward to `frr-store` only if FD-SUITE-3 delivers a verified synchronous closure with zero asupersync (GATE-SUITE-3).

| Crate or data | Subsystem and owned responsibility | asupersync | LOC cap |
|---|---|---|---:|
| `frr-core` | Units, money, IDs, epochs and ticks (`::time`, CF-03; the §32.4 calendar types and clock witness), CRS, `::rng` (lifted Philox core, `DrawKey` and `IntQuantileTable`; §15.10, §36.3, ID-31, ID-46), `::refusal` (the one refusal registry, §31, ID-42), `::key` (`EntityKey`, `EntityKind`, `Phase`, `EventKey`, `ConsistRevision`: shared identity and ordering values that only the kernel mints, §15.3, ID-47; round 2) and `::service` (`CarPhaseKind`, `WaitCause`, `PlacementKind`, `PlacementNotice`, `ConstructiveCause`: the shared service-reporting vocabulary, no behaviour, §16.8; round 2). Round 3 (I3 hand-off; D5 §15.3, D7 §22.3): `::key` adds `UnitId`, `SegId`, `GrantId` and `RailroadId`, with checked construction under a lint, and the commercial keys `InterchangeId`, `HandoffLineageId`, `HandoffAttemptId`, `ShipmentId` and `ShipperSiteId` (which replaces D5's `CustomerId`), and (I4 hand-off; D7 §22.3 and §22.8.1) `ChargeId`, `SettlementId` and `ClearingRef`, the identifiers that `frr-ledger`'s pricing contract carries; `::service` adds `ServiceRun`, `PlanId`, `ServiceSymbol`, `ServiceDate`, `AssignmentRef`, `HandoffState` and `HandoffRefusal`. Round 4: `::time` holds the one `Tick` definition (§32.2; D5 §15.4 uses it); the Gauge wire values `SimCursor`, `DeliveryCursor` and `ReleaseStamp` (D2 §8.6; their fields name §15 `Tick` and `Frontier` and frr-core's own `WorldGeneration` and `BeliefRev`, whose meaning D8 §27.8 keeps; r6, CO6-I5-1 (d)); `::lane` holds `LicenceLane` and `Taint` as wire types whose semantics §11.3 owns, so `frr-claim` reads them without a `claim` → `src` edge, which would close a cycle with `src` → `claim` (I1 hand-off); and `Pin`, `PrincipalKind` and `ProviderLaneId` (D8 §27.8, §28.7), so `frr-authz` links neither Gym nor Arena (CO4-I5-1 (a)). Round 4: `::key` adds the `PartyId` newtype, whose meaning and minting D3 §12.5 owns (CO4-I2-2 (b)), and (I4 hand-off; D7 §22.3, §22.8.1) the opaque commercial and finance keys `QuoteId`, `QuoteRef`, `RfqId`, `ContractRef`, `TariffItemRef`, `AfeId`, `ScheduleRef`, `LeaseRef` and `FacilityRef`, and `::service` adds `CustodyIntervalRef`, so the ledger carries them without importing their producers (the type homes below) | No | 12k |
| `frr-claim` | Gauge claims, guards, forecast ledger, surprise | No | 10k |
| `frr-store` | Versioned store contract, snapshots, content-addressed object semantics, reference backend | No | 8k |
| `frr-src` | Waybill registry, snapshots, source roles, licence and holdout manifests | Fetch feature only | 14k |
| `frr-ingest` | Waybill parsers, dialects, quarantine receipts | No | 20k |
| `frr-net` | Roadbed claim ledger, link carrier, projections, rights and lineage. `::schema` (r7, DR EX-02; BD-0327): the network schema, internal identity under `IdContract::InternalOnly`, link-carrier invariants and the query traits, populated by no adapter, so a generated world compiles and runs against it while the release adapters that fill the claim ledger are absent | No | 22k |
| `frr-net-sa` | Roadbed physically separate ShareAlike store and projection | No | 6k |
| `frr-infer` | Fieldbook rules baseline and active joint latent model | No | 15k |
| `frr-gen` | Test Track truth, topology families, disclosure mirror. The generated family (BD-0328) builds on `frr-net::schema` alone; the Roadbed-derived family (BD-0066) binds the claim ledger's `ProjectionReceipt` (r7, DR EX-02) | No | 18k |
| `frr-recon` | Yard Check identifiability (`::ident`), calibration, parity, holdouts and prospective scoring; consumes `frr-flow` ensembles. Its identifiability and calibration solves use the suite solver stack (`fsci-opt`, behind `suite-solvers`) under the §35.2 admission row (r4, BD-0153) | No | 16k |
| `frr-flow` | Yard Check traffic-field estimation and flow assignment as posterior flow ensembles at identified supports (ID-36). Pure model crate: no asupersync and no `frr-runtime` or other shell edge; it consumes frozen flow-problem inputs and returns ensembles to its caller (§35.2) | No | 12k |
| `frr-kernel` | Train Sheet authoritative DES and committed event frontier (`::queue`, `::frontier`, `::authority`, `::legal`, `::entity`, `::baseline`; D5 §15). r5 type names (D5 §15, §16.4, §20; CO5-I3-2 (e)): the kernel's authority-unit window is `UnitWorkWindow` (D6's `WorkWindow` keeps its name and D7's `PossessionPlan` uses it), its restriction is `UnitRestriction`, and `UnitId` is the authority unit only (§32.2's measurement unit is `ReportUnit(MeasureUnitId)`) | No | 30k |
| `frr-maxplus` | Train Sheet integer max-plus T0 | No | 4k |
| `frr-macro` | Train Sheet T0 flow and queueing validity box | No | 8k |
| `frr-micro` | Timetable point-mass and longitudinal compilers, headway, energy and tables (`::tpc`, `::ltd`, `::table`, `::energy`) | No | 14k |
| `frr-yard` | Hump classification, terminals, dwell and the phase-5 yard step functions (§17.4 leaf step contract; pure, no kernel dependency: it takes yard-owned state, `frr-core::key` and `::service` values and ticks, and returns yard-owned outcomes). The kernel's Yard-phase adapter, in `frr-kernel`, implements the kernel handler trait and calls these functions (round 1 called them "the kernel's `Yard` phase handlers", which read as kernel types) | No | 12k |
| `frr-plan` | Trip Plan, solver-free (ID-57): `::schema` (plan types and the `ReplayOracle` trait) and `::check` (the independent integer feasibility checker, whose finding record is `PlanViolation`; HOS findings are `frr-crew`'s `HosViolation` and D7 §26.9's compliance findings stay distinct; r5, D5 §16.4). The kernel depends on this package only. No solver stack, no `solve` feature | No | 12k |
| `frr-plan-solve` | Trip Plan engines (new package, ID-57): blocking, train plan, car trip plans, empty distribution and locomotive assignment, plus `::dispatch` (`RollingMip`) and `::decomp`. Depends on `frr-plan` and the solver stack (`fsci-opt`, behind `suite-solvers`). Never a dependency of `frr-kernel`, directly or transitively | No | 15k |
| `frr-crew` | Extra Board and US/CA/MX HOS and agreement logic: `::hos` (the shared factual schema and pinned rule data, schema-only since r7: types, constants and clause rows, no classifier), `::project` (r7, DR OP-11; was `hos::project`: the forward projection of a journal into a `DutyLog`, used by `plan`, `check` and the kernel guard and unreachable from `verify`), `::plan` (forward deadline planner, returning `DutyDeadlines`), `::check` (the actor-visible checks `check::call`, `check::movement`, `check::plan` and `check::regime_loaded`, which yield RC-402 and RC-406; `check::plan` returns `PlanCrewFinding`s for the plan checker), `::roster` (r5, D5 §20.6: `roster::eligible`, the one crew-eligibility predicate that F-02, the M1 candidate, the exact mini oracle, `check::call` and the kernel's `Crew`-phase reservation all call; it imports `hos` and `plan`) and `::verify` (the independent backward HOS verifier, which §15 cites as `frr-crew::hos::verify`; it imports `hos` only and owns its own activity classifier. One package is retained, so a module rule alone would not establish independence: §35.2's symbol-level forbidden-import check fails any path from `verify` to `project`, `plan` or `check`, including a direct call, an aliased import, a re-export through `hos` and a helper-mediated call, while a shared enum or unit type stays legal; BD-0093 and BD-0094, r7, DR OP-11). The `CrewCallAction` Rust type is declared here, so the kernel's `ActionBody` reaches it through the existing kernel → crew edge; D8 §27.4 owns its schema (round 3, I3 hand-off) | No | 10k |
| `frr-assets` | Section Gang asset identity and span mappings. `::influence` (r7, CO7-I3-11; BD-0366): Rail Mill's `InfluenceCard` and the pure integer `load_effect` reader, beside `StructureRating`'s `InfluenceCardRef`; `frr-fatigue` writes the cards offline | No | 8k |
| `frr-degrade` | Section Gang degradation cards and transitions | No | 10k |
| `frr-mow` | Section Gang inspection, work windows, maintenance and applicable Rule Book checks | No | 10k |
| `frr-wheelrail`, `frr-track`, `frr-fatigue` | Rail Mill offline generators and response surfaces | No | 20k total |
| `packs/rail-v1` | Rail Mill manifests and licensed source rows, externally validated | — | Data |
| `frr-econ` | Tariff C0–C4/R/S, C3, URCS side view and pricing | No | 18k |
| `frr-demand` | Tariff shippers, market models and demand axes; `::prospect` for industrial prospecting (§22) | No | 8k |
| `frr-interchange` | Tariff commitments, car hire, divisions, haulage, settlement. `::industry` (r7, DR A-07; WP-67, BD-0354): §34.5's `IndustrialScenarioContract` and its pure mine, rail and books adapters, defined by §34.5 and reviewed by Tariff | No | 8k + 3k |
| `frr-ledger` | Paymaster cash event stream, pure statement projection, metrics | No | 8k |
| `frr-fa-bridge` | Paymaster posting intents, subprocess, pending pairs and receipts | Yes | 10k |
| `frr-decide` | Train Order DecisionCards, VOI/EVSI and scenario index | No | 10k |
| `frr-capital` | AFE interaction graph, cluster oracles, forced bundles and MIP. An external real-corridor ranking needs a passing GATE-CAP-4 admission (§25, registered in §40; filed by BD-0248 in WP-57; round 2) | No | 12k |
| `frr-regime` | Rule Book dated rules, dockets and compliance automata | No | 14k |
| `frr-belief` | Roundhouse belief from delivered reports, producing a `BeliefCut`. Depends on neither `frr-gym` nor `frr-kernel` (round 2, D8) | No | 10k |
| `frr-gym` | Roundhouse decision points, sessions' pure environment state, VecEnv; `::report` for scorecards; `legal_visible` and `ParticleWorld` construction, and the `DispatcherView` implementation over a `BeliefCut` (round 2, D8 §27); `::task` owns `ArtifactManifest`, `ComputeLedger` and the requirement-language declarations, the contract that `frr-agent-ref` and `frr-arena` both read (r4, D8 §27.8, §28.7) | No | 18k |
| `frr-arena` | Roundhouse qualification, foils, alpha spending, receipts | No | 12k |
| `frr-agent-ref` | Dispatcher reference plan plus exceptions | No | 10k |
| `frr-authz` | Interlocking policy matrix (`::matrix`), effect and authorization contracts | No | 10k |
| `frr-release` | Interlocking separately linked release binary | Yes | 4k |
| `frr-verbs` | Cab verb and wire schema registry and surface projections | No | 6k |
| `frr-cli` | Cab `frr`, robot and human CLI | Yes | 6k |
| `frr-daemon` | Cab/Ballast `frrd`, sessions, gym, sweeps and stores | Yes | 8k |
| `frr-mcp` | Cab local socket adapter | Exact 0.6.2 via fastmcp_rust | 4k |
| `frr-tui` | Cab dispatcher console | Optional 0.7.0 | 10k |
| `frr-py` | Cab Gymnasium process-boundary annex | No | 3k |
| `frr-runtime` | Ballast regions, admission, native store driver and compute pools; the store-backed Gauge `EvidenceRead` adapter of §33.4 (BD-0319; r6) | Yes | 6k |
| `frr-harness` | Geometry Car fixtures, semantic acceptance and mutation potency (`::tier` for TA tests) | No | 10k |
| `frr-bench` | Geometry Car native throughput and saturation harness | Yes | 3k |

**DESIGN (type homes registered in round 4; I3, I4 and I5 hand-offs).** The owning section keeps each type's meaning; this
list fixes only the crate that declares it, by the rule that a type read by several engines lives at the lowest owner
already responsible for it (§35.1 doctrine) and that no edge runs upward (§35.2). The R15/R16 type lint (§44.4 rule 16)
checks that each is defined.
- **`frr-core::key`** (identities; owner semantics in brackets): the commercial and finance keys above [§22, §25];
  `CapitalProjectRef` [§25.3], because §15's `InterventionBody::Construct` names it and `kernel` cannot depend on
  `capital`; `DecisionCardRef { id: DecisionId, digest: Blake3 }` and its `DecisionId` key [§24.3], because
  `EffectDraft.card` in `frr-authz` names it (r5, CO5-I4-5 (a)); `Blake3`, the plan's 32-byte BLAKE3 content digest
  (this Part's sketches write the opaque `Digest` for the same value, as D8 §27 does), and `MmrRoot(Blake3)`
  [§23.4.3], the root over canonical line digests that ledger rows carry (r5, CO5-I4-5 (b); D7 §22.3 sketches both
  only so the type lint resolves); `ChargeComponentRef`
  [§22.9], which ledger lines carry; and Section Gang's shared work identities `MaintainerRef`, `MaintenanceProgramRef`,
  `MowScheduleRef`, `WorkAttemptId`, `CompletedWorkId`, `WorkScopeRef`, `AssetId`, `InstallationId` and `RenewalNeedId`
  [D6 §18.3, §18.6], which §15's usage events, §22's `WindowValuation`, §23's `classify_work` and §25's renewal
  candidates all carry.
- **`frr-core::service`**: `CustodyIntervalRef` [§15, §22.9] and `MowCategory` [§18.6], a closed physical vocabulary
  with no behaviour, like the other `::service` values.
- **`frr-core`** (wire values): `SignoffRequirement` [§24.3; roles and basis only, ID-20], because D8 §29.5's
  multi-party sign-off in `frr-authz` reads it and `authz` → `core`, `claim` only. `Jurisdiction { Us, Ca, Mx }`
  [D7 §26.3, its one definition], beside §32.3's `Currency`, because D3 §11.3–§12.5, D5 §15–§20 and §26 all read it;
  and `CustomsAuthority` [§26.9], because D5 §16.9's `BorderInput.issuer` resolves to it and D8 §27.7's customs
  reports name it (r5, CO5-I4-5 (c)).
- **Round 6 (graph-root moves; meaning stays with the sketching section).** From I3 (D5 §15.3 rows; CO6-I3-1):
  `frr-core::rng` adds `StreamNamespace` and `RangeSpec` [§15.10]; `frr-core::time` adds `EventBudget` [§15.16];
  `frr-core::service` adds `OwnerClass`, `WeekTime`, `LocalService` and `IndustryStop` [§16.4, §17.6], which `frr-plan`
  and `frr-yard` both import, so neither imports the other; the same module holds `RuleProfileRef(pub Blake3)` [§16.9]
  beside the r5 border vocabulary, the content address of `BorderScript.release_profile`, whose rows D7 §26.9 owns (r6b,
  CO6-I3-17 (c)); `frr-micro::table` holds `AdhesionClass`, `MicroVariant` and
  `TonnageRatingRow` [§15.13] beside `TableKey`, `RunTimeTable` and `ProducerManifest`; `frr-plan::schema` holds
  `IntervalMilli` [§16.4]; `frr-crew::hos` adds `CrewContact` and `ContactInitiator` [§20.5]; and §36.2's
  `Determinism` is declared in `frr-core`, because `frr-plan`'s `ReplayReceipt` and `frr-micro`'s `ProducerManifest`
  name it and the §15.3 root rule puts a type read by several engines at the root. From I5 (D8 §27.8 ownership
  paragraph; CO6-I5-1): `frr-core` holds `DeskId`, `DpKey`, `WorldGeneration`, `BeliefRev`, `AccessClass`, `SchemaId`,
  `FieldPath`, `IdemKey`, `TokenBudget`, `Signature`, `SigAlg` and the `CardRef` content address (each card stays with
  its domain owner); `::key` adds `AltId` [D7 §24.3] beside `DecisionCardRef` and `AfeId`, because D8 §29.6's
  `EffectDraft.alternative` in `frr-authz` names it; `::refusal` holds `Refusal`, `Repair`, `ProposalPatch`,
  `RetryClass`, `RcFamily`, `ExitCode`, `RcCode`, `RuleRef`, `RepairRef`, `Anchor` and `RefusalBasis` (D3 §11's variants
  and source decisions; D8 §31's registry and rendering), and `::key` adds the field types `RefusalBasis` needs:
  `SnapshotId` [D3 §11.4], `LegalCiteRef` [D3 §11.3, an opaque clause reference] and `PolicyRevision` [§37.3]. So
  `frr-authz` compiles against `core` and `claim` alone (BD-0122). DESIGN (I6, CO6-I5-2; D8 §28.7, D7 §25.10): the
  terminal value records `TerminalReferenceReceipt`, `TerminalValueReceipt`, `TerminalValue` and `TerminalMethod`
  [D8 §28.4, §28.7] and D7 §25.10's `TerminalReferenceBasis`, `TerminalValueBasis` and `RankAgreement` are declared in
  `frr-core` beside `Money` and `Ratio` (§32.2), so `frr-arena` emits them and `frr-decide` (§24) and `frr-capital`
  (§25) resolve them without an arena edge. Their references are `frr-core::key` values: the digests `PairedRunRef` and
  `FlowPerimeterRef`, the receipt addresses `TerminalValueReceiptRef` and `TerminalReferenceReceiptRef` that D7's §24
  and §25 records hold, and the opaque `ObligationRef` [D7 §26.9 `Obligation`; D8 §28.7 types table; r6b, CO6-I5-11 (e)], `HandoverPolicyRef` and
  `DisposalMarketRef` [D7 §25.10; meaning D8 §28.4] (r6, CO6-I4-9: `ObligationRef` was cited to D7 §23, which never names it),
  whose meaning stays with their owners. `TerminalSpec`, with `DecisionErrorBound`, stays in the §28.7 task contract
  (`frr-gym::task`), which a receipt cites by its `value_spec` digest.
- **`frr-regime`** [§26]: `LegalInstrumentKind` [§26.3; not FA's `InstrumentKind`], and `ComplianceViolation`,
  `CustomsStep` and `CustomsPredicate` [§26.9]. The kernel's §16.9 border handler reads `CustomsPredicate` rows by
  row identity through the `kernel` → `regime` edge in §35.2 (r5, CO5-I4-5 (c)).
- **`frr-mow`** [D6 §18.6]: the records `MaintenanceProgram`, `ProgramBasis`, `WorkDisposition`, `RealizedIntervention`
  and `RenewalNeed`. `capital` reads `RenewalNeed` and `RealizedIntervention` through the `capital` → `mow` edge
  registered in §35.2.
- **`frr-econ`** [§22]: `::pricing` holds `PricingInput` (moved from `frr-ledger` in r4), `price_episode`, and
  `EpisodePricingInput` and `EpisodePricing` [§22.8.1; r5, CO5-I4-5 (c)];
  `QuoteAcceptance`; `WindowValuationRequest` and `WindowValuation`, the one duals-only refusal site (§22.4.5,
  PO-ECON-13; BD-0289).
- **`frr-interchange::charges`** [§22.9]: `ThroughDivision` (the clearing reference and the frozen agreement versions),
  which `frr-econ`'s `CommercialTrigger` and `SettlementPath` hold through the existing `econ` → `interchange` edge;
  no new edge (r6, CO6-I4-6).
- **`frr-ledger`** [§23]: `PricingGap`, `GapKind`, `WorkKey`, `WorkClass`, `classify_work`, `PropertyAccount`,
  `PropertyUnit`, `PropertyUnitRef`, `CapitalSource` and the keyed `CapitalFlow` cases; `PricingContext`,
  `RateTablePin` and `PricingFamily` [§23.4.1], because the `econ`, `interchange` and `ledger` pricers all take the
  context and `ledger` imports neither of the others (r5, CO5-I4-5 (c)); `PaymentTerms` and `TermsRule` [§23.4.1],
  whose `StatutoryDue { due, witness }` replaces `OrderDate` (r6, CO6-I4-6).
- **`frr-decide`** [§24]: `DecisionClass`, `StudyLawValue`, `StudyWitness`, `StudyOutcomeRef`, `StageInformationSet`,
  `ScenarioDraw`, and `VoiStatus` [§24.3], which adds `SupportOnly` (r6, CO6-I4-6).
- **`frr-capital`** [§25]: `WorkScope`, `PossessionPlan`, `StageGate`, `CostEnsemble`, `RetireRule`,
  `CapitalDecisionClass`, `Portfolio`, `ClusterPortfolios`, `ProgramColumn`, `ColumnCoefficients`, `CrossBundleLink`,
  `StageGateRecourse`, `StageAction`, `SelectedProgram`, `AfeRecord`, `AfeExposure`, `RenewalEncoding`,
  `CashCheckpoint` and `SolverBound` [§25.3; r5, CO5-I4-5 (c)], plus the
  opaque `ReferenceClassRef` (OPEN-CAP-1's reference class) and `CompositionWitnessRef` (I4's proposal, adopted).
- **`frr-kernel`** [§15.13]: `InterventionBody`, including `Construct` and `PossessionProgram { schedule: MowScheduleRef }`.
- **`AffordabilityReceiptRef`** (`SelectedProgram.affordability`): an opaque `frr-core::key` digest whose content
  D7 §25.7 owns, because both `capital` and D8 §29's release path read it (r5, CO5-I5-7 (b); D8 §29.6 names it "D7
  §25.7's affordability receipt, an opaque `frr-core::key` digest". Was "Open: waits for I5 to name its owner (CO4-I4-2 (e))", with
  `frr-core::key` as the default until decided).
- **Round 7 (deep-review homes; meaning stays with the defining section).** `frr-core::quantity` holds
  `AmountResult<T>`, `UnresolvedReason` and `PairingWitness` [§32.2; DR E07, EX-04], beside `Money` and `Ratio`, so D7
  §24.3/§25.3 and D8 §28.7 resolve them without an arena or decide edge (the module name matches D8 §28.7's types table;
  D7's §25 reason enum is `CoverageGapReason`, so `UnresolvedReason` names only this one; CO7-I4-9 (b)), and
  `MoneyRegistryBinding` [§32.3; DR EX-03], the only type the `fa-money-core` adapter exchanges. `frr-core::time` holds
  `TimeScale`, `ConversionPolicy`, `TimeLabelEvidence` and `SmearFunctionId` [§32.4; DR P-12]. `frr-net::schema` holds
  the network schema and internal identity that the generated family builds on [§12, §35.1 row; DR EX-02].
  `frr-interchange::industry` holds `IndustrialScenarioContract` and its §34.5 records [DR A-07]. `ConsumerAdmission`,
  `ArithmeticClass`, `ProblemClassId` and `DeterminismClassId` [§34.4; DR §4] live in `xtask`'s admission schema and
  `registries/consumer_admissions.toml`, not in a production crate. `GuaranteeKind` stays Gauge's (`frr-claim`, D2
  §8.3) and is cited, never redefined, by §39.3 and §40 (CO7-I1-8 (a)). The owners' r7 hand-offs place the rest:
  - *From I1, I2 and this part (D2, D3, D10a; r7, found by §44.4 rule 36's first run).* `frr-claim` holds D2 §8.2's
    `RegionSemantics`, `SensitivityDomain`, `DomainRule`, `ConfidenceRegion`, `RegionTarget` and `RegionConstruction`
    [DR E01] beside `IntervalKind` and `GuaranteeKind`. `frr-src` holds D3 §11.3's `PublisherVersion`,
    `SourceVersionCandidate`, `VersionBridge` and `VersionBridgeRef` [DR EX-01], the registry records `frr-ingest`'s FAF 6
    interpreter fills (BD-0361). `frr-harness` holds §39.3's `CounterexampleRef` [DR EX-04] beside `ObligationRow`.
  - *From I3 (D5, D6; CO7-I3-10 (b)).* `frr-core::service` adds `BlockTrackAssignment`, `AssignmentPurpose` and
    `TrackFormulation` [§16.6, §17.3], which `frr-plan::check` reads without importing `frr-yard`. `frr-kernel::legal`
    holds `OccupiedInterval`, `SeparationWitness`, `CouplingAuthorization`, `SecurementProof` and their parts
    [§15.7], beside `AuthorityView` and `legal_set`. `frr-micro` holds `PneumaticState`, `PneumaticSupport`,
    `LineGrade`, `TrainGrade` and `GradeSupport` [§15.13]; it reads D3 §12.7's `RailProfile` only through its
    `ProfileDigest`, so no `micro` → `net` edge forms. `frr-kernel` holds `BoundaryPort`, `PortLedgers`,
    `FeedbackBasis` and `CirculationRecord` [§15.19, T-KERN-11], and `WaitDependency` and `MechanismPatch` [§15.11]
    beside `InterventionBody`. `frr-plan::schema` holds `EquipmentRouteCompatibility`, `VehicleBasis`,
    `EquipmentSuitability` and `ConditioningTask` [§16.6]. `frr-crew::hos` adds `DutyHistory` [§20.5]. `frr-yard::maneuver`
    holds `LocalWorkPlan` and `ManeuverWitness` [§17.6]. D6's `StructureRating`, `RatingForm`, `BrakeEquipmentCondition`,
    `HandBrakeState`, `LeakageEvidence` and `CarConfigurationFact` stay in `frr-assets` [§18.3–§18.4]. The new module
    `frr-assets::influence` holds `InfluenceCard` and the pure integer `load_effect` reader [§19.5], beside
    `StructureRating`, which already holds `InfluenceCardRef`; `plan::check` evaluates the `RatingForm::InfluenceEnvelope`
    form through `plan` → `assets` (BD-0366), and `frr-fatigue` keeps only the offline generator that compiles influence
    lines into a card, so no offline generator runs in the movement path (r7, CO7-I3-11; was "`InfluenceCard` with
    `load_effect` in Rail Mill's generator", which `plan` could not reach without a `plan` → `fatigue` edge). **Edge adjustment (DESIGN; I3's request to fix
    conflicts):** the compatibility receipt and the suitability check evaluate `frr-assets` rating and configuration
    rows, so §35.2 registers a downward `plan` → `assets` edge (BD-0352, BD-0381; WP-21 → WP-18). `ClaimSource::Reservation`
    cites `ReliabilityProductRef`.
  - *From I4 (D7; CO7-I4-9 (a)).* `frr-ledger` holds `ValueBasis`, `RecoveryState` and `ReceivableStatus` [§23.4.1,
    §23.5]; `ValueBasisRef`, its digest, is a `frr-core::key` value, as D8 §28.7's `ValueEstimate` reads it (was
    proposed for `frr-ledger`, which would add an `arena` → `ledger` edge for a digest). `frr-decide` holds
    `FlipBoundary`, `DecisionAtlas` and `CausalDecisionSpec` [§24.3, §24.6]. `frr-econ` holds `ReliabilityProduct` and
    `ExposureMeter` [§22.4.6, §22.8.2]; `frr-core::key` holds `ReliabilityProductId` and `ReliabilityProductRef`, because
    `frr-plan` names the reference and `econ` → `plan` already exists, so a `plan` → `econ` edge would close a cycle.
    `frr-capital` holds `ValuationBundle`, `EnablementGraph`, `CommitmentGroup` and `CommitmentGroupId` [§25.3].
    `frr-regime` holds `LimitBasis`, `MxCrewRuleProfile` and `MxApplicabilityReceipt` [§26.3, §26.9].
  - *From I5 (D8; CO7-I5-4 (c)).* `frr-core` holds `InterventionMode`, `ReviewerPolicy`, `ReviewerPolicyRef`,
    `EligibilityRef`, `VolumeBand`, `ExposureRegime`, `ExposureClaimKind`, `ExposureBoundReceipt`,
    `ExposureBoundReceiptRef` and `StandingBasis` [§28, §29; D7 §24.6.3], which `frr-econ`'s meter emits and `frr-authz`
    and the §29 path read; and `PairedAmounts` and `DiagnosticStatus` [§28.7] beside `TerminalValueReceipt`.
    `frr-gym::task` holds `EndpointConstraint`, `EndpointVector`, `HazardEstimand`, `RiskTarget`, `ProcessWitness`,
    `BaselineRule`, `Normalization`, `LinkKind`, `CompositeRule` and `CausalEventDef` [§28.3, §28.14]. `frr-belief`
    holds `BeliefObject`, `BeliefObjectKind`, `FamilyMember`, `FamilyBasis`, `SupportPoint` and `BeliefProvenance`
    [§27.8]. `frr-gym` holds `MeasurementAction` and `MeasurementTarget` [§27]. `frr-agent-ref` holds `CompanyArtifact`,
    `RoleInstance`, `RoleBinding` and `RoleSnapshot` [§30.10; r7 closing pass: was "§30.8", which states the isolation
    rule and suite case 4], with the session in `frrd`; `CompanyAgent` is retired.
  - **Edge adjustments (DESIGN, I6; meaning unchanged).** D7 §24.6.2 consumes D8 §28.4's `RegretAttribution`, and
    `RegretAttribution` holds D7 §24.3's `AttributionBasis`. With `RegretAttribution` in `frr-arena` and
    `AttributionBasis` in `frr-decide`, that needs both `decide` → `arena` (upward, from the study layer into the agent
    layer) and `arena` → `decide`, a cycle. So, as r6 did for the terminal-value records, `frr-core` declares
    `AttributionBasis`, `AttributionConvention`, `InteractionTreatment`, `InterventionGraphRef` and `MechanismId`
    (D7 §24.3 keeps their meaning) and `RegretAttribution` and `RegretChannel` (D8 §28.4 keeps theirs; `frr-arena`
    emits them). Each field is already a `frr-core` value (`AltId`, `PairedRunRef`, `Money`, `AmountResult`). Likewise
    `MeasurementCost` [§27] is declared in `frr-core`, because D7 §24.3's `InformationOption.measurement` names it and
    `decide` → `gym` would be an upward edge; `MeasurementAction` stays in `frr-gym`. Was: CO7-I5-4 (c) placed
    `RegretAttribution` and `RegretChannel` in `frr-arena` and `MeasurementCost` in `frr-gym`, and CO7-I4-9 (a) placed
    `AttributionBasis` in `frr-decide` (hand-offs CO7-I6-3 and CO7-I6-4 ask I5 and I4 to update their owner cells).

### 35.2 Dependency DAG and mechanical enforcement

**DESIGN.** An arrow below means “may depend on.” The table grants direct edges by family, subject to the more specific exceptions. Each direct crate edge is enumerated by source, target, target kind and feature in the workspace topology registry before admission. Undeclared edges fail. In the pure strata `frr-core` is the only root among `frr-*` crates.

| Layer | Owned crates | Permitted dependencies |
|---|---|---|
| Foundation | `core`, `claim`, `store`, `authz` | `claim` and `store` → `core`. `authz` → `core`, `claim`. No reverse edges. `authz` reads `Pin`, `PrincipalKind` and `ProviderLaneId` from `core`, so it links neither `gym` nor `arena`; `claim` reads `LicenceLane` and `Taint` from `core::lane` (r4). |
| Source and rules | `src`, `ingest`, `net`, `net-sa`, `regime` | `src` and `ingest` → frozen core and claim types. `net` → core, claim and store contracts. `net-sa` → pure net and store contracts within its posture. `regime` → core and claim. Ingest consumes frozen source descriptors, keeping fetch features outside its imports. |
| Pure domain leaves | `maxplus`, `micro`, `yard`, `crew`, `assets`, `degrade`, `mow`, `wheelrail`, `track`, `fatigue`, `demand` | Lower pure contracts. `assets` may read network spans, `degrade` may use asset cards, and `mow` may use assets, degradation and regime. `fatigue` may use `assets`, a lateral edge within the pure leaves, because its offline card generator writes `frr-assets::influence`'s `InfluenceCard`; `assets` depends on no Rail Mill crate, and there is no `plan` → `fatigue` edge (r7, CO7-I3-11; D6 §19.5; WP-45 → WP-21 already exists). `crew` may use `regime`, because `HosClause.rows: Vec<LawVersionId>` names `frr-regime`'s law versions (round 3, I3 hand-off; the same edge `mow` already has). Inside `crew`, `::roster` imports `::hos` and `::plan`, `::check` calls `roster::eligible`, and `::verify` still imports neither `plan` nor `check` (r5, D5 §20.6; module rule enforced by the topology registry's module rows). **r7 (DR OP-11; D5 §20.5):** `::hos` is schema-only (the factual records, `DutyHistory` and the pinned rule data); the forward projection, the guard's classifier and its counters move to `::project`; `::plan` and `::check` may import `::project`; `::verify` owns `verify::classify` and reaches none of `::project`, `::plan` or `::check` at symbol level, through aliases, re-exports or helpers (§35.2's symbol-level check; BD-0092–BD-0094). **r7 (DR OP-05; D5 §17.6):** `frr-yard::maneuver` holds `LocalWorkPlan`, `ManeuverWitness` and the constructive checker; the kernel's Yard-phase adapter calls it for the per-step recheck, and it imports no kernel type (BD-0350). Rail Mill generators write versioned artifacts, consumed via core schemas and validated §19 cards. |
| World and study | `kernel`, `macro`, `plan`, `plan-solve`, `interchange`, `ledger`, `econ`, `decide`, `capital`, `infer`, `gen`, `flow`, `recon` | `kernel` → pure system leaves (including the `yard` step functions it calls from its Yard-phase adapter), frozen input types and the solver-free `plan` package (`plan::schema`, `plan::check`; ID-57). `kernel` may also read `regime`'s `CustomsPredicate` rows by row identity for the §16.9 border handler (BD-0318, on BD-0317's rows), a downward edge like `crew` → `regime` (r5, CO5-I4-5 (c); D7 §26.9). Timetable artifacts are data inputs. `plan` may use crew contracts and `maxplus`, and never depends on `kernel` or `plan-solve`. **r7 (DR OP-03, OP-17; D5 §16.6):** `plan` may also read `assets`' `StructureRating` revisions, `RatingForm` evaluation inputs, vehicle and `CarConfigurationFact` records, a downward edge into the pure leaves like `kernel`'s, so `plan::check` builds the `EquipmentRouteCompatibility` receipt and the suitability check without a kernel or Rail Mill edge (BD-0352, BD-0381). **Decided (r4, CO4-I2-2 (b); D3 §12.5):** the `PartyId` newtype lives in `frr-core::key` with the other commercial keys, and D3 §12.5 keeps its meaning and minting, so `ServicePromise.recipient: PartyId` adds no `plan` → `net` edge into the pure domain layer (was the round-3 OPEN from I3, whose default was this move). `plan-solve` → `plan`, crew contracts, `maxplus` and the gated solver stack (`fsci-opt`); it never depends on `kernel`, and `kernel` never depends on it: comparative replay enters `plan-solve::decomp` through the `ReplayOracle` trait that `plan::schema` defines and `kernel` implements, injected by the trusted composition (§44.5). `macro` may call `kernel` replay and `maxplus`. `interchange` and `ledger` consume typed realized events. `interchange` → `ledger`: interchange charges are returned as `frr-ledger` contract types (`TypedEvent`, `PricingGap`, `PricingContext`), as Tariff's are through `econ` → `ledger`; `ledger` depends on neither `econ` nor `interchange`, so no cycle forms (round 3, I4 hand-off; D7 §22.8.1's crate-edge note; the bead edge BD-0143 ← BD-0147 and WP-27 → WP-26 follow from it). `econ` → replay, demand, plan, interchange, ledger. `decide` uses study and claim outputs. `capital` may call these study oracles through owned contracts. `capital` → `ledger` (r4, I4 hand-off): capital returns `Capital { Cip | InService | Retirement }` as `frr-ledger` contract events, as `econ` and `interchange` do; and `capital` → `mow` for the `RenewalNeed` and `RealizedIntervention` records (D6 §18.6). The closure check rejects every reverse edge from `ledger` to `econ`, `interchange` or `capital` (D7 §22.8.1). `infer` consumes source and network views (and has no `recon` edge: where a Fieldbook proof needs §21.4's identification certificate from `recon::ident`, the trusted composition in `harness` or the study driver passes the certificate as data; both crates sit in this layer and neither depends on the other, BD-0162), `gen` composes world inputs, `flow` consumes frozen flow-problem inputs and returns ensembles to its caller, and `recon` → `flow` plus the inputs it needs to compare generated, modeled and admissible observed views. **Solver admission (r4; fresh-eyes §1.1 item 5, CO4-I2-2 (b)):** `recon` may also use the gated solver stack (`fsci-opt`, behind `suite-solvers`, under the same GATE-SUITE-1 admission as `plan-solve`) for `::ident`'s constrained-optimization and profile-likelihood solves, behind the offline solver boundary of §34.3. A solver status never certifies a verdict by itself: each `::ident` verdict carries its witness and checked bounds (BD-0153). `recon` is outside the kernel closure, so the ID-57 kernel-closure check is unchanged. |
| Agent and wire | `belief`, `gym`, `arena`, `agent-ref`, `verbs`, `py` | `belief` → delivered report and model contracts only; never `gym` or `kernel`. `gym` → kernel, belief, authz and pure study types; `gym` builds `legal_visible` and `ParticleWorld` and implements `DispatcherView` over a `BeliefCut` (round 2). `arena` → gym, sealed generator and score inputs. `agent-ref` → actor-facing contracts, scoped plan interfaces and the `gym::task` contract (`ArtifactManifest`, `ComputeLedger`, the requirement-language declarations; r4, CO4-I5-1 (a)), and nothing else in `gym`. `verbs` → core, claim, authz, with generated pure wire types. `py` → wire contract, over a process transport. |
| Shell | `runtime`, `fa-bridge`, `daemon`, `cli`, `tui`, `mcp`, `release` | `runtime` → pure contracts and native drivers, admitting jobs by typed interfaces. `fa-bridge` → runtime and Paymaster contracts. `daemon` → runtime, verbs, approved model composition. `cli`, `tui` and `mcp` → Cab contract and their own transport. `release` → authz, verbs and its dedicated shell configuration. |
| Proof | `harness`, `bench` | `harness` → pure crates and fixtures. `bench` → harness, runtime and native composition by the declared test transport. |

**DESIGN.** Ban `kernel → runtime`, any path from `kernel` to `plan-solve` or `fsci-opt` (ID-57), any path from `ledger` to `econ`, `interchange` or `capital` (r4; the producers return ledger events, so a reverse edge closes a cycle), any leaf → `kernel` import (including `yard` → `kernel`), `belief` → `gym` or `belief` → `kernel`, all model-to-shell edges, every inbound Cargo edge to `frr-release`, all Open-lane dependencies on `frr-net-sa`, any solver or agent dependency that provides privileged truth by construction, and any daemon or agent graph edge to FA or frankensim. Actor surfaces do not link the arena or sealed-world custody. The daemon does not obtain the release process's credentials. It can prepare a versioned envelope and read an authorized receipt. `frr-release` starts from its own root with its own service identity.

**DESIGN.** The Open daemon uses the Open composition. ShareAlike is a distinct profile and store instance with its own read and publication policy. Any profile containing ShareAlike integration is itself non-Open for dependency checking. Private inputs have separate roots by steward scope (§37). Process roots verify the manifest and capabilities at startup.

```rust
pub struct BuildClosure {
    root: PackageId,
    target: TargetTriple,
    profile: ProfileId,
    licence_lane: LaneId,
    resolved_packages: Vec<PackageId>,
    resolved_edges: Vec<DependencyEdge>,
    root_unit: BuildUnitRef,          // round 2: the root compilation unit of the emitted binary
    unit_evidence: BuildReceiptRef,   // round 2: captured unit graph and artifact records for that binary digest
}
pub trait ClosureRule {
    fn check(&self, closure: &BuildClosure) -> Result<(), ClosureViolation>;
}
// Supporting declarations (round 3 type lint; DESIGN sketches).
pub struct TargetTriple(String);      // e.g. "aarch64-apple-darwin"
pub struct DependencyEdge { from: PackageId, to: PackageId, kind: DependencyKind }
pub enum DependencyKind { Normal, Build, Dev }
pub struct ClosureViolation { rule: RuleRef, edge: Option<DependencyEdge>, package: Option<PackageId> }
```

| Check | **DESIGN** enforcement |
|---|---|
| `xtask check-deps` | Resolve each supported locked package, bin, target and feature selection, including combined builds: Cargo can unify features across a resolved graph, so one checkout-wide scan or individually clean manifests cannot settle a selected binary's closure. Use Cargo metadata for declared edges and full package identities. For linkage and feature claims, walk the root's observed compilation-unit dependencies using captured compiler/extern inputs and Cargo artifact records, or equivalent evidence tied to the emitted binary digest. Key units by package ID, target, features and dependency kind. Track target runtime, host build and proc macro, test and tooling paths and apply the corresponding rule to each. Preserve the source, forbidden-edge, zero-runtime and incompatible-linkage checks. Incomplete unit evidence is ineligible for a binary pass. **Why (round 2).** Cargo's documentation of the unstable unit graph notes that the metadata resolve graph cannot show features per dependency kind where one package builds in several units, so a feature seen on a host build script does not prove it entered the target binary; the unstable `--unit-graph` output can cross-check the reconstruction without the shipping build adopting nightly ([Cargo unstable features, unit-graph](https://doc.rust-lang.org/cargo/reference/unstable.html#unit-graph)). Round 1 resolved closures from metadata alone. |
| Build-unit potency (round 2) | Exercise a host-only dependency that must not be counted as target linkage and a co-selected target dependency that must be counted. A test-root receipt cannot qualify the production root, and the same version from a different source remains a different package identity (BD-0002). |
| Pure checker profile and kernel closure (ID-57) | **Package-level dependency-closure check:** for every supported package, target and feature selection, including any combined build, the resolved closure of `frr-kernel` and of the kernel command contains neither `frr-plan-solve` nor `fsci-opt`, nor any other solver-only package or feature. The check reads the resolved graph per selection (Cargo unifies features across a resolved graph, so a `solve` feature on a kernel dependency would be switched on by any binary that also links the solvers; a package boundary is enforceable, a feature flag is not). Planted failures: a reverse `plan` → `kernel` edge, a `kernel` → `plan-solve` edge, a `plan` → `fsci-opt` edge, and a co-selected feature that would otherwise pull a solver into the kernel profile; each must fail (BD-0095). |
| Ledger reverse closure (r4; D7 §22.8.1) | For every supported selection, `frr-ledger`'s resolved closure contains none of `frr-econ`, `frr-interchange` and `frr-capital`. Planted failures: a `ledger` → `econ` edge for `PricingInput` (the round-3 placement), a `ledger` → `interchange` edge for a custody type and a `ledger` → `capital` edge for an AFE type; each must fail. BD-0147 builds the producer-independent contract alone, and BD-0277's dispatcher build exercises the four producer paths |
| Symbol-level forbidden imports (r7, DR OP-11) | For a module whose independence a PO relies on (first `frr-crew::verify`, PO-CREW-8), resolve every path the module's items reach at symbol level, through `use` aliases, `pub use` re-exports and the call graph of helpers in permitted modules, and fail on any reach into a forbidden module (`frr-crew::project`, `::plan`, `::check`). Types, enums and constants of a permitted schema module stay legal. Planted failures: a direct call, an aliased import, a re-export through `hos` and a helper in `hos` that calls `project`; each must fail with the rule name (BD-0093, BD-0094). |
| `cargo-deny` | Check allowed licences and sources, configured advisory policy and explicit duplicate-version policy. Suite rider waivers and the MCP arrangement are scoped in the policy. |
| `xtask check-caps` | Validate region ceilings, registered constructor sites and prohibited I/O or process capabilities. Combine with native masks, deployment tests and authority-matrix enumeration. |
| `xtask check-det` | Reject ambient time, entropy, nondeterministic output ordering or float paths in strict core modules. Check declared backend guarantees and annotated exceptions against evidence (§36). |
| `xtask check-lifts` and `xtask registry-check` | Verify upstream snapshot and per-file lift metadata. Check schemas, tombstones, unique IDs, generated dispatch/refusal coverage and exact registry parity. |
| `xtask loc` | Count hand-maintained production Rust, including lifted code. Track generated Rust, tests and fixture bytes independently. Review a budget change with its new responsibility and verification burden. |
| `xtask plan-check` (r2; rules extended r3 and r4) | Run `tools/plan-check`, the committed plan checker, over the WP and bead tables, the PO tables and the §40 and §42 registers: every rule in §44.4's table (22 in round 4), including graph shape and ancestry, the ID-55 direct-edge and advisory rules, the in-plan verification-input map, gate filing and gate-evidence closure with named-check runners, dated checkpoints, the register index, the full stale-ID deny-list, the type-definition lint, the seed export round trip and the acceptance-criterion check (§44.4, BD-0003). Was (r2): owner-text agreement for §40 rows, since replaced by the register index. **r7 (DR EX-04; CO7-I1-8 (a)): executable semantic contracts.** Plan-check also compiles the canonical Rust sketches that own a shared vocabulary (D2 §8.2's value, knowledge, interval and region enums with `GuaranteeKind`, §32.2's `AmountResult`, §32.4's `TimeScale`) into a standalone contracts crate with exhaustive-match projections, so a variant that another variant would erase fails to compile; runs each registered typed equation's unit check (§32.2); replays each state-machine contract's allowed and forbidden witness traces; and requires, for every row of the DR counterexample suite (§39.5), a named control that passes and a named mutant that fails. Prose tables that these artifacts can generate are generated; the plan-text parts of these checks are §44.4 rules 34–37. |

### 35.3 Features, binaries and delivery

| Profile or feature | **DESIGN** boundary |
|---|---|
| Core/reference | Pure contracts, local synthetic data and reference store. No asupersync, native fsqlite connection or external tools. |
| `native-store` on `frr-runtime` | Pinned fsqlite adapter, native synchronous calls behind the blocking boundary. SQLite extensions selected explicitly. |
| `fetch` on `frr-src` | Public or steward-approved fetchers in a separate admitted closure. Parsing and interpretation remain pure. |
| `suite-solvers` / `rail-micro` | Gated offline adapters and rail generator profiles. Online T1 consumes checked artifacts. The pure Rust integer baseline builds separately. For Trip Plan, `suite-solvers` lives on `frr-plan-solve` only, never on `frr-plan` or any other package in `frr-kernel`'s closure (ID-57). |
| `sharealike` / `private-ingest` | Distinct admitted deployments and stores. No feature silently combines compartments. Private ingest also requires M-P terms at runtime. |
| `mcp` / `tui` / Gymnasium | `frr-mcp` and `frr-tui` binaries and the `frr-py` annex deployed from their explicit profiles. Shared contract is Cab. |
| Release test profile | `frr-release` exercises mock endpoints and all permitted semantics. Default installations have no real effect endpoint or key. Build flags alone cannot arm real release. |

**DESIGN.** `frr` and `frrd` are the primary CLI and service. `frr-mcp`, `frr-tui` and the Gymnasium annex are clients. `frr-release` is a separate deployable. `frr-bench` executes named benchmark workloads, and `xtask` enforces the workspace contract. Use workspace lockfiles as build inputs and seal toolchain, features, supplied registries and sources in each release receipt.

**DESIGN.** Use the installed `rch` Cargo admission path, including nested scripts. Save terminal results and identify execution infrastructure separately from tests that actually ran. Put heavy scratch under `$BUILD_SSD`, through the configured scratch and isolated target roots. Keep source worktrees under `~/projects`. If large output cannot be placed on the SSD, leave the large job pending or use an admitted worker with adequate workspace. No cleanup by deletion without the owner's exact authorization. Apply the machine's disk preflight for heavy lanes (`../AGENTS.md`, Rule 1, build SSD and Cargo offload rules).

### 35.4 CI and assumptions

| Lane | **DESIGN** acceptance |
|---|---|
| Per change, pure | Format, lint, closure and registry checks. Canonical integer fixtures in debug and release. Ingest decoder and policy matrix tests. Frozen M0 acceptance can be red with named missing capabilities. |
| Per change, supported closures | Resolve every shipped binary and selected feature profile on its declared target. Count package IDs. Build the split MCP closure, native store and `frr-release` mock profile independently. |
| Native x86_64 Linux and AArch64 macOS | D0 and D1 cross-ISA corpus. D2 on pinned environments. Native saturation, storage and restart cases. Record which actual executions supply which receipts. |
| Scheduled protocol and data | Lab seeded runs, bounded DPOR, corruption and crash cuts, decoder fuzzing and lane noninterference. Private or prohibited data stays outside shared build and fuzz artifacts. |
| Milestone and release | Re-run Geometry Car proof obligations with mutation potency, security review and representative performance traces. Ship digest, SBOM, policy version and supported feature/target matrix. |

| ID | Rule |
|---|---|
| PO-SUITE-1 | **DESIGN.** Pure, Open and release isolation survive feature resolution. Plant a transitive runtime import in a pure crate, a foreign source of `asupersync` at the same version, an Open-to-SA edge and a forbidden inbound release edge. |
| GATE-SUITE-9 | **TARGET.** Before a supported binary ships, every declared graph closure, registry and LOC check passes and prohibited mutation builds fail. Record untested platforms as unsupported. |
| A-SUITE-2 | **HYPOTHESIS.** Pure APIs and a small number of binary profiles cover the first end-to-end scenario without a reverse edge. Test Shortline-1 across all desks. An actual missing contract goes to its existing type owner and has its direct edges reviewed. |
| A-SUITE-3 | **HYPOTHESIS (the plan's one host assumption; MF-4, ID-33, ID-44).** The owner host has 36 physical cores, heavily shared (load ~200 on 2026-11-27); A-KERN-6 records about 16 effective cores under that contention. Every budget is stated in core-seconds per unit of work, never in dedicated cores. Every throughput gate records its scheduled core allocation, and campaign sizes and wall times stay HYPOTHESIS until T-KERN-1 is measured on that allocation. Ballast owns the inventory and publishes the allocation with each [PERF] receipt. |
| OPEN-SUITE-2 | **OPEN.** Minimum native toolchains and supported OS lanes after admission. Ballast publishes the matrix from pinned builds. Default to the tested reference hosts and the independent MCP toolchain. |

## 36. Numerics posture and determinism

### 36.1 Doctrine and classes

- **DESIGN.** Every certificate names inputs, arithmetic, producer and replay classes. The weakest participating class bounds the integrated claim (CF-03).
- **DESIGN.** T1 is D0 given fixed quantized inputs, explicit actions and the admitted stream registry. The process that creates those inputs keeps its own class.
- **DESIGN.** Floats are confined to T2 integrators and offline generators, including fit, calibration and solver tools admitted in that posture. Use integers, scaled decimals and exact rationals in meso state, postings, money, report conversion and online policy boundaries.
- **DESIGN.** Paired comparisons preserve draw identity and record the quality of pairing. Replay, statistical variance reduction and suitability for a decision have distinct tests.

**FACT.** The class names and guarantees come from spine §6 and FrankenRobotics §35.1. R4:336–342, `franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md:24083–24101`.

| Class | **DESIGN** guarantee and railroad application |
|---|---|
| D0 exact | Integer, rational or symbolic result under the declared contract. Canonical T1 transitions, conservation, fixed-input transforms in the admitted exact subset, hashes and fixed-point monetary checks. |
| D1 bitwise across backends | Identical bits over a named backend set. Qualify every admitted producer and its actual compiler/math profiles. An untested target stays outside the guarantee. |
| D2 bitwise per backend | Identical canonical output under a pinned compiler, backend and profile. The same world survives changes of worker count, slot, batch neighbors and unrelated cancellation. This is Cab's action-log replay floor. |
| D3 tolerance | Agreement within a predeclared, scaled numerical envelope and separately tested decision agreement in scope. A close result that flips a meet, blocking or capital choice remains decision-sensitive. |
| D4 unspecified/external | No replay promise for the producer. External LLM calls and fast exploration carry this class. Use logged actions for replay and fresh sealed clusters for qualification of the observed policy process (§28). |

### 36.2 Certificates, quantization and causal replay

```rust
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum Determinism { D0, D1, D2, D3, D4 }   // declared in frr-core (§35.1; r6, CO6-I3-1): ReplayReceipt and ProducerManifest name it
pub struct ProducerPin {
    input_root: Digest,
    code_root: Digest,
    backend: BackendFingerprint,
    arithmetic: ArithmeticProfileId,
    class: Determinism,
}
pub struct QuantizedTableRef {
    canonical_table: Digest,
    producer: ProducerPin,
    quantizer: QuantizerId,
    validity: ValidityBoxRef,
    error: ApproximationReceipt,
}
pub struct NumericsReceipt {
    inputs: Digest,
    output: Digest,
    participants: Vec<ProducerPin>,
    integrated_class: Determinism,
    fixed_input_replay_class: Determinism,
    action_log: Option<Digest>,
}
// Supporting declarations (round 3 type lint; DESIGN sketches).
pub struct BackendFingerprint { target: TargetTriple, library: Digest, flags: Digest } // ISA, math-library build, codegen flags
pub struct ApproximationReceipt { max_abs_error: RationalReceipt, method: Digest } // certified bound over the validity box
```

**DESIGN.** T2 publishes a table keyed by consist, route and operating assumptions as specified in §15. Quantization declares rounding, units, error bound and admissible domain. Timing and safety-envelope bounds round in the direction the consumer rule requires. Refuse NaNs, infinities, out-of-domain samples and unaddressed quantization overflow before creating a table. The table's canonical integer bytes carry their own digest. The producer receipt binds model, algorithm, backend and source material. An offline degradation process can also produce a recorded typed restriction stream for a D0 replay.

**DESIGN.** On an integrated run, compute the weakest class by the ordering in the sketch. A reproducible reader of a frozen table can prove exactly what it did with those bytes. A report about the process that generated the table includes the producer class. D4-external agent runs record action and observation anchors, provider and artifact pin strength, clock, budget and refusals actually applied. Replaying the captured actions must meet D2 end to end. The fixed-input T1 trajectory inside that replay is D0. Re-querying the provider is a new external run (B2:756–767, B3:732–734, B8 CF-03).

**DESIGN.** A resumable artifact carries Train Sheet's `last_committed` frontier as part of its snapshot and digest, together with the queued keys and per-origin counters. The runtime can yield at a defined stop boundary, then pass back the same world state and frontier. Every insertion and restore validates the strictly-forward rule. Test next-round decisions, earlier-phase fork injection and a zero-time cycle. Matching two event queue implementations is one test. Independently asserting strict committed-key growth is another (C-B2-01, B8 §1.2).

### 36.3 Philox, float boundaries and canonical reduction

**FACT.** `frankensim/crates/fs-rand/src/philox.rs:1,28,114` implements Philox4x32-10 and contains Random123 known answers. B2:734–753 proposes logical keyed streams and integer quantile tables. C-B2-03 shows that the B2 allocation index and its original self-pair mutation are insufficient.

```rust
pub trait DrawSource {
    // §15.10 `draw_u32` behind a fallible substrate interface (ID-46). A consumer that needs a wider
    // value composes it by a registered extraction rule that the replay manifest pins; §15.10 owns the rule.
    fn u32_at(&self, at: &DrawKey) -> Result<u32, DrawFault>;
}
pub struct ResolvedStream {
    id: StreamId,
    meaning: StreamMeaning,
    entity_kind: EntityKind,
    ordinal_law: OrdinalLawId,
    quantiles: Option<Digest>,
}
pub struct IntQuantileTable {
    values: Box<[i64]>,
    interpolation: QuantizerId,
    content: Digest,
}
// Supporting declarations (round 3 type lint; DESIGN sketches).
pub enum DrawFault { UnregisteredStream, OrdinalOutOfRange, KeyMismatch }
pub struct StreamMeaning { draws: String, consumer: String } // what the stream draws and who consumes it
```

- **DESIGN.** Version stream IDs. The canonical packing into the Philox counter and key is §15.10's fixed layout, not a D9 choice: key = world seed; counter = `[stream, serial bits 0..32, (serial bits 32..48) | (ordinal bits 32..48) << 16, ordinal bits 0..32]`, with serial and ordinal each below 2⁴⁸ (H.2.3 row 46). A layout change is a versioned stream-registry migration that changes every affected input digest. The replay manifest binds the layout version and the u32 extraction rule. The Philox known answers verify the block function only; a railroad-specific known answer toggles each high-half packing field to verify the addressing. For each fixed world seed, assign registered stream and stable-entity indices without truncated hashes or slot-derived aliases. Check the admitted range and uniqueness for the chosen packing. Keep its mapping immutable across paired arms, snapshots and forks. Use domain-separated lineage for genuinely new units and preserve old bindings. Record ordinals for physical opportunities in their world state. No global consumption cursor.
- **DESIGN (r7, DR OP-14; D5 §15.10 owns the rule).** The packing makes counter addresses unique within a key domain; it does not make values unique. Two distinct addresses may return equal `u32` values (from about 77,200 distinct draws on, a repeated 32-bit value is more likely than not: the birthday threshold is n ≈ 1.1774 × 2¹⁶ ≈ 77,163; recomputed r7), so a drawn value never serves as an identity, a lifecycle key or a deduplication key. `DrawSource` refuses an aliased address (`DrawFault::KeyMismatch`), never a repeated value.
- **DESIGN.** Exogenous draws attach to demand opportunities, weather cells or equipment lives in declared use units. An unchanged locomotive can fail after the same accumulated usage on a different date under another plan. Endogenous visit draws match only if the occurrence semantics match. Report realized pairing coverage and observed covariance where a claim relies on them.
- **DESIGN.** Compile stochastic laws into monotone integer tables with checked integer interpolation and versioned endpoint and tie rules. Use the measured approximation error in the admission receipt. Changing a knot or law changes the input digest and qualifies as a new study input.
- **DESIGN.** Online T0 uses integer or rational screens, checked candidates and declared validity. Move float fits, sparse numerical solves, coordinate transforms using floating point and discount-curve construction into offline generation. The online policy can consume a quantized coefficient, interval, timetable or oracle-produced proposal with a receipt. It uses a fixed-point or rational consumer law. Where approximation can reverse a budget or ranking check, refine the inputs offline or report the decision unresolved.
- **DESIGN.** Use explicit event and key order. Reduce world results in a fixed order or with exact commutative operations and checked bounds. Offline producers declare FMA, transcendental, vector and reduction policy in their fingerprint. Canonical bit encoding alone cannot make a float producer portable. A declared D1 guarantee needs actual cross-backend evidence.

### 36.4 Golden digests, experiments and gates

**DESIGN.** Golden fixtures include canonical inputs, expected digest and an independent reason to trust the expected result. Include hand-computed conservation cases, RNG known answers, committed event traces, binary checkpoint fixtures, exact small optimization cases and reference table checks. Keep schema, algorithm and stream revisions in identity. Revise a golden with reviewed first divergence and the changed invariant or intended migration. Keep environment timing and diagnostic text outside the simulation digest, while covering them under separate protocol tests.

| ID | **DESIGN** proof or **TARGET** gate | Evidence |
|---|---|---|
| PO-DET-3 | D0 core replay preserves inputs, sign and canonical bytes. | Restore, fork and queue parity. Compare committed keys separately. Compare the event-trace, canonical-state and required-output digests at the registered proof cuts (the §15.5 state and outcome witnesses; §15.12), not the trace digest alone. Reject mutated frontier, bad sort order, unchecked arithmetic and ambient input. Plant an omitted terminal custody write or a changed duty quantity with every consumed event unchanged: trace equality passes, and the state or output witness must fail and name the first differing cut and record family (round 2). |
| PO-DET-4 | Common draw identity survives permutation and slot reuse (amends PO-KERN-11, which carries B2 PO-RNG-01; §40.6 finding 19). | Insert an unrelated extra draw in one arm. Restore, reuse a retired arena slot for a different entity and vary scheduling. Compare common keyed outputs to known answers. Catch sequential and slot-only mutations. Toggle each high-half packing field of the §15.10 counter against a railroad-specific known answer. In a fork fixture, let each arm introduce a different new entity: common entities keep their addresses, and the two new entities cannot silently share an address as if they were common. |
| PO-DET-5 | Quantization and weakest-class propagation match the contract. | Run known-answer boundary cases and a timing perturbation that flips a downstream meet. Plant a D4 producer beneath a D0 replay and ensure the integrated certificate remains D4. |
| PO-DET-6 | Same logged episode replays at D2 across supported surfaces and batch placements. | Replay through CLI, native gym, MCP and the Gymnasium annex as admitted. Vary workers, co-tenants, cancellation of unrelated jobs and checkpoint position. Compare actor-visible trace and action digest (§31). |
| GATE-DET-REPLAY | **TARGET.** Before M1 exit, T-KERN-4 (was B2 T-004, ID-23) and the frontier and stream potency fixtures pass. D0 reference corpus produces the same bytes on x86_64 Linux and AArch64 macOS, with matching event-trace, canonical-state and required-output digests at the registered proof cuts (§15.5, §15.12; round 1 required identical trace digests only). | Cross-ISA and debug/release receipts, denominator by fixture, mutation detections and first divergence on failure. Keep §15's kernel determinism gate linked. Fail: D0 is claimed per ISA only (OPEN-KERN-6); see KILL-KERN-D0 (round 3: moved from the §40.3 register). |
| GATE-DET-TABLE | **TARGET.** Before claiming a fidelity result, its producer passes the declared class and decision tests over the named support. | D1 across stated backends, D2 repeated per backend, or D3 tolerance plus decision/regret treatment. **DESIGN (integrator-chosen; Timetable to confirm).** A claimed transfer of a table to another backend, class or corridor needs a table recompiled independently from the same card by a second producer path (BD-0278's T2b oracle for T2b classes, the f64 T2a reference for T2a) and compared at the declared class; BD-0279's TA-1 and TA-1D receipts are the decision tests (r4; R3 fresh-eyes §1.4 item 9: was "include independently checked tables for claimed transfer", with no producer). Filed by BD-0266 in WP-35. Fail: no fidelity claim on that support; KILL-DET-1 applies. |
| KILL-DET-1 | Producer fails the proposed portability profile or a decision fails the certified error envelope. | Keep accepted frozen bytes or rerun in a qualified profile. Demote the live producer claim and block decision promotion on the affected support. |

**HYPOTHESIS — GB-DET-1.** A small timing interval can certify a whole class of dispatch decisions without regenerating micro tables on every world. On a passing siding fixture, perturb travel and clearance times within the certified interval. If one admissible perturbation changes the chosen meet or materially changes regret, split the class or run the decision-specific challenger. Report the size of the certified region alongside the computational savings (DR-2, C-B2-03).

**OPEN — OPEN-DET-1.** Timetable and Geometry Car decide whether a portable T2 profile is worth maintaining by comparing runtime cost and decision coverage against fixed table retrieval and D3 challengers. Default to quantized artifacts with producer identity and per-backend guarantees where demonstrated.

**HYPOTHESIS — A-DET-1.** Most comparative studies can use common exogenous streams with a meaningful common support. Test matched common-car, independently spawned traffic and divergent route cases. A failed pairing assumption affects efficiency and inference. It does not license resampling favorable seeds.

## 37. Security, confidentiality, safety and the exclusions

### 37.1 Doctrine and threat model

- **DESIGN.** Agents are untrusted principals. They can exercise the whole simulated company through scoped actions. Interlocking owns the real authority boundary (E002, B8 §§1.3, 4, 6).
- **DESIGN.** Documents, source snapshots, optimizer output and actions enter as typed inputs of known custody. They carry evidence and can propose changes through defined validators.
- **DESIGN.** Check admission and use as well as export. Counts, refusals, timing, digests, derived labels and previews can reveal restricted input.
- **DESIGN.** Model real railroad decisions without movement authority or safety-critical controls. Human authorizations, provider licence decisions and partner data grants each have separate scope.

| Threat | **DESIGN** enforcement and test focus |
|---|---|
| Untrusted policy or agent action | Parse and bound before evaluation. Capability-scoped proposals, independent legal set, authority matrix and per-principal budget. Plant ill-typed actions, replay after revocation and equal-information leakage controls. |
| Source poisoning and stale claims | Immutable manifests, field evidence, vintage and support checks, independent controls and quarantine. Freeze holdouts before fitting. Include a plausibly copied stale report mutation (§21). |
| Licence leakage | Compartmentalized read sets, durable taint plus attribution and export review. Include cache warming, overlays, models, fixtures and derived exports in the tests. |
| Confidential partner information | Per-partner access and storage walls, scoped signed grants, private audit, authorized computation and reviewed exports. Test equal queries with and without another partner's data. |
| Real-world authority escalation | Distinct release process, typed effect policy, single-use and revocable approvals and enforceable committed-plus-pending caps. A monitor's detection latency is measured separately (C-B3-02). |

**DESIGN.** B8 accepts physically separate licence lanes (CF-04), an exhaustive effect matrix and distinct process authority (C-B3-01, DR-3). The design runs at OD-02's R3 real-mode default. Build and test R4/R5 through simulation fixtures. EC-3 has no standing exception. A real release capability can enter use only through the §29 and OD-02 gates. No effect-class mapping can represent movement authorities or safety signoffs at any rung.

### 37.2 Hard exclusions and enforcement

**DESIGN.** Enforce the spine §7 item 16 and E093 list at source registration, file and connector admission, adapter build, typed proposal routing and release or export as applicable. Excluded files presented as generic CSV, text or images still fail their custody and content review. Register summary audit evidence of the refusal without retaining prohibited bytes in shared logs.

| Exclusion | Enforcement point |
|---|---|
| ATCS, PTC, EOT/HOT and voice radio intercepts or telemetry intercepts | **DESIGN.** Deny source family at Waybill and `frr-ingest`. Build profiles contain no receiver or decoder for these feeds, with no path through document tools. Use modeled reports in Test Track. |
| Self-deployed AEI readers and real AEI captures | **DESIGN.** Refuse hardware and real capture dialect registrations. Accept AEI-like records generated by Test Track with a declared synthetic issuer (§38). |
| SSI and excluded restricted hazmat information, route analyses or emergency-response flow products | **DESIGN.** Deny source classes at admission. Reject or quarantine references or documents of unresolved custody before extraction. Review export read sets, joins and report semantics before rendering. |
| Confidential STB waybill sample and FRA link-level MGT layer | **DESIGN.** Deny registry and provenance, including repackaging or proxy inputs of that custody. Scope the public waybill sample and admitted public density observations to their own support. E084, E088, E093. |
| Leaked timetables, track charts and similar material | **DESIGN.** Deny leaked or uncertain custody. LIC-9 quarantines OSM operational attributes derived from such material. Search, OCR and NLP cannot adopt this content into a pack or training set. |
| Proprietary Railinc/Umler data and scraped carrier customer portals | **DESIGN.** Deny built-in source and connector registrations. Allow the abstract interface and independent synthetic fixtures. A partner can deliver its authorized, independently admissible export under §38. |
| Decrypted or unauthorized Amtrak feeds | **DESIGN.** Deny the source and downstream mirrors that share its custody. Apply a separate grant check for official static schedules. |
| Drone collection and right-of-way or yard trespass | **DESIGN.** Reject acquisition plans, collector identities and field artifacts with those means of collection. Use admitted lawful public or partner-provided surveys subject to all other exclusions. |
| Ranking real assets by attack consequence or hazmat exposure | **DESIGN.** OD-06 applies to objectives, feature joins, bulk query permissions and exports. Refuse the ranking and data products designed to reconstruct it. Keep service, maintenance and resilience studies scoped to their legitimate decision and disclosure form. |
| Real-time control of real trains and real safety-critical actuation | **DESIGN.** The effect registry has no movement or safety-critical class (EC-5 stays absent). Deployment denies control-system egress, and the release connector allow-list includes only adjudicated non-safety paths. Parse advice as advice in each surface. **Kind of limit (r7, DR EX-05).** This is the project's present exclusion. Separate legal floors govern who may hold and exercise each act (qualified-person responsibility, railroad designation, and required approval or certification of signal and train-control products); D1 §4.2's per-act table names them, and a refusal (RC-307) cites that table and never says the act is unlawful for software. A simulated or research control artifact gains no release capability, and an approval granted in an independent control program widens no other permission in this project (CO7-I1-8 (f)). |

**FACT.** MOR_CASE ERR-3 makes the broader ranking prohibition a project choice. ERR-5 identifies public/partner intake and the no-real-time-control scope as default decisions in the case, subject to independently applicable limits. **DESIGN.** Adopt OD-06 and OD-10 as written in the binding plan. The current engineering contract has the exclusions above. No authority or partner agreement turns a prohibited item into an admitted one. **r7 (DR EX-05).** Each row is first a statement of this project's present exclusion. Where a law or regulator also limits the act, the owning section names the kind of limit (qualified-person responsibility, railroad designation, required approval or certification, prohibition of the act in its context, or unavailable evidence) and its dated source, as D1 §4.2 and §26 do; a renderer that explains an unavailable action states the exclusion first and the kind of limit second, and never converts a design exclusion into a statutory prohibition. GATE-SEC-2's battery (§37.5) adds three fixtures: a refusal whose rendered reason calls a project exclusion "illegal" fails; a research control artifact presented to `frr-release` gains no release capability; and an experimental-approval flag on one effect class leaves every other class's standing unchanged. The wording of ID-51 and MF-13 that this refines is a proposed binding change in the r7 log (CO7-I1-10).

### 37.3 Licence, custody and partner terms

```rust
pub struct UseScope {
    compartment: CompartmentId,
    purpose: PurposeId,
    terms: PolicyRevision,
}
pub struct Custody {
    read_set: ReadSetRoot,
    taint: TaintLabel,
    attribution: AttributionSet,
    scope: UseScope,
}
pub struct PartnerGrant {
    agreement: AgreementRef,
    steward: PrincipalId,
    authorized_classes: Vec<DataClass>,
    permitted_uses: Vec<PurposeId>,
    recipients: RecipientPolicy,
    location: ResidencyPolicy,
    expires: UtcMillis,
    retention: RetentionPolicy,
}
// Supporting declarations (round 3 type lint; DESIGN sketches).
pub struct PolicyRevision { policy: Digest, revision: u32 }   // declared in frr-core::key (§35.1; r6, CO6-I5-1), meaning here
pub struct ReadSetRoot(Digest);       // Merkle root of every input read
pub type TaintLabel = Taint;          // the D3 §11 taint lattice
pub struct AttributionSet { notices: Vec<Digest> } // attribution notices the outputs must carry
pub struct DataClass(String);         // a partner data class registered in the agreement
pub struct RecipientPolicy { principals: Vec<PrincipalId>, onward_transfer: bool }
pub struct ResidencyPolicy { allowed_locations: Vec<String> }
pub struct RetentionPolicy { keep_days: u32, delete_on_expiry: bool }
```

- **DESIGN.** Open admits public data cleared for its specified use. ShareAlike holds OSM-dependent scope in a physically separate store. Private partitions by agreement and principal. Taint propagates by read set across tables, features, fitted weights, embeddings, reports and replay fixtures, where the read set is everything the producing principal *could* read, not just the values it used (LIC-3, §11; round 1 wrote "actual read set", which could be read as the values consumed). Attribution is a separate lineage obligation. Public queries, models and renderer inputs have a permitted closure checked at publish time.
- **DESIGN.** Keep the OD-04 ShareAlike twin internal by default. Evaluate ODbL duties on actual artifacts and reads. Apply OD-05 density-class disclosure only at the approved scope and without a per-operator split. Enforce LIC-9 at parsing, matching, pack assembly and projection. The public topology and blinded qualification families obey CF-04. B8 §§2, 6 and B7 §10. [ODbL §§4.4–4.6](https://opendatacommons.org/licenses/odbl/1-0/)
- **DESIGN.** OD-11 requires a signed agreement and named steward to open M-P. The grant names sources, purposes, downstream users, authorized processors, permitted computation and export, field suppression, retention, location and withdrawal handling. A change in terms invalidates dependent cached access. Keep restricted material out of shared CI, testing, support logs and external model prompts absent an applicable explicit grant. Contractual handling of expired data is part of the steward-controlled deployment and requires its own authorized disposition workflow.
- **FACT.** The surveyed suite rider expressly reaches specified ML uses. It grants no rights to a Restricted Party absent express prior written permission, and its "use" includes executing, benchmarking, testing and incorporating the software into an evaluation harness or ML pipeline, so benchmark execution by such a party is covered. Any distribution of the software or a derivative work must include the rider unmodified (E047, MF-12, B7 §10, `asupersync@v0.7.0:LICENSE:12–44`, re-read for this revision). A provider name alone gives no legal permission. **DESIGN.** At session admission and again before any external transfer, check `registries/licence_positions.toml` against the exact dependency or lift, principal, executor or processor, payload, proposed use and publication scope. Owner use and third-party reliance have separate recorded positions. `undecided` (or a missing position) supplies no permission for the affected route, which is refused with RC-306 before any data or software is exposed (ID-50). `internal-only` requires an affirmative internal position scoped to the named use and executor; "internal" is a publication disposition and does not by itself settle who executes covered software or receives observations. Enforce recipient and processor grants independently of the software licence. Record the position and segregate results by provider lane (OD-01). Refuse uses without a recorded applicable permission (RC-306), so an unauthorized route receives zero bytes, while an owner-local deterministic or scripted run stays available under its own recorded position.

### 37.4 Capability checks, document tools and audit

**DESIGN.** Authorize through §29's effect matrix before reserving or dispatching real effects. Use first-party macaroons bound to principal, audience, scope, mode, allowed verb, expiry and applicable read or effect digest, encoded as D8 §29.10's table states: the principal is the identifier's issuer and named human, and audience, mode and verb are `Custom("aud")`, `Custom("mode")` and `Custom("verb")` caveats; scope is `ResourceScope`; expiry is `TimeBefore` against an explicitly supplied release-host clock; the effect digest is `Custom("effect")`. Single use, rate and money limits are enforced by the nonce, window and exposure ledgers, never by a caveat alone (r4, CO4-I5-1 (b); R3 fresh-eyes WP-51 #9 and §6 fix 6). Interlocking owns human mint and redemption, signer evidence, nonce consumption and revocation. A human release binds the exact effect. A standing grant adds hard committed-plus-pending exposure limits under a transactional reservation and rechecks revocation before the effect crosses the release boundary. An ambiguous outcome stays pending until reconciled. A transport retry uses the original idempotency identity. Use `CapSet` to narrow region services and narrow OS resources as a second boundary. Reject all-zero signatures, undeclared caveats and mismatched audiences. Preserve the child-region attenuation and mask regressions from the mining example (R4:65–69,133–143 and §33).

**DESIGN (deployment identity and custody manifest; r4, CO4-I5-1 (b)).** Each deployed profile pins one manifest, which D8 §31.4 (peer identity and bootstrap), §29.5 (human authentication) and §29.10 (root keys) cite, and which `frr doctor` checks. It is a registry file (`registries/deployment/<profile>.toml`) whose digest every run manifest records.

```rust
pub struct DeploymentManifest {
    profile: ProfileId,
    revision: Digest,
    boundaries: Vec<ServiceBoundary>,       // one row per service boundary (frrd, frr-mcp, frr-release, frr-fa-bridge, ...)
    launcher: BootstrapLauncher,
    human_authenticator: AuthenticatorRef,  // the registered authenticator of D8 §29.5; two factors at a partner (TARGET)
    release_keys: ReleaseKeyStore,
}
pub struct ServiceBoundary {
    service: ServiceId,
    socket: SocketPolicy,
    allowed_peers: Vec<PeerIdentity>,       // the OS credential predicate is checked before an envelope is parsed
}
pub struct SocketPolicy { path: String, owner_uid: u32, mode: u16 } // development profile: directory 0700, socket 0600
pub struct PeerIdentity { uid: u32, gid: Option<u32>, registered_service: ServiceId } // r5: was `service`, which the OS cannot observe
pub struct BootstrapLauncher {
    launcher: Digest,                       // the trusted launcher binary
    channel: GrantChannel,
    grant_ttl_ms: u32,                      // short-lived, single-use bootstrap grant
}
pub enum GrantChannel { InheritedFd }       // fd number named by FRR_BOOTSTRAP_FD; never argv or a plain environment value
pub struct ReleaseKeyStore {
    store: KeyStoreRef,                     // readable by frr-release only; no other binary's manifest may name it
    active: KeyId,
    retired: Vec<KeyId>,                    // a retired key never verifies; the nonce ledger keys by issuer and key id
    rotation: RotationPolicy,
}
pub struct RotationPolicy { max_age_days: u32, overlap_ms: u32 } // overlap ≤ the 15 min token expiry (§29.10)
```

- **DESIGN (r5, R5 review F item 8).** Peer identities authenticate a process boundary only. Before an envelope is parsed, the OS-observed uid and any required gid (`getpeereid` on macOS, `SO_PEERCRED` on Linux) are compared with the receiving endpoint's pinned peer predicates. `registered_service` names the manifest entry; the socket check cannot observe it. Mutually untrusted service classes therefore need disjoint observable predicates, or an independently admitted §31.4 isolation control for that actual boundary. The provisioned bootstrap grant (D8 §31.4) is bound to the receiving service endpoint, the admitted peer class, the principal and the compartment, never derived from a uid, so two logical agents in the trusted single-operator profile still receive separate scoped grants. A connection outside the allowed predicates closes before any envelope is parsed. (Was, r4: "checked by getpeereid or SO_PEERCRED" over a `PeerIdentity` that included a `ServiceId`, so two entries with the same uid could not be told apart.)
- **DESIGN.** Root keys exist only in the `frr-release` key store. Rotation installs a new key id; a token under a retired id stops verifying, which its ≤ 15 min expiry bounds. A manifest change is a new revision and invalidates cached sessions of the affected boundary.
- **DESIGN.** `frr doctor` fails when a running binary's socket, peer set, launcher digest, authenticator or key-store reference differs from the pinned revision, when mutually untrusted manifest entries have overlapping credential predicates without an admitted isolation proof, or when any binary's graph holds more than one asupersync package id. PO-SEC-3 exercises these admission checks and the grant's endpoint binding.

**DESIGN.** OCR and NLP run in bounded isolation with input digests and approved model/tool profiles. Pass page text, hidden layers, captions and extracted instructions as quoted evidence fields. Tool output can contain only schema-checked data or annotations about specified fields. It receives no release keys, source-registration authority, shell or arbitrary network capability. Keep document content out of tool control and authorization parameters. Validate field values against independent rules and original-page locators before use. A passage that requests disclosure or a tool action cannot insert that request into Cab. Build matched clean and injected fixtures for consequential document classes and report unauthorized-action and field-error outcomes independently (R4:369–375).

**DESIGN.** The first policy-script option uses typed restricted policies. Consider franken_engine `0.1.0` at `7dcfc34de3fd` only as an isolated tool trial (R4:213, `franken_engine/Cargo.toml:18`). Freeze input/output schemas, deny filesystem and network access, cap memory, CPU and output, and verify data-only returns through ordinary action validation. Pin the script and interpreter. Terminate the script session on a resource violation and account for it in the run receipt. A claimed runtime sandbox needs evidence under its actual process and host configuration.

**DESIGN.** The audit stream binds principal, action or read class, included scope and anchor, policy and source revisions, request and payload digests, decision, refusal family and durable outcome. Separate security logs by compartment. Record access before delivering restricted results and retain enough order to reconstruct revocation and publication. Keep raw secrets and restricted payload text out of shared audit and doctor output. Publish only scoped, reviewed receipts. Hash-chain or anchor the append stream and check its prefix on read-back.

### 37.5 Security gates and open work

| ID | **DESIGN** obligation or **TARGET** gate | Discriminating evidence |
|---|---|---|
| PO-SEC-1 | Authorized views are independent of other compartments. | Run outside principals against Twin A and Twin B with equal delivered facts. Compare counts, absence, masks, refusal repair, watch cursors, event timing and cache effects. |
| PO-SEC-2 | Lineage and taint survive every derived path. | Plant a restricted calibration row, OSM operational tag and private OCR extraction in alternate inputs. Prove public reports, weights and test artifacts are unchanged or export refuses. |
| PO-SEC-3 | Authority cannot expand on a child region, stale token or retry. | Matrix enumeration, wrong audience, missing caveat, expiry, nonce replay, revocation and overlapping pending-cap fixtures. Mutate commit and release order. Deployment manifest (§37.4; r4, r5): an unregistered peer, a bootstrap grant passed in argv, a grant for a different endpoint and a token under a retired key id are each refused. Two mutually untrusted entries with overlapping credential predicates and no admitted isolation control are rejected, and the trusted single-operator control runs with separate principal grants (r5, R5 review F item 8). |
| PO-SEC-4 | Excluded families have no admitted source or effect route. | Build checks, deployment egress denial, provenance substitution fixtures and end-to-end tests under all compiled modes and rungs. |
| PO-SEC-5 | Document and policy inputs produce only schema-conforming eligible evidence or proposals inside resource limits. | Matched clean and adversarial documents, nested attachments, adversarial script requests and resource-denial fixtures. Audit actual action and disclosure counts. |
| GATE-SEC-1 | **TARGET.** Before any partner bytes enter, pass the custody and wall battery on the actual deployment and verify the signed agreement and steward. | Separate independent defensive review of data admission, credentials, persistence and export. Report the tested and untested paths. |
| GATE-SEC-2 | **TARGET.** Before any real effect connection, pass DR-3 isolation, the matrix and revocation battery, indeterminate recovery and pending exposure checks in the release profile. | A failed release gate holds the real connection closed while R3 drafts and simulation continue. One battery is shared with GATE-AUTH-6 (§29), and each gate files its own receipt (round 3: moved from the §40.3 register). The battery includes §37.2's three r7 limit-kind fixtures (DR EX-05). |
| KILL-SEC-1 | Script or extraction tooling fails a wall, resource or unauthorized-action obligation. | Disable that integration in the failing posture and route consequential input through the bounded typed or reviewed path. |
| KILL-SEC-2 | A candidate output can reconstruct an excluded ranking or cross-wall view. | Withdraw that output form, retain authorized aggregate views and prove walls on the amended query family before publishing. |

**HYPOTHESIS — A-SEC-1.** A physically separated projection per compartment is sufficient for the tested disclosure model when caches, service identities and logs are similarly scoped. Measure timing and shared-service side channels under the actual load profile. A failed test moves the affected service to stronger isolation or refuses the query.

**OPEN — OPEN-SEC-1.** The owner, counsel and data steward settle provider rights (OD-01) and class-by-class partner terms (OD-11), including location, retention and training or evaluation use. Until then, the partner and unapproved provider uses remain closed. Public and synthetic work continues within recorded grants.

## 38. Industry interoperability inside a closed universe

### 38.1 Doctrine and admission posture

- **DESIGN.** Exercise interoperability with synthetic and rights-cleared public material. Partner feeds enter only with an OD-11 grant and explicit dialect admission.
- **DESIGN.** Parse a documented dialect into a versioned internal evidence event. Preserve the original source digest, accepted meaning, omissions, clocks, units and licence scope.
- **DESIGN.** Synthetic emissions go to local fixtures, training participants and approved export bundles. Interlocking alone governs real non-safety releases (§29). Industry-format resemblance confers no authority or compatibility claim.
- **DESIGN.** A claimed format includes revision, carrier or implementation guide where applicable, permitted direction, supported subset, validation oracle and legally usable fixture population.

**FACT.** E092–E093 and R5:371,377–389 distinguish the proprietary car/event and equipment sets from the public source catalog. B3:803–832 permits public and contract-authorized partner input through the declared surfaces and excludes built-in Railinc/Umler and radio adapters. **DESIGN.** Adapt mining §32's dialect registry and quarantine-on-import to `frr-src` and `frr-ingest`. A carrier message can inform a belief or settle a simulated transaction. Its meaning, evidence class and authority are checked independently.

### 38.2 Formats, direction and licence

**FACT.** X12's public transaction-set catalog verifies the five titles below (checked 2026-11-27, [X12 transaction sets](https://x12.org/products/transaction-sets)). **HYPOTHESIS.** Everything else in each row is a starting point for schema research: field mappings, versions, segments, carrier implementation guides, partner variants, jurisdictional use and redistribution rights are not established by the catalog. For each row, a rights-cleared specification plus independent fixtures must support both the semantic mapping and the direction claimed for the requested version. Until then, use railroad-owned synthetic message types, without a claim of conformance to the numbered transaction set.

| Candidate | Proposed mapping to exercise | Admissible direction pending proof |
|---|---|---|
| 404, Rail Carrier Shipment Information | **HYPOTHESIS.** Shipper tender, parties, equipment requirements, commodity and origin/destination in synthetic order-to-waybill studies. | Synthetic input and local output. Actual dialect read only after rights and semantic checks. |
| 417, Rail Carrier Waybill Interchange | **HYPOTHESIS.** Shipment, carrier junctions and routing references, charges and revisions where the selected guide permits. | Synthetic round trip for the supported subset. Authorized partner read after qualification. |
| 418, Rail Advance Interchange Consist | **HYPOTHESIS.** Expected delivery to the connecting carrier, declared cars and expected window. It is advance information: accept the notice, then hold the observed transfer state and the downstream accounting trigger until separate observed handoff evidence arrives before custody moves. | Synthetic send and receive inside Roundhouse. Authorized partner read with witnessed semantics. |
| 322, Terminal Operations and Intermodal Ramp Activity | **HYPOTHESIS.** Terminal or intermodal event statuses mapped to lifts, arrivals, departures or gates only where the guide supports that meaning. | Synthetic events first. Partner read requires fixture and terminology agreement. |
| 214, Transportation Carrier Shipment Status Message | **HYPOTHESIS.** Status reports with location and timing for the subset that applies. Establish the transport-mode applicability before asserting a rail mapping. | Synthetic status first. No claim of a freight-rail deployment convention; carrier deployment and revision stay open. |

| Format or system | **DESIGN** read and emit posture | Rights and claim boundary |
|---|---|---|
| Railinc, Umler, licensed car-event and equipment products | Interface-only types for car references, equipment attributes and event observations. Reject raw proprietary system data and direct connectors under E093. | Test independent synthetic codes and records. A partner-provided normalized export needs a grant for that exact data and permitted derivative use. A trademark, reference field or schema name grants no record access. |
| AEI tag reads | Synthetic reads, misses, duplicates and delayed delivery for the car-movement observation model. | Synthetic only. No hardware interface or real reader output in the corpus. |
| Static GTFS | Read admitted public schedule packages for passenger paths and proposed timetable slots on shared infrastructure. Emit labelled synthetic schedules or owned projections after dialect admission. | Availability of Amtrak static GTFS is recorded in R5:212–214. Terms remain internal pending review in B4:1095,1144. A schedule is a planned slot with route-match uncertainty. |
| BTS/NTAD NARN Lines/Nodes and admitted auxiliary layers | Read pinned source JSON or file snapshots of verified schema. Emit owned lane-specific link and claim projections with optional source footprints. | E080–E082 and Appendix J govern rights and support. Preserve raw NARN meaning and distinguish its IDs from canonical identities. |
| NRWN, ATTRAPI RFN and public crossings | Read approved national and crossing layers, including the supplied metre, kilometre and milepost references. Emit owned views under source-specific terms and attribution. | Verify terms per snapshot. ATTRAPI RFN is CC BY 4.0 in E090. Canadian coverage and vintage limits stay on the projection (E089). |
| Public workbook, CSV and spatial dialects | Read admitted R-1, EP 724, public waybill, StatCan, ATTRAPI and elevation extracts. Emit typed public summaries and provenance bundles. | Per-source manifest and attribution apply. Preserve masked fields and published support. Form 55 remains the Class I system × month marginal (ERR-2). |
| OSM export or source subset | Read permitted inputs in the ShareAlike lane and apply LIC-9. | Internal by default under OD-04. Public export requires review of the actual artifact and read set (CF-04, E083). |
| Other authorized partner files or APIs | Read steward-approved snapshots through registered dialects and approved network routes. Emit partner-only reconciliation or analytical artifacts under the same grant. | Recover the snapshot and evidence lineage from its receipt. Treat writes as §29 effects only where a separate route and authorization have been admitted. |

### 38.3 Adapter contract and failure handling

```rust
pub struct DialectAdmission {
    schema: DialectId,
    revision: Digest,
    source_scope: UseScope,
    expected_fields: Vec<FieldInterpretation>,
    support: SupportRef,
    limits: DecodeLimits,
}
pub struct ImportReceipt {
    bytes: Digest,
    dialect: DialectId,
    accepted: u64,
    refused: Vec<RowRefusal>,
    duplicate_count: u64,
    unknown_count: u64,
    provenance: ReadSetRoot,
}
pub trait IndustryDialect {
    fn decode(
        &self, raw: &[u8], admission: &DialectAdmission,
    ) -> Result<(Vec<EvidenceSubmission>, ImportReceipt), ImportFault>;
    fn encode(
        &self, rows: &[AuthorizedExportRow], scope: &UseScope,
    ) -> Result<ExportBundle, ExportFault>;
}
// Supporting declarations (round 3 type lint; DESIGN sketches; §8 owns evidence admission).
pub struct FieldInterpretation { field: String, unit: Option<ReportUnit>, meaning: Digest }
pub struct DecodeLimits { max_bytes: u64, max_rows: u64, max_depth: u16 }
pub struct RowRefusal { row: u64, code: RefusalCode }
pub struct EvidenceSubmission { claim: Digest, support: SupportRef, provenance: ReadSetRoot } // one decoded row offered to Gauge
pub enum ImportFault { LimitExceeded, UnadmittedDialect, ScopeRefused }
pub struct ExportBundle { bytes: Digest, rows: u64, scope: UseScope }
pub enum ExportFault { ScopeRefused, UnauthorizedRow { row: u64 } }
```

1. **DESIGN.** A source manifest names scope and rights before parsing starts. Stage immutable bytes under the compartment. Validate cap on raw and expanded size, length, field counts, encodings and payload version. Bound parse work as well as allocations. Leave unresolved custody in quarantine.
2. **DESIGN.** Locate workbook fields by versioned labels and expected checks, with explicit treatment of corrections and missing data. For exchange records, declare partner identity scope, date/time zone, units, field cardinality, defaults and whether extensions can be preserved. Unregistered semantics stay unknown with a refusal for downstream uses requiring them.
3. **DESIGN.** Preserve source identity and revision. Distinguish an acknowledgement of receipt, an admissible decoded message, an observed event and a posting receipt. On deterministic duplicate delivery, return the existing custody receipt. The same partner key and revision with different bytes opens a conflict. Late correction supplies its own record time and valid-time evidence. Preserve delayed reports so hindcasts reconstruct what each desk knew.
4. **DESIGN.** Actor observations deliver only authorized fields at their report time. A placement, interchange, load or settlement candidate passes its own proof and matching rules. None of these protocol messages is a Train Sheet grant, an actual ledger posting or a partner contract by its arrival alone.
   **DESIGN (round 2).** Synthetic border adapters carry shipment revision, jurisdiction, issuer, scoped disposition and delivery anchor separately from the equipment and custody event. Model filing received, physical arrival, held or referred cargo, eligible onward movement or release, and fiscal-document evidence as distinct inputs. A superseded response never clears the current shipment revision. Rule Book supplies the scenario's applicability and release predicates. The initial deployment uses owned data-only messages and no authority-system connector. **Why.** The primary sources separate these events: US advance electronic cargo information for covered inbound trains is due 2 hours before the cargo reaches the first US port of arrival (19 CFR §123.91); CBSA distinguishes rail pre-arrival information, arrival reporting and the release or referral that the arrival message generates (Memorandum D3-6-6); and SAT's Carta Porte complement is a fiscal document for moving goods, rail included. A fiscal document therefore cannot serve as release evidence, and a customs disposition is not a custody transfer (FACT, read 2026-11-27; links in §43.7). The M2 border witness exercises these inputs (§43.7, BD-0192); production declaration formats, timing assumptions and customs connectors are out of M2 scope.
   **Types (r5; R4 fresh-eyes §3 #3, CO5-I5-9).** The typed border inputs are D5 §16.9's, in `frr-core::service`: a `BorderInput { body, issued_at, issuer, jurisdiction, anchor }` whose `BorderInputBody` is `FilingReceived`, `PhysicalArrival` (at a `BorderCrossingId`, never an `InterchangeId`), `Disposition` (`CustomsDisposition` `Held`, `Referred`, `Released` or `EligibleOnward`, with its `supersedes` link and shipment revision) or `FiscalDocument` (evidence only, never a release). §15.14's `BorderFixtureRef` addresses a §16.9 `BorderScript`, which holds the scripted inputs and their frozen delivery timing. The kernel commits each input as `ExoEvent::Border`; only the §16.9 hold lifecycle under Rule Book's `CustomsPredicate`s (D7 §26.9) opens or closes a `CustomsHold`. BD-0295 is the M2 synthetic adapter: it applies items 1–3 above to the scripted inputs and delivers the resulting reports to D8 §27.7's customs and border holds channel at the scenario's customs-report lag. (Was, r2–r4: this item described the inputs in prose only, and §43.7 cited "typed border inputs" that had no types.)
5. **DESIGN.** Export requires a validated direction, complete provenance and an allowed recipient and purpose. Redact or refuse extra fields before rendering. Preserve unknown extensions only when both direction and rights allow them. Publish deterministic row order and byte or canonical-record digests as applicable, with a receipt naming incomplete fields and intentionally lossy mappings.

**DESIGN — Why.** A syntactically valid exchange notice can precede the physical handoff. Treating it as the handoff would give an actor future state and could start simulated car hire or settlement prematurely. An explicit evidence event and subsequent delivered observation preserve the trip-plan and posting clocks. A fixture with delayed delivery and a corrected equipment identifier can discriminate these designs before any carrier contract is needed.

### 38.4 Proof, gate and open items

| ID | Obligation or gate | Evidence and fallback |
|---|---|---|
| PO-SRC-20 | **DESIGN.** Dialect parsers enforce limits, scope and typed field meaning. | Fuzz malformed, huge and recursively packed records. Plant an axis swap, a time-zone loss, an unknown segment or column and an excluded feed masquerading as a public file. |
| PO-SRC-21 | **DESIGN.** Eligible round trips preserve supported meaning, with rejection and information loss recorded. | Compare to an independently prepared oracle by direction and version. Exercise duplicate, late delivery, contradiction, correction, data gaps and canonical re-export. |
| PO-SRC-22 | **DESIGN.** Metadata and equivalence tests cannot imply a licence grant or observed movement. | Mutate rights and custody records independently of payload. Verify private exports, synthetic AEI, timetable interpretation and pending interchange. |
| GATE-SRC-INTEROP | **TARGET.** Admit a format only after rights, direction, version, scope, semantic parity and boundary tests pass for its declared fixture population. | Keep the denominator by dialect, version, direction and refusal. For partner admission, run the same test on an authorized witnessed sample in M-P. |
| KILL-SRC-INTEROP | **DESIGN.** Format admission would require prohibited bytes, unlicensed fixtures, an unsafe connector or a dependency outside the approved closure. | Use an owned normalized interface or an authorized offline conversion with provenance. Withhold the failed conformance claim. |

**HYPOTHESIS — A-SRC-20.** A small set of typed shipment, status and terminal-event interfaces suffices to exercise the main desks before choosing a partner dialect. Run Shortline-1 with missing messages, out-of-order correction and cross-carrier handoff. Missing semantics become explicit adapter contract work.

**OPEN — OPEN-SRC-20.** Waybill and Interchange identify the exact AAR/X12 revisions and permitted reuse, carrier-specific mappings and conditional requirements with the steward or rights holder. Default to synthetic messages. Claims based on earlier numbering hypotheses require a versioned replacement in the registry.

**OPEN — OPEN-SRC-21.** Waybill verifies redistribution and modeling rights for each static schedule, workbook and spatial layer. Open only the tested read or emit direction. Default to internal review when terms or field support are unresolved.

<!-- DRAFTER NOTES
Conflicts resolved in this draft:
- D9's explicit first-heading and verbatim-output instructions place this document's source comment after the heading and put the handoff here.
- Native synchronous fsqlite links asupersync transitively in the checked manifests. §35 keeps the pure `frr-store` contract and moves native driver linkage to Ballast. Register this refinement against spine §8.
- fastmcp_rust's 0.6.2 pin is exact. frankensearch's manifest says `0.6.2` without `=`, and its component crates need per-package pins. `GATE-SUITE-ONEASUP` is a closure check, with a separate MCP exception.
- B2's early queue, RNG and protocol sketches are subordinate to the committed-frontier, stable-key and refusal-registry amendments. Its 2 µs/event gate cannot establish the 40-minute continental target at the stated event count. ERR-1 replaces the E102 arithmetic.
- B2 permits floating-point online paths in some T0/policy/reporting sketches. D9's narrower rule puts such solvers and fitting in offline generation and requires exact or quantized online adapters. Coordinate with §§15–16, 21–25 and 28 on boundary contracts.
- B1's coarse 2 m cross-frame allowance remains a scoped hypothesis. Keep the exact CRS refusal assignment in the one registry. The mining numeric classes and historical runtime pins are examples, while B8 and the railroad spine govern.
Unanchored or unexecuted: The numbered EDI mappings are hypotheses. Source-specific vertical and Mexican horizontal frame metadata, time-zone rules, schedule redistribution, candidate-package build and performance evidence, and partner dialect rights need their named gates.
Register in Appendix B and §40: PO-DET-1–6, PO-NET-20, PO-CAB-20, PO-RT-1–4, PO-SUITE-1, PO-SEC-1–5 and PO-SRC-20–22.
Register gates: GATE-DET-INPUTS, GATE-DET-REPLAY, GATE-DET-TABLE, GATE-RT-1/2, GATE-SUITE-ONEASUP, GATE-SUITE-1–9, GATE-SEC-1/2 and GATE-SRC-INTEROP.
Register kills: KILL-RT-1/2, KILL-SUITE-1/2, KILL-DET-1, KILL-SEC-1/2 and KILL-SRC-INTEROP. KILL-SUITE-1 adapts mining KILL-2.
Register Appendix F asks: FD-ASUP-1/2 and FD-SUITE-1–4. Paymaster and Rail Mill retain their own upstream asks.
Register open items and assumptions: OPEN-NET-20, OPEN-RT-1–3, OPEN-SUITE-1/2, OPEN-DET-1, OPEN-SEC-1, OPEN-SRC-20/21, A-NET-20, A-RT-1, A-SUITE-1/2, A-DET-1, A-SEC-1 and A-SRC-20. Appendix D receives GB-DET-1. Align new IDs with the other drafts before freezing the registry.
Round 1 integration (I6, R1_review_F items 3, 5, 6, 8, 9, 14; §40.6 findings 7, 8, 19, 23, 29, 33; H.2.3 rows 14, 19, 30, 32, 41, 42, 46):
- §33 now states bounded tracing by default and carries GATE-RT-3 (MF-5; ID-48 assigns §33 with §15). The C049 byte projection is HYPOTHESIS.
- §33.3 adds the two cancellation clocks, the Ballast-held queue and the out-of-order staging HYPOTHESIS; item 5 resolves retries by idempotency record before new-write preconditions; §33.4 adds durable publication.
- §35.1 registers frr-flow (ID-36), frr-core::rng and ::refusal, and the frr-plan, frr-crew, frr-yard, frr-kernel, frr-micro and frr-harness modules (ID-31), plus the frr-store/native-driver refinement against spine §8. §35.2 removes plan → kernel (ReplayOracle) and adds the pure checker profile.
- A-SUITE-3 (new) is the plan's one host assumption (ID-44). DrawAddress is retired for DrawKey (ID-46) and DrawSource returns u32.
- §38.2's five X12 titles are FACT (verified on the X12 catalog 2026-11-27); mappings, versions and rights stay HYPOTHESIS.
- ID-52 (operator ruling during round 1; split out as ID-57 on 2026-11-27, and ID-52 now means only the HOS limbo reading): Trip Plan is two packages. §35.1 rows `frr-plan` (solver-free: ::schema, ::check, ReplayOracle; 12k) and `frr-plan-solve` (engines, ::dispatch, ::decomp; depends on frr-plan and fsci-opt; 15k). §35.2 adds the edges, the kernel → plan-solve / fsci-opt ban and the package-level kernel-closure check (BD-0095); §35.3 puts `suite-solvers` on frr-plan-solve only; §34.2 and §34.3 route fsci-opt through frr-plan-solve.
Round 2 integration (I6, R2_review_F items 3 (the GATE-CAP-4 backlink on the `frr-capital` row), 6, 7, 8, 9 and 11; fresh-eyes fix 9 and items 1.2 #5, 1.5 #1; I1, I2, I3 and I5 hand-offs):
- §32.2 registers `ExactSpeed` in native units (NOM-003 states km/h; mph × 1609344/1000000 is exact). §32.4 defines `ZoneRulesId`, `LocalDateTime`, `LocalTime`, `LocalTimeEvidence` and `CivilDate`, references D2 §6.3's `CivilInstant` without restating it, and adds the clock witness (`ClockWitness`, `ClockSource`, `ClockReading`; D2 §10). PO-DET-2 gains the CA–US crew-calendar fixture (TC rules 7.4 and 7.11), the MX arm under ID-10 and the straddling-reading case.
- §33.4 object lifetime and PO-RT-2 (item 7). §33.5 exact-trajectory commitment, GATE-RT-1 and GATE-RT-3 (item 9). PO-DET-3 and GATE-DET-REPLAY cite D0's state and output witnesses (§15.5, §15.12; I3).
- §35.1 states the five-reason decomposition principle and the LOC-cap provenance (FACT: spine §8 gives caps with no derivation), registers `frr-core::key` and `::service` (I3), recasts `frr-yard` as pure phase-5 step functions called by the kernel's Yard-phase adapter, and gives `frr-gym` `legal_visible`, `ParticleWorld` and `DispatcherView` over a `BeliefCut` (I5, D8). §35.2 adds build-unit evidence to `check-deps` and `BuildClosure` (item 8; Cargo unit-graph documentation quoted), the build-unit potency row, the `xtask plan-check` row, bans on `yard` → `kernel` and `belief` → `gym`/`kernel`, and the `infer`/`recon` composition note.
- §37.3 names the "could-read set" (LIC-3; I2). §38.3 item 4 adds the typed border inputs (item 6).
- ID-52 → ID-57 wherever the `frr-plan` / `frr-plan-solve` split is meant; ID-52 now means only the HOS limbo reading. No new gate, kill, PO or OPEN ID.

Round 3 integration (I6, R3_review_F items 3, 8 and 10; fresh-eyes J7; CO3-2; I3 and I4 hand-offs; log in planning/rounds/R3_integration_I6.md):
- §32.2 `ExactSpeed` is a reduced `numerator: u32` / `NonZeroU32` denominator compared in checked `u128` cross-products (mph × 25146/15625 = km/h, NIST HB 133 App. E), with downward rounding of executable caps (item 10). §32.3 gives the reason for integer minor units and `i128` (J7). §32.4's clock witness brackets the durable commit (item 3; CO3-2: "appended for the named durable commit"). `ZoneRulesId` holds a `String` instead of the unadmitted third-party `SmolStr` (R15 type lint).
- §33.5 states T-KERN-17's finite-workload order statistic and lifecycle endpoints (item 8).
- §35.1 `frr-core::key` adds the I3 kernel and commercial keys and, from I4, `ChargeId`, `SettlementId` and `ClearingRef`; `frr-crew` rows follow D5 §20 (I3). §35.2 grants `crew` → `regime` (I3) and `interchange` → `ledger` (I4; D7 §22.8.1), and records the `PartyId` OPEN for the §12.5 owner (closed r4: the newtype moved to `frr-core::key`).
- No new gate, kill, PO or OPEN ID.

Round 4 integration (I6, R4_review_F items 4–7; CO4-I1-1 (c), CO4-I2-2 (b), CO4-I4-3 (b), CO4-I5-1 (a)–(c); R2 fresh-eyes B3; log in planning/rounds/R4_integration_I6.md):
- §32.3 FX selection is reproducible at the evidence cut (item 6). §32.4 resolves local clocks by dated place and use (item 7). §32.5 adds `ProjectedSourcePoint` and the projected-coordinate admission path (item 5). §32.7's PO-DET-1 and PO-NET-20 rows carry their fixtures. §32.2's `Tick` is the one definition (CO4-I1-1 (c)).
- §33.3 `WorldSliceGrant` carries admission limits across world slices, retries and recovery, and §33.5's PO-RT-1 row plants the resets (item 4). §33.3 session records are durable, RC-617 is the admission refusal, and `op.status` resolves across sessions (CO4-I5-1 (c)).
- §35.1 registers the I1 wire values and `core::lane`, the I4 `frr-core::key` placements and `PartyId`; `gym::task` owns the contract that `agent-ref` and `arena` read. §35.2 admits `fsci-opt` to `recon` behind the offline solver boundary, adds `capital` → `ledger` with the ledger reverse-closure check, and names the `agent-ref` → `gym::task` edge (CO4-I2-2 (b), CO4-I4-3 (b), CO4-I5-1 (a)). §37.4 adds the deployment identity and custody manifest (CO4-I5-1 (b)). `AffordabilityReceiptRef` stays open for I5 (§35.1).
- §35.1's round-history parentheticals compressed to "was …" notes (B3). No new gate, kill, PO or OPEN ID.

Round 7 integration (I6, the external deep review FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md; items EX-02, EX-03, EX-04, E07, P-11, P-12, OP-11, OP-14, A-07, review §4 and EX-05's substrate half; CO7 hand-offs; log in planning/rounds/R7_integration_I6.md):
- §32.2 `AmountResult<T>`, `UnresolvedReason` and `PairingWitness` with the paired-difference rule and typed equations (E07, EX-04; DR suite cases 13–14). §32.3 `MoneyRegistryBinding` and `MoneyFault::RegistryAlias` / `InexactRounding` for the `fa-money-core` adapter (EX-03; case 16). §32.4 `TimeScale`, `ConversionPolicy`, `TimeLabelEvidence` and `SmearFunctionId`; `UtcMillis` is POSIX-ms with a declared scale; the leap-second label, smear and no-leap fixtures (P-12; case 15; smear arithmetic 43200.8 s = 23:59:60.800, 0.2 s before the cutoff, read 0.3 s late as plain UTC); its DST example now cites the separately registered demurrage instrument (D7 §22.8.1; P-11). §33.1 separates Ballast's monotonic and civil clocks (P-12).
- §34.1 the consumer admission record, per capability and never per repository (review §4); §34.2 rows re-read at the review's commits, and "Money core reuse" (EX-03; FACT at FA `f32c64a6`: `publish = false`, `no_std`, `forbid(unsafe_code)`, `Amount { unit: UnitId, mantissa: i128 }`, `UnitId(pub u32)`); §34.4 `ConsumerAdmission`, `ArithmeticClass`, `ProblemClassId`, `DeterminismClassId`; §34.5 the industrial scenario contract (A-07).
- §35.1 homes for the r7 types of every part (including the edge adjustments that keep `decide`↔`arena` acyclic and add `plan` → `assets`); `frr-net::schema` (EX-02); `frr-crew::project` (OP-11). §35.2 symbol-level forbidden imports (OP-11) and the plan-check executable contracts row (EX-04). §36.3 counter-address uniqueness cites D5 §15.10 (OP-14). §37.2 states each exclusion's kind of limit, and an approval in one control program widens no other (EX-05).
- New IDs: PO-DET-7, PO-DET-8, PO-DET-9; PO-SUITE-2; GATE-SUITE-10; KILL-SUITE-3; OPEN-SUITE-3. RC-530…533 are registered in D8 §31.7 and App. B.6. No ID retired.
-->


