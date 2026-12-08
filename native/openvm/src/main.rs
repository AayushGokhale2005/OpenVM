use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use openvm_core::{CreateSession, ExecRequest, api};
use reqwest::Method;
use serde_json::{Value, json};
#[derive(Parser)]
#[command(
    name = "openvm",
    version,
    about = "Disposable Ubuntu computers for agents"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    Serve,
    Prepare,
    Status,
    Activity,
    Pause {
        id: String,
    },
    Resume {
        id: String,
    },
    Doctor,
    Create {
        #[arg(long, default_value = "Ubuntu workspace")]
        name: String,
        #[arg(long, default_value_t = 1024)]
        memory: u64,
        #[arg(long, default_value_t = 512)]
        idle_memory: u64,
        #[arg(long, default_value_t = 3600)]
        ttl: u64,
        #[arg(long)]
        wait: bool,
    },
    Exec {
        id: String,
        #[arg(long)]
        command: String,
        #[arg(long, default_value_t = 120)]
        timeout: u64,
    },
    Memory {
        id: String,
        #[arg(long)]
        mib: u64,
    },
    Destroy {
        id: String,
    },
    ConnectCodex,
    Desktop {
        id: String,
    },
    Screenshot {
        id: String,
        #[arg(long)]
        output: std::path::PathBuf,
    },
    Input {
        id: String,
        #[arg(long)]
        kind: String,
        #[arg(long)]
        x: Option<u64>,
        #[arg(long)]
        y: Option<u64>,
        #[arg(long)]
        button: Option<u64>,
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        output: Option<std::path::PathBuf>,
    },
}
#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("{}", json!({"error":format!("{error:#}")}));
        std::process::exit(1);
    }
}
async fn run() -> Result<()> {
    let output = match Cli::parse().command {
        Commands::Serve => {
            api::serve().await?;
            return Ok(());
        }
        Commands::Prepare => api::request(Method::POST, "/v1/image", None).await?,
        Commands::Status => api::request(Method::GET, "/v1/status", None).await?,
        Commands::Activity => api::request(Method::GET, "/v1/activity", None).await?,
        Commands::Pause { id } => {
            api::request(Method::POST, &format!("/v1/sessions/{id}/pause"), None).await?
        }
        Commands::Resume { id } => {
            api::request(Method::POST, &format!("/v1/sessions/{id}/resume"), None).await?
        }
        Commands::Doctor => {
            let qemu = if cfg!(target_arch = "aarch64") {
                "qemu-system-aarch64"
            } else {
                "qemu-system-x86_64"
            };
            let mut checks = serde_json::Map::new();
            for tool in [qemu, "qemu-img", "ssh", "ssh-keygen"] {
                let out = std::process::Command::new(tool)
                    .arg(if tool == "ssh" {
                        "-V"
                    } else if tool == "ssh-keygen" {
                        "-?"
                    } else {
                        "--version"
                    })
                    .output();
                checks.insert(tool.into(), json!(out.is_ok()));
            }
            json!({"tools":checks,"architecture":openvm_core::image::architecture(),"data_dir":openvm_core::data_dir(),"memory_model":"Demand-paged file-backed RAM plus virtio ballooning; no remote RAM streaming"})
        }
        Commands::Create {
            name,
            memory,
            idle_memory,
            ttl,
            wait,
        } => {
            let c = CreateSession {
                name,
                memory_mib: memory,
                idle_memory_mib: idle_memory,
                ttl_seconds: ttl,
            };
            c.validate()?;
            let mut session =
                api::request(Method::POST, "/v1/sessions", Some(serde_json::to_value(c)?)).await?;
            if wait {
                let id = session["id"]
                    .as_str()
                    .context("Missing session id")?
                    .to_string();
                for _ in 0..240 {
                    let status = api::request(Method::GET, "/v1/status", None).await?;
                    session = status["sessions"]
                        .as_array()
                        .and_then(|s| s.iter().find(|s| s["id"] == id))
                        .cloned()
                        .context("Session ended during boot")?;
                    if session["status"] == "ready" {
                        break;
                    }
                    anyhow::ensure!(
                        !session["status"]
                            .as_str()
                            .unwrap_or("")
                            .starts_with("error"),
                        "{}",
                        session["status"]
                    );
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                }
                anyhow::ensure!(
                    session["status"] == "ready",
                    "Ubuntu did not become ready; inspect session status"
                );
            }
            session
        }
        Commands::Exec {
            id,
            command,
            timeout,
        } => {
            let result = api::request(
                Method::POST,
                &format!("/v1/sessions/{id}/exec"),
                Some(serde_json::to_value(ExecRequest {
                    command,
                    timeout_seconds: timeout,
                })?),
            )
            .await?;
            print_json(&result);
            std::process::exit(if result["exit_code"].as_i64() == Some(0) {
                0
            } else {
                1
            });
        }
        Commands::Memory { id, mib } => {
            api::request(
                Method::POST,
                &format!("/v1/sessions/{id}/memory"),
                Some(json!({"mib":mib})),
            )
            .await?
        }
        Commands::Destroy { id } => {
            api::request(Method::DELETE, &format!("/v1/sessions/{id}"), None).await?
        }
        Commands::Desktop { id } => {
            api::request(Method::POST, &format!("/v1/sessions/{id}/desktop"), None).await?
        }
        Commands::Screenshot { id, output } => save_frame(
            api::request(Method::POST, &format!("/v1/sessions/{id}/screenshot"), None).await?,
            &output,
        )?,
        Commands::Input {
            id,
            kind,
            x,
            y,
            button,
            text,
            key,
            output,
        } => {
            let frame=api::request(Method::POST,&format!("/v1/sessions/{id}/input"),Some(json!({"kind":kind,"x":x,"y":y,"button":button,"text":text,"key":key,"capture":output.is_some()}))).await?;
            if let Some(path) = output {
                save_frame(frame, &path)?
            } else {
                frame
            }
        }
        Commands::ConnectCodex => api::request(Method::POST, "/v1/codex/install", None).await?,
    };
    print_json(&output);
    Ok(())
}
fn print_json(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap());
}

fn save_frame(value: Value, path: &std::path::Path) -> Result<Value> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD.decode(
        value["image_base64"]
            .as_str()
            .context("Missing screenshot")?,
    )?;
    std::fs::write(path, bytes)?;
    Ok(
        json!({"path":path.canonicalize()?,"mime_type":"image/jpeg","width":value["width"],"height":value["height"]}),
    )
}
