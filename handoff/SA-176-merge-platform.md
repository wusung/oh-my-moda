**Task ID:** SA-176
**PR:** #443 https://github.com/wusung/oh-my-moda/pull/443
**分支：** SA-176-swe-20261904
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-176-swe-20261904
**Head：** 4d949dccbefba9a0ee45f69c6f0226b5c3f41fc8
**標題：** Redo sweep 不限 UUID 檔名＋命令結束前等待 sweep 完成
**開立：** task_pr.py 2026-12-20 05:59:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-176（Redo：驗收失敗退回）
**分支：** SA-176-swe-20261904
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-176-swe-20261904
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-176-swe-20261904.md

## Commits（main..HEAD）
- 4d949dccb SA-176: Redo sweep 不限 UUID 檔名＋命令結束前限時等待 sweep 完成

## 根因
- 主因：`sweep_sessions`／`sweep_plans` 以 `is_uuid` 過濾檔名；QA 驗收腳本以 `exp-0001`、`orph-0005`、`old-0010`、`pers-0011`、`sess-0013-1.md` 預置，全被略過。以 UUID id 對同一 binary 實測：`session cleanup sweep: candidates=1 deleted=1`（sweep 有跑）。
- 次因：sweep 為背景執行緒、無人等待；`session list` 等短命子命令可能在 sweep 完成前退出（競態）。

## 逐條對應退回原因
| 退回 | 修正 |
|---|---|
| #1 AC-176-01 exp-0001 兩檔未刪 | sessions 目錄（ommd 專屬）不再要求 UUID；record 須可解析且 `id` 欄位＝檔名主幹（新增防護，避免誤刪非 session JSON） |
| #5 AC-176-05 孤兒 orph-0005.messages.jsonl 未刪 | 孤兒逐字稿主幹不限 UUID（排除 `.` 開頭隱藏檔） |
| #10 AC-176-10 35 天前 old-0010 未刪 | 同 #1 |
| #11 AC-176-11 --no-session-persistence 下 pers-0011 未刪 | 同 #1（sweep 本來就不受該旗標影響） |
| #13 AC-176-13 sess-0013-1.md 未刪 | 預設 plans 目錄（~/.moda/plans，ommd 專屬）不限 session-id 形式；自訂 plansDirectory 仍只認 UUID（ommd 建立的檔名一律 UUID，避免刪到使用者自己的 `notes-1.md`） |
| 競態（全部短命子命令） | `commands/dispatch.rs::run_command` 結束前 `finish_startup_sweep(2s)`；啟動仍不等待（FR-176-03） |

## 未做（範圍外）
- #8（雙 ommd 並行）、#9b（`--debug` 旗標）、#12（互動 picker）：驗收檔註明為環境／旗標限制，PM 判定不影響結果；不實作。
- REQ 文字 `<uuid>.json` 未改（REQ 屬 SA）；實作放寬檔名的理由見上，請 SA 視需要同步 REQ 措辭。

## 驗證
- 新增整合測試 `crates/oh-my-moda-cli/tests/session_retention_startup.rs`：走 `ommd --settings <檔> session list` 真實路徑、使用 QA 形式 id（AC-176-01／02／05／06／10／11／13），修正前 5/5 FAIL、修正後 5/5 PASS。
- 單元測試新增：非 UUID id 清除、id 與檔名不符不刪、未 spawn 時 finish 立即返回、預設 plans 目錄檔名規則。
- `cargo check --workspace --tests` OK；`cargo test --workspace --no-fail-fast`：84 個 test result 全 ok，合計 1336 passed／0 failed。
- `module_lint.py`：MODULE-LINT OK 336。
- QA 驗收腳本 `tests/acceptance/SA-176.sh` 對本次 debug binary：#1～#7、#9a、#10、#11、#13 PASS；#8／#9b／#12 SKIP（同 QA）；#9c 本機 FAIL，原因是沙盒 HOME 沒有 API 金鑰（rc=1，stdout 仍是純 JSON `{"...is_error":true...}`），與 sweep 無關，QA 部署環境下原本就是 PASS。

## 驗收條件
REQ-176 AC-176-01～13（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-176-session-retention.md），重點重驗 #1／#5／#10／#11／#13。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #443 3bbaf2bbb7c6f4bb52c37079e09f1f815bb42934（pr_merge.py）
