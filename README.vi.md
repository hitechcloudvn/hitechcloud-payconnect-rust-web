# HiTechCloud Pay Connect cho axum và actix-web

[English](README.md)

Gói tích hợp framework web Rust cho [HiTechCloud Pay Connect](https://developers.hitechcloud.vn/sdk): extractor xác minh webhook cho axum 0.8 và actix-web 4, cùng client [SDK HiTechCloud Pay Connect](https://github.com/hitechcloudvn/hitechcloud-payconnect-sdk) dùng chung, xây trên [`hitechcloud-core`](https://github.com/hitechcloudvn/hitechcloud-rust-core).

## Cài đặt (trong khi crate chưa lên crates.io)

```toml
[dependencies]
hitechcloud-payconnect-web = { version = "0.1", features = ["axum"] }
```

Dùng `features = ["actix"]` cho actix-web.

## Cấu hình

| Biến | Công dụng |
| --- | --- |
| `HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET` | Secret ký webhook (bắt buộc để nhận webhook; không đặt: 500 `webhook_secret_not_configured`) |
| `HITECHCLOUD_PAYCONNECT_URL` | Địa chỉ API (mặc định `https://payconnect-api.hitechcloud.vn/v1`) |
| `HITECHCLOUD_PAYCONNECT_KEY`, `HITECHCLOUD_PAYCONNECT_SECRET` | Thông tin xác thực API cho client dùng chung |
| `HITECHCLOUD_PAYCONNECT_TIMEOUT`, `HITECHCLOUD_PAYCONNECT_MAX_RETRIES` | Thời gian chờ (giây) và số lần thử lại của client |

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
    .layer(webhook_layer())                                  // secret lấy từ HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET
    .layer(client_layer(hitechcloud_payconnect_web::client_from_env()?));
```

Với axum, extractor webhook đọc body nên phải là tham số cuối cùng của handler.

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

## Xác minh webhook

Extractor đọc nguyên văn body, kiểm tra header `X-PayConnect-Signature` bằng `verify_webhook` của SDK (`hmac_ts_dot_body_hex`, header thời gian `X-PayConnect-Timestamp`, dung sai 300 giây) rồi mới chạy handler. Khi lỗi trả JSON `{"ok": false, "error": "...", "message": "..."}`:

| Mã | `error` | Khi nào |
| --- | --- | --- |
| 401 | `invalid_signature` | thiếu header, sai chữ ký, timestamp quá hạn hoặc JSON không hợp lệ |
| 500 | `webhook_secret_not_configured` | chưa đặt `HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET` |

`WebhookEvent` có `event_type`, `id`, `data` và toàn bộ `payload`. Các sự kiện được tài liệu hoá: `order.paid`, `order.partial`, `order.overpaid`, `transaction.review`, `ping`.
Dùng `PayconnectVerifier::new(secret)` với `webhook_layer_with` / `webhook_data_with` để tự truyền secret, và `.with_tolerance(seconds)` để đổi khoảng thời gian chấp nhận.

## Ví dụ

```bash
HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET=... cargo run --example axum --features axum
HITECHCLOUD_PAYCONNECT_WEBHOOK_SECRET=... cargo run --example actix --features actix
```

## Phát triển

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Sinh tự động bởi hitechcloud-sdk-generator từ manifest HiTechCloud Pay Connect; không sửa tay.

## Giấy phép

MIT, xem [LICENSE](LICENSE).
