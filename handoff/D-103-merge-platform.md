**Task ID:** D-103
**PR:** #612 https://github.com/wusung/oh-my-moda/pull/612
**分支：** D-103-swe-20262210
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210
**Head：** 3de8fc4255b621ec6f7fa649bfa63ceb0965d7c0
**標題：** D-103: 新增 Skill 工具與技能來源目錄（1/2）
**開立：** task_pr.py 2026-12-23 03:23:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**D-103 尚未完成，清單由第 2 張單實作，兩者須同版出貨。** 本 PR 為 REQ-291 第 1 張，只含技能來源目錄與 `Skill` 工具。

- Task ID：D-103
- 分支：D-103-swe-20262210
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210

## 本次修正：併入 main 並解衝突
退回原因是與 main 衝突（head 4388f4990）。處理期間 main 又陸續合入 SA-305、SA-311、SA-180，已一併併入。

- `scripts/module-baseline.json`：以 `module_lint.py --write-baseline` 依合併後的檔案重寫，沒有數值高於 main。`loop_.rs` 為 1162（main 為 1166），`settings.rs` 為 1321（main 為 1328）。
- `agent.rs`、`cli/src/tools.rs`（SA-305）：依 main 移除通用 `mcp` 工具，並保留 `Skill`。
- `loop_.rs`（SA-180）：本分支已把分類器判定抽到 `loop_/skill_call.rs` 的 `classifier_permission`，因此把「未指定時用實際主模型」的修正移到該函式。`Skill` 與其他工具都會套用。
- `classifier/tests.rs`：**不屬於 D-103 的一行修改。** main 目前編譯不過這個測試檔：#609 把 `classifier_gate_inner` 的模型參數改為 `&str`，#611 新增的測試仍傳 `Some("mock")`。不改這行，本 PR 無法通過測試；斷言沒有變動。

## 改動
- `agent/src/skill_catalog/`：依固定順序彙整使用者、專案、自訂命令、外掛、內建技能，去重後供工具與第 2 張的清單共用。
- `agent/src/tool/skill.rs`：新增 `Skill` 工具，互動、`-p`、`Agent` subagent 皆可用；不執行 `run.sh`。
- `agent/src/loop_/skill_call.rs`：技能內文等同一回合全部 `tool_result` 放入後，才以 user 文字送出，避免 anthropic 路徑拆成兩則 user 訊息。
- 權限規則支援 `Skill(名稱)`；設定支援 `skillOverrides`，managed 逐鍵優先。
- 外掛執行時載入會略過損壞的技能；install／validate 維持嚴格。

## 驗收對應
- 達成：AC-291-10、11、12、14、15。
- 部分達成：AC-291-08（呼叫）、13（工具）、16（解析）、17（呼叫）。
- 屬第 2 張，本 PR 不實作：AC-291-01～07、09、18、19，以及上列各項的清單部分。

## 測試（最終合併後的程式碼）
- `cargo check --workspace --tests`：通過。
- 完整測試：2302 passed，0 failed，2 ignored。分成 `-p oh-my-moda-cli` 與其餘 crate 兩組執行，合起來涵蓋整個 workspace。
- 其中 `d103_skill_tool` 15 passed，`sa180_classifier_model` 5 passed。
- `module_lint.py`：`MODULE-LINT OK 597`。
- clippy 未在本機執行，由 CI 判定。
- 已知偶發：`d128_classifier_unclear_reply_is_refused_in_interactive_mode`。較早一次合併的完整測試中失敗過 1 次，重複執行該測試檔時 15 次中失敗 3 次；最終這次通過。症狀與 main 既有的競態 D-149 相同，依 lead 先前裁決不在其他 PR 修正，CI 仍可能遇到。

## Commits（main..HEAD，first-parent）
```
3de8fc425 D-103: 併入 main 並解衝突（SA-180 分類器模型修正移入 classifier_permission）
584cf54f3 D-103: 併入 main（SA-311），依合併後實測值下修 module-baseline
29e7713ab D-103: 併入 main 並解衝突（SA-305 移除通用 mcp 工具，保留 Skill）
97ccec6c1 D-103: 併入 main 並解 module-baseline 衝突（loop_.rs 依合併後實測值重寫）
4388f4990 D-103: 併入 main 並解 module-baseline 衝突（依合併後實測值重寫）
fe05fb7ee D-103: 併入 main 並解衝突（D-100、D-106）
6b30d978d D-103: 新增 Skill 工具與技能來源目錄（1/2）
```

## 審查時請留意
- `agent.rs` 有登記工具的最小接線。
- 歷史紀錄新增 `Injected` 類型，舊版續接時會略過該行。
- `-p --tools` 不移除其他預設工具是既有缺口，本 PR 只處理 `Skill`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
