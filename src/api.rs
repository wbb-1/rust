use axum::{
    extract::{Query, State},
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::worker::WorkerPool;

#[derive(Clone)]
pub struct AppState {
    pub worker_pool: Arc<WorkerPool>,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/check", get(check_prime))
        .route("/next", get(get_next_prime))
        .route("/stats", get(get_stats))
        .route("/health", get(health_check))
        .with_state(state)
}

async fn root() -> impl IntoResponse {
    Json(serde_json::json!({
        "service": "Prime Number Service",
        "version": "1.0.0",
        "endpoints": {
            "/check?n=<number>": "Check if a number is prime",
            "/next?n=<number>": "Get the next prime number >= n",
            "/stats": "Get service statistics",
            "/health": "Health check"
        }
    }))
}

#[derive(Deserialize)]
struct PrimeQuery {
    n: u64,
}

#[derive(Serialize)]
struct CheckResponse {
    number: u64,
    is_prime: bool,
    cached: bool,
}

#[derive(Serialize)]
struct NextPrimeResponse {
    input: u64,
    next_prime: u64,
    cached: bool,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

async fn check_prime(
    State(state): State<AppState>,
    Query(params): Query<PrimeQuery>,
) -> impl IntoResponse {
    let n = params.n;
    
    let cached = state.worker_pool.cache.is_prime_cached(n).is_some();
    let is_prime = state.worker_pool.check_prime(n);
    
    Json(CheckResponse {
        number: n,
        is_prime,
        cached,
    })
}

async fn get_next_prime(
    State(state): State<AppState>,
    Query(params): Query<PrimeQuery>,
) -> impl IntoResponse {
    let n = params.n;
    
    let cached = state.worker_pool.cache.find_next_prime_in_cache(n).is_some();
    let next_prime = state.worker_pool.get_next_prime(n);
    
    Json(NextPrimeResponse {
        input: n,
        next_prime,
        cached,
    })
}

async fn get_stats(State(state): State<AppState>) -> impl IntoResponse {
    let stats = state.worker_pool.get_stats();
    Json(stats)
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

mod chrono {
    use std::time::{SystemTime, UNIX_EPOCH};
    
    pub struct Utc;
    
    impl Utc {
        pub fn now() -> DateTime {
            DateTime {
                timestamp: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            }
        }
    }
    
    pub struct DateTime {
        timestamp: u64,
    }
    
    impl DateTime {
        pub fn to_rfc3339(&self) -> String {
            format!("timestamp_{}", self.timestamp)
        }
    }
}
