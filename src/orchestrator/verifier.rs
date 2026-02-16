use anyhow::Result;
use std::path::Path;
use tokio::process::Command;

/// Run verification for a completed node.
///
/// Currently supports `verification: tests` which runs `cargo test`.
/// Returns true if verification passes.
pub async fn verify(intent_path: &Path, working_dir: &Path) -> Result<bool> {
    // Read the node to check verification method
    let content = std::fs::read_to_string(intent_path)?;
    let (spec, _) = crate::tree::node::parse_feature_md(&content)?;

    match spec.verification {
        Some(crate::tree::node::VerificationMethod::Tests) | None => {
            run_tests(working_dir).await
        }
        Some(crate::tree::node::VerificationMethod::Contracts) => {
            // Future: contract verification
            Ok(true)
        }
        Some(crate::tree::node::VerificationMethod::Proofs) => {
            // Future: formal proof verification
            Ok(true)
        }
    }
}

/// Run `cargo test` and return whether all tests pass.
async fn run_tests(working_dir: &Path) -> Result<bool> {
    let output = Command::new("cargo")
        .arg("test")
        .current_dir(working_dir)
        .output()
        .await?;

    Ok(output.status.success())
}

/// Run verification with retries.
///
/// If verification fails, returns the error output for feedback to the agent.
pub async fn verify_with_retry(
    intent_path: &Path,
    working_dir: &Path,
    max_retries: usize,
) -> Result<VerificationResult> {
    for attempt in 0..=max_retries {
        let passed = verify(intent_path, working_dir).await?;
        if passed {
            return Ok(VerificationResult {
                passed: true,
                attempts: attempt + 1,
                last_error: None,
            });
        }

        if attempt < max_retries {
            // Capture error output for the next retry
            let output = Command::new("cargo")
                .arg("test")
                .current_dir(working_dir)
                .output()
                .await?;

            let error = String::from_utf8_lossy(&output.stderr).to_string();
            // In a real implementation, we'd feed this back to the agent
            eprintln!(
                "Verification attempt {} failed, retrying...",
                attempt + 1
            );
            let _ = error; // Will be used for agent retry feedback
        }
    }

    Ok(VerificationResult {
        passed: false,
        attempts: max_retries + 1,
        last_error: Some("Max retries exceeded".to_string()),
    })
}

#[derive(Debug)]
pub struct VerificationResult {
    pub passed: bool,
    pub attempts: usize,
    pub last_error: Option<String>,
}
