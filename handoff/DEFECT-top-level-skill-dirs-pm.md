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
