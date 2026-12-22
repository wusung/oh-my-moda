**Task ID:** D-103
**PR:** #612 https://github.com/wusung/oh-my-moda/pull/612
**分支：** D-103-swe-20262210
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210
**Head：** 4388f49906659291cd58e07766217c73f0d3feba
**標題：** D-103: 新增 Skill 工具與技能來源目錄（1/2）
**開立：** task_pr.py 2026-12-22 23:15:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**D-103 尚未完成，清單由第 2 張單實作，兩者須同版出貨。** 本 PR 為 REQ-291 第 1 張，只含技能來源目錄與 `Skill` 工具。

- Task ID：D-103
- 分支：D-103-swe-20262210
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210

## 本次修正（4388f4990）
- 原因：PR 與 main 衝突，唯一衝突檔為 `scripts/module-baseline.json`，兩邊都下修了 `settings.rs` 的行數。
- 做法：併入 main，以 `module_lint.py --write-baseline` 依合併後的檔案重寫基準。`settings.rs` 為 1321（main 為 1328），`loop_.rs` 維持 1159，`register_effective_tools` 維持移除；沒有數值高於 main。
- 除合併與筆記外，沒有其他改動。

## 改動
- `agent/src/skill_catalog/`：依固定順序彙整使用者、專案、自訂命令、外掛、內建技能，去重後供工具與第 2 張的清單共用。
- `agent/src/tool/skill.rs`：新增 `Skill` 工具，互動、`-p`、`Agent` subagent 皆可用；不執行 `run.sh`。
- `agent/src/loop_/skill_call.rs`：技能內文等同一回合全部 `tool_result` 放入後，才以 user 文字送出，避免 anthropic 路徑拆成兩則 user 訊息。
- 權限規則支援 `Skill(名稱)`；設定支援 `skillOverrides`，managed 逐鍵優先。
- 外掛執行時載入會略過損壞的技能；install／validate 維持嚴格。

## 驗收對應
- 達成：AC-291-10、11、12、14、15。
- 部分達成：AC-291-08（呼叫）、13（工具）、16（解析）、17（呼叫）。
- 屬第 2 張：AC-291-01～07、09、18、19，以及上列各項的清單部分。

## 測試（併入 main 後）
- `cargo check --workspace --tests`：通過。
- `cargo test -p oh-my-moda-config`：407 passed，0 failed。
- `tests/d103_skill_tool.rs`：15 passed，0 failed。
- agent crate 的技能與外掛載入單元測試：25＋2 passed，0 failed。
- `module_lint.py`：`MODULE-LINT OK 558`。
- 依 Lead 裁決縮減本機驗證，併入後未重跑全 workspace 測試，由 CI 判定；clippy 同樣由 CI 判定。

## Commits（main..HEAD）
```
4388f4990 D-103: 併入 main 並解 module-baseline 衝突（依合併後實測值重寫）
fe05fb7ee D-103: 併入 main 並解衝突（D-100、D-106）
6b30d978d D-103: 新增 Skill 工具與技能來源目錄（1/2）
```

## 審查時請留意
- `agent.rs` 779→783 行，是登記工具的最小接線。
- 歷史紀錄新增 `Injected` 類型，舊版續接時會略過該行。
- `-p --tools` 不移除其他預設工具是既有缺口，本 PR 只處理 `Skill`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
