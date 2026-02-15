#[cfg(test)]
mod tests {
    use actix_web::{test, web, App, http::StatusCode};
    use rusqlite::Connection;
    use std::sync::Arc;
    use serde_json::json;

    use crate::api::server::{AppState, report_action};
    use crate::api::rate_limiter::RateLimiter;
    use crate::db::{Repository, schema};
    use crate::adapters::AdapterManager;

    async fn create_test_state(rate_limit: usize) -> web::Data<AppState> {
        // In-memory DB
        let conn = Connection::open_in_memory().unwrap();
        schema::create_tables(&conn).unwrap();
        let repo = Arc::new(Repository::new(conn));

        // Empty adapter manager
        let adapters = Arc::new(AdapterManager::new().await);

        // Strict rate limiter
        let rate_limiter = RateLimiter::new(rate_limit, 1000);

        web::Data::new(AppState {
            adapters,
            repo,
            rate_limiter,
        })
    }

    #[actix_web::test]
    async fn test_rate_limiting_enforcement() {
        // Allow 2 requests per minute
        let state = create_test_state(2).await;

        let app = test::init_service(
            App::new()
                .app_data(state.clone())
                .route("/api/actions/report", web::post().to(report_action))
        ).await;

        let payload = json!({
            "service": "test_service",
            "action": "test_action",
            "success": true
        });

        // Request 1: Should succeed
        let req1 = test::TestRequest::post()
            .uri("/api/actions/report")
            .insert_header(("X-Agent-Id", "test-agent"))
            .set_json(&payload)
            .to_request();
        let resp1 = test::call_service(&app, req1).await;
        assert_eq!(resp1.status(), StatusCode::OK, "First request should succeed");

        // Request 2: Should succeed
        let req2 = test::TestRequest::post()
            .uri("/api/actions/report")
            .insert_header(("X-Agent-Id", "test-agent"))
            .set_json(&payload)
            .to_request();
        let resp2 = test::call_service(&app, req2).await;
        assert_eq!(resp2.status(), StatusCode::OK, "Second request should succeed");

        // Request 3: Should fail with 429 Too Many Requests
        let req3 = test::TestRequest::post()
            .uri("/api/actions/report")
            .insert_header(("X-Agent-Id", "test-agent"))
            .set_json(&payload)
            .to_request();
        let resp3 = test::call_service(&app, req3).await;

        // Third request should be rate limited
        assert_eq!(resp3.status(), StatusCode::TOO_MANY_REQUESTS, "Third request should be rate limited");
    }
}
