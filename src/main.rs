mod api;
mod auth;
mod config;
mod db;
mod error;
mod llm;
mod orchestrator;
mod rules;
mod sie;
mod whatsapp;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    extract::{DefaultBodyLimit, State},
    http::{
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
        Method,
    },
    routing::{get, patch, post},
    Json, Router,
};
use serde_json::{json, Value};
use sqlx::SqlitePool;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{config::AppConfig, llm::client::LlmClient, sie::client::SieClient};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: SqlitePool,
    pub sie: SieClient,
    pub llm: LlmClient,
    pub whatsapp_allowed: Arc<tokio::sync::RwLock<Vec<String>>>,
}

#[tokio::main]
async fn main() {
    let config = AppConfig::from_env().expect("Failed to load configuration");

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "yantradesk=info,tower_http=warn".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tokio::fs::create_dir_all(&config.media_storage_dir)
        .await
        .expect("Failed to create media storage directory");

    let db = db::init_pool(&config.database_url)
        .await
        .expect("Failed to initialize database and run migrations");

    db::seed::seed_if_empty(&db)
        .await
        .expect("Failed to seed initial data");

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("Invalid HOST:PORT address");

    let sie = SieClient::new(&config.sie_base_url, &config.sie_api_key);
    let llm = LlmClient::new(&config.llm_base_url, &config.llm_api_key, &config.llm_model);

    // Load any runtime AI model/API overrides persisted in system_settings
    let saved_base = db::repo::get_system_setting(&db, "llm_base_url").await.ok().flatten();
    let saved_model = db::repo::get_system_setting(&db, "llm_model").await.ok().flatten();
    let saved_llm_key = db::repo::get_system_setting(&db, "llm_api_key").await.ok().flatten();
    if saved_base.is_some() || saved_model.is_some() || saved_llm_key.is_some() {
        llm.update_config(saved_base, saved_llm_key, saved_model).await;
    }
    if let Ok(Some(saved_sie_key)) = db::repo::get_system_setting(&db, "sie_api_key").await {
        sie.set_api_key(&saved_sie_key).await;
    }

    // Load runtime WhatsApp outbound whitelist override if configured in system_settings
    let initial_allowed: Vec<String> =
        match db::repo::get_system_setting(&db, "whatsapp_allowed_numbers")
            .await
            .ok()
            .flatten()
        {
            Some(saved_csv) => saved_csv
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            None => config.whatsapp_allowed_numbers.clone(),
        };

    let state = AppState {
        config: Arc::new(config),
        db,
        sie,
        llm,
        whatsapp_allowed: Arc::new(tokio::sync::RwLock::new(initial_allowed)),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE, Method::OPTIONS])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE, ACCEPT]);

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/auth/login", post(auth::login))
        .route("/auth/change-password", post(auth::change_password))
        .route("/settings/status", get(api::audit::get_settings_status))
        .route("/settings/whatsapp-policy", patch(api::audit::update_whatsapp_policy))
        .route(
            "/customers",
            get(api::customers::list_customers).post(api::customers::create_customer),
        )
        .route(
            "/customers/{id}",
            get(api::customers::get_customer).patch(api::customers::update_customer),
        )
        .route(
            "/customers/{id}/assets",
            post(api::customers::create_asset),
        )
        .route("/assets/pm-watchlist", get(api::customers::list_pm_watchlist))
        .route("/assets/{id}/log-pm", post(api::customers::log_asset_pm))
        .route(
            "/contracts",
            get(api::contracts::list_contracts).post(api::contracts::create_digital_amc),
        )
        .route("/contracts/{id}/pdf", get(api::contracts::get_contract_pdf))
        .route("/contracts/ingest", post(api::contracts::ingest_document))
        .route("/tickets", get(api::tickets::list_tickets))
        .route("/tickets/{id}", get(api::tickets::get_ticket_detail))
        .route("/tickets/{id}/messages/{message_id}/photo", get(api::tickets::get_message_photo))
        .route("/tickets/{id}/approve", post(api::tickets::approve_ticket))
        .route("/orchestrator/inbound", post(api::tickets::trigger_inbound))
        .route("/qc/disputes", get(api::audit::list_qc_disputes))
        .route("/qc/{ticket_id}/photo", get(api::audit::get_qc_photo))
        .route("/qc/{ticket_id}/resolve", post(api::audit::resolve_qc_dispute))
        .route("/audit/feed", get(api::audit::get_audit_feed))
        .route("/audit/{ticket_id}", get(api::audit::get_ticket_audit))
        .route(
            "/technicians",
            get(api::audit::list_technicians).post(api::audit::create_technician),
        )
        .route(
            "/technicians/{id}",
            get(api::audit::get_technician_detail).patch(api::audit::update_technician),
        )
        .route(
            "/vendors",
            get(api::audit::list_vendors).post(api::audit::create_vendor),
        )
        .route(
            "/vendors/{id}",
            get(api::audit::get_vendor_detail).patch(api::audit::update_vendor),
        )
        .route(
            "/parts",
            get(api::audit::list_parts).post(api::audit::create_part),
        )
        .route("/purchase-orders", get(api::audit::list_purchase_orders))
        .route(
            "/settings/ai",
            get(api::audit::get_ai_settings).patch(api::audit::update_ai_settings),
        )
        .route(
            "/whatsapp/inbound",
            post(whatsapp::inbound::handle_bridge_inbound),
        )
        .route(
            "/webhooks/whatsapp",
            get(whatsapp::inbound::verify_meta_webhook).post(whatsapp::inbound::handle_meta_webhook),
        )
        .layer(DefaultBodyLimit::max(25 * 1024 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    tracing::info!("YantraDesk server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app)
        .await
        .expect("Server exited with error");
}

async fn health_check(State(state): State<AppState>) -> Json<Value> {
    let db_ok = sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&state.db)
        .await
        .is_ok();
    let customers: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM customers")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);
    let assets: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assets")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);
    let parts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM parts_catalog")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);

    Json(json!({
        "status": if db_ok { "ok" } else { "degraded" },
        "service": "yantradesk",
        "database": db_ok,
        "seeded": {
            "customers": customers,
            "assets": assets,
            "parts": parts,
        }
    }))
}
