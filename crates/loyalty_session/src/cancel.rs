//! Splits one cancel signal into independent effects.
//! The pinpad payment is always cancelled on a tender change, so a card is never left pending.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelSource {
    TenderPopup,
    PinpadPayment,
    PinpadLoyaltyPrompt,
    FullVoidKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoyaltyStatus {
    None,
    Pending,
    Locked,
    Expired,
    Committed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub cancel_tender: bool,
    pub cancel_pinpad_payment: bool,
    pub clear_loyalty: bool,
    pub void_basket: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelError {
    NotAuthorized,
}

pub fn decide(source: CancelSource, loyalty: LoyaltyStatus, void_authorized: bool) -> Result<Decision, CancelError> {
    let active = matches!(loyalty, LoyaltyStatus::Pending | LoyaltyStatus::Locked);
    match source {
        CancelSource::FullVoidKey => {
            if !void_authorized {
                return Err(CancelError::NotAuthorized);
            }
            Ok(Decision { cancel_tender: true, cancel_pinpad_payment: true, clear_loyalty: true, void_basket: true })
        }
        CancelSource::TenderPopup | CancelSource::PinpadPayment => Ok(Decision {
            cancel_tender: true,
            cancel_pinpad_payment: true,
            clear_loyalty: !active && loyalty != LoyaltyStatus::None && loyalty != LoyaltyStatus::Committed,
            void_basket: false,
        }),
        // The customer withdrew their own loyalty entry. This does not touch the payment.
        CancelSource::PinpadLoyaltyPrompt => Ok(Decision {
            cancel_tender: false,
            cancel_pinpad_payment: false,
            clear_loyalty: active,
            void_basket: false,
        }),
    }
}

#[derive(Debug, Clone)]
pub struct CancelLog {
    pub source: CancelSource,
    pub loyalty_active: bool,
    pub lock_to_cancel_s: Option<u64>,
}

pub fn make_log(source: CancelSource, loyalty: LoyaltyStatus, lock_at_s: Option<u64>, cancel_at_s: u64) -> CancelLog {
    CancelLog {
        source,
        loyalty_active: matches!(loyalty, LoyaltyStatus::Pending | LoyaltyStatus::Locked),
        lock_to_cancel_s: lock_at_s.map(|l| cancel_at_s.saturating_sub(l)),
    }
}

/// Descriptive tag only. The threshold is a hypothesis to test against logs.
pub fn short_interval(log: &CancelLog, threshold_s: u64) -> bool {
    log.lock_to_cancel_s.is_some_and(|d| d < threshold_s)
}

#[derive(Debug, Clone)]
pub struct GhostLock {
    pub key: String,
    pub cancelled_at_s: u64,
}

pub fn reattachable(g: &GhostLock, now_s: u64, grace_s: u64) -> bool {
    now_s >= g.cancelled_at_s && now_s - g.cancelled_at_s <= grace_s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_cancel_keeps_active_loyalty_but_cancels_payment() {
        for s in [LoyaltyStatus::Pending, LoyaltyStatus::Locked] {
            let d = decide(CancelSource::TenderPopup, s, false).unwrap();
            assert!(d.cancel_tender && d.cancel_pinpad_payment);
            assert!(!d.clear_loyalty && !d.void_basket);
        }
    }

    #[test]
    fn full_void_needs_authorization() {
        assert_eq!(decide(CancelSource::FullVoidKey, LoyaltyStatus::Locked, false), Err(CancelError::NotAuthorized));
        let d = decide(CancelSource::FullVoidKey, LoyaltyStatus::Locked, true).unwrap();
        assert!(d.void_basket && d.clear_loyalty);
    }

    #[test]
    fn customer_loyalty_withdrawal_leaves_payment() {
        let d = decide(CancelSource::PinpadLoyaltyPrompt, LoyaltyStatus::Pending, false).unwrap();
        assert!(d.clear_loyalty && !d.cancel_tender && !d.cancel_pinpad_payment);
    }

    #[test]
    fn committed_loyalty_is_never_cleared_by_popup() {
        let d = decide(CancelSource::TenderPopup, LoyaltyStatus::Committed, false).unwrap();
        assert!(!d.clear_loyalty);
    }

    #[test]
    fn log_and_grace_window() {
        let l = make_log(CancelSource::TenderPopup, LoyaltyStatus::Locked, Some(100), 105);
        assert_eq!(l.lock_to_cancel_s, Some(5));
        assert!(l.loyalty_active && short_interval(&l, 8));
        let g = GhostLock { key: "k".into(), cancelled_at_s: 200 };
        assert!(reattachable(&g, 290, 90));
        assert!(!reattachable(&g, 291, 90));
        assert!(!reattachable(&g, 199, 90));
    }
}
