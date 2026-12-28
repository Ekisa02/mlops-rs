use mlops_rs::api::server::run_server;
use tracing_subscriber;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();
    run_server("127.0.0.1:8080").await
}
