use isitrustyet::{
    catalog::Catalog,
    config::Config,
    web::{App, router},
};
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "isitrustyet=info,tower_http=info".into()),
        )
        .init();
    let config = Config::load()?;
    let catalog = std::sync::Arc::new(Catalog::load(std::path::Path::new(&config.data_dir))?);
    let listener = tokio::net::TcpListener::bind(&config.bind).await?;
    tracing::info!(address=%config.bind,records=catalog.records.len(),"observatory ready");
    axum::serve(listener, router(App { catalog, config }))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}
async fn shutdown() {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("signal handler");
        tokio::select! { _=tokio::signal::ctrl_c()=>{}, _=term.recv()=>{} }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}
