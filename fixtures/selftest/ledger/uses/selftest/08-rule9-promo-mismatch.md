+++
consumer = "BD-0050-case-08"
gate = "GATE-ST-PROMO"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 8: rule 9 Dispatch receipt offered for Treasury"
required_keys = ["promo-check"]
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"

[promotion_scope]
artifact = "shortline-dispatch-v1"
desk_or_role = "Treasury"
intervention = "Shadow"
+++

# Case 8: rule 9 PromotionScope mismatch
