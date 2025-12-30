mod prime;
mod cache;
mod worker;
mod api;

use cache::PrimeCache;
use worker::WorkerPool;
use api::{create_router, AppState};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "prime_service=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting Prime Number Service...");

    let cache = PrimeCache::new();
    
    let cpu_count = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    
    let initial_mining_threads = (cpu_count * 2) / 3;
    let initial_search_threads = cpu_count - initial_mining_threads;
    
    tracing::info!(
        "Initializing worker pool with {} mining threads and {} search threads (total CPUs: {})",
        initial_mining_threads,
        initial_search_threads,
        cpu_count
    );

    let worker_pool = WorkerPool::new(cache, initial_mining_threads, initial_search_threads);

    let state = AppState {
        worker_pool: worker_pool.clone(),
    };

    let app = create_router(state);

    let addr = "0.0.0.0:3000";
    tracing::info!("Server listening on http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");

    tracing::info!("Prime Number Service is ready!");
    tracing::info!("");
    tracing::info!("========================================");
    tracing::info!("  服务地址: http://localhost:3000");
    tracing::info!("========================================");
    tracing::info!("");
    tracing::info!("API 端点 (可直接在浏览器中访问):");
    tracing::info!("  1. 服务信息:     http://localhost:3000/");
    tracing::info!("  2. 检查质数:     http://localhost:3000/check?n=97");
    tracing::info!("  3. 获取下一质数: http://localhost:3000/next?n=1000");
    tracing::info!("  4. 系统统计:     http://localhost:3000/stats");
    tracing::info!("  5. 健康检查:     http://localhost:3000/health");


    axum::serve(listener, app)
        .await
        .expect("Server failed");
}
