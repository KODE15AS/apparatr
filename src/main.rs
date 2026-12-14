mod api;
mod register;
mod web;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};

fn env_port(navn: &str, standard: u16) -> Result<u16> {
    match std::env::var(navn) {
        Ok(v) => v.parse().with_context(|| format!("{navn}={v} er ikke en port")),
        Err(_) => Ok(standard),
    }
}

/// Leser `<NAVN>_FIL` (Bitvordr-leveranse montert som compose-secret),
/// ellers `<NAVN>` fra miljøet. Tom verdi regnes som ikke levert.
fn hemmelighet(navn: &str) -> Result<Option<String>> {
    let verdi = match std::env::var(format!("{navn}_FIL")) {
        Ok(fil) => std::fs::read_to_string(&fil).with_context(|| format!("kan ikke lese {navn}_FIL"))?,
        Err(_) => std::env::var(navn).unwrap_or_default(),
    };
    let verdi = verdi.trim().to_string();
    Ok((!verdi.is_empty()).then_some(verdi))
}

/// Helsesjekken i compose: containeren har verken curl eller wget.
fn helse(port: u16) -> Result<()> {
    let mut s = TcpStream::connect(("127.0.0.1", port))?;
    s.set_read_timeout(Some(Duration::from_secs(3)))?;
    s.write_all(b"GET /healthz HTTP/1.0\r\nHost: localhost\r\n\r\n")?;
    let mut svar = String::new();
    s.read_to_string(&mut svar)?;
    anyhow::ensure!(svar.starts_with("HTTP/1.0 200") || svar.starts_with("HTTP/1.1 200"), "healthz svarte ikke 200");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let web_port = env_port("WEB_PORT", 8111)?;
    let api_port = env_port("API_PORT", 8112)?;

    if std::env::args().nth(1).as_deref() == Some("helse") {
        return helse(web_port);
    }

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let db_sti = PathBuf::from(std::env::var("DB_STI").unwrap_or_else(|_| "/data/apparatr.db".into()));
    let register = Arc::new(register::Register::apne(&db_sti)?);
    let token = hemmelighet("APPARATR_API_TOKEN")?;
    if token.is_none() {
        tracing::warn!("APPARATR_API_TOKEN er ikke levert; Øst-Vest-API-et avviser alt unntatt /healthz");
    }

    let web = tokio::net::TcpListener::bind(("0.0.0.0", web_port)).await?;
    let api = tokio::net::TcpListener::bind(("0.0.0.0", api_port)).await?;
    tracing::info!("web-siden på :{web_port}, Øst-Vest-API-et på :{api_port}, register {}", db_sti.display());

    tokio::try_join!(
        axum::serve(web, web::ruter(register.clone())),
        axum::serve(api, api::ruter(register, token)),
    )?;
    Ok(())
}
