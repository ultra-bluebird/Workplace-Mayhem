//! Header-level loyalty session, independent of tender attempts.
//! The key hash is FNV-1a (non-cryptographic) for modeling only.
//! Production should use a salted keyed hash. Raw phone numbers are never stored.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Init,
    PhoneCaptured,
    RewardLocked,
    TenderSelected,
    PaymentCompleted,
    RewardCommitted,
    RewardExpired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenderKind {
    Debit,
    Cash,
    Card,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenderStatus {
    Active,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct Tender {
    pub id: u32,
    pub kind: TenderKind,
    pub amount_cents: i64,
    pub status: TenderStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Illegal(State),
    UnknownTender(u32),
    InvalidPhone,
    PhoneMismatch,
    NoReward,
    NotQualifying,
}

pub fn lock_key(phone: &str, store: &str, register: &str, basket: &str, date: &str) -> Result<String, Error> {
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 10 {
        return Err(Error::InvalidPhone);
    }
    let input = format!("{digits}|{store}|{register}|{basket}|{date}");
    let mut h: u64 = 0xcbf29ce484222325;
    for b in input.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    Ok(format!("{h:016x}"))
}

#[derive(Debug)]
pub struct Session {
    pub state: State,
    pub key: Option<String>,
    pub basket_total_cents: i64,
    eligible_cents: i64,
    pub reward_cents: i64,
    pub tenders: Vec<Tender>,
    pub expire_reason: Option<&'static str>,
    pub commit_count: u32,
    resume: State,
    next_id: u32,
}

impl Session {
    pub fn new(basket_total_cents: i64, eligible_cents: i64) -> Self {
        Self {
            state: State::Init,
            key: None,
            basket_total_cents,
            eligible_cents,
            reward_cents: 0,
            tenders: vec![],
            expire_reason: None,
            commit_count: 0,
            resume: State::Init,
            next_id: 1,
        }
    }

    fn closed(&self) -> bool {
        matches!(self.state, State::RewardCommitted | State::RewardExpired)
    }

    pub fn capture_phone(&mut self, key: String) -> Result<String, Error> {
        if self.closed() {
            return Err(Error::Illegal(self.state));
        }
        match &self.key {
            Some(k) if *k == key => Ok(k.clone()),
            Some(_) => Err(Error::PhoneMismatch),
            None => {
                self.key = Some(key.clone());
                self.state = State::PhoneCaptured;
                Ok(key)
            }
        }
    }

    pub fn lock_reward(&mut self, cents: i64) -> Result<(), Error> {
        match self.state {
            State::PhoneCaptured => {
                self.reward_cents = cents;
                self.state = State::RewardLocked;
                Ok(())
            }
            State::RewardLocked | State::TenderSelected | State::PaymentCompleted => Ok(()),
            s => Err(Error::Illegal(s)),
        }
    }

    pub fn select_tender(&mut self, kind: TenderKind, amount_cents: i64) -> Result<u32, Error> {
        if self.closed() || self.state == State::PaymentCompleted {
            return Err(Error::Illegal(self.state));
        }
        if self.state != State::TenderSelected {
            self.resume = self.state;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tenders.push(Tender { id, kind, amount_cents, status: TenderStatus::Active });
        self.state = State::TenderSelected;
        Ok(id)
    }

    /// Cancels one payment attempt only. Reward and basket are untouched.
    pub fn cancel_tender(&mut self, id: u32) -> Result<(), Error> {
        let t = self.tenders.iter_mut().find(|t| t.id == id).ok_or(Error::UnknownTender(id))?;
        if t.status == TenderStatus::Cancelled {
            return Ok(());
        }
        if t.status == TenderStatus::Completed {
            return Err(Error::Illegal(self.state));
        }
        t.status = TenderStatus::Cancelled;
        let any_active = self.tenders.iter().any(|t| t.status == TenderStatus::Active);
        if self.state == State::TenderSelected && !any_active {
            let any_done = self.tenders.iter().any(|t| t.status == TenderStatus::Completed);
            if !any_done {
                self.state = self.resume;
            }
        }
        Ok(())
    }

    pub fn complete_tender(&mut self, id: u32) -> Result<(), Error> {
        if self.closed() {
            return Err(Error::Illegal(self.state));
        }
        let t = self.tenders.iter_mut().find(|t| t.id == id).ok_or(Error::UnknownTender(id))?;
        if t.status == TenderStatus::Cancelled {
            return Err(Error::Illegal(self.state));
        }
        t.status = TenderStatus::Completed;
        let paid: i64 = self.tenders.iter().filter(|t| t.status == TenderStatus::Completed).map(|t| t.amount_cents).sum();
        if paid >= self.basket_total_cents {
            self.state = State::PaymentCompleted;
        }
        Ok(())
    }

    /// Returns Ok(true) on the first commit and Ok(false) on repeats.
    pub fn commit(&mut self) -> Result<bool, Error> {
        match self.state {
            State::RewardCommitted => Ok(false),
            State::PaymentCompleted => {
                if self.key.is_none() || self.reward_cents <= 0 {
                    return Err(Error::NoReward);
                }
                if self.basket_total_cents <= 0 {
                    return Err(Error::NotQualifying);
                }
                self.state = State::RewardCommitted;
                self.commit_count += 1;
                Ok(true)
            }
            s => Err(Error::Illegal(s)),
        }
    }

    pub fn void_basket(&mut self, reason: &'static str) -> Result<(), Error> {
        if self.state == State::RewardCommitted {
            return Err(Error::Illegal(self.state));
        }
        for t in self.tenders.iter_mut().filter(|t| t.status == TenderStatus::Active) {
            t.status = TenderStatus::Cancelled;
        }
        self.state = State::RewardExpired;
        self.expire_reason = Some(reason);
        Ok(())
    }

    /// Prorates the reward on a basket change. It expires with a reason code only at zero.
    pub fn adjust_eligible(&mut self, new_eligible_cents: i64) -> Result<(), Error> {
        if self.closed() {
            return Err(Error::Illegal(self.state));
        }
        if new_eligible_cents <= 0 {
            self.state = State::RewardExpired;
            self.expire_reason = Some("ELIGIBILITY_ZERO");
            return Ok(());
        }
        if self.eligible_cents > 0 {
            self.reward_cents = self.reward_cents * new_eligible_cents / self.eligible_cents;
        }
        self.eligible_cents = new_eligible_cents;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> String {
        lock_key("(602) 555-0100", "S1", "R1", "B1", "2026-12-04").unwrap()
    }

    fn locked() -> Session {
        let mut s = Session::new(1000, 1000);
        s.capture_phone(key()).unwrap();
        s.lock_reward(100).unwrap();
        s
    }

    #[test]
    fn cancel_debit_then_cash_commits() {
        let mut s = locked();
        let d = s.select_tender(TenderKind::Debit, 1000).unwrap();
        s.cancel_tender(d).unwrap();
        assert_eq!(s.state, State::RewardLocked);
        let c = s.select_tender(TenderKind::Cash, 1000).unwrap();
        s.complete_tender(c).unwrap();
        assert!(s.commit().unwrap());
    }

    #[test]
    fn double_cancel_and_reentry_commit_once() {
        let mut s = locked();
        let d = s.select_tender(TenderKind::Debit, 1000).unwrap();
        s.cancel_tender(d).unwrap();
        s.cancel_tender(d).unwrap();
        assert_eq!(s.capture_phone(key()).unwrap(), key());
        let c = s.select_tender(TenderKind::Cash, 1000).unwrap();
        s.complete_tender(c).unwrap();
        assert!(s.commit().unwrap());
        assert!(!s.commit().unwrap());
        assert_eq!(s.commit_count, 1);
    }

    #[test]
    fn split_tender_commits_once() {
        let mut s = locked();
        let a = s.select_tender(TenderKind::Cash, 400).unwrap();
        s.complete_tender(a).unwrap();
        assert_eq!(s.state, State::TenderSelected);
        let b = s.select_tender(TenderKind::Debit, 600).unwrap();
        s.complete_tender(b).unwrap();
        assert_eq!(s.state, State::PaymentCompleted);
        assert!(s.commit().unwrap());
    }

    #[test]
    fn void_expires_with_reason() {
        let mut s = locked();
        s.void_basket("CLERK_VOID").unwrap();
        assert_eq!(s.state, State::RewardExpired);
        assert_eq!(s.expire_reason, Some("CLERK_VOID"));
        assert!(s.commit().is_err());
    }

    #[test]
    fn basket_change_prorates_then_expires_at_zero() {
        let mut s = locked();
        s.adjust_eligible(500).unwrap();
        assert_eq!(s.reward_cents, 50);
        s.adjust_eligible(0).unwrap();
        assert_eq!(s.expire_reason, Some("ELIGIBILITY_ZERO"));
    }

    #[test]
    fn key_is_stable_and_rejects_short_phone() {
        assert_eq!(key(), key());
        assert!(lock_key("123", "S1", "R1", "B1", "d").is_err());
    }

    #[test]
    fn different_phone_same_basket_rejected() {
        let mut s = locked();
        let other = lock_key("6025550199", "S1", "R1", "B1", "2026-12-04").unwrap();
        assert_eq!(s.capture_phone(other), Err(Error::PhoneMismatch));
    }
}
