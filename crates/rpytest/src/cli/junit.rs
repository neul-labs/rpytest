//! Combine pytest's native reports from the local daemon's individual batches.
use anyhow::{bail, Context, Result};
use std::{fs, path::Path, process::Command};
use tempfile::{NamedTempFile, TempDir};

pub fn write(
    staging: TempDir,
    destination: &Path,
    prefix: Option<&str>,
    duration_ms: u64,
    total: usize,
) -> Result<()> {
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let report = NamedTempFile::new_in(parent)?;
    let python = which::which("python3")
        .or_else(|_| which::which("python"))
        .context("could not find Python to combine the JUnit reports")?;
    let output = Command::new(python)
        .args(["-I", "-c", include_str!("junit_merge.py")])
        .arg(staging.path())
        .arg(prefix.unwrap_or(""))
        .arg(duration_ms.to_string())
        .arg(total.to_string())
        .stdout(report.reopen()?)
        .stderr(std::process::Stdio::piped())
        .spawn()?
        .wait_with_output()?;
    if !output.status.success() {
        bail!(
            "could not build JUnit report: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    report
        .persist(destination)
        .with_context(|| format!("could not write JUnit report to {}", destination.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unfinished_batch_preserves_the_previous_report() {
        let dir = tempfile::tempdir().unwrap();
        let previous = dir.path().join("report.xml");
        fs::write(&previous, "previous successful run").unwrap();
        let staging = tempfile::tempdir().unwrap();
        fs::write(staging.path().join("batch-interrupted.xml"), "").unwrap();

        assert!(write(staging, &previous, None, 0, 1).is_err());
        assert_eq!(
            fs::read_to_string(previous).unwrap(),
            "previous successful run"
        );
    }
}
