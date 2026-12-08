use crate::{Manager, types::*};
use anyhow::{Context, Result};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use fs2::FileExt;
use serde_json::{Value, json};
use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
};
#[derive(Clone)]
struct App {
    manager: Arc<Manager>,
    token: String,
}
type ApiResult<T> = std::result::Result<Json<T>, ApiError>;
struct ApiError(anyhow::Error);
impl<E: Into<anyhow::Error>> From<E> for ApiError {
    fn from(e: E) -> Self {
        Self(e.into())
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":format!("{:#}",self.0)})),
        )
            .into_response()
    }
}
async fn auth(State(app): State<App>, request: Request, next: Next) -> Response {
    let authorized = request
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v == format!("Bearer {}", app.token));
    // Browsers cannot call the execution API cross-origin; no CORS wildcard is enabled.
    if !authorized || request.headers().contains_key("origin") {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Local OpenVM bearer authentication required"})),
        )
            .into_response();
    }
    next.run(request).await
}
async fn status(State(app): State<App>) -> Json<Status> {
    Json(app.manager.status().await)
}
async fn prepare(State(app): State<App>) -> ApiResult<Value> {
    app.manager.prepare().await?;
    Ok(Json(json!({"ready":true})))
}
async fn create(
    State(app): State<App>,
    Json(request): Json<CreateSession>,
) -> ApiResult<SessionInfo> {
    Ok(Json(app.manager.create(request).await?))
}
async fn exec(
    State(app): State<App>,
    Path(id): Path<String>,
    Json(request): Json<ExecRequest>,
) -> ApiResult<ExecResult> {
    Ok(Json(app.manager.execute(&id, request).await?))
}
async fn destroy(State(app): State<App>, Path(id): Path<String>) -> ApiResult<Value> {
    app.manager.destroy(&id).await?;
    Ok(Json(json!({"discarded":true})))
}
async fn memory(
    State(app): State<App>,
    Path(id): Path<String>,
    Json(v): Json<Value>,
) -> ApiResult<Value> {
    app.manager
        .set_budget(&id, v["mib"].as_u64().context("mib is required")?)
        .await?;
    Ok(Json(json!({"requested":true})))
}
async fn desktop(State(app): State<App>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(app.manager.open_desktop(&id).await?))
}
async fn screenshot(State(app): State<App>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(app.manager.screenshot(&id).await?))
}
async fn input(
    State(app): State<App>,
    Path(id): Path<String>,
    Json(value): Json<Value>,
) -> ApiResult<Value> {
    Ok(Json(app.manager.desktop_input(&id, value).await?))
}
async fn skill_install(_headers: HeaderMap) -> ApiResult<Value> {
    let exe = std::env::current_exe()?;
    let cli = exe
        .parent()
        .context("Executable directory missing")?
        .join("openvm");
    Ok(Json(json!({"path":crate::skill::install(&cli)?})))
}
pub async fn serve() -> Result<()> {
    let dir = data_dir();
    private_dir(&dir)?;
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("daemon.lock"))?;
    lock.try_lock_exclusive()
        .context("An OpenVM service is already running")?;
    // Holding the exclusive lock proves the previous owner stopped. Never reuse old guest data.
    let sessions = dir.join("sessions");
    if sessions.exists() {
        for entry in std::fs::read_dir(&sessions)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let directory = entry.path();
            let id = entry.file_name().to_string_lossy().into_owned();
            if let Ok(name) =
                crate::qmp::command(&directory.join("qmp.sock"), "query-name", json!({})).await
            {
                anyhow::ensure!(
                    name["name"] == format!("openvm-{id}"),
                    "Refusing to clean an unrecognized VM"
                );
                // QMP quit closes the socket before a response on some QEMU releases.
                let _ = crate::qmp::command(&directory.join("qmp.sock"), "quit", json!({})).await;
                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
            }
            if let Ok(pid) = std::fs::read_to_string(directory.join("qemu.pid")) {
                let output = tokio::process::Command::new("ps")
                    .args(["-p", pid.trim(), "-o", "command="])
                    .output()
                    .await?;
                let args = String::from_utf8_lossy(&output.stdout);
                anyhow::ensure!(
                    !args.contains(&format!("openvm-{id}")),
                    "Previous VM {id} is still running. Stop it before restarting OpenVM."
                );
            }
        }
        std::fs::remove_dir_all(&sessions).context("Cannot clean stale temporary sessions")?;
    }
    private_dir(&sessions)?;
    let manager = Manager::new();
    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let listener =
        tokio::net::TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))).await?;
    let endpoint = Endpoint {
        url: format!("http://{}", listener.local_addr()?),
        token: token.clone(),
        pid: std::process::id(),
    };
    private_write(&dir.join("endpoint.json"), &serde_json::to_vec(&endpoint)?)?;
    let app = App {
        manager: manager.clone(),
        token,
    };
    let router = Router::new()
        .route("/v1/status", get(status))
        .route("/v1/image", post(prepare))
        .route("/v1/sessions", post(create))
        .route("/v1/sessions/{id}", delete(destroy))
        .route("/v1/sessions/{id}/exec", post(exec))
        .route("/v1/sessions/{id}/memory", post(memory))
        .route("/v1/codex/install", post(skill_install))
        .route("/v1/sessions/{id}/desktop", post(desktop))
        .route("/v1/sessions/{id}/screenshot", post(screenshot))
        .route("/v1/sessions/{id}/input", post(input))
        .layer(DefaultBodyLimit::max(128 * 1024))
        .layer(middleware::from_fn_with_state(app.clone(), auth))
        .with_state(app);
    let maintenance = manager.clone();
    let task = tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            maintenance.maintenance().await;
        }
    });
    eprintln!("OpenVM service listening on {}", endpoint.url);
    let shutdown_manager = manager.clone();
    let result = axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            let _ = tokio::signal::ctrl_c().await;
            shutdown_manager.shutdown().await;
        })
        .await;
    task.abort();
    manager.shutdown().await;
    let _ = std::fs::remove_file(dir.join("endpoint.json"));
    result?;
    Ok(())
}
pub fn endpoint() -> Result<Endpoint> {
    let endpoint: Endpoint = serde_json::from_slice(
        &std::fs::read(data_dir().join("endpoint.json"))
            .context("Open OpenVM Desktop or run `openvm serve` first")?,
    )?;
    let url = reqwest::Url::parse(&endpoint.url)?;
    anyhow::ensure!(
        url.scheme() == "http" && url.host_str() == Some("127.0.0.1"),
        "Invalid local OpenVM endpoint"
    );
    Ok(endpoint)
}
pub async fn request(method: reqwest::Method, path: &str, body: Option<Value>) -> Result<Value> {
    let endpoint = endpoint()?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(1000))
        .build()?;
    let mut r = client
        .request(method, format!("{}{path}", endpoint.url))
        .bearer_auth(endpoint.token);
    if let Some(body) = body {
        r = r.json(&body);
    }
    let response = r
        .send()
        .await
        .context("OpenVM service is not reachable; open the app")?;
    let status = response.status();
    let body: Value = response.json().await?;
    anyhow::ensure!(
        status.is_success(),
        "{}",
        body["error"].as_str().unwrap_or("OpenVM request failed")
    );
    Ok(body)
}
