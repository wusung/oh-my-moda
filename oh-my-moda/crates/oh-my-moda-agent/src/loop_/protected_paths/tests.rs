//! D-135：session 的例外由 agent 端提供，並套用到整個權限閘門。

use super::super::ToolPermission;
use super::*;
use crate::plan_mode::{PlanModeState, PlanSeq};
use crate::tool::Tool;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

/// D-145：兩個 `HOME` 的分類不同時，順序不影響結果，也不會變寬鬆。
#[test]
fn the_stricter_class_wins() {
    let guarded = |hit: fn(PathBuf) -> Hit, unresolvable| ToolClass::Guarded { hit: hit("/x".into()), unresolvable };
    let (critical, write) = (guarded(Hit::CriticalRemoval, false), guarded(Hit::ProtectedWrite, false));
    let (unknown, loop_) = (guarded(Hit::UnknownRemoval, false), ToolClass::UnresolvablePath("/x".into()));
    let ask = ToolClass::AlwaysAsk("why".into());
    let cases = [
        (ask.clone(), critical.clone(), ask.clone()),
        (ask.clone(), ToolClass::FsCommandInCwd, ask),
        (critical.clone(), unknown.clone(), critical.clone()),
        (write.clone(), unknown.clone(), write.clone()),
        (critical.clone(), write.clone(), critical),
        (write, loop_.clone(), guarded(Hit::ProtectedWrite, true)),
        (unknown, guarded(Hit::ProtectedWrite, true), guarded(Hit::ProtectedWrite, true)),
        (loop_.clone(), ToolClass::FsCommandInCwd, loop_),
        (ToolClass::FsCommandInCwd, ToolClass::Other, ToolClass::Other),
        (ToolClass::FsCommandInCwd, ToolClass::FsCommandInCwd, ToolClass::FsCommandInCwd),
    ];
    for (a, b, expected) in cases {
        assert_eq!(stricter(a.clone(), b.clone()), expected, "{a:?} {b:?}");
        assert_eq!(stricter(b.clone(), a.clone()), expected, "{b:?} {a:?}");
    }
}

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("not expected")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("not expected")
    }
}

/// `plans` 為 plansDirectory；scratchpad 為 `<base>/.moda/s1/scratchpad`。allow 規則放行所有 Write。
fn agent(mode: PermissionMode, base: &Path) -> AgenticLoop {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings.permissions.allow = vec!["Write".to_string()];
    settings.permissions.plans_directory = base.join("plans").to_string_lossy().into_owned();
    let settings = Arc::new(settings);
    let plan = ExitPlanMode::new(settings.clone(), PlanModeState::new(mode), "s1".into(), PlanSeq::default());
    let tools: HashMap<String, Arc<dyn Tool>> =
        HashMap::from([("write".to_string(), Arc::new(crate::tool::WriteTool) as _), ("ExitPlanMode".to_string(), Arc::new(plan) as _)]);
    let mut agent = AgenticLoop::new(Arc::new(NoModel), tools, settings);
    agent.set_scratchpad_dir(base.join(".moda/s1/scratchpad"));
    agent
}

fn base() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    for dir in ["plans", ".moda/s1/scratchpad", ".git/hooks"] {
        std::fs::create_dir_all(base.join(dir)).unwrap();
    }
    (tmp, base)
}

async fn gate(agent: &AgenticLoop, path: PathBuf) -> ToolPermission {
    agent.permission_gate("write", &json!({"path": path, "content": "x"})).await
}

#[tokio::test]
async fn scratchpad_is_exempt_and_git_hooks_are_not() {
    let (_tmp, base) = base();
    for mode in [PermissionMode::Manual, PermissionMode::AcceptEdits, PermissionMode::DontAsk] {
        let agent = agent(mode, &base);
        let exempt = gate(&agent, base.join(".moda/s1/scratchpad/.git/x")).await;
        assert!(matches!(exempt, ToolPermission::Allow), "{mode:?}");
        let hooks = gate(&agent, base.join(".git/hooks/p")).await;
        assert!(!matches!(hooks, ToolPermission::Allow), "{mode:?}");
    }
}

/// scratchpad 被換成指向 `.git` 的連結：免詢問不得放行；不在本項範圍的模式維持原結果。
#[tokio::test]
async fn replaced_scratchpad_does_not_skip_approval() {
    let (_tmp, base) = base();
    std::fs::remove_dir(base.join(".moda/s1/scratchpad")).unwrap();
    std::os::unix::fs::symlink(base.join(".git"), base.join(".moda/s1/scratchpad")).unwrap();
    let target = base.join(".moda/s1/scratchpad/hooks/p");
    for mode in [PermissionMode::Manual, PermissionMode::AcceptEdits, PermissionMode::DontAsk] {
        assert!(!matches!(gate(&agent(mode, &base), target.clone()).await, ToolPermission::Allow), "{mode:?}");
    }
    let bypass = gate(&agent(PermissionMode::BypassPermissions, &base), target.clone()).await;
    assert!(matches!(bypass, ToolPermission::Allow), "{bypass:?}");
    // D-136：plan 模式寫入受保護路徑須詢問（互動可核准），-p 則拒絕；被換掉的 scratchpad 亦適用。
    let plan = gate(&agent(PermissionMode::Plan, &base), target).await;
    assert!(matches!(&plan, ToolPermission::NeedsPrompt(..)), "{plan:?}");
}

/// FR-197-02：plan 模式可以寫入本會話的 scratchpad；其他路徑即使有 allow 規則也拒絕。
#[tokio::test]
async fn plan_mode_may_write_only_the_scratchpad() {
    let (_tmp, base) = base();
    let agent = agent(PermissionMode::Plan, &base);
    let own = gate(&agent, base.join(".moda/s1/scratchpad/n.txt")).await;
    assert!(matches!(own, ToolPermission::Allow), "{own:?}");
    // `.moda` 是受保護路徑，plan 模式改為詢問（AC-153-13），`-p` 拒絕。
    // D-384：固定為 `-p`；有終端機的互動 session 改為詢問。受保護路徑在 `-p` 一併拒絕（PM 定案）。
    let mut settings = (*agent.settings).clone();
    settings.permissions.headless = true;
    let mut print = self::agent(PermissionMode::Plan, &base);
    print.settings = Arc::new(settings);
    for path in ["n.txt", ".moda/s1/n.txt", ".moda/s1/scratchpad/../n.txt"] {
        let got = gate(&print, base.join(path)).await;
        assert!(
            matches!(&got, ToolPermission::Deny(why) if why.contains("while in plan mode")),
            "{path}：{got:?}"
        );
    }
    for path in [".moda/s1/n.txt", ".moda/s1/scratchpad/../n.txt"] {
        let got = gate(&agent, base.join(path)).await;
        assert!(
            matches!(&got, ToolPermission::NeedsPrompt(why, _) if why.contains("writes to protected path")),
            "{path}：{got:?}"
        );
    }
}
