use crate::types::{home, private_dir, private_write};
use anyhow::{Result, ensure};
use std::path::{Path, PathBuf};
pub fn path() -> PathBuf {
    home().join(".agents/skills/openvm")
}
pub fn installed() -> bool {
    path().join("SKILL.md").exists()
}
pub fn install(cli: &Path) -> Result<PathBuf> {
    install_at(&path(), cli)
}
pub fn install_at(destination: &Path, cli: &Path) -> Result<PathBuf> {
    let marker = destination.join(".openvm-managed");
    ensure!(
        !destination.exists() || marker.exists(),
        "An existing openvm skill is not managed by this app. It has not been overwritten."
    );
    ensure!(
        cli.is_file(),
        "Build or install the openvm CLI next to the desktop executable first"
    );
    private_dir(destination)?;
    private_dir(&destination.join("scripts"))?;
    private_write(
        &destination.join("SKILL.md"),
        include_bytes!("../../skills/openvm/SKILL.md"),
    )?;
    private_write(
        &destination.join("scripts/openvm.py"),
        include_bytes!("../../skills/openvm/scripts/openvm.py"),
    )?;
    private_write(
        &destination.join("scripts/config.json"),
        &serde_json::to_vec(
            &serde_json::json!({"cli":cli.canonicalize()?,"data_dir":crate::data_dir()}),
        )?,
    )?;
    private_write(&marker, b"OpenVM managed skill v1\n")?;
    Ok(destination.into())
}
