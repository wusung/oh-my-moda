**Task ID:** D-103
**PR:** #612 https://github.com/wusung/oh-my-moda/pull/612
**分支：** D-103-swe-20262210
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210
**Head：** 4af55c14f47dd2ffd30dbc5718f56ab04a7fc762
**標題：** D-103: 新增 Skill 工具與技能來源目錄（1/2）
**開立：** task_pr.py 2026-12-23 05:14:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**D-103 尚未完成，清單由第 2 張單實作，兩者須同版出貨。** 本 PR 為 REQ-291 第 1 張，只含技能來源目錄與 `Skill` 工具。

- Task ID：D-103
- 分支：D-103-swe-20262210
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210

## 本次修正：併入 main 並解衝突
head 3de8fc425 已 review PASS，等合併期間 main 合入 PR #649（權限規則判定搬到 `loop_/rule_decision.rs`），再次衝突。

- 處理期間 main 又合入 SA-210，已一併併入；`config/src/lib.rs` 兩邊各加一行 `mod`，都保留。
- `scripts/module-baseline.json`：以 `module_lint.py --write-baseline` 依合併後的檔案重寫，沒有數值高於 main：`loop_.rs` 1153（main 1158）、`settings.rs` 1321（main 1328）。
- 其餘檔案由 git 自動合併，沒有其他手動修改。
- 前一輪不屬於 D-103 的 `classifier/tests.rs` 一行修改已不在本 PR：main 已自行修正，該檔與 main 相同。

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

## 測試（合併後的程式碼）
- `cargo check --workspace --tests`：通過。
- 完整測試：2367 passed，0 failed，4 ignored。分成 `-p oh-my-moda-cli`（1042 passed）與其餘 crate（1325 passed）兩組執行，合起來涵蓋整個 workspace。
- 其中 `d103_skill_tool` 15 passed，`sa180_classifier_model` 5 passed。
- `module_lint.py`：`MODULE-LINT OK 611`。
- clippy 未在本機執行，由 CI 判定。
- 已知偶發：`d128_classifier_unclear_reply_is_refused_in_interactive_mode` 在前一輪曾偶發失敗，症狀與 main 既有競態 D-149 相同；本輪通過。
- 以上在 350d543fa 執行；之後再併一次 main 沒有衝突，只帶入文件、交接單與驗收腳本，`crates/`、`Cargo.*`、`scripts/` 都沒有變動，因此未重跑。

## Commits（main..HEAD，first-parent）
```
4af55c14f Merge branch 'main' into D-103-swe-20262210
350d543fa D-103: 併入 main 並解衝突（SA-210、PR #649），依合併後實測值下修 module-baseline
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

**已合入：** PR #612 5a2a7a4bb132f5c8ec764a8c26ae46c709c2c114（pr_merge.py）
