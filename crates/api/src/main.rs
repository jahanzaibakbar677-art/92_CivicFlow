use anyhow::{bail, Context};
use civicflow_api::{config::Config, jobs, routes, seed, state::AppState, MIGRATOR};
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tokio::{net::TcpListener, sync::watch};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let command = std::env::args().nth(1).unwrap_or_else(|| "serve".into());
    if command == "openapi" {
        println!("{}", routes::openapi().to_pretty_json()?);
        return Ok(());
    }
    if !["serve", "migrate", "seed", "create-admin"].contains(&command.as_str()) {
        bail!("unknown command {command}; use serve, migrate, seed, create-admin or openapi");
    }

    let config = Config::from_env()?;
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into());
    let logs = tracing_subscriber::fmt().with_env_filter(filter);
    if config.log_json {
        logs.json().init();
    } else {
        logs.init();
    }

    let db = PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
        .context("cannot connect to PostgreSQL")?;
    if command != "serve" || config.run_migrations {
        MIGRATOR.run(&db).await.context("migration failed")?;
    }
    match command.as_str() {
        "migrate" => tracing::info!("migrations applied"),
        "seed" => {
            if config.production {
                bail!("demo data cannot be seeded when APP_ENV=production");
            }
            let password = std::env::var("SEED_PASSWORD").context("SEED_PASSWORD is required")?;
            seed::demo(&db, password).await?;
        }
        "create-admin" => {
            let email = std::env::var("ADMIN_EMAIL").context("ADMIN_EMAIL is required")?;
            let password = std::env::var("ADMIN_PASSWORD").context("ADMIN_PASSWORD is required")?;
            seed::platform_admin(&db, &email, password).await?;
        }
        _ => serve(AppState::new(db, config)).await?,
    }
    Ok(())
}

async fn serve(state: AppState) -> anyhow::Result<()> {
    let (stop, stopped) = watch::channel(false);
    let worker = jobs::spawn_escalation(state.clone(), stopped);
    let listener = TcpListener::bind(state.config.bind_addr).await?;
    tracing::info!(address = %state.config.bind_addr, "listening");
    let pool = state.db.clone();
    axum::serve(listener, routes::build(state)).with_graceful_shutdown(shutdown_signal()).await?;
    stop.send(true).ok();
    if let Some(worker) = worker {
        worker.await.ok();
    }
    pool.close().await;
    tracing::info!("shutdown complete");
    Ok(())
}

async fn shutdown_signal() {
    let interrupt = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for Ctrl+C");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
