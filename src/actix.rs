//! actix-web 4 integration (feature `actix`).
//!
//! ```no_run
//! use actix_web::{web, App};
//! use hitechcloud_payconnect_web::actix::{webhook_data, VerifiedWebhook, PayconnectWebhook};
//!
//! async fn handle(VerifiedWebhook(event): PayconnectWebhook) -> &'static str {
//!     println!("{} {}", event.event_type, event.data);
//!     "ok"
//! }
//!
//! let _app = App::new()
//!     .app_data(webhook_data())
//!     .route("/webhooks/payconnect", web::post().to(handle));
//! ```

use actix_web::web;

pub use hitechcloud_core::actix::{client_data, header_pairs, SharedClient, VerifiedWebhook};

use crate::{sdk, PayconnectVerifier};

/// Extractor yielding a verified [`crate::WebhookEvent`]; 401 JSON `invalid_signature` on failure.
pub type PayconnectWebhook = VerifiedWebhook<PayconnectVerifier>;

/// Extractor for the shared SDK client registered with [`client_data`].
pub type PayconnectClient = SharedClient<sdk::Client>;

/// App data registering a verifier that reads `HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET`.
pub fn webhook_data() -> web::Data<PayconnectVerifier> {
    webhook_data_with(PayconnectVerifier::from_env())
}

/// App data registering a given verifier.
pub fn webhook_data_with(verifier: PayconnectVerifier) -> web::Data<PayconnectVerifier> {
    hitechcloud_core::actix::webhook_data(verifier)
}
