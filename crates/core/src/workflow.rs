//! State machines for requests and work orders.
use crate::{RequestStatus as R, WorkOrderStatus as W};

impl R {
    /// Transitions a person can request through triage. `in_progress` and `resolved`
    /// are driven by work orders and are checked with [`R::can_transition_to`].
    pub fn can_transition_to(self, next: R) -> bool {
        use R::*;
        matches!(
            (self, next),
            (Submitted, UnderReview | Approved | Rejected | InfoRequested | Duplicate | Cancelled)
                | (UnderReview, Approved | Rejected | InfoRequested | Duplicate | Cancelled)
                | (InfoRequested, UnderReview | Rejected | Cancelled)
                | (Approved, InProgress | Rejected | Duplicate | Cancelled)
                | (InProgress, Resolved | Approved)
                | (Resolved, Closed | UnderReview)
        )
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, R::Closed | R::Rejected | R::Cancelled | R::Duplicate)
    }

    /// Whether the SLA clock has stopped.
    pub fn is_settled(self) -> bool {
        self.is_terminal() || self == R::Resolved
    }
}

impl W {
    pub fn can_transition_to(self, next: W) -> bool {
        use W::*;
        matches!(
            (self, next),
            (Draft, Scheduled | Cancelled)
                | (Scheduled, InProgress | Cancelled)
                | (InProgress, OnHold | PendingInspection | Cancelled)
                | (OnHold, InProgress | Cancelled)
                | (PendingInspection, Rework | Completed)
                | (Rework, InProgress)
        )
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, W::Completed | W::Cancelled)
    }

    /// States in which work is being carried out and usage may be recorded.
    pub fn is_active(self) -> bool {
        matches!(self, W::InProgress | W::OnHold | W::Rework)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_cannot_skip_approval() {
        assert!(!R::Submitted.can_transition_to(R::InProgress));
        assert!(!R::UnderReview.can_transition_to(R::Resolved));
        assert!(R::Approved.can_transition_to(R::InProgress));
    }

    #[test]
    fn terminal_states_are_final() {
        for from in R::ALL.iter().filter(|s| s.is_terminal()) {
            assert!(R::ALL.iter().all(|to| !from.can_transition_to(*to)), "{from} should be final");
        }
        for from in W::ALL.iter().filter(|s| s.is_terminal()) {
            assert!(W::ALL.iter().all(|to| !from.can_transition_to(*to)), "{from} should be final");
        }
    }

    #[test]
    fn work_cannot_complete_without_review_step() {
        assert!(!W::InProgress.can_transition_to(W::Completed));
        assert!(W::PendingInspection.can_transition_to(W::Completed));
    }
}
