//! Web-siden (Nord-Sør): `https://apparatr.kode15.app` i lesemodus.
//!
//! Lytteren svarer bare på GET og HEAD, uansett hva gatewayen slipper
//! gjennom, fordi containeren står på `drengr-nett` der andre drenger
//! teknisk når den. Styring av enheter hører ikke hjemme her.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};

use crate::register::{Enhet, Register};

const CSS: &str = include_str!("../web/kode15.css");
const LOGO: &[u8] = include_bytes!("../web/kode15-app-logo.png");
const IKON: &[u8] = include_bytes!("../web/kode15-kvadrat.jpg");

pub fn ruter(register: Arc<Register>) -> Router {
    Router::new()
        .route("/", get(forside))
        .route("/healthz", get(|| async { "ok" }))
        .route("/api/enheter", get(enheter))
        .route("/kode15.css", get(|| async { ([(header::CONTENT_TYPE, "text/css")], CSS) }))
        .route("/kode15-app-logo.png", get(|| async { ([(header::CONTENT_TYPE, "image/png")], LOGO) }))
        .route("/favicon.jpg", get(|| async { ([(header::CONTENT_TYPE, "image/jpeg")], IKON) }))
        .with_state(register)
}

async fn enheter(State(register): State<Arc<Register>>) -> Response {
    match register.enheter() {
        Ok(e) => Json(e).into_response(),
        Err(feil) => intern_feil(feil),
    }
}

async fn forside(State(register): State<Arc<Register>>) -> Response {
    match register.enheter() {
        Ok(e) => Html(side(&e)).into_response(),
        Err(feil) => intern_feil(feil),
    }
}

fn intern_feil(feil: anyhow::Error) -> Response {
    tracing::error!("registeret: {feil:#}");
    (StatusCode::INTERNAL_SERVER_ERROR, "registeret svarer ikke").into_response()
}

fn side(enheter: &[Enhet]) -> String {
    let innhold = if enheter.is_empty() {
        "<p>Registeret er tomt. Kjente enheter og discovery på kontor-wifi-en kommer i etappe 1.</p>"
            .to_string()
    } else {
        let rader: String = enheter
            .iter()
            .map(|e| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc(&e.navn),
                    esc(&e.slag),
                    esc(&e.adresse),
                    esc(e.drengr.as_deref().unwrap_or("—")),
                )
            })
            .collect();
        format!(
            "<table class=\"enheter\"><thead><tr><th>Navn</th><th>Slag</th><th>Adresse</th><th>Drengr</th></tr></thead><tbody>{rader}</tbody></table>"
        )
    };
    format!(
        r#"<!doctype html>
<html lang="nb">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>apparatr – fysiske enheter</title>
<link rel="icon" href="favicon.jpg">
<link rel="stylesheet" href="kode15.css">
<style>
  main {{ max-width: 960px; margin: 0 auto; padding: 32px 20px; }}
  .enheter {{ width: 100%; border-collapse: collapse; }}
  .enheter th, .enheter td {{ text-align: left; padding: 8px 12px; border-bottom: 1px solid var(--k15-linje); }}
  .enheter th {{ color: var(--k15-blaagraa-mork); font-weight: 500; }}
  .enheter td {{ color: var(--k15-tekst); }}
</style>
</head>
<body class="k15-page">
<header class="k15-header"><img class="k15-logo" src="kode15-app-logo.png" alt="KODE15.app"></header>
<main>
  <p class="k15-kicker">apparatr</p>
  <h1>Fysiske enheter</h1>
  <p>Shelly, Modbus-enheter og Mill på kontor-wifi-en. Andre drenger når dem gjennom apparatr.</p>
  <section class="k15-card">
    <h2>Registeret</h2>
    {innhold}
  </section>
</main>
</body>
</html>
"#
    )
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tester {
    use super::*;
    use axum::body::Body;
    use axum::http::{Method, Request};
    use tower::ServiceExt;

    fn app() -> Router {
        ruter(Arc::new(Register::i_minnet().unwrap()))
    }

    async fn kall(metode: Method, sti: &str) -> StatusCode {
        let req = Request::builder().method(metode).uri(sti).body(Body::empty()).unwrap();
        app().oneshot(req).await.unwrap().status()
    }

    #[tokio::test]
    async fn lesende_kall_svarer() {
        for sti in ["/", "/healthz", "/api/enheter", "/kode15.css"] {
            assert_eq!(kall(Method::GET, sti).await, StatusCode::OK, "{sti}");
            assert_eq!(kall(Method::HEAD, sti).await, StatusCode::OK, "{sti}");
        }
    }

    #[tokio::test]
    async fn skrivende_kall_avvises() {
        for metode in [Method::POST, Method::PUT, Method::DELETE, Method::PATCH] {
            assert_eq!(kall(metode.clone(), "/api/enheter").await, StatusCode::METHOD_NOT_ALLOWED, "{metode}");
        }
    }

    #[test]
    fn navn_escapes() {
        let e = Enhet {
            id: 1,
            navn: "<script>".into(),
            slag: "shelly".into(),
            adresse: "10.10.0.14".into(),
            mac: None,
            drengr: None,
            opprettet: String::new(),
        };
        let html = side(&[e]);
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
    }
}
