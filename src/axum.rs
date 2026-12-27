//! axum 0.8 integration (feature `axum`).
//!
//! ```no_run
//! use axum::{routing::post, Router};
//! use hitechcloud_payconnect_web::axum::{webhook_layer, VerifiedWebhook, PayconnectWebhook};
//!
//! async fn handle(VerifiedWebhook(event): PayconnectWebhook) -> &'static str {
//!     println!("{} {}", event.event_type, event.data);
//!     "ok"
//! }
//!
//! let app: Router = Router::new()
//!     .route("/webhooks/payconnect", post(handle))
//!     .layer(webhook_layer());
//! ```

use std::sync::Arc;

use axum::Extension;

pub use hitechcloud_core::axum::{client_layer, header_pairs, SharedClient, VerifiedWebhook};

use crate::{sdk, PayconnectVerifier};

/// Extractor yielding a verified [`crate::WebhookEvent`]; 401 JSON `invalid_signature` on failure.
pub type PayconnectWebhook = VerifiedWebhook<PayconnectVerifier>;

/// Extractor for the shared SDK client registered with [`client_layer`].
pub type PayconnectClient = SharedClient<sdk::Client>;

/// Layer registering a verifier that reads `HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET`.
pub fn webhook_layer() -> Extension<Arc<PayconnectVerifier>> {
    webhook_layer_with(PayconnectVerifier::from_env())
}

/// Layer registering a given verifier.
pub fn webhook_layer_with(verifier: PayconnectVerifier) -> Extension<Arc<PayconnectVerifier>> {
    hitechcloud_core::axum::webhook_layer(verifier)
}
