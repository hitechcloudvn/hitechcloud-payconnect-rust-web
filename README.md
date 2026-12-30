<p align="center"><img src="docs/presentation/images/banner-en.png" alt="HiTechCloud Pay Connect for Rust web: Verified HiTechCloud Pay Connect webhook extractors for axum and actix-web"></p>

# HiTechCloud Pay Connect for Rust web

**English** · [Tiếng Việt](README.vi.md)

Rust crate that receives webhooks from HiTechCloud Pay Connect. The extractor checks the signature and parses the event before your handler runs, so an unverified request never becomes a handler argument. It also shares one SDK client. For services built with axum 0.8 or actix-web 4; pick the framework with a Cargo feature.

**Showcase**: [features, flow, components](docs/presentation/SHOWCASE.md) · **Overview deck**: [PowerPoint](docs/presentation/hitechcloud-payconnect-rust-web-en.pptx), [PDF](docs/presentation/hitechcloud-payconnect-rust-web-en.pdf)

<p align="center"><img src="docs/presentation/images/features-en.png" alt="Payment webhooks in Rust: Verified extractor; Typed event; axum and actix-web; Shared client; JSON failures; Your own verifier"></p>

## How it works

<p align="center"><img src="docs/presentation/images/flow-en.png" alt="Event happens → The extractor checks it → Handler runs → Bad requests stop"></p>

## Crates

[![CI](https://github.com/hitechcloudvn/hitechcloud-payconnect-rust-web/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-payconnect-rust-web/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/hitechcloud-payconnect-web)](https://crates.io/crates/hitechcloud-payconnect-web)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

| Crate | Role |
| --- | --- |
| [`hitechcloud-payconnect-web`](https://crates.io/crates/hitechcloud-payconnect-web) | This crate: extractors for axum 0.8 (feature `axum`) and actix-web 4 (feature `actix`) |
| [`hitechcloud-payconnect`](https://crates.io/crates/hitechcloud-payconnect) | API client and `verify_webhook`, from the [HiTechCloud Pay Connect SDK](https://github.com/hitechcloudvn/hitechcloud-payconnect-sdk) |
| [`hitechcloud-core`](https://crates.io/crates/hitechcloud-core) | Shared configuration, verifier trait and error answers ([repository](https://github.com/hitechcloudvn/hitechcloud-rust-core)) |

## Installation

```toml
[dependencies]
hitechcloud-payconnect-web = { version = "0.1", features = ["axum"] }
```

Use `features = ["actix"]` for actix-web.

## Configuration

| Variable | Purpose |
| --- | --- |
| `HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET` | Webhook signing secret (required to receive webhooks; unset: 500 `webhook_secret_not_configured`) |
| `HITECHCLOUD_PAYCONNECT_URL` | API base URL (default `https://payconnect-api.hitechcloud.vn/v1`) |
| `HITECHCLOUD_PAYCONNECT_KEY`, `HITECHCLOUD_PAYCONNECT_SECRET` | API credentials for the shared client |
| `HITECHCLOUD_PAYCONNECT_TIMEOUT`, `HITECHCLOUD_PAYCONNECT_MAX_RETRIES` | Client timeout (seconds) and retries |

## axum

```rust
use axum::{routing::post, Router};
use hitechcloud_payconnect_web::axum::{
    client_layer, webhook_layer, VerifiedWebhook, PayconnectClient, PayconnectWebhook,
};

async fn webhook(client: PayconnectClient, VerifiedWebhook(event): PayconnectWebhook) -> &'static str {
    match event.event_type.as_str() {
        "order.paid" => { /* event.data */ }
        _ => {}
    }
    "ok"
}

let app: Router = Router::new()
    .route("/webhooks/payconnect", post(webhook))
    .layer(webhook_layer())                                  // secret from HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET
    .layer(client_layer(hitechcloud_payconnect_web::client_from_env()?));
```

In axum the webhook extractor reads the body, so it must be the last handler argument.

## actix-web

```rust
use actix_web::{web, App};
use hitechcloud_payconnect_web::actix::{client_data, webhook_data, VerifiedWebhook, PayconnectWebhook};

async fn webhook(VerifiedWebhook(event): PayconnectWebhook) -> &'static str {
    "ok"
}

App::new()
    .app_data(webhook_data())
    .app_data(client_data(hitechcloud_payconnect_web::client_from_env()?))
    .route("/webhooks/payconnect", web::post().to(webhook));
```

## Webhook verification

The extractor reads the raw body, checks the `X-PayConnect-Signature` header with the SDK's `verify_webhook` (`hmac_ts_dot_body_hex`, timestamp header `X-PayConnect-Timestamp`, tolerance 300 s) and only then runs the handler. Failures answer JSON `{"ok": false, "error": "...", "message": "..."}`:

| Status | `error` | When |
| --- | --- | --- |
| 401 | `invalid_signature` | missing header, bad signature, stale timestamp or invalid JSON |
| 500 | `webhook_secret_not_configured` | `HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET` is not set |

`WebhookEvent` exposes `event_type`, `id`, `data` and the full `payload`. Documented events: `order.paid`, `order.partial`, `order.overpaid`, `transaction.review`, `ping`.
Use `PayconnectVerifier::new(secret)` with `webhook_layer_with` / `webhook_data_with` to pass the secret yourself, and `.with_tolerance(seconds)` to change the timestamp window.

## Examples

```bash
HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET=... cargo run --example axum --features axum
HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET=... cargo run --example actix --features actix
```

## Development

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Generated by hitechcloud-sdk-generator from the HiTechCloud Pay Connect manifest; do not edit by hand.

## License

MIT, see [LICENSE](LICENSE).

## Project documents

[License](LICENSE) · [Security policy](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Support](SUPPORT.md) · [Changelog](CHANGELOG.md)
