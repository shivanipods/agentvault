use actix_web::{test, web, App};
use std::sync::Arc;
use rusqlite::Connection;
use crate::api::server::{AppState, report_action};
use crate::api::rate_limiter::RateLimiter;
use crate::adapters::AdapterManager;
use crate::db::{Repository, schema};

#[actix_web::test]
async fn test_rate_limiting_enforcement() {
    // 1. Setup in-memory DB
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");
    schema::create_tables(&conn).expect("Failed to create tables");
    let repo = Arc::new(Repository::new(conn));

    // 2. Setup AppState with strict RateLimiter (2 req/min)
    let adapters = Arc::new(AdapterManager::new().await);
    let rate_limiter = RateLimiter::new(2, 10);

    let state = web::Data::new(AppState {
        adapters,
        repo,
        rate_limiter,
    });

    // 3. Setup App
    let app = test::init_service(
        App::new()
            .app_data(state.clone())
            .route("/api/actions/report", web::post().to(report_action))
    ).await;

    // 4. Send requests
    let agent_id = "test-agent-123";
    let payload = serde_json::json!({
        "service": "test-service",
        "action": "test-action",
        "success": true
    });

    // Request 1: Should succeed
    let req = test::TestRequest::post()
        .uri("/api/actions/report")
        .insert_header(("X-Agent-Id", agent_id))
        .insert_header(("Content-Type", "application/json"))
        .set_json(&payload)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200, "First request should succeed");

    // Request 2: Should succeed
    let req = test::TestRequest::post()
        .uri("/api/actions/report")
        .insert_header(("X-Agent-Id", agent_id))
        .insert_header(("Content-Type", "application/json"))
        .set_json(&payload)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200, "Second request should succeed");

    // Request 3: Should FAIL (429)
    let req = test::TestRequest::post()
        .uri("/api/actions/report")
        .insert_header(("X-Agent-Id", agent_id))
        .insert_header(("Content-Type", "application/json"))
        .set_json(&payload)
        .to_request();
    let resp = test::call_service(&app, req).await;

    // Check for 429 Too Many Requests
    assert_eq!(resp.status(), 429, "Third request should be rate limited (429)");
}
