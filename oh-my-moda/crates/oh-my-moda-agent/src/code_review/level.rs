//! effort 等級 → 審查計畫（REQ-276 FR-276-02；lead 裁決 OQ-1，handoff/SA-294-lead.md）。
//!
//! | level | 審查 subagent | 驗證輪 | 預設上限 | Nit／Pre-existing |
//! |---|---|---|---|---|
//! | low | 1（correctness＋CLAUDE.md 合併） | 無 | 5 | 隱藏 |
//! | medium（首次預設） | 1 | 無 | 10 | 隱藏 |
//! | high | 1 | 1 輪 | 15 | 隱藏 |
//! | xhigh | 3 並行（correctness、CLAUDE.md、security） | 1 輪 | 25 | 隱藏 |
//! | max | 3 並行 | 1 輪 | all | 全顯示 |
//! | ultra（`ommd ultrareview`，REQ-060 OQ-3） | 4 並行（correctness、security、規範遵循、測試與回歸） | 1 輪 | all | 全顯示 |

/// `/code-review` 的 effort 等級。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

/// 首次未給 level 時的預設（FR-276-02）。
pub const DEFAULT_LEVEL: Level = Level::Medium;

impl Level {
    pub const ALL: [Level; 5] = [Level::Low, Level::Medium, Level::High, Level::Xhigh, Level::Max];

    pub fn parse(s: &str) -> Option<Level> {
        match s {
            "low" => Some(Level::Low),
            "medium" => Some(Level::Medium),
            "high" => Some(Level::High),
            "xhigh" => Some(Level::Xhigh),
            "max" => Some(Level::Max),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Level::Low => "low",
            Level::Medium => "medium",
            Level::High => "high",
            Level::Xhigh => "xhigh",
            Level::Max => "max",
        }
    }
}

/// 單一審查 subagent 的焦點。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reviewer {
    /// correctness＋CLAUDE.md 合併（low～high）。
    Combined,
    Correctness,
    ClaudeMd,
    Security,
    /// 規範遵循：repo 的 AGENTS.md／CLAUDE.md／REVIEW.md（ultra）。
    Conventions,
    /// 測試與回歸：改動缺測試、既有行為被改變（ultra）。
    Regression,
}

impl Reviewer {
    pub fn name(self) -> &'static str {
        match self {
            Reviewer::Combined => "combined",
            Reviewer::Correctness => "correctness",
            Reviewer::ClaudeMd => "claude-md",
            Reviewer::Security => "security",
            Reviewer::Conventions => "conventions",
            Reviewer::Regression => "tests-regression",
        }
    }

    /// 給審查 subagent 的焦點說明（英文 prompt）。
    pub fn focus(self) -> &'static str {
        match self {
            Reviewer::Combined => "correctness bugs introduced by the change AND violations of the CLAUDE.md rules quoted below",
            Reviewer::Correctness => "correctness bugs introduced by the change (logic errors, crashes, wrong results, broken edge cases)",
            Reviewer::ClaudeMd => "violations of the CLAUDE.md rules quoted below; report nothing else",
            Reviewer::Security => "security bugs introduced by the change (injection, secrets, unsafe input handling, auth bypass); tag every finding \"Security\"",
            Reviewer::Conventions => "violations of the repository conventions (AGENTS.md, CLAUDE.md, REVIEW.md) quoted below; report nothing else",
            Reviewer::Regression => "missing tests for the changed behaviour and regressions (existing behaviour changed or broken by this change)",
        }
    }
}

/// 一個 level 的審查計畫。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewPlan {
    /// 並行執行的審查 subagent。
    pub reviewers: Vec<Reviewer>,
    /// 是否跑一輪逐筆驗證（剔除不成立者）。
    pub verify: bool,
    /// 預設 `--max-findings`；`None`＝all。
    pub max_findings: Option<usize>,
    /// 是否預設顯示 Nit／Pre-existing（只有 max 為 true；FR-276-06）。
    pub show_minor: bool,
}

/// level → 審查計畫（lead 裁決 OQ-1）。
pub fn plan(level: Level) -> ReviewPlan {
    let three = vec![Reviewer::Correctness, Reviewer::ClaudeMd, Reviewer::Security];
    let (reviewers, verify, max_findings, show_minor) = match level {
        Level::Low => (vec![Reviewer::Combined], false, Some(5), false),
        Level::Medium => (vec![Reviewer::Combined], false, Some(10), false),
        Level::High => (vec![Reviewer::Combined], true, Some(15), false),
        Level::Xhigh => (three, true, Some(25), false),
        Level::Max => (three, true, None, true),
    };
    ReviewPlan { reviewers, verify, max_findings, show_minor }
}

/// `ommd ultrareview`／`/code-review ultra` 的審查計畫（REQ-060 FR-060-03、FR-060-11；lead 裁決 OQ-3）：
/// 4 個並行審查代理＋1 個驗證代理、不截斷、Nit／Pre-existing 全顯示。
pub fn ultra_plan() -> ReviewPlan {
    ReviewPlan {
        reviewers: vec![Reviewer::Correctness, Reviewer::Security, Reviewer::Conventions, Reviewer::Regression],
        verify: true,
        max_findings: None,
        show_minor: true,
    }
}

#[cfg(test)]
mod tests;
