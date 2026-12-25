//! Loopback Streamable HTTP MCP bridge for ACP CLI agents.
//!
//! Exposes Atoma's `AcpToolHost` (built once in the runner from `RuntimeTools`) over
//! a single ephemeral `127.0.0.1:0` HTTP/1.1 listener secured with a per-run CSPRNG
//! Bearer token. Each external tool server gets its own `/mcp/s/<server>` path so
//! ACP clients advertise `mcp__<server>__<tool>` cleanly with zero double-prefixing,
//! while built-in skills live at `/mcp/builtin`.

use crate::domain::ports::{AcpExposedTool, AcpToolHost};
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinHandle;

const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;
const MCP_PROTOCOL_VERSION: &str = "2025-11-25";

/// One HTTP MCP endpoint registered with an ACP session.
#[derive(Debug, Clone)]
pub struct BridgeEndpoint {
    #[cfg(test)]
    pub server_name: Option<String>,
    pub display_name: String,
    pub url: String,
    /// Names this endpoint advertises its tools under.
    pub tool_names: Vec<String>,
}

#[derive(Clone)]
struct RouteEntry {
    server_label: String,
    tool_list_json: Value,
    canonical_by_advertised: HashMap<String, String>,
}

struct BridgeShared {
    token: String,
    expected_port: u16,
    routes: HashMap<String, RouteEntry>,
    host: Arc<dyn AcpToolHost>,
    in_flight: AtomicUsize,
}

/// Running loopback Streamable HTTP MCP bridge.
pub struct McpHttpBridge {
    token: String,
    endpoints: Vec<BridgeEndpoint>,
    shutdown_tx: watch::Sender<bool>,
    accept_task: Option<JoinHandle<()>>,
    conn_tasks: Arc<Mutex<HashMap<u64, JoinHandle<()>>>>,
}

impl McpHttpBridge {
    /// Bind `127.0.0.1:0`, generate an ephemeral Bearer token, and start serving
    /// `/mcp/builtin` and `/mcp/s/<server>` routes from `host`.
    pub async fn start(host: Arc<dyn AcpToolHost>) -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .context("Failed to bind loopback HTTP MCP bridge")?;
        let addr = listener.local_addr()?;
        let token = generate_bearer_token()?;

        let servers = host.servers();
        let taken_names: HashSet<String> = servers
            .iter()
            .filter_map(|s| s.server_name.clone())
            .collect();

        let mut routes = HashMap::new();
        let mut endpoints = Vec::new();

        for server in servers {
            let (path, display_name) = match &server.server_name {
                None => {
                    let name = unique_builtin_display_name(&taken_names);
                    ("/mcp/builtin".to_string(), name)
                }
                Some(name) => (
                    format!("/mcp/s/{}", percent_encode_segment(name)),
                    name.clone(),
                ),
            };
            let entry = build_route_entry(&display_name, &server.tools);
            routes.insert(path.clone(), entry);
            let tool_names = server
                .tools
                .iter()
                .map(|tool| tool.advertised_name.clone())
                .collect();
            endpoints.push(BridgeEndpoint {
                #[cfg(test)]
                server_name: server.server_name,
                display_name,
                url: format!("http://127.0.0.1:{}{}", addr.port(), path),
                tool_names,
            });
        }

        let shared = Arc::new(BridgeShared {
            token: token.clone(),
            expected_port: addr.port(),
            routes,
            host,
            in_flight: AtomicUsize::new(0),
        });

        let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
        let conn_tasks = Arc::new(Mutex::new(HashMap::new()));
        let conn_tasks_bg = conn_tasks.clone();
        let next_conn_id = Arc::new(AtomicU64::new(1));

        let accept_task = tokio::spawn(async move {
            loop {
                tokio::select! {
                    biased;
                    changed = shutdown_rx.changed() => {
                        if changed.is_err() || *shutdown_rx.borrow() {
                            break;
                        }
                    }
                    accepted = listener.accept() => {
                        match accepted {
                            Ok((stream, _peer)) => {
                                let conn_id = next_conn_id.fetch_add(1, Ordering::Relaxed);
                                let shared = shared.clone();
                                let mut conn_shutdown = shutdown_rx.clone();
                                let tasks_ref = conn_tasks_bg.clone();
                                let handle = tokio::spawn(async move {
                                    serve_connection(stream, shared, &mut conn_shutdown).await;
                                    if let Ok(mut map) = tasks_ref.lock() {
                                        map.remove(&conn_id);
                                    }
                                });
                                if let Ok(mut map) = conn_tasks_bg.lock() {
                                    map.insert(conn_id, handle);
                                }
                            }
                            Err(err) => {
                                tracing::debug!("MCP bridge accept error: {}", err);
                                break;
                            }
                        }
                    }
                }
            }
        });

        Ok(Self {
            token,
            endpoints,
            shutdown_tx,
            accept_task: Some(accept_task),
            conn_tasks,
        })
    }

    pub fn bearer_token(&self) -> &str {
        &self.token
    }

    pub fn endpoints(&self) -> &[BridgeEndpoint] {
        &self.endpoints
    }

    /// Stop accepting new requests and abort/join all active connection tasks so
    /// shared `AcpToolHost` references are released before state extraction.
    pub async fn shutdown(mut self) {
        self.stop_inner().await;
    }

    async fn stop_inner(&mut self) {
        let _ = self.shutdown_tx.send(true);
        if let Some(handle) = self.accept_task.take() {
            handle.abort();
            let _ = handle.await;
        }
        let handles: Vec<JoinHandle<()>> = match self.conn_tasks.lock() {
            Ok(mut map) => map.drain().map(|(_, h)| h).collect(),
            Err(_) => Vec::new(),
        };
        for handle in handles {
            handle.abort();
            let _ = handle.await;
        }
    }
}

impl Drop for McpHttpBridge {
    fn drop(&mut self) {
        let _ = self.shutdown_tx.send(true);
        if let Some(handle) = self.accept_task.take() {
            handle.abort();
        }
        if let Ok(mut map) = self.conn_tasks.lock() {
            for (_, handle) in map.drain() {
                handle.abort();
            }
        }
    }
}

/// The display name the built-in server is advertised under. It avoids the `atoma` stem
/// on purpose: the model copies this name into its tool calls, and the `atoma`/`atomaton`
/// names it sees elsewhere were measured being mixed up with it.
fn unique_builtin_display_name(taken: &HashSet<String>) -> String {
    if !taken.contains("builtin") {
        return "builtin".to_string();
    }
    let mut candidate = "builtin_skills".to_string();
    let mut suffix = 2usize;
    while taken.contains(&candidate) {
        candidate = format!("builtin_skills_{suffix}");
        suffix += 1;
    }
    candidate
}

fn build_route_entry(label: &str, tools: &[AcpExposedTool]) -> RouteEntry {
    let mut list = Vec::with_capacity(tools.len());
    let mut canonical_by_advertised = HashMap::with_capacity(tools.len());
    for tool in tools {
        canonical_by_advertised.insert(tool.advertised_name.clone(), tool.canonical_name.clone());
        list.push(json!({
            "name": tool.advertised_name,
            "description": tool.description,
            "inputSchema": tool.input_schema,
        }));
    }
    RouteEntry {
        server_label: label.to_string(),
        tool_list_json: json!({ "tools": list }),
        canonical_by_advertised,
    }
}

fn generate_bearer_token() -> Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("CSPRNG failed: {e}"))?;
    let mut hex = String::with_capacity(6 + bytes.len() * 2);
    hex.push_str("atoma-");
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok(hex)
}

fn percent_encode_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            out.push(*b as char);
        } else {
            use std::fmt::Write;
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

struct ParsedRequest {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
    close_requested: bool,
}

async fn read_http_request<R: AsyncRead + Unpin>(
    reader: &mut BufReader<R>,
) -> std::result::Result<Option<ParsedRequest>, (&'static str, &'static str)> {
    let mut request_line = String::new();
    match reader.read_line(&mut request_line).await {
        Ok(0) | Err(_) => return Ok(None),
        Ok(_) => {}
    }
    let line = request_line.trim_end_matches(['\r', '\n']);
    if line.is_empty() {
        return Ok(None);
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("");
    let path = target.split('?').next().unwrap_or(target).to_string();

    let mut headers = HashMap::new();
    let mut total_header_bytes = request_line.len();
    loop {
        let mut hline = String::new();
        let n = reader
            .read_line(&mut hline)
            .await
            .map_err(|_| ("400 Bad Request", "malformed headers"))?;
        if n == 0 {
            return Err(("400 Bad Request", "unexpected EOF in headers"));
        }
        total_header_bytes += n;
        if total_header_bytes > 64 * 1024 {
            return Err(("431 Request Header Fields Too Large", "headers too large"));
        }
        let trimmed = hline.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let close_requested = headers
        .get("connection")
        .is_some_and(|v| v.to_ascii_lowercase().contains("close"));

    let is_chunked = headers
        .get("transfer-encoding")
        .is_some_and(|v| v.to_ascii_lowercase().contains("chunked"));

    let body = if is_chunked {
        read_chunked_body(reader).await?
    } else if let Some(len_str) = headers.get("content-length") {
        let len: usize = len_str
            .parse()
            .map_err(|_| ("400 Bad Request", "invalid content-length"))?;
        if len > MAX_BODY_BYTES {
            return Err(("413 Payload Too Large", "body exceeds limit"));
        }
        let mut buf = vec![0u8; len];
        reader
            .read_exact(&mut buf)
            .await
            .map_err(|_| ("400 Bad Request", "truncated body"))?;
        buf
    } else {
        Vec::new()
    };

    Ok(Some(ParsedRequest {
        method,
        path,
        headers,
        body,
        close_requested,
    }))
}

async fn read_chunked_body<R: AsyncRead + Unpin>(
    reader: &mut BufReader<R>,
) -> std::result::Result<Vec<u8>, (&'static str, &'static str)> {
    let mut out = Vec::new();
    loop {
        let mut size_line = String::new();
        let n = reader
            .read_line(&mut size_line)
            .await
            .map_err(|_| ("400 Bad Request", "invalid chunk header"))?;
        if n == 0 {
            return Err(("400 Bad Request", "unexpected EOF in chunked body"));
        }
        let hex_len = size_line.trim().split(';').next().unwrap_or("").trim();
        let chunk_len = usize::from_str_radix(hex_len, 16)
            .map_err(|_| ("400 Bad Request", "invalid chunk size"))?;
        if chunk_len == 0 {
            // Drain trailer lines up to the empty line.
            loop {
                let mut trailer = String::new();
                if reader.read_line(&mut trailer).await.unwrap_or(0) == 0 {
                    break;
                }
                if trailer.trim_end_matches(['\r', '\n']).is_empty() {
                    break;
                }
            }
            return Ok(out);
        }
        if out.len().saturating_add(chunk_len) > MAX_BODY_BYTES {
            return Err(("413 Payload Too Large", "chunked body exceeds limit"));
        }
        let start = out.len();
        out.resize(start + chunk_len, 0);
        reader
            .read_exact(&mut out[start..])
            .await
            .map_err(|_| ("400 Bad Request", "truncated chunk data"))?;
        let mut crlf = [0u8; 2];
        let _ = reader.read_exact(&mut crlf).await;
    }
}

async fn write_http_response(
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    status: &str,
    extra_headers: &[(&str, &str)],
    content_type: Option<&str>,
    body: &[u8],
) -> std::io::Result<()> {
    let mut head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\n", body.len());
    if let Some(ct) = content_type {
        head.push_str(&format!("Content-Type: {ct}\r\n"));
    }
    for (k, v) in extra_headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    writer.write_all(head.as_bytes()).await?;
    if !body.is_empty() {
        writer.write_all(body).await?;
    }
    writer.flush().await
}

struct InFlightGuard {
    counter: Option<Arc<BridgeShared>>,
}

impl InFlightGuard {
    fn new(shared: Arc<BridgeShared>) -> Self {
        shared.in_flight.fetch_add(1, Ordering::AcqRel);
        Self {
            counter: Some(shared),
        }
    }

    /// Release after the HTTP response is safely flushed to the socket.
    fn finish_after_flush(mut self) {
        if let Some(shared) = self.counter.take() {
            let remaining = shared.in_flight.fetch_sub(1, Ordering::AcqRel) - 1;
            shared.host.on_response_flushed(remaining);
        }
    }
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        if let Some(shared) = self.counter.take() {
            let remaining = shared.in_flight.fetch_sub(1, Ordering::AcqRel) - 1;
            shared.host.on_response_flushed(remaining);
        }
    }
}

async fn serve_connection(
    stream: TcpStream,
    shared: Arc<BridgeShared>,
    shutdown_rx: &mut watch::Receiver<bool>,
) {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);

    loop {
        let req = tokio::select! {
            biased;
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
                continue;
            }
            res = read_http_request(&mut reader) => match res {
                Ok(Some(req)) => req,
                Ok(None) => break,
                Err((status, msg)) => {
                    let _ = write_http_response(
                        &mut write_half,
                        status,
                        &[("Connection", "close")],
                        Some("text/plain"),
                        msg.as_bytes(),
                    ).await;
                    break;
                }
            }
        };

        // 1. Validate Host header against loopback address.
        if let Some(host) = req.headers.get("host") {
            let ok = host == &format!("127.0.0.1:{}", shared.expected_port)
                || host == &format!("localhost:{}", shared.expected_port)
                || host == "127.0.0.1"
                || host == "localhost";
            if !ok {
                let _ = write_http_response(
                    &mut write_half,
                    "403 Forbidden",
                    &[("Connection", "close")],
                    Some("text/plain"),
                    b"forbidden host",
                )
                .await;
                break;
            }
        }

        // 2. Validate Bearer token using constant-time comparison.
        let authorized = req
            .headers
            .get("authorization")
            .and_then(|val| {
                val.strip_prefix("Bearer ")
                    .or_else(|| val.strip_prefix("bearer "))
            })
            .is_some_and(|presented| {
                constant_time_eq(presented.as_bytes(), shared.token.as_bytes())
            });
        if !authorized {
            let _ = write_http_response(
                &mut write_half,
                "401 Unauthorized",
                &[("Connection", "close")],
                Some("text/plain"),
                b"unauthorized",
            )
            .await;
            break;
        }

        // 3. Validate MCP route.
        let Some(route) = shared.routes.get(&req.path) else {
            let _ = write_http_response(
                &mut write_half,
                "404 Not Found",
                &[],
                Some("text/plain"),
                b"unknown mcp endpoint",
            )
            .await;
            if req.close_requested {
                break;
            }
            continue;
        };

        // 4. Method dispatch.
        match req.method.as_str() {
            "GET" => {
                let _ = write_http_response(
                    &mut write_half,
                    "405 Method Not Allowed",
                    &[("Allow", "POST, DELETE")],
                    Some("text/plain"),
                    b"SSE stream not offered; use POST",
                )
                .await;
            }
            "DELETE" => {
                let _ =
                    write_http_response(&mut write_half, "204 No Content", &[], None, b"").await;
            }
            "POST" => {
                handle_jsonrpc_post(&req.body, route, &shared, &mut write_half).await;
            }
            _ => {
                let _ = write_http_response(
                    &mut write_half,
                    "405 Method Not Allowed",
                    &[("Allow", "POST, DELETE")],
                    Some("text/plain"),
                    b"method not allowed",
                )
                .await;
            }
        }

        if req.close_requested {
            break;
        }
    }
}

async fn handle_jsonrpc_post(
    body: &[u8],
    route: &RouteEntry,
    shared: &Arc<BridgeShared>,
    write_half: &mut tokio::net::tcp::OwnedWriteHalf,
) {
    let payload: Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(err) => {
            let resp = json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {err}") }
            });
            let bytes = serde_json::to_vec(&resp).unwrap_or_default();
            let _ =
                write_http_response(write_half, "200 OK", &[], Some("application/json"), &bytes)
                    .await;
            return;
        }
    };

    let id = payload.get("id").cloned();
    let method = payload.get("method").and_then(Value::as_str).unwrap_or("");
    let params = payload.get("params");

    // Notifications have no id (and `notifications/*` expects HTTP 202 empty body).
    let Some(req_id) = id else {
        let _ = write_http_response(write_half, "202 Accepted", &[], None, b"").await;
        return;
    };

    let mut guard_to_flush: Option<InFlightGuard> = None;
    let reply = match method {
        "server/discover" => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "error": { "code": -32601, "message": "server/discover not supported; use initialize" }
        }),
        "initialize" => {
            let requested_version = params
                .and_then(|p| p.get("protocolVersion"))
                .and_then(Value::as_str)
                .unwrap_or(MCP_PROTOCOL_VERSION);
            json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "protocolVersion": requested_version,
                    "capabilities": {
                        "tools": { "listChanged": false }
                    },
                    "serverInfo": {
                        "name": route.server_label,
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            })
        }
        "ping" => json!({ "jsonrpc": "2.0", "id": req_id, "result": {} }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "result": route.tool_list_json
        }),
        "tools/call" => {
            let tool_name = params
                .and_then(|p| p.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let args = params
                .and_then(|p| p.get("arguments"))
                .cloned()
                .unwrap_or_else(|| json!({}));

            let Some(canonical_name) = route.canonical_by_advertised.get(tool_name) else {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "error": {
                        "code": -32602,
                        "message": format!("Unknown tool '{}' on server '{}'", tool_name, route.server_label)
                    }
                });
                let bytes = serde_json::to_vec(&err_resp).unwrap_or_default();
                let _ = write_http_response(
                    write_half,
                    "200 OK",
                    &[],
                    Some("application/json"),
                    &bytes,
                )
                .await;
                return;
            };

            let guard = InFlightGuard::new(shared.clone());
            let result = shared.host.call_tool(canonical_name, &args).await;
            guard_to_flush = Some(guard);

            let mut content_blocks = vec![json!({ "type": "text", "text": result.content })];
            for img in result.images {
                if let (Some(data), Some(mime)) = (
                    img.get("data").and_then(Value::as_str),
                    img.get("mimeType").and_then(Value::as_str),
                ) {
                    content_blocks.push(json!({
                        "type": "image",
                        "data": data,
                        "mimeType": mime
                    }));
                }
            }
            json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "content": content_blocks,
                    "isError": result.is_error
                }
            })
        }
        other => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "error": { "code": -32601, "message": format!("Method not found: {other}") }
        }),
    };

    let bytes = serde_json::to_vec(&reply).unwrap_or_default();
    let _ = write_http_response(write_half, "200 OK", &[], Some("application/json"), &bytes).await;

    // Flush completed strictly before signaling `on_response_flushed` so `session/cancel`
    // can never overtake the HTTP tool response.
    if let Some(guard) = guard_to_flush {
        guard.finish_after_flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ports::{AcpExposedServer, BridgedToolResult};
    use async_trait::async_trait;
    use std::sync::atomic::AtomicBool;

    struct StubHost {
        servers: Vec<AcpExposedServer>,
        flushed_calls: Mutex<Vec<usize>>,
        last_canonical: Mutex<Option<String>>,
        response_first: AtomicBool,
    }

    impl StubHost {
        fn new(servers: Vec<AcpExposedServer>) -> Self {
            Self {
                servers,
                flushed_calls: Mutex::new(Vec::new()),
                last_canonical: Mutex::new(None),
                response_first: AtomicBool::new(false),
            }
        }
    }

    #[async_trait]
    impl AcpToolHost for StubHost {
        fn servers(&self) -> Vec<AcpExposedServer> {
            self.servers.clone()
        }

        async fn call_tool(&self, canonical_name: &str, arguments: &Value) -> BridgedToolResult {
            *self.last_canonical.lock().unwrap() = Some(canonical_name.to_string());
            BridgedToolResult {
                content: format!("called:{canonical_name}:{arguments}"),
                images: Vec::new(),
                is_error: false,
            }
        }

        fn on_response_flushed(&self, in_flight_remaining: usize) {
            self.response_first.store(true, Ordering::SeqCst);
            self.flushed_calls.lock().unwrap().push(in_flight_remaining);
        }
    }

    fn sample_host() -> Arc<StubHost> {
        Arc::new(StubHost::new(vec![
            AcpExposedServer {
                server_name: None,
                tools: vec![AcpExposedTool {
                    advertised_name: "load_skill".into(),
                    canonical_name: "load_skill".into(),
                    description: "Load a skill".into(),
                    input_schema: json!({"type": "object"}),
                }],
            },
            AcpExposedServer {
                server_name: Some("fs".into()),
                tools: vec![AcpExposedTool {
                    advertised_name: "read_file".into(),
                    canonical_name: "fs__read_file".into(),
                    description: "Read file".into(),
                    input_schema: json!({"type": "object"}),
                }],
            },
        ]))
    }

    #[tokio::test]
    async fn enforces_bearer_auth_and_rejects_get_with_405() {
        let host = sample_host();
        let bridge = McpHttpBridge::start(host).await.unwrap();
        let fs_url = bridge
            .endpoints()
            .iter()
            .find(|e| e.server_name.as_deref() == Some("fs"))
            .unwrap()
            .url
            .clone();

        let client = reqwest::Client::new();
        let unauth = client
            .post(&fs_url)
            .json(&json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}))
            .send()
            .await
            .unwrap();
        assert_eq!(unauth.status(), reqwest::StatusCode::UNAUTHORIZED);

        let get_resp = client
            .get(&fs_url)
            .bearer_auth(bridge.bearer_token())
            .send()
            .await
            .unwrap();
        assert_eq!(get_resp.status(), reqwest::StatusCode::METHOD_NOT_ALLOWED);

        bridge.shutdown().await;
    }

    #[tokio::test]
    async fn routes_per_server_without_double_prefix_and_fires_flush_hook() {
        let host = sample_host();
        let bridge = McpHttpBridge::start(host.clone()).await.unwrap();
        let fs_ep = bridge
            .endpoints()
            .iter()
            .find(|e| e.server_name.as_deref() == Some("fs"))
            .unwrap()
            .clone();
        let builtin_ep = bridge
            .endpoints()
            .iter()
            .find(|e| e.server_name.is_none())
            .unwrap()
            .clone();

        assert!(fs_ep.url.ends_with("/mcp/s/fs"));
        assert!(builtin_ep.url.ends_with("/mcp/builtin"));

        let client = reqwest::Client::new();
        // 1. server/discover returns -32601 so ACP clients fall back cleanly.
        let discover: Value = client
            .post(&fs_ep.url)
            .bearer_auth(bridge.bearer_token())
            .json(&json!({"jsonrpc":"2.0","id":1,"method":"server/discover"}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(discover["error"]["code"], -32601);

        // 2. Notification returns 202 Accepted.
        let notif = client
            .post(&fs_ep.url)
            .bearer_auth(bridge.bearer_token())
            .json(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
            .send()
            .await
            .unwrap();
        assert_eq!(notif.status(), reqwest::StatusCode::ACCEPTED);

        // 3. tools/list lists bare `read_file`, not `fs__read_file`.
        let list: Value = client
            .post(&fs_ep.url)
            .bearer_auth(bridge.bearer_token())
            .json(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(list["result"]["tools"][0]["name"], "read_file");

        // 4. tools/call translates back to `fs__read_file` and calls on_response_flushed.
        let call: Value = client
            .post(&fs_ep.url)
            .bearer_auth(bridge.bearer_token())
            .json(&json!({
                "jsonrpc":"2.0",
                "id":3,
                "method":"tools/call",
                "params":{"name":"read_file","arguments":{"path":"Cargo.toml"}}
            }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(call["result"]["isError"], false);
        assert!(call["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("called:fs__read_file:"));
        assert_eq!(
            host.last_canonical.lock().unwrap().as_deref(),
            Some("fs__read_file")
        );
        assert_eq!(*host.flushed_calls.lock().unwrap(), vec![0]);

        bridge.shutdown().await;
    }

    #[test]
    fn builtin_display_name_is_builtin_and_falls_back_past_taken_names() {
        let none: HashSet<String> = HashSet::new();
        assert_eq!(unique_builtin_display_name(&none), "builtin");

        let taken = HashSet::from(["builtin".to_string()]);
        assert_eq!(unique_builtin_display_name(&taken), "builtin_skills");

        let taken = HashSet::from(["builtin".to_string(), "builtin_skills".to_string()]);
        assert_eq!(unique_builtin_display_name(&taken), "builtin_skills_2");
    }
}
