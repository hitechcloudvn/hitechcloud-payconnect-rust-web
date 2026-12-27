//! actix-web server receiving HiTechCloud Pay Connect webhooks.
//!
//! `HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET=<secret from the portal> cargo run --example actix --features actix`
//! then point the webhook of your HiTechCloud Pay Connect account at `https://<your host>/webhooks/payconnect`.

use actix_web::{web, App, HttpResponse, HttpServer};
use hitechcloud_payconnect_web::actix::{
    client_data, webhook_data, PayconnectClient, PayconnectWebhook, VerifiedWebhook,
};

async fn webhook(
    _client: PayconnectClient,
    VerifiedWebhook(event): PayconnectWebhook,
) -> HttpResponse {
    println!("{} {}", event.event_type, event.data);
    HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let client = hitechcloud_payconnect_web::client_from_env().map_err(std::io::Error::other)?;
    let client = client_data(client);
    let verifier = webhook_data();
    HttpServer::new(move || {
        App::new()
            .app_data(verifier.clone())
            .app_data(client.clone())
            .route("/webhooks/payconnect", web::post().to(webhook))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
