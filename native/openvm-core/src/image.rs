use crate::types::*;
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tokio::io::AsyncWriteExt;
pub const BUILD: &str = "20261017";
pub fn architecture() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "amd64"
    }
}
pub fn image_path() -> PathBuf {
    data_dir()
        .join("cache")
        .join(format!("ubuntu-24.04-{}.img", architecture()))
}
pub fn expected_sha() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "50e24e1fb79e89116e939d90aa7738f7af48c442fa1bc2510131e0b39c50348e"
    } else {
        "04e8f2461a16a44e78a370284471f29616cdd9baf1893df25807b71f985b6c94"
    }
}
pub fn url() -> String {
    format!(
        "https://cloud-images.ubuntu.com/releases/noble/release-{BUILD}/ubuntu-24.04-server-cloudimg-{}.img",
        architecture()
    )
}
pub async fn verify(path: &std::path::Path) -> Result<()> {
    use tokio::io::AsyncReadExt;
    let mut file = tokio::fs::File::open(path).await?;
    let mut hash = Sha256::new();
    let mut chunk = vec![0; 1024 * 1024];
    loop {
        let n = file.read(&mut chunk).await?;
        if n == 0 {
            break;
        }
        hash.update(&chunk[..n]);
    }
    ensure!(
        hex::encode(hash.finalize()) == expected_sha(),
        "Ubuntu image SHA-256 mismatch. Refusing to boot."
    );
    Ok(())
}
pub async fn prepare(status: Arc<Mutex<ImageStatus>>) -> Result<PathBuf> {
    let path = image_path();
    private_dir(path.parent().unwrap())?;
    if path.exists() {
        status.lock().unwrap().message = "Verifying cached Ubuntu image".into();
        verify(&path).await?;
        *status.lock().unwrap() = ImageStatus {
            ready: true,
            downloaded_bytes: std::fs::metadata(&path)?.len(),
            total_bytes: None,
            message: "Ubuntu 24.04 LTS · verified".into(),
        };
        return Ok(path);
    }
    let part = path.with_extension("part");
    let mut response = reqwest::Client::new()
        .get(url())
        .send()
        .await?
        .error_for_status()?;
    *status.lock().unwrap() = ImageStatus {
        ready: false,
        total_bytes: response.content_length(),
        message: "Downloading official Ubuntu image".into(),
        ..Default::default()
    };
    let mut file = tokio::fs::File::create(&part).await?;
    while let Some(chunk) = response.chunk().await? {
        file.write_all(&chunk).await?;
        status.lock().unwrap().downloaded_bytes += chunk.len() as u64;
    }
    file.flush().await?;
    drop(file);
    status.lock().unwrap().message = "Verifying Ubuntu SHA-256".into();
    verify(&part)
        .await
        .context("Downloaded Ubuntu image failed verification")?;
    tokio::fs::rename(&part, &path).await?;
    let mut s = status.lock().unwrap();
    s.ready = true;
    s.message = "Ubuntu 24.04 LTS · verified".into();
    Ok(path)
}
