# Cancel-domain split: scenario record

## Reported (user, not independently verified)
- Pressing debit/ATM opens a modal "waiting for customer MOP" with a Cancel button.
- That Cancel reportedly (1) cancels the tender attempt, (2) cancels the pinpad session, and (3) clears in-progress loyalty verification.
- The T0-T6 sequence is the user's description. No logs were supplied.

## Scenario model (simulation, not measurement)
P_error = P_base x (1 + TimePressure) x (1 + TaskSwitches) x (1 + QueueDepth)
Example inputs: 0.001 x 4 x 5 x 3 = 0.06, so 0.06 x 300 = 18 per shift.
All four inputs are assumptions. The 18 per shift is an illustration, not an observed count.
The model describes system load. It says nothing about any person's skill or fault.

## Claims removed as unsupported
- "70% reduction" from a non-blocking status line.
- "90% of lost rewards come from the tender popup."
Treat both as hypotheses to test with the log fields below.

## Log fields (no phone number, no card data)
source, loyalty_active, lock_to_cancel_s, basket_id (internal), timestamp.

## Open design decisions
- Grace window: the 90 s ghost session works only if it respects the 15-minute lock TTL from the earlier design. A tender cancel never shortens the lock, and the grace window only applies to recovering a reward cleared by the legacy path.
- Always cancel the pinpad payment on a tender change. Only the loyalty part is preserved.
- A pinpad "Skip" or loyalty withdrawal by the customer is the customer's choice and must stay honored.

## Follow-up
Ask the register and payment-terminal vendors or the system administrator whether the cancel wiring is configurable. The store should not modify the software itself.
