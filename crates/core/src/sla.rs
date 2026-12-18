//! Service level deadlines, breach state and escalation.
use crate::Priority;
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SlaState {
    OnTrack,
    DueSoon,
    Breached,
    Met,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadlines {
    pub response_due_at: DateTime<Utc>,
    pub resolution_due_at: DateTime<Utc>,
}

/// Category hours are defined for medium priority and scaled for the others.
fn scale_minutes(hours: i32, priority: Priority) -> i64 {
    let minutes = i64::from(hours) * 60;
    match priority {
        Priority::Urgent => minutes / 4,
        Priority::High => minutes / 2,
        Priority::Medium => minutes,
        Priority::Low => minutes * 2,
    }
}

pub fn deadlines(
    created_at: DateTime<Utc>,
    response_hours: i32,
    resolution_hours: i32,
    priority: Priority,
) -> Deadlines {
    Deadlines {
        response_due_at: created_at + Duration::minutes(scale_minutes(response_hours, priority)),
        resolution_due_at: created_at + Duration::minutes(scale_minutes(resolution_hours, priority)),
    }
}

/// `completed_at` is set once the clock has stopped. "Due soon" means under 20%
/// of the allowed window remains.
pub fn state(
    created_at: DateTime<Utc>,
    due_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> SlaState {
    match completed_at {
        Some(done) if done <= due_at => SlaState::Met,
        Some(_) => SlaState::Breached,
        None if now > due_at => SlaState::Breached,
        None if (due_at - now) * 5 < (due_at - created_at) => SlaState::DueSoon,
        None => SlaState::OnTrack,
    }
}

/// 0 = within SLA, 1 = overdue, 2 = overdue by more than the whole original window.
pub fn escalation_level(created_at: DateTime<Utc>, due_at: DateTime<Utc>, now: DateTime<Utc>) -> i32 {
    if now <= due_at {
        0
    } else if now - due_at > due_at - created_at {
        2
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(hours: i64) -> DateTime<Utc> {
        DateTime::<Utc>::UNIX_EPOCH + Duration::hours(hours)
    }

    #[test]
    fn priority_scales_deadlines() {
        let at = |p| deadlines(t(0), 8, 48, p).resolution_due_at;
        assert_eq!(at(Priority::Urgent), t(12));
        assert_eq!(at(Priority::High), t(24));
        assert_eq!(at(Priority::Medium), t(48));
        assert_eq!(at(Priority::Low), t(96));
    }

    #[test]
    fn states() {
        assert_eq!(state(t(0), t(100), None, t(50)), SlaState::OnTrack);
        assert_eq!(state(t(0), t(100), None, t(81)), SlaState::DueSoon);
        assert_eq!(state(t(0), t(100), None, t(101)), SlaState::Breached);
        assert_eq!(state(t(0), t(100), Some(t(100)), t(500)), SlaState::Met);
        assert_eq!(state(t(0), t(100), Some(t(101)), t(500)), SlaState::Breached);
    }

    #[test]
    fn escalation_levels() {
        assert_eq!(escalation_level(t(0), t(10), t(10)), 0);
        assert_eq!(escalation_level(t(0), t(10), t(11)), 1);
        assert_eq!(escalation_level(t(0), t(10), t(21)), 2);
    }
}
