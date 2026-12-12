use crate::activity;
use crate::events::OrderPlaced;
use gritshield::deps::serde::{Deserialize, Serialize};
use gritshield::job;
use gritshield::GritJob;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Serialize, Deserialize, GritJob)]
pub struct SendInvoiceJob {
    pub order_id: String,
    pub email: String,
}

#[job(retries = 3)]
impl SendInvoiceJob {
    pub async fn perform(&self) -> Result<(), String> {
        activity::record(
            "job/invoice",
            format!("sending invoice for {} to {}", self.order_id, self.email),
        );

        // The worker scopes the event bus as a task-local before perform().
        OrderPlaced {
            order_id: self.order_id.clone(),
            email: self.email.clone(),
            total_cents: 0,
        }
        .publish()
        .await;

        Ok(())
    }
}

// State must be external: each attempt deserializes a fresh job.
static FLAKY_ATTEMPTS: AtomicU32 = AtomicU32::new(0);

#[derive(Serialize, Deserialize, GritJob)]
pub struct FlakyChargeJob {
    pub order_id: String,
    pub succeed_on_attempt: u32,
}

#[job(retries = 4)]
impl FlakyChargeJob {
    pub async fn perform(&self) -> Result<(), String> {
        let attempt = FLAKY_ATTEMPTS.fetch_add(1, Ordering::SeqCst) + 1;

        if attempt < self.succeed_on_attempt {
            activity::record(
                "job/flaky",
                format!(
                    "attempt {}/{} for {} failed, will retry",
                    attempt, self.succeed_on_attempt, self.order_id
                ),
            );
            return Err(format!("upstream gateway refused attempt {attempt}"));
        }

        activity::record(
            "job/flaky",
            format!("attempt {} for {} finally went through", attempt, self.order_id),
        );
        Ok(())
    }
}

#[derive(Serialize, Deserialize, GritJob)]
pub struct AlwaysFailsJob {
    pub order_id: String,
}

// retries = 2 means two attempts, then the job is terminal.
#[job(retries = 2)]
impl AlwaysFailsJob {
    pub async fn perform(&self) -> Result<(), String> {
        activity::record(
            "job/doomed",
            format!("attempt for {} failed, unrecoverable", self.order_id),
        );
        Err("ledger is offline".to_string())
    }
}

// Cron jobs are enqueued with a null payload, so this type takes no fields.
#[derive(Serialize, Deserialize, GritJob)]
pub struct Heartbeat;

// Six fields: second, minute, hour, day, month, weekday; validated at compile time.
#[job(cron = "* * * * * *")]
impl Heartbeat {
    pub async fn perform(&self) -> Result<(), String> {
        activity::record("cron/heartbeat", "tick");
        Ok(())
    }
}
