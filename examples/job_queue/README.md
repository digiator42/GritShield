# Job Queue

Events, jobs, retries and a cron tick. Background activity is appended to a bounded in-process log.

```bash
cargo run --manifest-path examples/job_queue/Cargo.toml
```

```bash
curl -X POST localhost:8086/api/orders -H 'Content-Type: application/json' \
  -d '{"email":"ada@example.com","total_cents":4200,"succeed_on_attempt":3}'
sleep 8
curl -s localhost:8086/api/activity
curl -X DELETE localhost:8086/api/activity
```

- `src/events.rs`: `#[derive(GritEvent, Clone, Serialize, Deserialize)]` plus `#[event] impl ... { async fn handle(&self, event: Arc<OrderPlaced>) }`. `Router::new()` auto-discovers handlers; two handlers can subscribe to one event.
- `src/jobs.rs`: `#[derive(GritJob)]` plus `#[job(name = "...", retries = N, cron = "...")] impl ... { async fn perform(&self) }`; enqueue with `enqueue()` or `enqueue_in(delay)`.
- `SendInvoiceJob` publishes an event from `perform()`; `FlakyChargeJob` retries with backoff; `AlwaysFailsJob` exhausts its retries; `Heartbeat` ticks on `* * * * * *`.
- Job state must live outside the struct (a `static`), because each attempt deserializes a fresh job.
- `src/activity.rs` is the log behind `GET /api/activity`; `DELETE /api/activity` clears it so one run is easy to watch.
