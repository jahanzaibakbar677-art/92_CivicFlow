//! Background processing.
use crate::{services::sla, state::AppState};
use chrono::Utc;
use std::time::Duration;
use tokio::{sync::watch, task::JoinHandle, time::MissedTickBehavior};

/// Periodically escalates overdue requests until `shutdown` changes.
pub fn spawn_escalation(state: AppState, mut shutdown: watch::Receiver<bool>) -> Option<JoinHandle<()>> {
    let seconds = state.config.escalation_interval_seconds;
    if seconds == 0 {
        return None;
    }
    Some(tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(seconds));
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                _ = shutdown.changed() => break,
                _ = ticker.tick() => match sla::escalate_overdue(&state.db, None, Utc::now()).await {
                    Ok(0) => {}
                    Ok(count) => tracing::info!(count, "escalated overdue requests"),
                    Err(error) => tracing::error!(%error, "escalation run failed"),
                },
            }
        }
        tracing::debug!("escalation worker stopped");
    }))
}
