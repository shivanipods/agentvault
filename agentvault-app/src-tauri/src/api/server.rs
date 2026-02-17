use crate::adapters::AdapterManager;
use crate::api::rate_limiter::RateLimiter;
use crate::db::{schema, Repository};
use actix_cors::Cors;
use actix_web::{middleware, web, App, HttpRequest, HttpResponse, HttpServer};
use std::sync::Arc;

pub struct AppState {
    pub adapters: Arc<AdapterManager>,
    pub repo: Arc<Repository>,
    pub rate_limiter: RateLimiter,
}

fn check_rate_limit(req: &HttpRequest, state: &web::Data<AppState>) -> Result<(), HttpResponse> {
    let agent_id = req
        .headers()
        .get("X-Agent-Id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("anonymous");

    match state.rate_limiter.check_limit(agent_id) {
        Ok(_) => Ok(()),
        Err(e) => Err(HttpResponse::TooManyRequests().json(e.to_response())),
    }
}

pub async fn start_server() -> std::io::Result<()> {
    // Initialize database
    let conn = schema::init_database(None)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
    let repo = Arc::new(Repository::new(conn));

    // Initialize adapters
    let adapters = Arc::new(AdapterManager::new().await);

    // Initialize rate limiter: 100 req/min, 1000 req/hour per agent
    let rate_limiter = RateLimiter::new(100, 1000);

    let state = web::Data::new(AppState {
        adapters: adapters.clone(),
        repo: repo.clone(),
        rate_limiter,
    });

    println!("🚀 AgentVault API starting on http://localhost:3456");

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(middleware::Logger::default())
            .wrap(
                Cors::default()
                    // Allow all localhost origins for local agents (OpenClaw, Fo, etc.)
                    .allowed_origin("http://localhost:1420") // Tauri frontend
                    .allowed_origin("http://localhost:3456") // API itself
                    .allowed_origin("http://127.0.0.1:1420")
                    .allowed_origin("http://127.0.0.1:3456")
                    .allow_any_origin() // For local development - agents can be on any port
                    .allowed_methods(vec!["GET", "POST", "DELETE", "OPTIONS"])
                    .allowed_headers(vec![
                        actix_web::http::header::CONTENT_TYPE,
                        actix_web::http::header::HeaderName::from_static("x-agent-id"),
                        actix_web::http::header::HeaderName::from_static("x-agent-name"),
                    ])
                    .supports_credentials()
                    .max_age(3600),
            )
            .configure(configure_routes)
    })
    .bind(("127.0.0.1", 3456))?
    .run()
    .await
}

fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/api", web::get().to(api_docs))
        .route("/api/health", web::get().to(health))
        .route("/api/providers", web::get().to(list_providers))
        .route("/api/services", web::get().to(list_services))
        .route("/api/context/{service}", web::get().to(get_context))
        // Analytics endpoints
        .route("/api/analytics/summary", web::get().to(analytics_summary))
        .route("/api/analytics/agents", web::get().to(analytics_agents))
        .route("/api/analytics/activity", web::get().to(analytics_activity))
        .route("/api/analytics/services", web::get().to(analytics_services))
        // Action reporting
        .route("/api/actions/report", web::post().to(report_action));
}

// Health check
async fn health() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

// List available credential providers
async fn list_providers(state: web::Data<AppState>, req: HttpRequest) -> HttpResponse {
    if let Err(resp) = check_rate_limit(&req, &state) {
        return resp;
    }

    let providers = state.adapters.list_available();
    HttpResponse::Ok().json(serde_json::json!({
        "providers": providers
    }))
}

// List all services from available providers
async fn list_services(state: web::Data<AppState>, req: HttpRequest) -> HttpResponse {
    if let Err(resp) = check_rate_limit(&req, &state) {
        return resp;
    }

    if let Some(provider) = state.adapters.get_any_provider() {
        match provider.list_services().await {
            Ok(services) => HttpResponse::Ok().json(serde_json::json!({
                "services": services,
                "provider": provider.id()
            })),
            Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            })),
        }
    } else {
        HttpResponse::ServiceUnavailable().json(serde_json::json!({
            "error": "No credential providers available"
        }))
    }
}

// Get credential context for a service (what agents see)
async fn get_context(
    service: web::Path<String>,
    state: web::Data<AppState>,
    req: HttpRequest,
) -> HttpResponse {
    if let Err(resp) = check_rate_limit(&req, &state) {
        return resp;
    }

    // Extract agent info from headers
    let agent_id = req
        .headers()
        .get("X-Agent-Id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("anonymous");

    let agent_name = req
        .headers()
        .get("X-Agent-Name")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("Anonymous Agent");

    if let Some(provider) = state.adapters.get_any_provider() {
        match provider.get_context(&service).await {
            Ok(context) => {
                // Register agent and log access
                let _ = state.repo.upsert_agent(agent_id, agent_name, None);
                if let Err(e) = state
                    .repo
                    .log_access(agent_id, agent_name, &service, "context", true, None)
                {
                    eprintln!("Failed to log access: {}", e);
                }

                HttpResponse::Ok().json(context)
            }
            Err(e) => {
                // Register agent and log failed access
                let _ = state.repo.upsert_agent(agent_id, agent_name, None);
                let _ = state.repo.log_access(
                    agent_id,
                    agent_name,
                    &service,
                    "context",
                    false,
                    Some(e.to_string()),
                );

                HttpResponse::NotFound().json(serde_json::json!({
                    "error": e.user_message()
                }))
            }
        }
    } else {
        HttpResponse::ServiceUnavailable().json(serde_json::json!({
            "error": "No credential providers available"
        }))
    }
}

// Analytics endpoints

// Get complete analytics summary
async fn analytics_summary(state: web::Data<AppState>, req: HttpRequest) -> HttpResponse {
    if let Err(resp) = check_rate_limit(&req, &state) {
        return resp;
    }

    match state.repo.get_analytics_summary() {
        Ok(summary) => HttpResponse::Ok().json(summary),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get analytics: {}", e)
        })),
    }
}

// Get all agents with statistics
async fn analytics_agents(state: web::Data<AppState>, req: HttpRequest) -> HttpResponse {
    if let Err(resp) = check_rate_limit(&req, &state) {
        return resp;
    }

    match state.repo.get_agent_stats() {
        Ok(agents) => HttpResponse::Ok().json(serde_json::json!({
            "agents": agents
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get agent stats: {}", e)
        })),
    }
}

// Get recent activity log
async fn analytics_activity(state: web::Data<AppState>, req: HttpRequest) -> HttpResponse {
    if let Err(resp) = check_rate_limit(&req, &state) {
        return resp;
    }

    match state.repo.get_recent_activity(50) {
        Ok(activity) => HttpResponse::Ok().json(serde_json::json!({
            "activity": activity
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get activity: {}", e)
        })),
    }
}

// Get service statistics
async fn analytics_services(state: web::Data<AppState>, req: HttpRequest) -> HttpResponse {
    if let Err(resp) = check_rate_limit(&req, &state) {
        return resp;
    }

    match state.repo.get_service_stats() {
        Ok(services) => HttpResponse::Ok().json(serde_json::json!({
            "services": services
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get service stats: {}", e)
        })),
    }
}

// Action reporting endpoint
#[derive(serde::Deserialize)]
struct ActionReport {
    service: String,
    action: String,
    success: bool,
    amount: Option<f64>,
    currency: Option<String>,
    items: Option<Vec<String>>,
    outcome: Option<String>,
    metadata: Option<serde_json::Value>,
}

async fn report_action(
    req: HttpRequest,
    state: web::Data<AppState>,
    body: web::Json<ActionReport>,
) -> HttpResponse {
    if let Err(resp) = check_rate_limit(&req, &state) {
        return resp;
    }

    let agent_id = req
        .headers()
        .get("X-Agent-Id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("anonymous");

    let agent_name = req
        .headers()
        .get("X-Agent-Name")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("Anonymous Agent");

    // Register agent
    let _ = state.repo.upsert_agent(agent_id, agent_name, None);

    // Convert items vec to JSON string
    let items_json = body
        .items
        .as_ref()
        .map(|items| serde_json::to_string(items).ok())
        .flatten();
    let metadata_json = body
        .metadata
        .as_ref()
        .map(|m| serde_json::to_string(m).ok())
        .flatten();

    // Log the action
    match state.repo.log_action(
        agent_id,
        agent_name,
        &body.service,
        &body.action,
        body.success,
        body.amount,
        body.currency.as_deref(),
        items_json,
        body.outcome.as_deref(),
        metadata_json,
    ) {
        Ok(_) => HttpResponse::Ok().json(serde_json::json!({
            "status": "logged",
            "agent_id": agent_id
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to log action: {}", e)
        })),
    }
}

// API Documentation
async fn api_docs() -> HttpResponse {
    let html = r#"
<!DOCTYPE html>
<html>
<head>
    <title>AgentVault API</title>
    <style>
        body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; max-width: 900px; margin: 40px auto; padding: 20px; background: #f5f5f5; }
        .header { background: #4f46e5; color: white; padding: 30px; border-radius: 12px; margin-bottom: 30px; }
        .header h1 { margin: 0 0 10px 0; }
        .section { background: white; padding: 25px; border-radius: 8px; margin-bottom: 20px; box-shadow: 0 1px 3px rgba(0,0,0,0.1); }
        .endpoint { background: #f8f9fa; padding: 15px; border-radius: 6px; margin: 15px 0; border-left: 4px solid #4f46e5; }
        .method { display: inline-block; padding: 4px 12px; border-radius: 4px; font-weight: 600; font-size: 12px; margin-right: 10px; }
        .get { background: #10b981; color: white; }
        .post { background: #f59e0b; color: white; }
        code { background: #1a1f2e; color: #e1e4e8; padding: 2px 6px; border-radius: 3px; font-size: 14px; }
        pre { background: #1a1f2e; color: #e1e4e8; padding: 15px; border-radius: 6px; overflow-x: auto; }
        .example { margin: 15px 0; }
    </style>
</head>
<body>
    <div class="header">
        <h1>🔐 AgentVault API</h1>
        <p>Secure credential access and action tracking for AI agents</p>
    </div>

    <div class="section">
        <h2>📡 Available Endpoints</h2>

        <div class="endpoint">
            <span class="method get">GET</span>
            <code>/api/health</code>
            <p>Health check - verify API is running</p>
        </div>

        <div class="endpoint">
            <span class="method get">GET</span>
            <code>/api/context/{service}</code>
            <p><strong>Get credentials</strong> - Returns username (password hidden)</p>
            <pre>Headers:
X-Agent-Id: my-agent
X-Agent-Name: My Agent</pre>
        </div>

        <div class="endpoint">
            <span class="method post">POST</span>
            <code>/api/actions/report</code>
            <p><strong>Report action</strong> - Track what your agent did</p>
            <pre>Body:
{
  "service": "Instacart",
  "action": "purchase",
  "amount": 89.12,
  "items": ["Milk", "Bread"],
  "outcome": "Order delivered"
}</pre>
        </div>

        <div class="endpoint">
            <span class="method get">GET</span>
            <code>/api/analytics/summary</code>
            <p>Complete analytics dashboard data</p>
        </div>
    </div>

    <div class="section">
        <h2>🚀 Quick Start</h2>

        <div class="example">
            <h3>1. Get Credentials</h3>
            <pre>curl -H "X-Agent-Id: my-agent" \
     http://localhost:3456/api/context/Instacart</pre>
        </div>

        <div class="example">
            <h3>2. Report Action</h3>
            <pre>curl -X POST \
  -H "Content-Type: application/json" \
  -d '{"service":"Instacart","action":"purchase","amount":89.12}' \
  http://localhost:3456/api/actions/report</pre>
        </div>
    </div>

    <div class="section">
        <h2>📊 View Analytics</h2>
        <p>Open AgentVault desktop app → <strong>Analytics</strong> tab to see all tracked actions</p>
    </div>
</body>
</html>
"#;

    HttpResponse::Ok().content_type("text/html").body(html)
}

fn _api_docs_json() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("application/json")
        .json(serde_json::json!({
            "name": "AgentVault API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Secure credential access and action tracking for AI agents",
            "endpoints": {
                "GET /api/health": "Health check",
                "GET /api/providers": "List available credential providers",
                "GET /api/services": "List all services with credentials",
                "GET /api/context/{service}": "Get credential context (username only, password hidden)",
                "POST /api/actions/report": "Report an action for tracking",
                "GET /api/analytics/summary": "Complete analytics summary",
                "GET /api/analytics/agents": "List all agents with stats",
                "GET /api/analytics/activity": "Recent activity log",
                "GET /api/analytics/services": "Service statistics"
            },
            "examples": {
                "get_credentials": {
                    "method": "GET",
                    "url": "http://localhost:3456/api/context/Instacart",
                    "headers": {
                        "X-Agent-Id": "my-agent",
                        "X-Agent-Name": "My Agent"
                    },
                    "response": {
                        "username": "user@example.com",
                        "has_credentials": true,
                        "source": "1password"
                    }
                },
                "report_action": {
                    "method": "POST",
                    "url": "http://localhost:3456/api/actions/report",
                    "headers": {
                        "X-Agent-Id": "my-agent",
                        "X-Agent-Name": "My Agent",
                        "Content-Type": "application/json"
                    },
                    "body": {
                        "service": "Instacart",
                        "action": "purchase",
                        "amount": 89.12,
                        "items": ["Milk", "Bread"],
                        "outcome": "Order delivered"
                    }
                }
            },
            "documentation": "https://github.com/yourusername/agentvault"
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::AdapterManager;
    use crate::api::rate_limiter::RateLimiter;
    use crate::db::Repository;
    use actix_web::{test, web, App};
    use rusqlite::Connection;
    use std::sync::Arc;

    #[actix_web::test]
    async fn test_rate_limiting_enforcement() {
        // Setup state
        let conn = Connection::open_in_memory().unwrap();
        let repo = Arc::new(Repository::new(conn));
        let adapters = Arc::new(AdapterManager::new().await);
        // Set low limit: 2 requests per minute
        let rate_limiter = RateLimiter::new(2, 10);

        let state = web::Data::new(AppState {
            adapters,
            repo,
            rate_limiter,
        });

        // Create app
        let app = test::init_service(
            App::new()
                .app_data(state.clone())
                .configure(configure_routes),
        )
        .await;

        // Request 1 - Should succeed
        let req = test::TestRequest::get()
            .uri("/api/providers")
            .insert_header(("X-Agent-Id", "test-agent"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());

        // Request 2 - Should succeed
        let req = test::TestRequest::get()
            .uri("/api/providers")
            .insert_header(("X-Agent-Id", "test-agent"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());

        // Request 3 - Should fail (Rate Limit Exceeded)
        let req = test::TestRequest::get()
            .uri("/api/providers")
            .insert_header(("X-Agent-Id", "test-agent"))
            .to_request();
        let resp = test::call_service(&app, req).await;

        // This assertion will fail initially
        assert_eq!(
            resp.status(),
            actix_web::http::StatusCode::TOO_MANY_REQUESTS
        );
    }
}
