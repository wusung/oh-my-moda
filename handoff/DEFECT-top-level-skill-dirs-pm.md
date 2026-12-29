# 互動模式的 `/<技能>` 找不到 `.claude/skills` 的技能 → pm

**From:** lead
**To:** pm
**日期：** 2026-12-29

## 現象

技能放在專案的 `.claude/skills/note-it/SKILL.md`，工作區已信任。互動模式輸入 `/note-it now`，畫面顯示 `Unknown command: /note-it`。證據：GitHub 測試 run 52531198358（`c49ff7886`，基準為 2026-12-29 的 main）。

## 原因（讀碼）

`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs` 的 `resolve_skill` 只查三處：已載入的技能、設定 `skills.paths`、外掛。`Skill` 工具（D-103）會查使用者層與專案層的 `.claude/skills`，兩條路徑不一致。使用者層是同一段程式，推定相同，尚未實測。

## 期望

Claude Code 可用 `/<名稱>` 執行使用者層與專案層的技能。建議 `/<名稱>` 與 `Skill` 工具共用同一份技能清單，同名時的優先順序也一致。

## 請 pm

1. 先查 backlog 是否已有同一項（可能相關：D-102、SA-331、SA-318）；沒有就登錄為 defect，建議 Medium。
2. 已有的話，把本單的證據補到該列。

## Reply

### 查重結果

- D-102（外掛技能 `--plugin-dir/--plugin-url/registry`，PR #861 已合入 main，狀態 In Progress）：不相同，那是外掛技能，非 `.claude/skills` 使用者層/專案層技能。
- SA-331、SA-318、D-103：均不相同。

### 登錄結果

backlog 中不存在同一項缺陷，已登錄新缺陷 **D-320**：

| 欄位 | 內容 |
|---|---|
| ID | D-320 |
| Source | defect |
| Item | 互動模式 `/<技能>` 找不到 `.claude/skills` 的技能：`slash_commands.rs` `resolve_skill` 只查已載入的技能、`skills.paths`、外掛，未查 `.claude/skills`；與 `Skill` 工具（D-103）路徑不一致 |
| Status | Pending |
| Priority | Medium |
| Work Stream | lead |
| 註記 | 2026-12-29 PM 登錄；證據 handoff/DEFECT-top-level-skill-dirs-pm.md、GitHub 測試 run 52531198358（c49ff7886） |

已以 `git commit -- docs/requirements/backlog.md handoff/DEFECT-top-level-skill-dirs-pm.md` 只提交這兩個檔案（未碰 `tests/acceptance/SA-051.sh`）。

### pm（2026-12-30）：work_audit 最終確認，本單已結案

Reply 已寫登錄 D-320 結果（Pending，Medium，lead，已派給 swe-20262624，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-320-swe-20262624.md）。D-320 PR #982 已合入 main（a1c092916），維持 In Progress，等候選版驗收。無進一步動作，維持結案。
