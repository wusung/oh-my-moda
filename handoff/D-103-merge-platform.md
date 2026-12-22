**Task ID:** D-103
**PR:** #612 https://github.com/wusung/oh-my-moda/pull/612
**分支：** D-103-swe-20262210
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210
**Head：** fe05fb7eeaab6be8359bd79310ab0b4044f04ecb
**標題：** D-103: 新增 Skill 工具與技能來源目錄（1/2）
**開立：** task_pr.py 2026-12-22 21:47:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**D-103 尚未完成，清單由第 2 張單實作，兩者須同版出貨。** 本 PR 為 REQ-291 第 1 張，只含技能來源目錄與 `Skill` 工具。

## 改動
- `agent/src/skill_catalog/`：依固定順序彙整使用者、專案、自訂命令、外掛、內建技能，去重後供工具與第 2 張的清單共用。
- `agent/src/tool/skill.rs`：新增 `Skill` 工具，互動、`-p`、`Agent` subagent 皆可用；不執行 `run.sh`。
- `agent/src/loop_/skill_call.rs`：技能內文等同一回合全部 `tool_result` 放入後，才以 user 文字送出，避免 anthropic 路徑拆成兩則 user 訊息。
- 權限規則支援 `Skill(名稱)`；設定支援 `skillOverrides`，managed 逐鍵優先。
- 外掛執行時載入會略過損壞的技能；install／validate 維持嚴格。
- 已併入 main 並解衝突（D-100 的 `overlay_managed`、lint 基準）。

## 驗收對應
- 達成：AC-291-10、11、12、14、15。
- 部分達成：AC-291-08（呼叫）、13（工具）、16（解析）、17（呼叫）。
- 屬第 2 張：AC-291-01～07、09、18、19，以及上列各項的清單部分。

## 測試
- `cargo check --workspace --tests`：通過。
- 全 workspace 測試：CLI 878 passed、其餘 crate 1233 passed，0 failed，1 ignored。
- `tests/d103_skill_tool.rs`：修正前 15 項全失敗，修正後全過。
- `module_lint.py`：`MODULE-LINT OK 553`。clippy 由 CI 判定。

## 審查時請留意
- `agent.rs` 779→783 行，是登記工具的最小接線。
- 歷史紀錄新增 `Injected` 類型，舊版續接時會略過該行。
- `-p --tools` 不移除其他預設工具是既有缺口，本 PR 只處理 `Skill`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
