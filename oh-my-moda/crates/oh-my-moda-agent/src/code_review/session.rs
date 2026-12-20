//! `/code-review` 會話沿用值（REQ-276 FR-276-02、FR-276-07）。
//!
//! 斜線命令每次在暫存 agent 上執行（`SlashCommandHandler::handle_command`），
//! 沿用值因此放在行程層級的 [`global`]；一個 ommd 行程即一個會話。

use std::sync::{Mutex, OnceLock};

use super::args::{MaxFindings, ReviewArgs};
use super::level::{plan, Level, ReviewPlan, DEFAULT_LEVEL};

/// 本會話沿用的 level 與 `--max-findings`。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionState {
    last_level: Option<Level>,
    /// `None`＝用 level 預設；`Some(None)`＝all；`Some(Some(n))`＝n。
    max_findings: Option<Option<usize>>,
}

/// 本次審查實際採用的設定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub level: Level,
    pub plan: ReviewPlan,
    /// 實際上限；`None`＝all。
    pub max_findings: Option<usize>,
    pub show_nits: bool,
    pub show_pre_existing: bool,
}

impl SessionState {
    pub fn last_level(&self) -> Option<Level> {
        self.last_level
    }

    /// 套用本次參數並更新沿用值。
    pub fn resolve(&mut self, args: &ReviewArgs) -> Resolved {
        if let Some(level) = args.level {
            self.last_level = Some(level);
        }
        match args.max_findings {
            Some(MaxFindings::Count(n)) => self.max_findings = Some(Some(n)),
            Some(MaxFindings::All) => self.max_findings = Some(None),
            Some(MaxFindings::Default) => self.max_findings = None,
            None => {}
        }
        let level = self.last_level.unwrap_or(DEFAULT_LEVEL);
        let plan = plan(level);
        let max_findings = self.max_findings.unwrap_or(plan.max_findings);
        Resolved {
            level,
            show_nits: plan.show_minor || args.include_nits,
            show_pre_existing: plan.show_minor || args.include_pre_existing,
            plan,
            max_findings,
        }
    }
}

/// 行程層級的會話狀態。
pub fn global() -> &'static Mutex<SessionState> {
    static STATE: OnceLock<Mutex<SessionState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(SessionState::default()))
}
