# FormForge

A multi-step form builder with conditional field validation, rendered server-side with maud.

## Run

```bash
cargo run
```

Open http://127.0.0.1:8090.

## Pages

- `/` — form list and response counts
- `/new` — build a form (steps, fields, required flags, conditions)
- `/f/:slug` — fill out a form step by step
- `/stats` — request lifecycle counters
- `/theme/toggle` — switch light/night via cookie

## JSON API

- `GET /api/forms` — list forms
- `POST /api/forms` — create a form definition
- `GET /api/forms/:slug` — fetch a definition
- `POST /api/answers/:slug` — validate and record one step

## Features

- A field's `required` and type checks only apply when its `condition` matches.
- Every mutating `/api/*` request must send `Content-Type: application/json`.
- `ApiGuard` middleware rejects bad media types; `StatsHook` counts completed steps.
- Forms and counters live in memory and reset on restart.
