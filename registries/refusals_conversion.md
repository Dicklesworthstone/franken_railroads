# BDX-0010 Conversion-Surfaced Refusal Hand-Off List

One row per emitting/asserting bead from BDX-0010 Tables 1–3 (`registries/refusals.toml`, 74 active conversion-proposed rows, RC-150..168, RC-250..274, RC-330..336, RC-420..422, RC-540..543, RC-630..632, RC-860..872), followed by the Table 4 reuse summary.
Every listed code is `status = "active"` in `registries/refusals.toml`; none was renumbered during registry review.

## Emitting and Asserting Beads (Tables 1–3)

| Bead | Registered Code(s) | Typed Error / Condition Mapping |
|---|---|---|
| BD-0019.2 | RC-150 (exit 3), RC-151 (exit 3) | RC-150 <- `QuantityBasisMismatch / MixedMeasureError` (Incompatible quantity basis); RC-151 <- `SupportOperationError / UnprovedOverlapError` (Invalid support operation) |
| BD-0019.3 | RC-250 (exit 3), RC-251 (exit 3) | RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible); RC-251 <- `MissingAvailabilityWitness` (Hindcast without witness) |
| BD-0019.4 | RC-150 (exit 3), RC-151 (exit 3), RC-152 (exit 3), RC-153 (exit 3), RC-250 (exit 3) | RC-150 <- `QuantityBasisMismatch / MixedMeasureError` (Incompatible quantity basis); RC-151 <- `SupportOperationError / UnprovedOverlapError` (Invalid support operation); RC-152 <- `DoubleCountError` (Double count); RC-153 <- `DenominatorPopulationMismatch` (Mean without a like-population denominator); RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible) |
| BD-0020 | RC-250 (exit 3) | RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible) |
| BD-0021.1 | RC-252 (exit 3), RC-253 (exit 3), RC-254 (exit 3), RC-255 (exit 3), RC-256 (exit 3), RC-257 (exit 3), RC-330 (exit 7) | RC-252 <- `NlViolation::AttestationChangesStanding` (Attestation changes standing); RC-253 <- `NlViolation::FillForRefusedInput` (Fill for a refused input); RC-254 <- `NlViolation::SyntheticAsReal / SyntheticLineageRefusal` (Synthetic offered as real); RC-255 <- `NlViolation::BracketAsValidTime` (Publication bracket as valid time); RC-256 <- `NlViolation::RoleDisjointness / FitConfirmationOverlap` (Fit and confirmation overlap); RC-257 <- `RendererGateRefusal / MissingRulesVersionBasis` (Rendering loses scope); RC-330 <- `NlViolation::ExportClosureBreach / LicenceOrLaneExportBreach` (Export closure breach) |
| BD-0022 | RC-250 (exit 3), RC-542 (exit 8), RC-630 (exit 6), RC-861 (exit 3) | RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible); RC-542 <- `CallerSuppliedRecordStamp` (Caller-supplied stamp); RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity); RC-861 <- `LateOrUnwitnessedCommitment` (Late or unwitnessed commitment) |
| BD-0022.1 | RC-250 (exit 3), RC-542 (exit 8), RC-630 (exit 6), RC-861 (exit 3) | RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible); RC-542 <- `CallerSuppliedRecordStamp` (Caller-supplied stamp); RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity); RC-861 <- `LateOrUnwitnessedCommitment` (Late or unwitnessed commitment) |
| BD-0022.2 | RC-861 (exit 3) | RC-861 <- `LateOrUnwitnessedCommitment` (Late or unwitnessed commitment) |
| BD-0023.1 | RC-252 (exit 3), RC-253 (exit 3), RC-254 (exit 3), RC-255 (exit 3), RC-256 (exit 3), RC-257 (exit 3), RC-330 (exit 7) | RC-252 <- `NlViolation::AttestationChangesStanding` (Attestation changes standing); RC-253 <- `NlViolation::FillForRefusedInput` (Fill for a refused input); RC-254 <- `NlViolation::SyntheticAsReal / SyntheticLineageRefusal` (Synthetic offered as real); RC-255 <- `NlViolation::BracketAsValidTime` (Publication bracket as valid time); RC-256 <- `NlViolation::RoleDisjointness / FitConfirmationOverlap` (Fit and confirmation overlap); RC-257 <- `RendererGateRefusal / MissingRulesVersionBasis` (Rendering loses scope); RC-330 <- `NlViolation::ExportClosureBreach / LicenceOrLaneExportBreach` (Export closure breach) |
| BD-0023.2 | RC-151 (exit 3), RC-152 (exit 3), RC-250 (exit 3) | RC-151 <- `SupportOperationError / UnprovedOverlapError` (Invalid support operation); RC-152 <- `DoubleCountError` (Double count); RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible) |
| BD-0023.3 | RC-250 (exit 3), RC-542 (exit 8), RC-630 (exit 6), RC-861 (exit 3) | RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible); RC-542 <- `CallerSuppliedRecordStamp` (Caller-supplied stamp); RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity); RC-861 <- `LateOrUnwitnessedCommitment` (Late or unwitnessed commitment) |
| BD-0025 | RC-254 (exit 3), RC-330 (exit 7) | RC-254 <- `NlViolation::SyntheticAsReal / SyntheticLineageRefusal` (Synthetic offered as real); RC-330 <- `NlViolation::ExportClosureBreach / LicenceOrLaneExportBreach` (Export closure breach) |
| BD-0025.2 | RC-254 (exit 3) | RC-254 <- `NlViolation::SyntheticAsReal / SyntheticLineageRefusal` (Synthetic offered as real) |
| BD-0025.3 | RC-330 (exit 7) | RC-330 <- `NlViolation::ExportClosureBreach / LicenceOrLaneExportBreach` (Export closure breach) |
| BD-0025.4 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0027 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0029 | RC-250 (exit 3), RC-251 (exit 3) | RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible); RC-251 <- `MissingAvailabilityWitness` (Hindcast without witness) |
| BD-0029.4 | RC-250 (exit 3), RC-251 (exit 3) | RC-250 <- `CutIneligibleError / EvidenceCutError` (Information cut ineligible); RC-251 <- `MissingAvailabilityWitness` (Hindcast without witness) |
| BD-0053 | RC-543 (exit 8), RC-632 (exit 6) | RC-543 <- `InternalFault / SiblingInvariantBreach` (Internal fault); RC-632 <- `ApplyDigestMismatch` (Apply digest differs) |
| BD-0055 | RC-543 (exit 8) | RC-543 <- `InternalFault / SiblingInvariantBreach` (Internal fault) |
| BD-0056 | RC-632 (exit 6) | RC-632 <- `ApplyDigestMismatch` (Apply digest differs) |
| BD-0069 | RC-862 (exit 3) | RC-862 <- `ReceiptScopeMismatch` (Receipt scope mismatch) |
| BD-0082.1 | RC-540 (exit 8) | RC-540 <- `CardBindingMismatch` (Card binding mismatch) |
| BD-0082.2 | RC-540 (exit 8) | RC-540 <- `CardBindingMismatch` (Card binding mismatch) |
| BD-0082.4 | RC-540 (exit 8) | RC-540 <- `CardBindingMismatch` (Card binding mismatch) |
| BD-0084 | RC-268 (exit 3), RC-860 (exit 3) | RC-268 <- `StaleRegistryCitation` (Stale registry citation); RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0085 | RC-540 (exit 8) | RC-540 <- `CardBindingMismatch` (Card binding mismatch) |
| BD-0085.3 | RC-540 (exit 8) | RC-540 <- `CardBindingMismatch` (Card binding mismatch) |
| BD-0087.2 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0087.3 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0090 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0103 | RC-420 (exit 7) | RC-420 <- `WorkWithoutPossession` (Work without possession) |
| BD-0104 | RC-420 (exit 7) | RC-420 <- `WorkWithoutPossession` (Work without possession) |
| BD-0111.1 | RC-540 (exit 8), RC-541 (exit 8) | RC-540 <- `CardBindingMismatch` (Card binding mismatch); RC-541 <- `UnsupportedSchemaAtLoad` (Unsupported schema at load) |
| BD-0126 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0126.3 | RC-156 (exit 3), RC-332 (exit 7) | RC-156 <- `TripPlanIssue` (Itinerary fails the plan check); RC-332 <- `ForeignHandleBinding` (Handle bound elsewhere) |
| BD-0126.4 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0127 | RC-332 (exit 7), RC-631 (exit 6) | RC-332 <- `ForeignHandleBinding` (Handle bound elsewhere); RC-631 <- `SupersededGenerationError` (Superseded generation) |
| BD-0129 | RC-332 (exit 7), RC-631 (exit 6) | RC-332 <- `ForeignHandleBinding` (Handle bound elsewhere); RC-631 <- `SupersededGenerationError` (Superseded generation) |
| BD-0135.2 | RC-864 (exit 3), RC-865 (exit 3) | RC-864 <- `RequirementCheckFailed` (Requirement check failed); RC-865 <- `VacuousCompanyTask` (Vacuous company task) |
| BD-0135.3 | RC-863 (exit 3) | RC-863 <- `IncompleteComputeLedger` (Incomplete compute ledger) |
| BD-0135.4 | RC-866 (exit 3) | RC-866 <- `MissingNegativeControls` (Missing negative controls) |
| BD-0135.5 | RC-867 (exit 3) | RC-867 <- `AuditDefaultLoosened` (Audit default loosened) |
| BD-0135.6 | RC-862 (exit 3) | RC-862 <- `ReceiptScopeMismatch` (Receipt scope mismatch) |
| BD-0136 | RC-862 (exit 3) | RC-862 <- `ReceiptScopeMismatch` (Receipt scope mismatch) |
| BD-0138.1 | RC-862 (exit 3) | RC-862 <- `ReceiptScopeMismatch` (Receipt scope mismatch) |
| BD-0138.3 | RC-863 (exit 3) | RC-863 <- `IncompleteComputeLedger` (Incomplete compute ledger) |
| BD-0140.2 | RC-260 (exit 3) | RC-260 <- `MetaModelOutsideTrustRegion` (Meta-model outside trust region) |
| BD-0140.3 | RC-165 (exit 3) | RC-165 <- `UnadmittedValuationLevel` (Unadmitted valuation level) |
| BD-0147.2 | RC-257 (exit 3) | RC-257 <- `RendererGateRefusal / MissingRulesVersionBasis` (Rendering loses scope) |
| BD-0149 | RC-167 (exit 3) | RC-167 <- `MissingComparatorOrNoOp` (Ranking without no-op or comparator) |
| BD-0155 | RC-262 (exit 3) | RC-262 <- `ReceiptRoleBelowClaimType` (Receipt role below claim type) |
| BD-0156 | RC-630 (exit 6), RC-861 (exit 3) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity); RC-861 <- `LateOrUnwitnessedCommitment` (Late or unwitnessed commitment) |
| BD-0169.5 | RC-420 (exit 7) | RC-420 <- `WorkWithoutPossession` (Work without possession) |
| BD-0185.2 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0185.3 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0186.2 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0187 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0187.1 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0187.2 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0187.3 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0189 | RC-872 (exit 3) | RC-872 <- `UseWithdrawnByFiredKill` (Use withdrawn by a fired kill) |
| BD-0189.3 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0189.4 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0189.8 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0189.10 | RC-860 (exit 3), RC-872 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing); RC-872 <- `UseWithdrawnByFiredKill` (Use withdrawn by a fired kill) |
| BD-0190.1 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0197 | RC-863 (exit 3) | RC-863 <- `IncompleteComputeLedger` (Incomplete compute ledger) |
| BD-0203.1 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0203.4 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0203.5 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0206.4 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0207 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0214.3 | RC-332 (exit 7) | RC-332 <- `ForeignHandleBinding` (Handle bound elsewhere) |
| BD-0217 | RC-422 (exit 7) | RC-422 <- `PublicationWithoutExactCheck` (Publication without exact check) |
| BD-0225.1 | RC-868 (exit 3) | RC-868 <- `AmbiguousSelectionScope` (Selection scope ambiguous) |
| BD-0225.3 | RC-869 (exit 3) | RC-869 <- `InfeasibleQualificationDesign` (Infeasible design) |
| BD-0225.5 | RC-868 (exit 3) | RC-868 <- `AmbiguousSelectionScope` (Selection scope ambiguous) |
| BD-0225.6 | RC-870 (exit 3) | RC-870 <- `UnresolvedAuditFinding` (Unresolved audit finding) |
| BD-0228.3 | RC-261 (exit 3), RC-860 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate); RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0228.4 | RC-261 (exit 3), RC-860 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate); RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0233.3 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0233.4 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0234.1 | RC-333 (exit 7) | RC-333 <- `SurfaceClosedPendingGate` (Surface closed pending gate) |
| BD-0242 | RC-261 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate) |
| BD-0243.1 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0245.1 | RC-869 (exit 3), RC-871 (exit 3) | RC-869 <- `InfeasibleQualificationDesign` (Infeasible design); RC-871 <- `SelectionReadsEvaluationData` (Selection reads evaluation data) |
| BD-0245.2 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0250.1 | RC-333 (exit 7) | RC-333 <- `SurfaceClosedPendingGate` (Surface closed pending gate) |
| BD-0251.1 | RC-267 (exit 3), RC-330 (exit 7) | RC-267 <- `UnadmittedDialectError` (Unadmitted dialect); RC-330 <- `NlViolation::ExportClosureBreach / LicenceOrLaneExportBreach` (Export closure breach) |
| BD-0252.2 | RC-333 (exit 7) | RC-333 <- `SurfaceClosedPendingGate` (Surface closed pending gate) |
| BD-0257.1 | RC-334 (exit 7) | RC-334 <- `DelegationMissingMonitors` (Delegation without monitors) |
| BD-0267.1 | RC-865 (exit 3) | RC-865 <- `VacuousCompanyTask` (Vacuous company task) |
| BD-0270 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0276.1 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0289.3 | RC-162 (exit 3), RC-163 (exit 3) | RC-162 <- `RankRefusal::ScenarioMismatch / UnpairedArmSupport` (Paired arms off common support); RC-163 <- `RankRefusal::DualsOnly` (Ranked by duals alone) |
| BD-0291 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0291.4 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0298.3 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0306.1 | RC-263 (exit 3) | RC-263 <- `IncompleteLabelRecord` (Label record incomplete) |
| BD-0306.2 | RC-263 (exit 3) | RC-263 <- `IncompleteLabelRecord` (Label record incomplete) |
| BD-0307 | RC-256 (exit 3) | RC-256 <- `NlViolation::RoleDisjointness / FitConfirmationOverlap` (Fit and confirmation overlap) |
| BD-0308 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0308.2 | RC-261 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate) |
| BD-0308.3 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0313.2 | RC-261 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate) |
| BD-0313.3 | RC-261 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate) |
| BD-0314.1 | RC-258 (exit 3) | RC-258 <- `RegimeNotCurrentError / OpenReg6Refusal` (Regime basis not current) |
| BD-0314.2 | RC-261 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate) |
| BD-0315.2 | RC-261 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate) |
| BD-0316.1 | RC-263 (exit 3), RC-630 (exit 6) | RC-263 <- `IncompleteLabelRecord` (Label record incomplete); RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0321 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0321.3 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0330 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BD-0339 | RC-166 (exit 3) | RC-166 <- `UndeclaredRiskCharge / RiskTreatmentError` (Undeclared risk charge) |
| BD-0342 | RC-335 (exit 7) | RC-335 <- `UnauthorizedMeterCaller` (Meter caller not Interlocking) |
| BD-0343 | RC-266 (exit 3) | RC-266 <- `ZeroIncidentValidation` (Zero-incident validation) |
| BD-0346 | RC-160 (exit 3) | RC-160 <- `MoneyFault::ZeroRate / ZeroConversionRate` (Zero conversion rate) |
| BD-0354.1 | RC-157 (exit 3) | RC-157 <- `ContractRefusal` (Industrial contract inconsistent) |
| BD-0354.2 | RC-541 (exit 8) | RC-541 <- `UnsupportedSchemaAtLoad` (Unsupported schema at load) |
| BD-0354.3 | RC-261 (exit 3), RC-264 (exit 3) | RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate); RC-264 <- `MissingEvidenceFact` (State without its evidence fact) |
| BD-0355.1 | RC-158 (exit 3), RC-261 (exit 3), RC-264 (exit 3) | RC-158 <- `BlendingLawError` (Blending law misapplied); RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate); RC-264 <- `MissingEvidenceFact` (State without its evidence fact) |
| BD-0360 | RC-259 (exit 3) | RC-259 <- `ExclusionAsProhibition / MissingLimitBasis` (Exclusion shown as prohibition) |
| BD-0363.1 | RC-630 (exit 6) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity) |
| BD-0368.2 | RC-271 (exit 3), RC-272 (exit 3) | RC-271 <- `MissingCausalDecisionSpec / UnconditionalUnderDisagreement` (Intervention claim without spec); RC-272 <- `CausalReceiptStaleAfterChange` (Causal receipt reused after change) |
| BD-0374.1 | RC-265 (exit 3) | RC-265 <- `GuaranteeAboveMethod` (Guarantee above method) |
| BD-0374.3 | RC-265 (exit 3) | RC-265 <- `GuaranteeAboveMethod` (Guarantee above method) |
| BD-0376.1 | RC-271 (exit 3), RC-272 (exit 3) | RC-271 <- `MissingCausalDecisionSpec / UnconditionalUnderDisagreement` (Intervention claim without spec); RC-272 <- `CausalReceiptStaleAfterChange` (Causal receipt reused after change) |
| BD-0376.2 | RC-271 (exit 3), RC-272 (exit 3) | RC-271 <- `MissingCausalDecisionSpec / UnconditionalUnderDisagreement` (Intervention claim without spec); RC-272 <- `CausalReceiptStaleAfterChange` (Causal receipt reused after change) |
| BD-0379.1 | RC-331 (exit 7) | RC-331 <- `UnlistedMeasurementKind` (Measurement kind not listed) |
| BD-0379.3 | RC-331 (exit 7) | RC-331 <- `UnlistedMeasurementKind` (Measurement kind not listed) |
| BD-0380 | RC-264 (exit 3) | RC-264 <- `MissingEvidenceFact` (State without its evidence fact) |
| BD-0381.1 | RC-421 (exit 7) | RC-421 <- `MissingEquipmentSuitability` (Assignment without suitability) |
| BD-0381.3 | RC-421 (exit 7) | RC-421 <- `MissingEquipmentSuitability` (Assignment without suitability) |
| BD-0383.1 | RC-336 (exit 7), RC-871 (exit 3) | RC-336 <- `DraftArmAsRealAction` (Draft arm as real action); RC-871 <- `SelectionReadsEvaluationData` (Selection reads evaluation data) |
| BD-0383.3 | RC-336 (exit 7), RC-871 (exit 3) | RC-336 <- `DraftArmAsRealAction` (Draft arm as real action); RC-871 <- `SelectionReadsEvaluationData` (Selection reads evaluation data) |
| BD-0385.1 | RC-166 (exit 3), RC-273 (exit 3) | RC-166 <- `UndeclaredRiskCharge / RiskTreatmentError` (Undeclared risk charge); RC-273 <- `MissingCapacityWitness` (Offer without capacity witness) |
| BD-0385.2 | RC-166 (exit 3) | RC-166 <- `UndeclaredRiskCharge / RiskTreatmentError` (Undeclared risk charge) |
| BD-0385.3 | RC-166 (exit 3), RC-273 (exit 3) | RC-166 <- `UndeclaredRiskCharge / RiskTreatmentError` (Undeclared risk charge); RC-273 <- `MissingCapacityWitness` (Offer without capacity witness) |
| BD-0392.1 | RC-159 (exit 3) | RC-159 <- `MissingInterventionOrder` (Telescoping attribution without order) |
| BD-0392.2 | RC-159 (exit 3) | RC-159 <- `MissingInterventionOrder` (Telescoping attribution without order) |
| BD-0397.2 | RC-871 (exit 3) | RC-871 <- `SelectionReadsEvaluationData` (Selection reads evaluation data) |
| BD-0402.2 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BDX-0001 | RC-160 (exit 3), RC-161 (exit 3), RC-261 (exit 3), RC-543 (exit 8) | RC-160 <- `MoneyFault::ZeroRate / ZeroConversionRate` (Zero conversion rate); RC-161 <- `QuantityFault::ZeroWeightTotal` (All-zero allocation weights); RC-261 <- `MoneyFault::MissingRate / MissingFxReceiptRef` (Missing admitted rate); RC-543 <- `InternalFault / SiblingInvariantBreach` (Internal fault) |
| BDX-0004 | RC-162 (exit 3), RC-863 (exit 3) | RC-162 <- `RankRefusal::ScenarioMismatch / UnpairedArmSupport` (Paired arms off common support); RC-863 <- `IncompleteComputeLedger` (Incomplete compute ledger) |
| BDX-0005 | RC-269 (exit 3) | RC-269 <- `MissingReportDigest` (Decision without report digest) |
| BDX-0006 | RC-254 (exit 3), RC-268 (exit 3) | RC-254 <- `NlViolation::SyntheticAsReal / SyntheticLineageRefusal` (Synthetic offered as real); RC-268 <- `StaleRegistryCitation` (Stale registry citation) |
| BDX-0008 | RC-168 (exit 3), RC-256 (exit 3) | RC-168 <- `ExitStepOutsideWindow` (Exit step outside its dated window); RC-256 <- `NlViolation::RoleDisjointness / FitConfirmationOverlap` (Fit and confirmation overlap) |
| BDX-0009 | RC-162 (exit 3), RC-164 (exit 3), RC-165 (exit 3) | RC-162 <- `RankRefusal::ScenarioMismatch / UnpairedArmSupport` (Paired arms off common support); RC-164 <- `MissingAdditivityVerdict` (Additive value without verdict); RC-165 <- `UnadmittedValuationLevel` (Unadmitted valuation level) |
| BDX-0013 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BDX-0014 | RC-630 (exit 6), RC-872 (exit 3) | RC-630 <- `CommittedIdentityConflict / EditAfterFreeze` (Rewrite under committed identity); RC-872 <- `UseWithdrawnByFiredKill` (Use withdrawn by a fired kill) |
| BDX-0015 | RC-270 (exit 3) | RC-270 <- `ValueFromUnresolvedResult` (Value from an unresolved result) |
| BDX-0017 | RC-274 (exit 3) | RC-274 <- `UntypedExternalToolAdoption` (External-tool output adopted outside its typed path) |
| BDX-0020 | RC-150 (exit 3), RC-151 (exit 3), RC-152 (exit 3), RC-153 (exit 3), RC-154 (exit 3), RC-155 (exit 3) | RC-150 <- `QuantityBasisMismatch / MixedMeasureError` (Incompatible quantity basis); RC-151 <- `SupportOperationError / UnprovedOverlapError` (Invalid support operation); RC-152 <- `DoubleCountError` (Double count); RC-153 <- `DenominatorPopulationMismatch` (Mean without a like-population denominator); RC-154 <- `UnsupportedGatewayAttribution` (Unsupported gateway attribution); RC-155 <- `MissingContinuityWitness` (Splice without continuity) |
| BDX-0023 | RC-540 (exit 8), RC-541 (exit 8) | RC-540 <- `CardBindingMismatch` (Card binding mismatch); RC-541 <- `UnsupportedSchemaAtLoad` (Unsupported schema at load) |
| BDX-0024 | RC-540 (exit 8), RC-860 (exit 3) | RC-540 <- `CardBindingMismatch` (Card binding mismatch); RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BDX-0025 | RC-256 (exit 3), RC-860 (exit 3) | RC-256 <- `NlViolation::RoleDisjointness / FitConfirmationOverlap` (Fit and confirmation overlap); RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BDX-0026 | RC-860 (exit 3) | RC-860 <- `MissingPrerequisiteGateReceipt` (Prerequisite gate receipt missing) |
| BDX-0028 | RC-863 (exit 3) | RC-863 <- `IncompleteComputeLedger` (Incomplete compute ledger) |
| BDX-0030 | RC-864 (exit 3), RC-865 (exit 3) | RC-864 <- `RequirementCheckFailed` (Requirement check failed); RC-865 <- `VacuousCompanyTask` (Vacuous company task) |
| BDX-0030.1 | RC-864 (exit 3), RC-865 (exit 3) | RC-864 <- `RequirementCheckFailed` (Requirement check failed); RC-865 <- `VacuousCompanyTask` (Vacuous company task) |

## Reuse Rulings (Table 4 — Existing Rows Unchanged)

| Bead | Reused Code(s) | Ruling Reference |
|---|---|---|
| BD-0019.2 | RC-525, RC-608 | RC-525 (`BD-0019.2`); RC-608 (`BD-0019.2`) |
| BD-0021.1 | RC-201, RC-302, RC-845 | RC-201 (`BD-0021.1 (NL-13)`); RC-302 (`BD-0021.1 (NL-7)`); RC-845 (`BD-0021.1 (NL-8)`) |
| BD-0022 | RC-525 | RC-525 (`BD-0022`) |
| BD-0029.3 | RC-840, RC-841 | RC-840 (`BD-0029.3`); RC-841 (`BD-0029.3`) |
| BD-0085 | RC-525 | RC-525 (`BD-0085`) |
| BD-0111.1 | RC-525 | RC-525 (`BD-0111.1`) |
| BD-0111.3 | RC-404 | RC-404 (`BD-0111.3`) |
| BD-0126.3 | RC-608 | RC-608 (`BD-0126.3`) |
| BD-0129 | RC-525 | RC-525 (`BD-0129`) |
| BD-0133 | RC-608 | RC-608 (`BD-0133`) |
| BD-0135.4 | RC-302 | RC-302 (`BD-0135.4`) |
| BD-0155 | RC-302 | RC-302 (`BD-0155 step 4`) |
| BD-0185.3 | RC-841 | RC-841 (`BD-0185.3 step 1`) |
| BD-0186.1 | RC-841 | RC-841 (`BD-0186.1`) |
| BD-0187.1 | RC-841 | RC-841 (`BD-0187.1`) |
| BD-0189.3 | RC-841 | RC-841 (`BD-0189.3`) |
| BD-0190.2 | RC-845 | RC-845 (`BD-0190.2`) |
| BD-0196 | RC-525 | RC-525 (`BD-0196`) |
| BD-0197 | RC-525 | RC-525 (`BD-0197`) |
| BD-0316.1 | RC-840 | RC-840 (`BD-0316.1 step 3`) |
| BD-0319 | RC-525, RC-845 | RC-525 (`BD-0319`); RC-845 (`BD-0319`) |
| BD-0339 | RC-525 | RC-525 (`BD-0339`) |
| BD-0354.2 | RC-525 | RC-525 (`BD-0354.2`) |
| BDX-0004 | RC-841 | RC-841 (`BDX-0004`) |
| BDX-0005 | RC-302 | RC-302 (`BDX-0005`) |
| BDX-0009 | RC-840 | RC-840 (`BDX-0009`) |
| BDX-0013 | RC-841 | RC-841 (`BDX-0013`) |
| BDX-0014 | RC-840, RC-841 | RC-840 (`BDX-0014`); RC-841 (`BDX-0014`) |
| BDX-0025 | RC-840, RC-841 | RC-840 (`BDX-0025`); RC-841 (`BDX-0025`) |
