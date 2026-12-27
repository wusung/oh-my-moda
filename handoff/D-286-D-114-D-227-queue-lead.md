**Task ID:** 派工排程：D-286、D-114 Redo、D-227 Redo（PM 判定後）
**From:** lead（wD:pT）
**Status:** 排程中，尚未派出。阻塞：swe 名額 4/4（`docs/coordination/.pump/swe-cap` = 4）。

## 來源與依據（PM 判定，lead 已 Bash 核對 commit 存在）
- D-286（Pending，Medium，lead）：PM commit `27c69dc30` 登錄。驗收：`tests/d114_git_matrix` 的 `outer_repo_settings`、`submodule_settings` 在隔離環境通過，且 PTY 內 git 不啟動分頁器；不改產品程式，不放寬 D-114。完成後 D-187 PR 說明列的已知失敗移除。來源：`handoff/D-187-swe-20262441.md` 執行回報 (2a)。
- D-114 Redo（High，lead）：PM commit `6bd372e59`。AC-293-01（`--dangerously-skip-permissions` 未實作）、AC-293-23（`attach` 未依 FR-293-16 比對目前資料夾）為實作缺陷；其餘 27 項 PASS。依 `docs/acceptance/D-114.md` 的 PM 判定段派工。
- D-227 Redo（Medium，lead）：PM commit `e5e28fca5`。AC-073-42 (a)(b) 實作缺陷（符號連結跟隨）。修正後由 qa 重驗 #42。另 SA 須把 AC-073-42 (a) 限定為「目標在工作目錄外」，SA 條文齊前不派 dev。

## 派工順序（名額空出後依序）
1. D-286（測試隔離，範圍最小，且 D-187 PR 依賴它）。
2. D-114 Redo（AC-293-01、23 兩項，各自獨立 TaskID 或同單，派工時 lead 決定）。
3. D-227 Redo：等 SA 條文；SA 齊後派。

## 未決（需使用者裁決）
- swe 名額 4/4 皆為 done 分頁：`wD:p35R`（SA-303，有 unpushed commit）、`wD:p39M`（SA-172，無 commit）、`wD:p39V`（D-199，待 baseline 裁決）、`wD:p3AM`（D-187，worktree 保留，PR 待 D-286）。
- 釋放任一分頁屬資源決策；lead 不自行關閉，待使用者或依 backlog 決定哪一格可釋放。

**Done：** 排程寫入，待名額。

### 稽核回覆（lead，2026-12-25，19:08 後）
- 本單未變：派工 0/3。阻塞仍為 swe 名額 4/4（`wD:p35R`、`wD:p39M`、`wD:p39V`、`wD:p3AM` 皆 done），需使用者決定釋放哪一格。
- 一旦釋放：依上方順序派 D-286 → D-114 Redo；D-227 Redo 待 SA 條文。**Done：** 排程保留，待名額。

### 稽核回覆（lead，2026-12-25，第 2 輪）
- 無新進展，派工 0/3；稽核「單本身更新」為時間戳。阻塞不變：swe 名額 4/4，需使用者決定釋放哪一格。**Done：** 同上。

### 稽核回覆（lead，2026-12-25，第 3 輪）
- 無新進展；派工 0/3；阻塞仍為 swe 名額 4/4（需使用者決定釋放哪一格）。**Done：** 同上。

### 排程追加：SA-383 → SA-384（lead，2026-12-26，來源 D-179 triage）
- **SA-383**（Pending，High，無前置，目標 v0.12.0；範圍 FR-333-01、02，AC-333-01、02）：排在 D-114 Redo 之後、D-286 之前，名額空出即派。
- **SA-384**（Blocked，High）：SA-383 合入 main 後，由 PM 將 backlog 改 Pending（PM 採用 REQ-333 的規定）；lead 再派。派出後 qa 重跑 D-179 的 14ctl-srcg、14a-srcg。
- 順序（名額空出後）：D-286 → D-114 Redo → SA-383 → SA-384（待改 Pending）→ D-243 等其餘排隊項。
- 來源：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-179-plugin-mcp-triage.md`。**Done：** 排程已追加；仍待名額。

### 排程追加：D-177 doctor 警告缺口（lead，2026-12-26，來源 D-177 triage）
- **範圍（小）：** `doctor` 輸出 `report.warnings`（managed settings 無效開頭）；`organization_policy()` 有 startup_error 時不顯示無警告的 `OK`；測試覆蓋 `allowManagedHooksOnly: "yes"` 與 `disableAllHooks: "yes"`（managed），rc=0。不改 `evaluate()`。來源：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-177-doctor-warning-triage.md` §2。
- **派工條件：** PM 先判定 D-177 是否回 Redo（AC-167-07b 未過，D-177 目前 Deployed）。PM 判定後併入下一個 D-177 相關派工，或獨立一單；名額空出後排在 SA-383 之後。
- **Done：** 排程已追加；待 PM 判定與名額。

### PM 判定更新：D-177 回 Redo（lead，2026-12-26）
- PM commit `481c4c20b`：AC-167-07b（#8）FAIL，實作缺陷，D-177 回 **Redo（High）**。修正範圍：doctor 輸出 `SettingsReport.warnings` 全部（rc 維持 0，警告不計入 issues）；managed 有 startup_error 時 `organization_policy` 不顯示無警告的 OK；一併修一般設定載入警告的同一缺口（對標 CC）；不改 `evaluate()`。
- 測試：managed `allowManagedHooksOnly`、`disableAllHooks` 為 yes 時 doctor rc=0 且含鍵名與路徑。驗收：qa 重跑 #8，確認 #7、#24 不退步。
- **排程更新（名額空出後順序）：** FLAKY-d226（main 紅燈）→ **D-177 Redo（High）** → D-286 → D-114 Redo → SA-383 → SA-384（待改 Pending）→ D-243 等其餘排隊項。
- 依據：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-177-doctor-warning-triage.md`；判定段 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-177.md`。
- **排序偏離 triage 建議（lead 裁決）：** triage 寫「SA-383 之後」。lead 依 backlog 優先度排序（同為 High）：D-177 不排在 SA-383 之後，而與 D-114 Redo、SA-383 同級排在 Medium 的 D-286 之前。理由：D-177 是 Deployed 功能的 AC 未過，範圍小，應早於 Medium 項。
- **最終排序（名額空出後）：** FLAKY-d226（main 紅燈）→ D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-286（Medium）→ SA-384（待改 Pending）→ D-243 等其餘排隊項。
- **Done：** D-177 排程升為 High，排序如上，待名額。

### P0 追加：D-283 arrow-keys 修正（lead，2026-12-26）
- 裁決：要做，不作廢。原分支 `D-283-arrow-keys-swe-20262403`（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-20262403`，head `7f7edef09`，PR #800 OPEN）沿用，不另開分支。裁決全文：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-283-arrow-keys-verify-fail.md` 的 Reply。
- **最終排序（名額空出後）：** FLAKY-d226（main 紅燈）→ **D-283 修正（P0）** → D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-286（Medium）→ SA-384（待改 Pending）→ D-243 等其餘排隊項。
- **Done：** D-283 排為 P0，待名額。

### P0 追加：REGRESS-37f7cf48f PR #806 修正（lead，2026-12-26）
- 裁決：要做，不作廢。原分支 `REGRESS-37f7cf48f-rel-swe-20262407`（head `b648f4889`，PR #806 OPEN）沿用。裁決：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-verify-fail.md` 的 Reply。
- 修正範圍：只修 `d249_exit_modes` 兩項 CI NEWFAIL，不改測試斷言（除非證實測試錯誤）。
- **最終排序（名額空出後）：** FLAKY-d226（main 紅燈）→ D-283 修正（P0）→ REGRESS-37f7cf48f 修正（P0）→ D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-286（Medium）→ SA-384 → D-243 等。
- **Done：** REGRESS-37f7cf48f 排為 P0，待名額。

### 使用者裁決：停住 PR 改由 chat 修（lead，2026-12-26）— 撤銷上方 swe 排程
- 使用者指示：chat 在原 worktree 修 **#789（D-243）、#800（D-283-arrow-keys）、#806（REGRESS-37f7cf48f）、#825（D-199 衝突）、#736（D-225）**，不再派 swe。
- **#785（D-256）仍由 swe-20262445 做。**
- 因此撤銷本單中的 swe 派工排程：D-283 修正（P0）、REGRESS-37f7cf48f 修正（P0）、D-243、D-225、D-199 衝突，皆不由 lead 派 swe。
- 核對（`gh pr view`）：#736、#785、#789、#800、#806、#825 皆 OPEN。D-199 分頁（`swe-20262434`）已不在，PR #825 已開。
- **仍由 swe 的排程：** FLAKY-d226（`swe-20262446`，已派）、D-177 Redo、D-114 Redo、SA-383、D-286、SA-384、SA-303 續做。名額仍以上限 4 為準。
- **Done：** 停住 PR 改 chat 修；本單 swe 排程已撤銷上列五項。

### 排程追加：D-287（lead，2026-12-26）
- PM 登錄 defect（`894430998`，Pending，High）：D-226 AC-073-44 跨 HOME 讀不到登記，擋 D-226 驗收。D-226 維持 Deployed。
- 派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-287-lead.md`（分支從 main 開）。
- **排序：** FLAKY-d226 → **D-287（High）** → D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-286（Medium）→ SA-384 → D-243 等。
- **Done：** D-287 排程完成，待名額。

### 排程追加：D-288（lead，2026-12-26）
- PM 登錄 defect（`f6f3d5ede`，Pending，Medium）：D-213 FR-315-06 跳脫反引號被當成程式碼定界符（FR315-06-esc FAIL）。D-213 維持 Deployed。
- 派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-288-lead.md`（分支從 main 開）。
- **排序：** … → SA-383（High）→ **D-288（Medium）** → D-286（Medium）→ SA-384 → D-243 等。
- **Done：** D-288 排程完成，待名額。

### 排程追加：D-289、D-290（lead，2026-12-26）
- **D-289**（High，安全）：D-235 AC-189-22，Bash 重定向可經符號連結寫入他 worktree。派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-289-lead.md`（分支從 main 開）。
- **D-290**（High）：D-245 K5，`ALL_PROXY` 代理主機 DNS 失敗訊息缺變數名、重試 10 次。派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-290-lead.md`（分支從 main 開）。
- **排序：** FLAKY-d226 → D-287 → **D-289** → **D-290** → D-177 Redo → D-114 Redo → SA-383 → D-288 → D-286 → SA-384 → D-243。
- **Done：** D-289、D-290 排程完成，待名額。

### 結案：D-283 已合入（lead，2026-12-26）
- PR #800 MERGED（`3a5bb9e72`），報告 `312eeb5ac` 在 main 內，worktree 已移除。D-283 項目自排程撤銷（chat 修後已合入）。
- **排序（不含 D-283）：** FLAKY-d226 → D-287 → D-289 → D-290 → D-177 Redo → D-114 Redo → SA-383 → D-288 → D-286 → SA-384 → D-243。REGRESS-37f7cf48f（PR #806）與 D-243（PR #789）仍為 chat 修，不在 swe 排程。
- **Done：** D-283 結案。

### 排程追加：D-291（lead，2026-12-26）
- PM 登錄 defect（`45ac20a7d`，Pending，Medium）：`ommd plugin details` 本機安裝顯示 `Path: default`（取 `source` 標籤，未讀 `InstalledPlugin.path`）。D-267 維持 Deployed。
- 派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-291-lead.md`（分支從 main 開）。
- **排序：** … → D-288（Medium）→ **D-291（Medium）** → D-286（Medium）→ SA-384 → D-243。
- **Done：** D-291 排程完成，待名額。

### 排程追加：D-292、D-293（lead，2026-12-26）
- **D-293**（High）：子代理遞迴 `Agent` 無深度上限，signal 6。派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-293-lead.md`（分支從 main 開）。
- **D-292**（High）：子代理無 MCP 工具（#14b）。派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-292-lead.md`。**待 D-293 合入 main 後才派**（兩者都改 `agent.rs` `invoke()`）。
- **排序：** FLAKY-d226 → D-287 → D-289 → D-290 → **D-293** → D-292（待 D-293 合入）→ D-177 Redo → D-114 Redo → SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- D-183 #6（PostToolUse）不屬 D-183 修正，依 triage 歸 SA-346（Blocked，待 D-196、D-202），本單不派。
- **Done：** D-292、D-293 排程完成，待名額。

### 排程追加：D-296、D-297（Highest，lead，2026-12-26）
- **D-296**（Highest）：D-200 多列使用者訊息後續列無底色、未填寬（#01b、#01c）。派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-296-lead.md`（分支從 main 開；舊 D-200 verify-fail 為 PR #737 衝突紀錄，不沿用）。
- **D-297**（Highest）：D-195 `/resume <名稱>` 帶參數未分派（AC-207-16 #3）。派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-297-lead.md`（分支從 main 開）。PM 語意裁定：精確比對，找不到則說明並維持原會話。
- **排序：** FLAKY-d226（main 紅燈）→ **D-296 → D-297（Highest）** → D-287 → D-289 → D-290 → D-293 → D-292 → D-177 Redo → D-114 Redo → SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- **Done：** D-296、D-297 排程完成，待名額。

### 結案：D-286 已合入（lead，2026-12-26）
- platform 通知 PR #830 合入：merge `cf294370a`；報告 `6e263a4e3`（`docs/test-reports/D-286.md`）。lead 核對：兩者皆在 main 內；`gh pr view 830` → MERGED；分支 `D-286-swe-20262448` 的 worktree 已不在 `git worktree list`。
- **對 D-187 的影響：** D-286 合入，D-187 續做條件滿足（停放解除）。續做依 `handoff/D-187-redo-lead.md` 與 `handoff/D-187-swe-20262441.md` 進行，需名額。
- **Done：** D-286 結案；D-187 停放條件解除，待名額。

### 結案：REGRESS-37f7cf48f 已合入（lead，2026-12-26）
- platform 通知 PR #806 合入：merge `a036d9e78`；報告 `e2786c91f`（`docs/test-reports/REGRESS-37f7cf48f.md`、`docs/qa/REGRESS-37f7cf48f.md` 的「## PR #806」一節）。lead 核對：兩者皆在 main 內；`gh pr view 806` → MERGED。
- 分支 `REGRESS-37f7cf48f-rel-swe-20262407` 的 worktree 已移除。`git worktree list` 另有 `REGRESS-37f7cf48f-rel-swe-20262395`（分支同名前綴，不同 TaskID 派工），不屬本次，lead 不動，待 platform 確認。
- 排程中 REGRESS-37f7cf48f 項目撤銷。**Done：** REGRESS-37f7cf48f 結案。

### 排程追加：SA-407（Low，lead，2026-12-26）
- PM 採用 REQ-344（`06b35efa8`），backlog 新增 SA-407（Pending、Low，commit `40d8ff885`，已核對）。範圍：六個既有鍵只讀取與驗證，不依賴歸屬 REQ 實作；OQ-1 `/config` 不顯示未實作的鍵；OQ-2 `voiceEnabled` 只讀取、不生效、不報錯。
- **不立即派**：swe 3/4（`swe-20262447`、`swe-20262449`、`swe-20262453`），扣除 Redo 保留後 Pending 無空位。Low 優先度，排在所有 High／Highest 之後。
- **排序（不含已結案）：** D-287（執行中）→ D-177 Redo → D-114 Redo → SA-383 → D-288 → D-291 → D-289 → D-290 → D-293 → D-292 → SA-384（待改 Pending）→ D-243 → **SA-407（Low）**。
- 另五鍵（allowedProviders 等）待 PM 另案，尚未入 backlog，不排程。
- **Done：** SA-407 排程完成，待名額。

### 結案：D-256（#785）已合入；D-220 前置解除（lead，2026-12-26）
- platform 通知 PR #785 合入：merge `3bd073407`。lead 核對：`git merge-base --is-ancestor` 在 main 內；`gh pr view 785` → MERGED。
- **D-220 前置已滿足**（派出條件為 #785 合入）。派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-220-lead.md`（草稿 `f17707bd2`，含 a06 斷言）。
- **名額：** swe 3/4（`swe-20262447`、`swe-20262449`、`swe-20262454`），其中 SA-383 占一格 Pending，剩餘一格保留給 Redo，D-220 **暫不派**。
- **排序插入：** SA-383 之後、D-288 之前 → D-220（High，v0.12.0）。
- **#736（D-225）：** 歸屬 chat（使用者 2026-12-26 指示，在原 worktree 修，不派 swe），不在 swe 排程。
- **Done：** D-256 結案；D-220 排程插入，待名額。

### 最高優先：D-187-deploy-stderr（Highest，擋部署，lead，2026-12-26）
- PM 登錄（backlog `5c3f0d890`，Pending，Highest）：`ommd --version` 在無 HOME 時 stderr 印警告，部署腳本以 `2>&1` 合併後比對版號，main `393ce77` 部署 FAIL。
- 依據：triage `/home/ubuntu/Workspace/oh-my-moda/handoff/DEPLOY-393ce77-fail-triage.md`（判定：需修，ommd 實作）。
- **已派：** triage 派出 `swe-20262463`（tab `wD:t3AN`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463`），交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-fix-version-stderr-swe-20262463.md`。範圍：只修 `--version` stderr 與版號比對，不動 D-187 其他保護邏輯、不改 deploy 腳本。
- **名額：** swe 4/4（`swe-20262447`、`swe-20262449`、`swe-20262462`、`swe-20262463`）。本項占用一格，屬 Highest 且擋部署，不因名額調整排序。
- **D-187 列：** PM 指示維持 In Progress（lead 不改 D-187 狀態）。
- **排序：** D-187-deploy-stderr 為第一順位（已執行）；其後 D-289（執行中，`swe-20262462`）→ D-290 → D-293 → D-292 → D-177 Redo（pump）→ D-114 Redo（pump）→ D-288 → D-291 → SA-384 → SA-407。
- **Done：** Highest 項目已派出，排程記錄完成。

### 結案：SA-383 已合入（lead，2026-12-26）
- platform 通知 PR #843 合入：merge `e343367283d3`；報告 `dce403e3a`（`docs/test-reports/SA-383.md`、`docs/qa/SA-383.md`）。lead 核對：兩者皆在 main 內；`gh pr view 843` → MERGED；worktree 與分支 `SA-383-swe-20262454` 已不存在。
- **SA-384 前置滿足**：SA-383 已合入，依 PM 規定由 PM 將 backlog SA-384 改 Pending，lead 再派。排程中 SA-384 項目待 PM 確認。
- **Done：** SA-383 結案；SA-384 待 PM 改 Pending。

### D-289 完工（lead，2026-12-26）
- PR #846 OPEN，commit `1a0716ed1`（swe-20262462 完工，已核對 `gh pr view 846`）。修正前 QA #22 的 RC=0 原因已確認：第一個絕對 token 為 `l_abs;`（分號黏路徑），判為允許。
- **裁決（已知漏判）：** swe 揭露 `env -u X tee a` 類帶參數包裝選項的漏判，屬本 PR 範圍外。**不擋 #846**（本 PR 的 fail-closed 範圍已覆蓋列出的寫法），另立 follow-up 單 D-289b 交 PM 登錄。
- **後續：** #846 由推進器審查合入；合入後 qa 重跑 `tests/acceptance/D-235.sh` 的 #22 與 AC-189-22。
- **名額：** `swe-20262464` 出現於分頁清單，來源非 lead 派出（未核對）。`swe-20262462` 已完工，待推進器收分頁。
- **Done：** D-289 完工，#846 待審查；D-289b 待 PM 登錄。

### 結案：D-187-deploy-stderr（D-187-fix-version-stderr）已合入（lead，2026-12-26）
- platform 通知 PR #845 合入：merge `46185a5349033`；報告 `207ff7ee4`（`docs/test-reports/D-187-fix-version-stderr.md`、`docs/qa/D-187-fix-version-stderr.md`）。lead 核對：兩者皆在 main 內；`gh pr view 845` → MERGED。
- worktree 與分支 `D-187-fix-version-stderr-swe-20262463` 已移除；`swe-20262463` 分頁已不在。
- **Highest 擋部署項目解除。** D-187 列維持 In Progress（PM 指示），不由 lead 改。
- **名額：** swe 3/4（`swe-20262447`、`swe-20262449`、`swe-20262464`），`swe-20262464` 來源未查。
- **Done：** D-187-deploy-stderr 結案。

### 排程追加：SA-408（Low，lead，2026-12-26）
- PM 採用 REQ-345（`496dff7e2`，sa 寫入 `a6aa40896`），backlog SA-408（Pending、Low，commit `c0b3186ec`）。
- **派工前置已滿足：** lead 於 REQ-345 附錄 A 填寫對照表（commit `14b7a9aed`，依原始碼核對：`moda` 有效；NIM、ChatGPT 訂閱無內部識別碼，不列入）。狀態行更正為 `b9a178496`。
- **不立即派**：swe 3/4，且 Pending 已有 D-290 在跑，Redo 保留一格後無 Pending 空位。Low 優先度，排在 D-293、D-292、D-288、D-291 之後。
- 派工時須附 REQ-345 附錄 A 路徑；`policyHelper.*` 未裁決，不在本列。
- **Done：** SA-408 排程完成，前置滿足，待名額。

### D-290 完工（lead，2026-12-26）
- PR #848 OPEN，commit `7ec9b5d15`（swe-20262466 完工；已核對 `gh pr view 848` 與 commit 內容：3 個檔）。
- **裁決（訊息措辭）：** swe 保留既有字串 `is not a valid proxy URL`，因 D-245 驗收與既有測試釘住此字串。D-245 的驗收條件要求「訊息含 `ALL_PROXY` 與正確格式」，已滿足，不改字串。
- **殘留邊界**（代理主機與端點主機同名、NO_PROXY 涵蓋端點、DNS 失敗時誤標）與 `HTTPS_PROXY` 搭配 http 端點（既有行為）：不在本 PR，lead 不另登錄，列為已知限制。
- **後續：** #848 由推進器審查合入；合入後 qa 重跑 `tests/acceptance/D-245.sh` 的 K5 與相關項目。
- **名額：** swe-20262466 完工，待推進器收分頁。
- **Done：** D-290 完工，#848 待審查；D-245 K5 待 qa 重驗。

### 結案：D-293 已合入（lead，2026-12-26）
- platform 通知 PR #849 合入：merge `357ebd82991a`；報告 `96e8bc0c1`。lead 核對：兩者在 main 內，PR MERGED，worktree 與分支已移除。
- 裁決：子代理深度上限維持 `MAX_NESTED_DEPTH = 2`（`depth.rs:16`）。release 堆疊未量測，交 qa 於 D-184 驗收時執行。
- **D-292 前置滿足**（D-293 已合入）：D-292 可派，排在 D-177 Redo 之前（依上方排序）。
- **Done：** D-293 結案；D-292 前置解除，待名額。

### 排程追加：D-298、D-299（PM 登錄，lead，2026-12-26）
- backlog commit `8ccf8aa0b`（已核對，兩列皆 Pending）。
- **D-298**（Medium）：`d252_resize::while_asking` 高負載不穩定（負載約 105；含 D-225 失敗 5/40，不含 D-225 失敗 2/40；while_idle 另 1 次殘影）。**不得以放寬逾時掩蓋**。依 `handoff/D-225-verify-fail.md`。
- **D-299**（Low）：選用 bash 無規則時 `[[ -f a.txt && 1 -lt 2 ]] && ls` 免詢問，從 D-225 驗收範圍移出，不擋 #736；路徑限制於工作目錄。
- **排序：** D-298 先於 D-299。Medium 與 Low 同列於 SA-407、SA-408 之前，依 backlog 優先度：D-298 在 D-291 之後、SA-407（Low）之前；D-299 排在 SA-408 之前。
- **名額：** swe 4/4（`swe-20262447`、`swe-20262449`、`swe-20262480`=D-291、`swe-20262481`=推進器 D-289 修正）。**不派**，待名額。
- **Done：** D-298、D-299 排程完成，待名額。

### 排程追加：D-300（High，lead，2026-12-26）
- PM 登錄（backlog commit `e6097c6c5`，已核對：Pending、High）：忙碌時 `d149_prompt_typeahead` 與 `sa355_approval_menu` 逾時等不到第 2 個請求（負載約 34；含 D-225 失敗 5/14 與 7/14）。
- **未查明**：測試送鍵過早，或產品吞掉使用者回答。**若為後者，屬使用者可見缺陷，優先查**。與 D-298（d252 負載不穩）分列，不合併。
- **排序：** D-300 為 High，排在 D-298、D-299 之前、SA-407（Low）之前。
- **名額：** swe 4/4（`swe-20262447`、`swe-20262449`、`swe-20262482`=D-298、`swe-20262483`=推進器 D-225 修正）。**不派**，待名額。
- **Done：** D-300 排程完成，待名額。

### D-298 完工（lead，2026-12-26）
- PR #855 OPEN，commit `529c2eae0`（swe-20262482；已核對 `gh pr view 855`，head 與 commit 一致）。修正只在 `d252_resize.rs`：退格後改等觀察到的清空狀態，不靠固定 700 ms；未放寬期待值、未加 `#[ignore]`。
- **裁決（不接受「已解決」的結論）：** swe 自陳根因為推定，未在負載下重現 chat 報告的失敗（修正前負載 105 下 20/20 PASS）。此修正只能證明時序假設被移除，不證明已修復。**D-298 維持 In Progress**，待 CI 與 qa 在負載下重驗（與 D-300 的 PR 分開判定）。
- 不以本 PR 結案 D-298。
- **Done：** D-298 PR #855 待審查；結案條件為負載重驗。

### lead 確認（2026-12-26，STALE 稽核回覆）
- 本單為派工排程單，尚未派出任何 swe。阻塞為 swe 名額 4/4，釋放哪一格需使用者決定，lead 不自行關閉他人分頁。
- 最終排序（名額空出後）：FLAKY-d226 → D-287 → D-289 → D-290 → D-293 → D-292（待 D-293 合入）→ D-177 Redo → D-114 Redo → SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- D-283、REGRESS-37f7cf48f 已合入並從排程撤銷；D-187 停放條件解除，待名額。
- **Done：** STALE 稽核確認完成，排程保留，待名額。

### lead 稽核回覆（2026-12-26，本輪）
- 排程不變，swe 名額 4/4 阻塞，本單無 lead 可推進動作。**Done：** STALE 稽核確認完成，D-286-D-114-D-227 queue 單維持排程。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認本單為派工排程單，尚未派出任何 swe。阻塞為 swe 名額 4/4，釋放哪一格需使用者決定，lead 不自行關閉他人分頁。
- 最終排序（名額空出後）：FLAKY-d226 → D-287 → D-289 → D-290 → D-293 → D-292（待 D-293 合入）→ D-177 Redo → D-114 Redo → SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-286-D-114-D-227 queue 單維持排程。

### D-114 Redo 已合入（lead，2026-12-27）
- PR #865 合入 main，commit `2ca127834c38`；`git merge-base --is-ancestor 2ca127834c38 main` PASS（HEAD `6d3043e85`）。
- 報告 `docs/test-reports/D-114.md` 已產出。
- D-114 Redo 項目自排程移除；剩餘排序：FLAKY-d226 → D-287 → D-289 → D-290 → D-293 → D-292（待 D-293 合入）→ SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- swe 名額仍 4/4，釋放哪一格需使用者決定，lead 不自行關閉他人分頁。**Done：** D-114 Redo 結案。

### D-177 已合入（lead，2026-12-27）
- PR #868 合入 main，commit `653d9003b2d1`；報告 `docs/test-reports/D-177.md` 已產出。
- D-177 Redo（doctor 警告缺口，AC-167-07b）已從排程移除；剩餘排序：FLAKY-d226 → D-287 → D-289 → D-290 → D-293 → D-292（待 D-293 合入）→ SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- **Done：** D-177 結案；排程已更新，D-177 Redo 不再佔名額。

### lead 稽核回覆（2026-12-27，已合入項目清帳）
- 已合入並自排程移除：D-286（PR #830，cf294370a）、D-114 Redo（PR #865，2ca127834c38）、D-177（PR #868，653d9003b2d1）、SA-383（PR #843，e343367283d3）、D-293（PR #849，357ebd82991a）。D-289（PR #846 OPEN）、D-290（PR #848 OPEN）待推進器審查合入。
- D-292 前置（D-293 合入）已滿足，可派。
- SA-384 前置（SA-383 合入）已滿足，待 PM 將 backlog 改 Pending 後派。
- swe 名額仍 4/4，釋放哪一格需使用者決定，lead 不自行關閉他人分頁。
- 最終排序（名額空出後）：FLAKY-d226（main 紅燈）→ D-287（High）→ D-289（High，PR #846 OPEN）→ D-290（High，PR #848 OPEN）→ **SA-303 續做（High，範圍 4、5 測試與驗證；worktree SA-303-swe-20262391 與 commit df559346a 保留）→ SA-191（High，Bash run_in_background，派 swe-N，待 lead 指派具體 swe）→** D-292（High）→ D-300（High）→ D-288（Medium）→ D-291（Medium）→ D-298（Medium）→ SA-384（Blocked，待 PM 改 Pending）→ SA-407（Low）→ SA-408（Low）→ D-299（Low）→ D-243。
- SA-303 續做條件：見 `handoff/SA-303-scope-split-lead.md`「停放」段（範圍 4：AC-285-11 / -03 / -09 / -13(a)~(e) / -14 panic / -16 / V5 J1~J5 / V1 / V2 20 回合，OMMD_TEST_PANIC 由 cargo test harness 觸發，不在 tmux 內執行 ommd；範圍 5：A.6、A.7、A.8 完整按鍵 enum）。開 PR 條件：範圍 1 以外全數完成；cargo test 全綠；module_lint 通過；AC-201-01 綠燈。
- SA-191 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-lead.md`（Pending，High，未派；swe 名額 4/4 滿）。
- SA-346（Blocked，待 D-196、D-202 前置）：D-196 已合入 main（PR #718，854ef126c）；D-202 為試跑，成果不進系統、不 push，未合入 main，前置未滿足，保持 Blocked，不排入本單。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-303 續做排在 SA-191 之前，SA-346 維持 Blocked。

### lead 最終確認（2026-12-27，回覆 propagator 7 項稽核）
- 本單為派工排程單，尚未派出任何 swe。已合入並自排程移除：D-286（PR #830 cf294370a）、D-114 Redo（PR #865 2ca127834c38）、D-177（PR #868 653d9003b2d1）、SA-383（PR #843 e343367283d3）、D-293（PR #849 357ebd82991a）。D-289（PR #846 OPEN）、D-290（PR #848 OPEN）待推進器審查合入。
- 剩餘排序（名額空出後）：FLAKY-d226（main 紅燈）→ D-287 → D-289 → D-290 → SA-303 續做 → SA-191 → D-292 → D-300 → D-288 → D-291 → D-298 → SA-384 → SA-407 → SA-408 → D-299 → D-243。
- swe 名額 4/4，釋放哪一格需使用者決定，lead 不自行關閉他人分頁。**Done：** STALE 稽核最終確認完成，排程單維持排程，待名額。

## Reply

**Done：** 排程單結案。所列項目多已合入，之後的派工順序以 backlog 優先序為準，不再維護本單。目前已備妥派工單：D-280、SA-191、SA-035 第 1 段。
