use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};
pub async fn command(path: &Path, name: &str, args: Value) -> Result<Value> {
    tokio::time::timeout(Duration::from_secs(5), async {
        let stream = UnixStream::connect(path)
            .await
            .context("QMP is not available")?;
        let (read, mut write) = stream.into_split();
        let mut lines = BufReader::new(read).lines();
        lines.next_line().await?.context("No QMP greeting")?;
        write
            .write_all(b"{\"execute\":\"qmp_capabilities\",\"id\":\"cap\"}\n")
            .await?;
        loop {
            let v: Value = serde_json::from_str(&lines.next_line().await?.context("QMP closed")?)?;
            if v["id"] == "cap" {
                if !v["error"].is_null() {
                    bail!("QMP capabilities: {}", v["error"]);
                }
                break;
            }
        }
        let mut request =
            serde_json::to_vec(&json!({"execute":name,"arguments":args,"id":"request"}))?;
        request.push(b'\n');
        write.write_all(&request).await?;
        loop {
            let v: Value = serde_json::from_str(&lines.next_line().await?.context("QMP closed")?)?;
            if v["id"] == "request" {
                if !v["error"].is_null() {
                    bail!("QMP {name}: {}", v["error"]);
                }
                return Ok(v["return"].clone());
            }
        }
    })
    .await
    .context("QMP timed out")?
}
