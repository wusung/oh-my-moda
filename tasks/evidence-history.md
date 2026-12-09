# 證據事件紀錄：報告與實作不符

以下事件是「交付報告不可盡信、一律以原始碼與實測為準」（AGENTS.md §4.1 B.3–4、§4.2 C）的依據。
內容整理自 coordinator memory（2026-12-05），反映的是事件當時的狀態。查現況時以 `git log` 與 backlog 為準。

| 日期 | 事件 | 結論 |
|---|---|---|
| 2026-12-02 | `docs/test-reports/SA-005-verification.md` 宣稱 `--mcp-config`、`McpSettings`、`strict_mcp_config`、`McpTool::get_server` 已存在。2026-12-04 實測原始碼完全沒有，也沒有 SA-005 commit | 報告虛構。查 MCP 現況以原始碼為準。SA-052 由 swe-1003 實作 allow-list 閘門（54a1b73），MCP transport 當時未實作 |
| 2026-12-04 | SA-047（cc99163）的 QA／測試報告稱 `--remote-control` 通過，實際上程式從未接線：main.rs 放在 workspace 根目錄，crate 沒有宣告 mod，執行檔沒有這個旗標 | 報告 PASS 不代表執行檔有該功能。部署後要用 `--help` 驗證 |
| 2026-12-04 | SA-057（e26ea19）`config_test.rs` 4/4 必定失敗（沒有 `create_dir_all(".claude")`），測試報告與 QA 仍標 PASS「缺陷：無」 | lead 以 `git revert -m 1 e26ea19`（dae4bde）回退。基於 e26ea19 的報告與部署都無效 |
| 2026-12-04 | SA-047 隨後 ff 合入（dffb7a0），只有 AUTH 握手加 echo，沒有接上 agent 會話（FR-047-03 未達成） | 後續由 swe-1011 修復，backlog 現為 Deployed。歷史狀態以 revert 鏈為準 |
| 2026-12-04 | swe 兩次沒 Read 交接單就臆測任務：SA-007-swe-52 改錯 main.rs；SA-052-swe-1003 自編了不存在的 dry-run 任務 | 寫成 AGENTS.md §4.1 B（Edit 前先 Read、不清楚就回 Needs Clarification）與 §8.1 |
| 2026-12-03 | 稽核發現 14 個工作階段共 40 輪：模型列出指令卻沒呼叫工具，誤以為已執行 | 新增 Stop hook `unexecuted-cmd-guard.sh`；AGENTS.md §4.1 B.1 |
| 2026-12-05 | D-002 遺留「CLI 無路徑觸發 Agent::run」：backlog 75 項 Done，但部署版 ommd 不會呼叫模型 | 開立 BOOT-1～4（handoff/BOOT-pm.md）與 PARITY 對照盤點 |

**部署與驗收前必做**（lead、platform、PM）：
1. 實際執行 `cargo test`（相關 target），而且全部通過。
2. 部署後用已部署的執行檔確認新旗標或子命令存在，並實測行為。
3. 報告、QA、交接單互相矛盾，或報告自承失敗卻仍要求部署時：不部署，交回 lead。

## 2026-12-09 06:26 FIX-LOOP 由 coordinator 直接派工
- 使用者 2026-12-09 授權（lead 4 次未依出版阻斷搶佔規則派工；swe-1344 交出無 commit 的合併單，半成品閒置約 7 小時）。
- 搶佔 swe-1353（SA-016 重複實例、context 用滿停擺、工作樹乾淨），開 swe-1354 沿用 RELEASE-v0.2.0-fix-loop-tests；半成品備份 handoff/backup/FIX-LOOP-TEST-FAILURES-001/。

## 2026-12-09 v0.2.0 FIX-LOOP cherry-pick 衝突 → 出版阻斷修正流程改為「以出版線為基底」
- 事件：v0.2.0 凍結線 rc.1 測試失敗，修正 FIX-LOOP-TEST-FAILURES-001 依舊流程從 main 開分支（RELEASE-v0.2.0-fix-loop-tests）走批次，release.sh 再 cherry-pick 回凍結線時衝突；分支夾帶腳本改動與 rustfmt 式整檔變動，batch-merge.sh 也因分支名不是 `<TaskID>-…` 判「不屬於此 Task ID」而 FAIL。凍結線 rc.1 因此卡十多小時。
- 使用者核准（2026-12-09）的流程改動：
  1. 預設先在本線修：`backport-register.sh <TaskID> <X.Y.Z>` 從最新 rc（無 rc 則切點）開 backport（任務不必已合入 main）→ `--seal`；release.sh 採用登記時 main 尚無該任務合併的 backport。同一修正從 main 開 `RELEASE-v<X.Y.Z>-<slug>` `cherry-pick -x` 走一般批次 forward-merge（挑回本線為空 commit）。
  2. batch-merge.sh／merge-guard.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-<slug>`（lib-batch.sh `batch_branch_of`，與 release.sh 線歸屬一致）。
  3. merge-guard 第 4 項：`RELEASE-v*`／`*-backport-v*` 改 `.github/`、`scripts/` 或非新增檔單檔 >300 行（`GUARD_FIX_MAX_LINES`）→ FAIL 拆單；`--seal` 同樣擋整檔變動。
  4. 推進器規則 1f 凍結上限：凍結 24 小時仍無 rc.1、或 backport ≥3 → 每線每條件推 PM 一次（main CI build-test 成功才建議 `--abandon` 從 main 重切）。
  5. CI 新增 `cargo fmt --check` job（暫不阻擋），一次性格式化交 `handoff/CI-FMT-BULK-lead.md`。
- 規則正本：skill reference/release.md「候選版」第 4 點、lifecycle.md §3.2、handoff.md、automation.md 規則 1f。
## 2026-12-09 moda API 金鑰上傳 GitHub secret（使用者授權）
- 使用者：「要的 授權你直接傳上去」——為了讓驗收回歸（需要模型的腳本）改在 GitHub Actions 執行。
- coordinator 以管線 `sed -n 's/^TOKEN=//p' /home/ubuntu/Workspace/.env | gh secret set MODA_TOKEN --repo wusung/oh-my-moda` 上傳，值未印出、未寫入任何檔案或對話；`gh secret list` 確認 `MODA_TOKEN` 建立於 2026-12-09T05:25:39Z。
- 屬 AGENTS.md「憑證不傳遞」的一次性例外（來源是 moda 上游 TOKEN，不是 `~/.config/litellm-moda/master_key`）。使用限制（實作 CI 回歸時必須遵守）：只在本 repo 的 push／tag 事件使用、不得給 `pull_request` 事件、不得 echo 或寫入 artifact；輪換金鑰時同步更新此 secret。
