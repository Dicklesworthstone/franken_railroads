# Round-2 carry-over items for round 3

These are cross-section sync items that round-2 integrators raised after the owning integrator had already finished. Each round-3 integrator applies the rows that target its files and logs them under "R2 carry-over".

| # | Raised by | Target (owner) | Item |
|---|---|---|---|
| CO-1 | I3 | D8 §28.3 (I5) | The `rule.*` brake-test requirement now cites 49 CFR §§232.205, 232.209 and 232.211, TC Part II and NOM-005, following D5 §17.4. |
| CO-2 | I3 | D8 §27.6 rule 4 and PO-GYM-12 (I5) | Point to the kernel's held-effect and `close_held` semantics in D5 §15.4.4, which FX-KERN-9 covers. |
| CO-3 | I3 | D8 §30.4 cutover (I5) | Use the resource-claim sweep from D5 §16.6, run over the union of surviving commitments and new occurrences. |
| CO-4 | I3 | D4 §14 Shortline-1 (I2) | Bind the Shortline-1 yard to `fx-flat-1` (D5 §17). |
| CO-5 | I3 | D1 glossary (I1) | Align the §213.237 rows with D6 §18.5. The two-year response is (d)(1), not (e). Add the §213.240 continuous-test branch. |
| CO-6 | I3 | D8 log line refs (I5) | D8 and its log cite D5 by line number (D5:445, :454, :1169, :1209, :1541). Those lines have moved, so cite the anchors or IDs instead. |
| CO-7 | I1 | D3 comments (I2) | Comments that say "until §6/§32 register it" should now point to D2 §6.3, which defines `EvidenceCutId` and `CivilInstant`. |
| CO-8 | I4 | D5 §15 kernel `UsageEvent::Fuel` (I3) | The fuel event carries no location, so Paymaster cannot attribute train-less fuel (yard, light engine, idle) to a cost centre. Add a site field to the event, or document the position lookup Paymaster must use. D7 §23.4.1 currently raises a `PricingGap` when the site is unresolved. |
| CO-9 | I4 | D6 §18.5 vs D7 §26 (I3, I4) | §213.240(g) annual report: D6 says it could not be verified and leaves it out; D7 cites it as FACT from an LII read that came back as fragments. Re-verify against the primary eCFR text and make both drafts agree. If the primary text cannot be read, label the requirement HYPOTHESIS in both. |
| CO-10 | I6 | D1 Appendix A (I1) | Review F item 11 (round 2): bring the Appendix A deadhead and limbo rows in line with App. E.13 and PO-DET-2. These now include FRA's worked limbo example and a Canada–US duty crossing. |
