//! Unit tests for `tool/bash` foreground timeout resolution (FR-250-04-01).
//!
//! These cases mutate the shared `OMMD_BASH_TIMEOUT_SECS` / `BASH_*` env vars,
//! so they all run inside a single test to avoid concurrent-env races
//! (same idiom as `history.rs::budget_env_resolution`). SAFETY: no other test
//! in this binary reads or writes `OMMD_BASH_TIMEOUT_SECS` / `BASH_*`.

use super::*;

#[tokio::test]
async fn bash_timeout_ms_resolution_and_precedence() {
    let prev_secs = std::env::var("OMMD_BASH_TIMEOUT_SECS").ok();
    let prev_default = std::env::var("BASH_DEFAULT_TIMEOUT_MS").ok();
    let prev_max = std::env::var("BASH_MAX_TIMEOUT_MS").ok();
    unsafe {
        // Unset -> default 120000 ms.
        std::env::remove_var("OMMD_BASH_TIMEOUT_SECS");
        std::env::remove_var("BASH_DEFAULT_TIMEOUT_MS");
        std::env::remove_var("BASH_MAX_TIMEOUT_MS");
        assert_eq!(bash_timeout_ms(None), 120_000);

        // OMMD_BASH_TIMEOUT_SECS (seconds) overrides the default.
        std::env::set_var("OMMD_BASH_TIMEOUT_SECS", "2");
        assert_eq!(bash_timeout_ms(None), 2_000);

        // Per-call `timeout` (ms) takes priority over the env var.
        assert_eq!(bash_timeout_ms(Some(5_000)), 5_000);

        // `timeout` = 0 means "not given", fall back to the env var.
        assert_eq!(bash_timeout_ms(Some(0)), 2_000);

        // Value above the 600000 ms ceiling is clamped, not errored.
        assert_eq!(bash_timeout_ms(Some(700_000)), 600_000);

        // BASH_DEFAULT_TIMEOUT_MS raises the default (only upward).
        std::env::remove_var("OMMD_BASH_TIMEOUT_SECS");
        std::env::set_var("BASH_DEFAULT_TIMEOUT_MS", "300000");
        assert_eq!(bash_timeout_ms(None), 300_000);

        // BASH_MAX_TIMEOUT_MS raises the ceiling.
        std::env::set_var("BASH_MAX_TIMEOUT_MS", "900000");
        assert_eq!(bash_timeout_ms(Some(700_000)), 700_000);

        // 1 s timeout: `sleep 2` must be cut short with an error.
        std::env::remove_var("BASH_DEFAULT_TIMEOUT_MS");
        std::env::remove_var("BASH_MAX_TIMEOUT_MS");
        std::env::set_var("OMMD_BASH_TIMEOUT_SECS", "1");
        assert_eq!(bash_timeout_ms(None), 1_000);
        let tool = BashTool::new();
        let start = std::time::Instant::now();
        let result = tool
            .invoke(json!({"command": "sleep 2"}))
            .await;
        let elapsed = start.elapsed();
        assert!(
            result.is_err(),
            "expected timeout error, got: {result:?}"
        );
        assert!(
            elapsed < Duration::from_secs(2),
            "expected timeout before sleep finished, elapsed: {elapsed:?}"
        );

        // Restore prior state.
        match prev_secs {
            Some(v) => std::env::set_var("OMMD_BASH_TIMEOUT_SECS", v),
            None => std::env::remove_var("OMMD_BASH_TIMEOUT_SECS"),
        }
        match prev_default {
            Some(v) => std::env::set_var("BASH_DEFAULT_TIMEOUT_MS", v),
            None => std::env::remove_var("BASH_DEFAULT_TIMEOUT_MS"),
        }
        match prev_max {
            Some(v) => std::env::set_var("BASH_MAX_TIMEOUT_MS", v),
            None => std::env::remove_var("BASH_MAX_TIMEOUT_MS"),
        }
    }
}
