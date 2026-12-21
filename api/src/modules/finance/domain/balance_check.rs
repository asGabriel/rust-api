use chrono::{DateTime, NaiveDate, Utc};
use http_error::{HttpError, HttpResult};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use util::{from_row_constructor, getters, DeletedBy};
use uuid::Uuid;

use crate::modules::finance::domain::money::MoneyExt;

/// What the client reported to actually have, summing every bank account, at
/// the end of `check_date`. Payments and incomes dated up to `check_date` are
/// already inside `amount`; the expected balance moves from here with
/// whatever is dated after it.
///
/// Checks are append-only history: a new check never replaces an older one,
/// the latest active check is the one used as the base. The balance resets
/// every month, so a check only works as a base inside its own month.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceCheck {
    id: Uuid,
    client_id: Uuid,
    /// May be zero or negative (overdraft).
    amount: Decimal,
    check_date: NaiveDate,
    created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    deleted_by: Option<DeletedBy>,
}

impl BalanceCheck {
    pub fn new(client_id: Uuid, amount: Decimal, check_date: NaiveDate) -> HttpResult<Self> {
        if amount.exceeds_money_scale() {
            return Err(Box::new(HttpError::bad_request(
                "Balance check amount must have at most 2 decimal places",
            )));
        }

        Ok(Self {
            id: Uuid::new_v4(),
            client_id,
            amount,
            check_date,
            created_at: Utc::now(),
            deleted_by: None,
        })
    }

    pub fn belongs_to(&self, client_id: &Uuid) -> bool {
        &self.client_id == client_id
    }
}

getters! {
    BalanceCheck {
        id: Uuid,
        client_id: Uuid,
        amount: Decimal,
        check_date: NaiveDate,
        created_at: DateTime<Utc>,
        deleted_by: Option<DeletedBy>,
    }
}

from_row_constructor! {
    BalanceCheck {
        id: Uuid,
        client_id: Uuid,
        amount: Decimal,
        check_date: NaiveDate,
        created_at: DateTime<Utc>,
        deleted_by: Option<DeletedBy>,
    }
}

/// The two most recent active checks of a period. `previous` is what
/// `latest` is compared against to find unregistered movements; when it is
/// `None` the comparison starts from zero at the beginning of the period.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceCheckSnapshot {
    pub latest: Option<BalanceCheck>,
    pub previous: Option<BalanceCheck>,
}

impl BalanceCheckSnapshot {
    /// Builds the snapshot from checks already ordered most recent first.
    pub fn from_most_recent_first(checks: Vec<BalanceCheck>) -> Self {
        let mut iter = checks.into_iter();
        Self {
            latest: iter.next(),
            previous: iter.next(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(value: &str) -> Decimal {
        value.parse().unwrap()
    }

    fn check_date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 21).unwrap()
    }

    fn new_check(amount: &str) -> HttpResult<BalanceCheck> {
        BalanceCheck::new(Uuid::nil(), d(amount), check_date())
    }

    #[test]
    fn new_accepts_zero_and_negative_amounts() {
        assert!(new_check("0").is_ok());
        assert!(new_check("-150.25").is_ok());
    }

    #[test]
    fn new_rejects_more_than_two_decimal_places() {
        assert!(new_check("10.005").is_err());
        assert!(new_check("10.500").is_ok());
    }

    #[test]
    fn belongs_to_checks_the_client() {
        let check = new_check("100").unwrap();

        assert!(check.belongs_to(&Uuid::nil()));
        assert!(!check.belongs_to(&Uuid::new_v4()));
    }

    #[test]
    fn snapshot_takes_the_two_most_recent_checks() {
        let latest = new_check("300").unwrap();
        let previous = new_check("200").unwrap();
        let older = new_check("100").unwrap();

        let snapshot = BalanceCheckSnapshot::from_most_recent_first(vec![
            latest.clone(),
            previous.clone(),
            older,
        ]);

        assert_eq!(snapshot.latest.unwrap().id(), latest.id());
        assert_eq!(snapshot.previous.unwrap().id(), previous.id());
    }

    #[test]
    fn snapshot_of_no_checks_is_empty() {
        let snapshot = BalanceCheckSnapshot::from_most_recent_first(vec![]);

        assert!(snapshot.latest.is_none());
        assert!(snapshot.previous.is_none());
    }
}
