use actix_web::{test, web, App};
use crate::api::server::AppState;
use crate::adapters::AdapterManager;
use crate::db::{Repository, schema};
use crate::api::rate_limiter::RateLimiter;
use std::sync::Arc;
use rusqlite::Connection;
use crate::api::server::get_context;

#[cfg(test)]
mod tests {
    use super::*;

    #[actix_web::test]
    async fn test_rate_limiting_enforcement() {
        // 1. Setup in-memory DB
        let conn = Connection::open_in_memory().unwrap();
        schema::create_tables(&conn).unwrap();
        let repo = Arc::new(Repository::new(conn));

        // 2. Setup Adapters (empty)
        let adapters = Arc::new(AdapterManager::new().await);

        // 3. Setup Rate Limiter (2 req/min)
        let rate_limiter = RateLimiter::new(2, 5);

        // 4. Create App State
        let state = web::Data::new(AppState {
            adapters,
            repo,
            rate_limiter,
        });

        // 5. Create App
        let app = test::init_service(
            App::new()
                .app_data(state.clone())
                .route("/api/context/{service}", web::get().to(get_context))
        ).await;

        // 6. Send Request 1 (Should be OK or 503)
        let req = test::TestRequest::get()
            .uri("/api/context/test-service")
            .insert_header(("X-Agent-Id", "test-agent"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        println!("Req 1 Status: {:?}", resp.status());
        assert_ne!(resp.status(), 429, "First request should not be rate limited");

        // 7. Send Request 2 (Should be OK or 503)
        let req = test::TestRequest::get()
            .uri("/api/context/test-service")
            .insert_header(("X-Agent-Id", "test-agent"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        println!("Req 2 Status: {:?}", resp.status());
        assert_ne!(resp.status(), 429, "Second request should not be rate limited");

        // 8. Send Request 3 (Should be 429 Too Many Requests)
        let req = test::TestRequest::get()
            .uri("/api/context/test-service")
            .insert_header(("X-Agent-Id", "test-agent"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        println!("Req 3 Status: {:?}", resp.status());

        // This assertion expects 429. If rate limiting is not enforced, it will likely be 503 or 200, causing failure.
        assert_eq!(resp.status(), 429, "Third request SHOULD be rate limited");
    }
}
