use std::sync::{Arc, Mutex};

use anyhow::Result;
use embedded_svc::http::Headers;
use esp_idf_svc::http::server::{Configuration, EspHttpConnection, EspHttpServer, Request};
use esp_idf_svc::http::Method;
use esp_idf_svc::io::Write;

use crate::query::Query;
use crate::state::State;
use crate::ota;

const CALIBRATION_PAGE: &str = include_str!("calibration.html");
const MAX_DRAWING_BYTES: usize = 120_000;
const CORS: [(&str, &str); 2] = [("Access-Control-Allow-Origin", "*"), ("Cache-Control", "no-store")];

type Shared = Arc<Mutex<State>>;
type Req<'a, 'b> = Request<&'a mut EspHttpConnection<'b>>;

pub fn start(state: &Shared) -> Result<EspHttpServer<'static>> {
    let mut server = EspHttpServer::new(&Configuration { stack_size: 16384, ..Default::default() })?;
    server.fn_handler("/", Method::Get, |req| -> Result<()> {
        req.into_response(200, None, &[("Content-Type", "text/html; charset=utf-8")])?.write_all(CALIBRATION_PAGE.as_bytes())?;
        Ok(())
    })?;
    let shared = state.clone();
    server.fn_handler("/api", Method::Get, move |req| -> Result<()> {
        let query = Query::parse(req.uri());
        let result = {
            let mut st = shared.lock().unwrap();
            st.apply(&query).map(|()| st.json())
        };
        send_json(req, result)
    })?;
    let shared = state.clone();
    server.fn_handler("/api/draw", Method::Post, move |mut req| -> Result<()> {
        let len = req.content_len().unwrap_or(0) as usize;
        let result = if len == 0 || len > MAX_DRAWING_BYTES {
            Err("the drawing is empty or too big".to_string())
        } else {
            let text = read_text(&mut req, len)?;
            let mut st = shared.lock().unwrap();
            st.start_drawing(&text).map(|()| st.json())
        };
        send_json(req, result)
    })?;
    let shared = state.clone();
    server.fn_handler("/api/ota", Method::Post, move |mut req| -> Result<()> {
        let len = req.content_len().unwrap_or(0) as usize;
        let result = stop_servos_for_update(&shared).and_then(|()| ota::write_image(&mut req, len));
        let updated = result.is_ok();
        send_json(req, result.map(|()| r#"{"ok":"updated, restarting"}"#.to_string()))?;
        if updated {
            shared.lock().unwrap().restart = true;
        }
        Ok(())
    })?;
    Ok(server)
}

fn stop_servos_for_update(state: &Shared) -> Result<(), String> {
    let mut st = state.lock().unwrap();
    st.ensure_idle()?;
    st.enabled = false;
    Ok(())
}

fn read_text(req: &mut Req, len: usize) -> Result<String> {
    let mut body = vec![0u8; len];
    let mut received = 0;
    while received < len {
        let n = req.read(&mut body[received..])?;
        if n == 0 {
            break;
        }
        received += n;
    }
    Ok(String::from_utf8_lossy(&body[..received]).into_owned())
}

fn send_json(req: Req, result: Result<String, String>) -> Result<()> {
    let (code, body) = match result {
        Ok(json) => (200, json),
        Err(e) => (400, format!(r#"{{"error":"{e}"}}"#)),
    };
    send(req, code, Some("application/json"), body.as_bytes())
}

fn send(req: Req, code: u16, content_type: Option<&str>, body: &[u8]) -> Result<()> {
    let mut headers = Vec::with_capacity(3);
    if let Some(content_type) = content_type {
        headers.push(("Content-Type", content_type));
    }
    headers.extend_from_slice(&CORS);
    req.into_response(code, None, &headers)?.write_all(body)?;
    Ok(())
}
