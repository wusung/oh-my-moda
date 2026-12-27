//! `ommd ultrareview [target] [options]`（REQ-060；對標 `claude ultrareview`）。
//!
//! 本檔只做參數解析、資料夾信任檢查與輸出；審查邏輯在
//! `oh_my_moda_agent::code_review::ultra`（本機 moda 多代理審查，NFR-060-02）。

use std::io::{IsTerminal, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use oh_my_moda_agent::code_review::git::ReviewEnv;
use oh_my_moda_agent::code_review::ultra;
use oh_my_moda_agent::prompt_text::prompt_text;
use oh_my_moda_agent::terminal_text::for_stdout;
use oh_my_moda_config::trust;
use oh_my_moda_model::Model;
use oh_my_moda_ui::stdin_gate::ask_line;

use crate::Args;

/// `ommd ultrareview` 參數（FR-060-02；選項集對標 `claude ultrareview --help`）。
#[derive(Debug, clap::Args)]
#[command(
    override_usage = "ommd ultrareview [target] [options]",
    about = "Run a local multi-agent code review (moda models) of the current branch (or a PR number / base branch) and print the findings"
)]
pub(crate) struct UltrareviewArgs {
    /// PR number, or a base branch to review `merge-base(<base>, HEAD)..HEAD`; defaults to the current branch vs the default branch.
    #[arg(value_name = "target")]
    pub target: Option<String>,
    /// Print the raw findings JSON payload instead of formatted findings
    #[arg(long)]
    pub json: bool,
    /// Post the finished review's findings to the PR as you (PR targets only; one plain comment, not a review)
    #[arg(long, conflicts_with = "no_post")]
    pub post: bool,
    /// Don't post the findings to the PR (the default)
    #[arg(long)]
    pub no_post: bool,
    /// Maximum minutes to wait for the review to finish
    #[arg(long, value_name = "minutes", default_value_t = ultra::DEFAULT_TIMEOUT_MINUTES,
          value_parser = clap::value_parser!(u64).range(1..))]
    pub timeout: u64,
}

fn fail(msg: impl std::fmt::Display) -> ! {
    eprintln!("ommd ultrareview: {msg}");
    std::process::exit(1);
}

/// FR-060-09：未信任且非 TTY → 報錯；TTY → 詢問並記住。判定與寫入見 `oh_my_moda_config::trust`（D-113）。
fn ensure_trusted(home: &Path, dir: &Path) {
    if trust::is_trusted(dir) {
        return;
    }
    if !std::io::stdin().is_terminal() {
        // 前綴放進標籤（不經 `fail`），折行才算得到它的寬度（D-181）。
        let shown = prompt_text("ommd ultrareview: the folder ", &dir.display().to_string());
        eprintln!("{shown} is not trusted and stdin is not a terminal; re-run with --trust-workspace to trust it for this run");
        std::process::exit(1);
    }
    let shown = prompt_text("Do you trust the files in ", &dir.display().to_string());
    let show = || {
        eprint!("{shown}? ultrareview sends its changes to the moda model. [y/N] ");
        std::io::stderr().flush()
    };
    // 詢問出現前輸入的內容不算回答（D-155）；EOF 或讀取失敗時 answer 為空，視為不信任。
    let mut answer = String::new();
    let _ = ask_line(show, &mut answer);
    if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
        fail("folder not trusted; review not started");
    }
    if let Err(e) = trust::remember(home, dir) {
        fail(format!("cannot save the trusted folder: {e}"));
    }
    trust::start(trust::TrustLevel::Exact); // 本次執行改以信任的資料夾處理，不再問第二次
}

pub(crate) async fn run(ua: UltrareviewArgs, args: Args) {
    let target = ua.target.as_deref().map(str::trim).filter(|t| !t.is_empty());
    if ua.post && !target.is_some_and(ultra::is_pr_number) {
        fail("--post only works with a PR number target (e.g. `ommd ultrareview 123 --post`)");
    }
    let env = ReviewEnv::from_cwd();
    let home = dirs::home_dir().unwrap_or_else(|| env.repo.clone());
    ensure_trusted(&home, &env.repo);
    let settings = crate::load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref(), false);
    crate::setup::endpoint_trust::exit_if_blocked(&settings);
    let model: Arc<dyn Model> = Arc::new(crate::build_model(&settings, args.model.as_deref()));
    let rules = ultra::load_rules(&env, &home);
    let timeout = Duration::from_secs(ua.timeout * 60);
    let report = match ultra::run(model, &env, target, rules.as_deref(), timeout).await {
        Ok(r) => r,
        Err(e) => fail(e),
    };
    if ua.json {
        println!("{}", serde_json::to_string_pretty(&ultra::to_json(&report)).unwrap_or_default());
    } else {
        println!("{}", for_stdout(&ultra::render_text(&report)));
    }
    if ua.post {
        match report.pr.as_ref() {
            Some(pr) => {
                if let Err(e) = ultra::post(&env, pr, &ultra::post_body(&report)) {
                    fail(e);
                }
                eprintln!("Posted the findings to {} as one comment.", pr.id);
            }
            None => fail("--post: the target is not a PR"),
        }
    }
}
