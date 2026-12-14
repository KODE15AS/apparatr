//! Øst-Vest-API-et: `http://apparatr.rutr.kode15.app` → `apparatr:8112`.
//!
//! Alt unntatt `GET /healthz` krever `Authorization: Bearer <token>`.
//! Uten levert token avvises alt, slik at en manglende hemmelighet aldri
//! åpner API-et.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{header, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};

use crate::register::Register;

#[derive(Clone)]
struct Tilstand {
    register: Arc<Register>,
    token: Option<Arc<str>>,
}

pub fn ruter(register: Arc<Register>, token: Option<String>) -> Router {
    let tilstand = Tilstand { register, token: token.map(Into::into) };
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/api/enheter", get(enheter))
        .layer(middleware::from_fn_with_state(tilstand.clone(), krev_token))
        .with_state(tilstand)
}

async fn krev_token(State(t): State<Tilstand>, req: Request, neste: Next) -> Response {
    let apen = req.uri().path() == "/healthz" && matches!(*req.method(), Method::GET | Method::HEAD);
    if apen {
        return neste.run(req).await;
    }
    let Some(forventet) = t.token.as_deref() else {
        return (StatusCode::SERVICE_UNAVAILABLE, "API-tokenet er ikke levert").into_response();
    };
    let gitt = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    match gitt {
        Some(g) if lik(g.as_bytes(), forventet.as_bytes()) => neste.run(req).await,
        _ => (StatusCode::UNAUTHORIZED, [(header::WWW_AUTHENTICATE, "Bearer")], "krever token").into_response(),
    }
}

/// Sammenligner uten å avsløre hvor langt inn tokenene er like.
fn lik(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

async fn enheter(State(t): State<Tilstand>) -> Response {
    match t.register.enheter() {
        Ok(e) => Json(e).into_response(),
        Err(feil) => {
            tracing::error!("registeret: {feil:#}");
            (StatusCode::INTERNAL_SERVER_ERROR, "registeret svarer ikke").into_response()
        }
    }
}

#[cfg(test)]
mod tester {
    use super::*;
    use axum::body::Body;
    use tower::ServiceExt;

    fn app(token: Option<&str>) -> Router {
        ruter(Arc::new(Register::i_minnet().unwrap()), token.map(String::from))
    }

    async fn kall(app: Router, metode: Method, sti: &str, token: Option<&str>) -> StatusCode {
        let mut req = Request::builder().method(metode).uri(sti);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        app.oneshot(req.body(Body::empty()).unwrap()).await.unwrap().status()
    }

    #[tokio::test]
    async fn healthz_er_apen() {
        assert_eq!(kall(app(Some("hemmelig")), Method::GET, "/healthz", None).await, StatusCode::OK);
        assert_eq!(kall(app(None), Method::GET, "/healthz", None).await, StatusCode::OK);
    }

    #[tokio::test]
    async fn alt_annet_krever_token() {
        let a = || app(Some("hemmelig"));
        assert_eq!(kall(a(), Method::GET, "/api/enheter", None).await, StatusCode::UNAUTHORIZED);
        assert_eq!(kall(a(), Method::GET, "/api/enheter", Some("feil")).await, StatusCode::UNAUTHORIZED);
        assert_eq!(kall(a(), Method::POST, "/healthz", None).await, StatusCode::UNAUTHORIZED);
        assert_eq!(kall(a(), Method::GET, "/finnes-ikke", None).await, StatusCode::UNAUTHORIZED);
        assert_eq!(kall(a(), Method::GET, "/api/enheter", Some("hemmelig")).await, StatusCode::OK);
        assert_eq!(kall(a(), Method::GET, "/finnes-ikke", Some("hemmelig")).await, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn uten_levert_token_avvises_alt() {
        assert_eq!(
            kall(app(None), Method::GET, "/api/enheter", Some("hva-som-helst")).await,
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[test]
    fn sammenligning() {
        assert!(lik(b"abc", b"abc"));
        assert!(!lik(b"abc", b"abd"));
        assert!(!lik(b"abc", b"abcd"));
    }
}
