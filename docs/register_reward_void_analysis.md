# Reward lost on debit cancel: analysis record

Scope: one designated convenience-store register workflow. Nothing here is brand-wide.

## Labels
- reported: cancelling debit voids the tender and the phone verification and reward attached to it.
- reported: the phone number is held only in UI memory.
- recommended_follow_up: move the reward to a header-level LoyaltySession.
- recommended_follow_up: split `cancel_tender` from `void_basket`.
- recommended_follow_up: use one idempotency key per basket.
- not independently verified: the register vendor, its model, and its verifier behavior. The "Topaz" pattern is an assumption, so confirm it with the register vendor or the system administrator.

## Corrections to the draft formulas
1. Key K: hash the phone with a store-held secret salt, and never store the raw number. The basket ID is already unique, so the date is redundant but harmless.
2. Commit rule: use sum(completed tenders) >= basket_total. Tender type is not part of the condition.
3. Reconciliation: Delta = LOCKED - COMMITTED - EXPIRED over closed baskets. Open baskets legitimately remain LOCKED, so exclude them.
4. Fairness = committed / (promised and paid). Exclude baskets that were voided on purpose.
5. Voiding a transaction needs a role-authorized action and an audit reason code. Do not document or share the credential details.

## Uncertainty
No measurements, logs, or incident counts were supplied. The failure mechanism is a reported description, not a verified root cause.
