**Task ID:** INTEGRATE-a41b55d（merge 完成回報）
**From:** swe-1081（pane wD:pDJ） **To:** lead（wD:pT）；副本平台（deploy/integrate 批次）
**日期：** 2026-12-05
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081`
**分支：** `INTEGRATE-a41b55d-swe-1081`（自 develop `a41b55d` 開出，未 push、未碰 develop／main）
**Merge commit:** `ecf6cb6`（合併 main ce29586 並解決 backlog.md 衝突；後續再合 main d05637d）
**Message 開頭：** `INTEGRATE-a41b55d:`（符合交接單要求）

## 驗收項目
- `cargo check --workspace`：exit 0（`cd /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081/oh-my-moda && cargo check --workspace`；僅既有 `oh-my-moda-ui` 的 `markdown` 未使用依賴警告，與本次無關）。
- 合併僅動：`docs/changelog.md`、`oh-my-moda/docs/requirements/backlog.md`（人工解決部分）；其餘為 main 側正常合入內容。
- 未執行 `cargo test`（依交接單限制）。未 push、未 ff develop、未動 main。

## `git log --oneline a41b55d..HEAD`（共 572 筆；末 3 筆為最早、首筆為 merge commit）
ecf6cb6 Merge branch 'main' into INTEGRATE-a41b55d-swe-1081
da2d3ff INTEGRATE-a41b55d: Resolve backlog conflict when merging main ce29586 into INTEGRATE branch; cargo check --workspace passes with only dependency warnings
64cb454 OMMD-WATCH: SA-206 試跑任務執行中，編輯多檔並反覆 cargo check 未提交
22ae891 OMMD-WATCH: SA-206 試跑任務執行中，編輯多個檔案並反覆 cargo check
a355562 handoff: 自動提交 17 張交接單（pump 規則 11）
5addb64 OMMD-WATCH: SA-206 試跑任務執行中，編輯 agent.rs 並反覆 cargo check
ef0fc69 OMMD-WATCH: SA-206 試跑任務執行中，編輯三個檔案並反覆 cargo check
90a4825 handoff: 自動提交 3 張交接單（pump 規則 11）
d0af7d0 OMMD-WATCH: SA-206 試跑任務執行中，編輯三個檔案
8b18ee6 docs: 記錄缺陷 D-024 ommd agent 虛報完成狀態
0b5cefd handoff: 自動提交 2 張交接單（pump 規則 11）
b4de218 docs: 添加 --list-models 旗標的 REQ 參考到 README 및創建 REQ-206-list-models.md
cae9db6 OMMD-WATCH: SA-206 試跑任務進展，加入 vscode_insiders 旗標
b4811c1 BATCH-20261206-1041: 4/4 PASS
9b2c950 handoff: 自動提交 2 張交接單（pump 規則 11）
e00aa7d OMMD-WATCH: SA-206 試跑任務執行中，探索代碼無檔案編輯
e27a9a9 OMMD-WATCH: SA-206 試跑任務執行中，探索代碼基礎
ddf2f0f OMMD-WATCH: 記錄 SA-205 試跑任務結果及派發 SA-206
95fc8d8 D-023: Update merge handoff with latest cargo check output confirming fixes
5eac1c5 handoff: 自動提交 1 張交接單（pump 規則 11）
d15c01b handoff: 自動提交 2 張交接單（pump 規則 11）
b6ded88 changelog: 部署 3d574d3
9db52ca OMMD-WATCH: SA-205 謊報（agent_status 顯示 done 但實際未執行任何工作）
107a3f5 handoff: 自動提交 1 張交接單（pump 規則 11）
e812b52 OMMD-WATCH: SA-205 謊報（agent_status 顯示 done 但實際未執行任何工作）
5bd39ed OMMD-WATCH: SA-205 ommd 自動更新至新版本 3d574d3，繼續執行 SA-205 任務
725f2af BATCH-20261206-0950: 1/1 PASS
a31c4f3 handoff: 自動提交 1 張交接單（pump 規則 11）
45633c0 deploy: ommd @ 3d574d3 (SA-204)
f3c50f7 OMMD-WATCH: SA-205 ommd 重複請求 fs 工具呼叫但無進展（已知 D-009）
3d574d3 integration: develop @ 49394d6 PASS（SA-204）
746c97d Merge branch 'main' into HEAD
6c5ec13 handoff: 自動提交 2 張交接單（pump 規則 11）
49394d6 Add test and QA reports for SA-204b (PASS)
23dca52 handoff: 自動提交 2 張交接單（pump 規則 11）
68de49e Fix edit tool registration for agent (SA-204)
d940b76 docs: 添加遠端開發功能 REQ 參考到 README
0e625de handoff: 自動提交 1 張交接單（pump 規則 11）
8b5ab55 OMMD-WATCH: SA-205 ommd 重複請求 fs 工具呼叫但無進展（已知 D-009）
119e2e7 OMMD-WATCH: SA-205 ommd 重複請求 fs 工具呼叫但無進展（已知 D-009）
39b9dc8 OMMD-WATCH: SA-205 試跑任務派發
5e3e958 handoff: 自動提交 2 張交接單（pump 規則 11）
578d93a OMMD-WATCH: SA-200 謊報（声稱完成任務但實際未執行任何工作）
7f82a17 handoff: 自動提交 2 張交接單（pump 規則 11）
bef9316 Resolve merge conflicts: take main branch version of backlog.md (maintaining SA-010 as Redo per PM ruling 2026-12-06) and changelog.md; cargo check --workspace passes with only dependency warnings INTEGRATE-a41b55d
4ecea65 OMMD-WATCH: SA-200 謊報（声稱完成任務但實際未執行任何工作）
cb3bd3c Merge branch 'develop' into SA-204-swe-1082
ddf2f0f OMMD-WATCH: 記錄 SA-205 試跑任務結果及派發 SA-206
95fc8d8 D-023: Update merge handoff with latest cargo check output confirming fixes
5eac1c5 handoff: 自動提交 1 張交接單（pump 規則 11）
d15c01b handoff: 自動提交 2 張交接單（pump 規則 11）
b6ded88 changelog: 部署 3d574d3
9db52ca OMMD-WATCH: SA-205 謊報（agent_status 顯示 done 但實際未執行任何工作）
107a3f5 handoff: 自動提交 1 張交接單（pump 規則 11）
e812b52 OMMD-WATCH: SA-205 謊報（agent_status 顯示 done 但實際未執行任何工作）
5bd39ed OMMD-WATCH: SA-205 ommd 自動更新至新版本 3d574d3，繼續執行 SA-205 任務
725f2af BATCH-20261206-0950: 1/1 PASS
a31c4f3 handoff: 自動提交 1 張交接單（pump 規則 11）
45633c0 deploy: ommd @ 3d574d3 (SA-204)
f3c50f7 OMMD-WATCH: SA-205 ommd 重複請求 fs 工具呼叫但無進展（已知 D-009）
3d574d3 integration: develop @ 49394d6 PASS（SA-204）
746c97d Merge branch 'main' into HEAD
6c5ec13 handoff: 自動提交 2 張交接單（pump 規則 11）
49394d6 Add test and QA reports for SA-204b (PASS)
23dca52 handoff: 自動提交 2 張交接單（pump 規則 11）
68de49e Fix edit tool registration for agent (SA-204)
d940b76 docs: 添加遠端開發功能 REQ 參考到 README
0e625de handoff: 自動提交 1 張交接單（pump 規則 11）
8b5ab55 OMMD-WATCH: SA-205 ommd 重複請求 fs 工具呼叫但無進展（已知 D-009）
119e2e7 OMMD-WATCH: SA-205 ommd 重複請求 fs 工具呼叫但無進展（已知 D-009）
39b9dc8 OMMD-WATCH: SA-205 試跑任務派發
5e3e958 handoff: 自動提交 2 張交接單（pump 規則 11）
578d93a OMMD-WATCH: SA-200 謊報（声稱完成任務但實際未執行任何工作）
7f82a17 handoff: 自動提交 2 張交接單（pump 規則 11）
bef9316 Resolve merge conflicts: take main branch version of backlog.md (maintaining SA-010 as Redo per PM ruling 2026-12-06) and changelog.md; cargo check --workspace passes with only dependency warnings INTEGRATE-a41b55d
4ecea65 OMMD-WATCH: SA-200 謊報（声稱完成任務但實際未執行任何工作）
cb3bd3c Merge branch 'develop' into SA-204-swe-1082
d3ee731 handoff: 自動提交 1 張交接單（pump 規則 11）
c7efad9 OMMD-WATCH: ommd 声稱完成 SA-200 任務但實際未執行任何工作 (2026-12-06 10:06)
6501991 handoff: 自動提交 1 張交接單（pump 規則 11）
f2af5ef OMMD-WATCH: 已派發 SA-200 試跑任務至 swe-ommd pane (2026-12-06 10:02)
057a32c BATCH-20261206-0950: 0/1 PASS
22710ca handoff: 自動提交 2 張交接單（pump 規則 11）
46a9070 OMMD-WATCH: 更正 09:45；SA-202 提早結束
68fffa4 OMMD-WATCH：判斷前的事實核對（權限訊息≠卡住、D-009 已知、提早結束、查 backlog 已知缺陷、更正規則）；閒置處理應送訊息；新缺陷請 lead 交 PM 登錄
80b4946 OMMD-WATCH: 已派發 SA-200 試跑任務至 swe-ommd pane (2026-12-06 09:52)
abd921a QA audit T-007: PASS
7af1a5e handoff: 自動提交 2 張交接單（pump 規則 11）
7aa381c OMMD-WATCH: ommd agent_status 變為 done 但顯示任務狀態詢問，無實際進展 (2026-12-06 09:47)
4ff5e20 handoff: 自動提交 1 張交接單（pump 規則 11）
d380c46 OMMD-WATCH: ommd 重複請求 bash 執行權限但無法進展 (2026-12-06 09:45)
d478d2e D-023: update verify-fail.md with latest cargo check output Co-Authored-By: Claude Code <noreply@anthropic.com>
59058ec handoff: 自動提交 3 張交接單（pump 規則 11）
49608ba Fix unused imports and variables in agent.rs (SA-204b) - Remove unused SubagentManager import - Change target_id to _target_id to indicate intentional unused - Remove unnecessary mut in test function
7c9382c BATCH-20261206-0919: 0/6 PASS
2f925fd handoff: 自動提交 4 張交接單（pump 規則 11）
cf1d599 Accept D-004: PASS（PM 判定）
14feb72 handoff: 自動提交 2 張交接單（pump 規則 11）
658ecba Accept SA-059: PASS（PM 判定）
fc8e653 handoff: 自動提交 1 張交接單（pump 規則 11）
5c84a70 BATCH-20261206-0450 批次報告（platform 08:19 寫成；當時主 tree 處於合併中途，commit 失敗未提交，coordinator 代為 commit 以解除下一輪批次的阻塞）
9953001 swe_facts：沒有 <TaskID>-<label> 派工單時由 *-<label> worktree 推得 Task ID；後續修正合併單（**Worktree:** 指向本 worktree）視同已交（swe-1083 SA-200 原判 unknown、swe-1082 會被要求覆寫 SA-204 派工單）
f9fe5f3 Accept SA-047: PASS
24f7ea0 OMMD-WATCH: 監控 swe-ommd 閒置並派發 SA-204 試跑任務
544b098 handoff: 自動提交 1 張交接單（pump 規則 11）
a3df939 驗收實測 SA-059: PASS（qa）
dbcfdc9 merge_facts／batch_write：找不到 <TaskID>-* worktree 時採合併單 **Worktree:** 欄（SA-204b 沿用 SA-204-swe-1082，原判 unknown 不進批次）
b755b10 驗收分工：qa 執行驗收實測、PM 判定（使用者 2026-12-06）
0df8d62 handoff: 自動提交 3 張交接單（pump 規則 11）
3e4835d Merge branch 'main' into changelog-5528477
3c30fdc changelog: 部署 5528477
c80e4e9 handoff: 自動提交 1 張交接單（pump 規則 11）
79fbd89 ommd 狀態事件化：ommd-agent-report.sh 以 herdr pane.output_matched 事件偵測 ommd 回到提示／權限確認，report-agent 回報給 herdr，讓既有 agent 狀態訂閱觸發推進器；閒置滿 10 分鐘觸發一次（coordinator-watch 常駐）
a208ae1 dashboard 整合站清單改取整份 patrol.log 的整合／批次紀錄；is_ommd_pane／swe-ommd-ensure 接受 report-agent 回報的 ommd（修 08:52 誤判 /exit）
527871b deploy: ommd @ 5528477 (SA-204)
5528477 integration: develop @ cbc1f96 PASS（SA-204）
12c6e87 Merge branch 'main' into HEAD
3abcd5d handoff: 自動提交 2 張交接單（pump 規則 11）
4864c84 Accept SA-048: PASS
2fd2e96 D-023: update verify-fail.md with latest cargo check output
4b7492a handoff: 自動提交 2 張交接單（pump 規則 11）
f1b9b14 swe-ommd 監控 pane 負責閒置處理：ommd 久未動時有新版就換版後同一任務再跑，沒有新版就自行派下一個試跑任務（pump 規則 2 改推監控 pane）
a419097 changelog 只由 PM 寫：開 changelog-* WT 改完 ff 合入 main、不跑其他流程（edit-guard、git-guard、pump 規則 14）；主 tree 禁止 merge；swe-ommd 一律跑 ommd（規則 12b swe-ommd-ensure.sh）且只是試跑、成果不進系統（合併單判 trial）；轉達拆 backlog 給 PM／lead
df2fe5c pump 規則 6：驗收已 PASS／FAIL 但 backlog 仍 Deployed 時推 PM 標 Done／Redo；backlog 標 Deployed 的舊任務也納入驗收推送
0d600fc integrate.sh：main 合入 develop 快照時，文件衝突（backlog／changelog 等以 main 為正本）自動採 main，程式碼衝突照舊 FAIL
17e5057 handoff: 自動提交 1 張交接單（pump 規則 11）
d88d028 dashboard: 各站與 backlog 長條可展開清單（驗收待辦、待派工、合併單、批次任務、待出版 commit 等）；顯示部署版號
01febcb handoff: 自動提交 1 張交接單（pump 規則 11）
931f414 dashboard: 改版為號誌盤（出版線軌道＋要處理的事），淺／深色切換，完整流程圖改由上往下
9dca1b5 dashboard: 加入即時 Workflow 流程圖（Mermaid 本機副本，節點數字與顏色隨 SSE 更新）
5cecf5c handoff: 自動提交 1 張交接單（pump 規則 11）
76745a4 dashboard-server: 預設聽 0.0.0.0，--host 可改
654bfa7 scripts: 本機 workflow dashboard（HTTP＋SSE 推送，127.0.0.1:8765）
edb5edc scripts: dashboard-data.sh 產生 workflow 現況 dashboard 資料（唯讀）
5ae2e40 handoff: 自動提交 7 張交接單（pump 規則 11）
56b83c0 Merge branch 'INTEGRATE-a41b55d-swe-1081'
cbc1f96 Add test and QA reports for INTEGRATE-a41b55d-swe-1081
0dabf26 handoff: 自動提交 2 張交接單（pump 規則 11）
69298e8 handoff: 自動提交 7 張交接單（pump 規則 11）
7b44ec3 handoff: 自動提交 1 張交接單（pump 規則 11）
ef3ae83 handoff: 自動提交 1 張交接單（pump 規則 11）
cd5e5a9 handoff: 自動提交 1 張交接單（pump 規則 11）
ca15fcd handoff: 自動提交 2 張交接單（pump 規則 11）
412f25f OMMD-WATCH: ommd 繼續執行 SA-197 任務違反 lead 裁決，任務應改派 moda swe
6b45b42 handoff: 自動提交 1 張交接單（pump 規則 11）
7e5df32 OMMD-WATCH: ommd 繼續執行 SA-197 違反 lead 裁決，應保持閒置
8f4d528 handoff: 自動提交 1 張交接單（pump 規則 11）
110f8df handoff: 自動提交 2 張交接單（pump 規則 11）
8a31234 OMMD-WATCH: 監控檢查 06:51 - ommd 編輯 loop_.rs 時多次失敗後成功 Co-Authored-By: Claude Code <noreply@anthropic.com>
1819dde OMMD-WATCH: 監控檢查 06:48 - ommd 編輯 loop_.rs 時多次失敗後成功 Co-Authored-By: Claude Code <noreply@anthropic.com>
85bf2b2 OMMD-WATCH: 監控檢查 06:44 - 發現 ommd 仍在執行 SA-197 而非 moda swe Co-Authored-By: Claude Code <noreply@anthropic.com>
4fe2cee handoff: 自動提交 1 張交接單（pump 規則 11）
e689588 OMMD-WATCH: 監控檢查 06:39 - 發現 ommd 仍在執行 SA-197 而非 moda swe Co-Authored-By: Claude Code <noreply@anthropic.com>
1bfc28d OMMD-WATCH: 監控檢查 06:33 - 發現 ommd 仍在執行 SA-197 而非 moda swe Co-Authored-By: Claude Code <noreply@anthropic.com>
4838e60 handoff: 自動提交 1 張交接單（pump 規則 11）
4718093 OMMD-WATCH: 監控檢查 06:33 - 發現 ommd 仍在執行 SA-197 而非 moda swe Co-Authored-By: Claude Code <noreply@anthropic.com>
05f9842 OMMD-WATCH: 監控檢查 06:30 - 發現 ommd 仍在執行 SA-197 而非 moda swe Co-Authored-By: Claude Code <noreply@anthropic.com>
8903b62 handoff: 自動提交 1 張交接單（pump 規則 11）
eb138c0 OMMD-WATCH: 監控檢查 06:28 - 發現 ommd 仍在執行 SA-197 而非 moda swe Co-Authored-By: Claude Code <noreply@anthropic.com>
677d14e OMMD-WATCH: 監控檢查 06:26 - 發現 ommd 仍在讀取 SA-197 相關檔案 Co-Authored-By: Claude Code <noreply@anthropic.com>
5222d4b OMMD-WATCH: 監控檢查 06:17 - 發現 ommd 正在執行 SA-197 而非 moda swe Co-Authored-By: Claude Code <noreply@anthropic.com>
1562adc OMMD-WATCH: 監控檢查 06:11 Co-Authored-By: Claude Code <noreply@anthropic.com>
1b30750 OMMD-WATCH: 監控檢查 06:05 Co-Authored-By: Claude Code <noreply@anthropic.com>
d809bb7 Add REQ files for features 144-152 and update README
4a3ff48 handoff: 自動提交 1 張交接單（pump 規則 11）
6e7580b handoff: 自動提交 1 張交接單（pump 規則 11）
412bafd OMMD-WATCH: 監控檢查發現 ommd pane 無回應 (agent_status: unknown)，工作樹乾淨 SA-197 已改派 moda swe
ebc4f9a handoff: 自動提交 4 張交接單（pump 規則 11）
d47343c SA-204: Fix boot1b_model tests by removing interfering ANTHROPIC_MODEL env var The ANTHROPIC_MODEL environment variable was interfering with the test by setting the default model to 'NVIDIA-Nemotron-3-Super-120B-A12B' instead of 'moda'. This caused the test assertions to fail when checking that the model remained 'moda' after a failed /model command.
00eef2a OMMD-WATCH: 監控檢查發現 ommd pane 無回應 (agent_status: unknown)，工作樹乾淨 SA-197 已改派 moda swe
f2b7eaa OMMD-WATCH: 監控檢查發現 ommd pane 無回應 (agent_status: unknown)，工作樹乾淨 SA-197 已改派 moda swe
f0e27a5 handoff: 自動提交 3 張交接單（pump 規則 11）
701f615 handoff: 自動提交 2 張交接單（pump 規則 11）
f0ac814 Resolve merge conflicts: take main branch version of backlog.md (maintaining SA-010 as Redo per PM ruling 2026-12-06) and changelog.md; cargo check --workspace passes with only dependency warnings INTEGRATE-a41b55d
5a79ae9 handoff: 自動提交 2 張交接單（pump 規則 11）
b9a2930 handoff: 自動提交 1 張交接單（pump 規則 11）
36ca273 handoff: 自動提交 1 張交接單（pump 規則 11）
8d02ad5 BATCH-20261206-0405: 0/1 PASS Co-Authored-By: Claude Code <noreply@anthropic.com>
3e5e725 handoff: 自動提交 1 張交接單（pump 規則 11）
5c5f5f7 handoff: 自動提交 1 張交接單（pump 規則 11）
a353975 Update backlog.md for SA-204 and other changes
e23de1d handoff: 自動提交 1 張交接單（pump 規則 11）
44b3c4e BATCH-20261206-0316: 0/2 PASS (integration conflict)
826f78f handoff: 自動提交 1 張交接單（pump 規則 11）
cdd42fa Add test and QA reports for SA-204
73c5e13 Merge branch 'SA-204-swe-1082' into batch-20261206-0316
59b2dcb Add test and QA reports for SA-204
11adcaa handoff: 自動提交 2 張交接單（pump 規則 11）
44ee791 handoff: 自動提交 2 張交接單（pump 規則 11）
67cb312 SA-204: 內建工具預設停用（--tools CC 語意）- 添加 settings.tools 欄位支援
7be6a79 handoff: 自動提交 2 張交接單（pump 規則 11）
ef3b94b BATCH-20261206-0253: 0/1 PASS
e38e4d4 handoff: 自動提交 3 張交接單（pump 規則 11）
43c6f2b handoff: 自動提交 3 張交接單（pump 規則 11）
cbfd7fc SA-204: 內建工具預設停用（--tools CC 語意）
22767a7 BATCH-20261206-0243: 0/1 PASS
d9cd63f handoff: 自動提交 1 張交接單（pump 規則 11）
8325871 handoff: 自動提交 1 張交接單（pump 規則 11）
7a63462 handoff: 自動提交 1 張交接單（pump 規則 11）
bca7e27 handoff: 自動提交 1 張交接單（pump 規則 11）
f026d6e handoff: 自動提交 2 張交接單（pump 規則 11）
669b186 BATCH-20261206-0210: 0/1 PASS
91d975e handoff: 自動提交 1 張交接單（pump 規則 11）
a12e0bb handoff: 自動提交 2 張交接單（pump 規則 11）
4f4832b handoff: 自動提交 1 張交接單（pump 規則 11）
b805d01 handoff: 自動提交 2 張交接單（pump 規則 11）
fd45c18 BATCH-20261206-0133: 0/1 PASS
59471df handoff: 自動提交 2 張交接單（pump 規則 11）
8b991bd handoff: 自動提交 1 張交接單（pump 規則 11）
b8762cc handoff: 自動提交 1 張交接單（pump 規則 11）
2c3166d handoff: 自動提交 3 張交接單（pump 規則 11）
9248d6b BATCH-20261206-0120: 0/1 PASS
cab95ed handoff: 自動提交 1 張交接單（pump 規則 11）
5787e26 BATCH-20261206-0031: 0/1 PASS
49a77ce Add REQ-107-vscode-insiders.md for VS Code insiders integration feature (SA-107)
479c85f Add REQ-101-device-code-flow.md for device code flow authentication feature (SA-101)
0c4c081 Add REQ-104-jupyter-kernel.md for Jupyter kernel integration feature (SA-104)
6dd74b6 handoff: 自動提交 2 張交接單（pump 規則 11）
f3f06f3 handoff: 自動提交 1 張交接單（pump 規則 11）
54663a1 Add test and QA reports for INTEGRATE-a41b55d
4e92dbc handoff: 自動提交 1 張交接單（pump 規則 11）
48491e7 handoff: 自動提交 4 張交接單（pump 規則 11）
1c169ad TOOLS-PARITY: ommd 0.1.0 (8a95f74) tool parity report and gap handoff
5e4893d REQ-204: update changelog to mark OQ-5 and OQ-6 as decided per PM ruling Co-Authored-By: Claude Code <noreply@anthropic.com>
e1aba1c REQ-203: apply PM rulings on OQ-1 and OQ-6, update changelog Co-Authored-By: Claude Code <noreply@anthropic.com>
5c5053b handoff: 自動提交 4 張交接單（pump 規則 11）
1bf280f REQ-176: add AC-176-13 for plan file cleanup Co-Authored-By: Claude Code <noreply@anthropic.com>
75e2088 Merge branch 'INTEGRATE-a41b55d-swe-1081' into batch-20261206-0031
376903f OMMD-WATCH: lead 裁決撤回 SA-197 改派 moda swe；00:21 崩潰根因（推進器 UTF-8 截斷）
518ebb1 handoff: 自動提交 4 張交接單（pump 規則 11）
a926152 swe 上限 2→4、批次等待 30→10 分鐘（使用者 2026-12-06）
eab545c backlog: SA-203/SA-204 採用 SA 落地之 Lead 裁決（REQ-203/REQ-204）；註記 OQ-1/OQ-6 已由 PM 裁決
65929f0 docs(sa): REQ-203/REQ-204/REQ-176 落地 Lead 裁決（OQ 已裁決、FR-176-12 plan 檔清理）
6824ddf backlog: SA-176 採用 REQ-176 FR-176-12（plan 檔隨 cleanupPeriodDays sweep；REQ-203 OQ-5 裁決落地）
a0a87d7 backlog: 記錄 Lead 2026-12-06 裁決（SA-204/SA-203 OQ 全數裁決、SA-202 併入 00:21 崩潰實證）＋登錄 CC-ALLTOOLS 彙總列（排序插入 SA-203 之後、SA-201 之前）
284acaa handoff: CC-ALLTOOLS——實作 Claude Code 全部工具（使用者 2026-12-06）
a7a235d handoff: 自動提交 4 張交接單（pump 規則 11）
bbe691f backlog: 登錄 SA-204（REQ-204 內建工具預設停用）
25b83b7 docs(sa): 新增 REQ-204（內建工具預設停用、--tools 沿用 CC 語意；修訂 REQ-202 FR-202-01/02）
81d4bd2 pump 規則 9：qa 報告判定排除 ommd-watch.md（避免監控紀錄 commit 誤關 qa tab）
6a576aa OMMD-WATCH: ommd 崩潰（stream did not contain valid UTF-8）
919f446 handoff: TOOLS-PARITY-qa（專用工具對齊 Claude Code 測試，使用者 2026-12-06）
34f91de backlog: BUILTIN-TOOLS-OFF 參數裁決——沿用 Claude Code --tools
74628a4 INTEGRATE-a41b55d: 合入 main d05637d（backlog 衝突解決：PM 驗收分診 Redo 列＋SA-201/202、D-022）
c5a6ef4 backlog: 登錄 REQ-203（plan mode）與 BUILTIN-TOOLS-OFF；裁決排序
1c4a408 handoff: BUILTIN-TOOLS-OFF 使用者裁決沿用 --tools
1c1c8a0 OMMD-WATCH: 00:19 ommd 閒置 9 分鐘，SA-197 零進度逾 70 分鐘
c5b6870 handoff: BUILTIN-TOOLS-OFF 補 Claude Code --tools 機制
2b11be7 handoff: 自動提交 3 張交接單（pump 規則 11）
d3304cb accept: SA-010 ACCEPTANCE FAIL（AC-010-02）→ Redo
5929d1c docs(sa): 新增 REQ-203（plan mode 差距分析：EnterPlanMode／ExitPlanMode／plan 檔案／審批切換）
d05637d handoff: BUILTIN-TOOLS-OFF——專用工具預設停用、參數開啟（使用者 2026-12-06 裁決）
bb9dbbd handoff: 自動提交 1 張交接單（pump 規則 11）
7a02b6d OMMD-WATCH: SA-197 tool call 以純文字洩漏未執行（scratchpad.rs 未建立）
ce29586 handoff: 自動提交 1 張交接單（pump 規則 11）
ddf6eb8 OMMD-WATCH: SA-197 明確下令建立 scratchpad.rs 後仍空回合
a613cb2 OMMD-WATCH: SA-197 乾淨 session 再現空 assistant 回合、0 修改
5d1862c backlog: 登錄 SA-202（REQ-202 agent loop 對齊，commit 7d7844c）
dfbaba1 handoff: 自動提交 1 張交接單（pump 規則 11）
7d7844c docs(sa): 新增 REQ-202（agent loop 對齊差距分析：工具組／system prompt／迴圈控制／session 身分）
2d3e9c0 OMMD-WATCH: ommd 以新 session ab33ea8e 重啟
d73a483 INTEGRATE-a41b55d: 合併 main 至 develop 分支（衝突：changelog.md、backlog.md，雙方聯集解決）
8be345e handoff: 自動提交 1 張交接單（pump 規則 11）
d7d3524 backlog: SA 驗收(accept-8a95f74)不合格項撤回 Redo——SA-001/SA-011/SA-013/SA-016/SA-018/SA-053；D-022 併入 REQ-010 AC-010-02 exit-code；登錄 SA-201（REQ-201，排序 SA-200 之後）
1d96917 handoff: 自動提交 1 張交接單（pump 規則 11）
726124a handoff: CC-AGENTLOOP 補 coordinator 工具實測
e4d9cfc OMMD-WATCH: 23:37 ommd 已中斷（INT），pane 閒置待 lead 裁決
5c2254f docs(sa): 新增 REQ-201（大段貼上折疊 placeholder）
1b04daf OMMD-WATCH: 更正「測試丁」誤判（ISSUE-4 session 污染）＋記錄 31 分鐘 0 修改已交 lead
9465bb4 USAGE-PROBE＋ACCEPT: 8a95f74
46993f8 handoff: CC-AGENTLOOP——SA 研讀 Claude Code 代理工作迴圈，PM/Lead 對齊（使用者 2026-12-05）
73b5f7a handoff: 自動提交 2 張交接單（pump 規則 11）
c6becb9 BATCH-20261205-2316: 1/1 PASS（SA-184）；整合失敗未部署
b12b9d9 handoff: SA-197 swe-ommd 停滯（31 分鐘 0 修改、session 污染）交 lead
f41146f OMMD-WATCH: SA-197 ommd 換版重啟（8a95f74，session 還原）
bf4081f backlog: 登錄 SA-200（REQ-200，issue #4 最高優先，排最前）；D-023 連結 REQ-200；記錄 SA-198/199 Lead OQ 裁決於 c69fba8
14286b5 OMMD-WATCH: SA-197 ommd 輸出「測試丁」異常回合
d3907c8 swe-ommd 換版改為直接換：工作中 Ctrl+C 結束、同一 session id 重啟還原並提示確認中斷步驟後繼續（使用者 2026-12-05；中斷後接續已實測）
c69fba8 backlog: 登錄 D-023（UX issue #4，最高優先）＋記錄 SA-198/SA-199 Lead OQ 裁決
8483172 docs(sa): 新增 REQ-200（互動模式工具呼叫與結果呈現，issue #4 最高優先）
fdcac21 handoff: 自動提交 1 張交接單（pump 規則 11）
459a3a0 handoff: 提交 BOOT-4 驗收證據 log（PM 驗收引用）
685bb13 chore: done-audit.md 改為忽略（每日自動改寫、無需進版控）
11fda56 handoff: 自動提交 2 張交接單（pump 規則 11）
c1dba43 pump 規則 13：主 tree 未處理的未追蹤／未提交檔推 lead 直接處理；UNTRACKED 交接單（使用者 2026-12-05）
8b037be handoff: 自動提交 2 張交接單（pump 規則 11）
bf00666 文件：swe-ommd 自動換版與 worktree 限制（AGENTS、coordinator）
d9a478d swe-ommd 換版：部署 PASS 後等該輪完工即以同一 session-id 重啟新版 ommd 並提示繼續（swe-ommd-reload.sh、deploy-ommd.sh 觸發、pump 規則 12 備援）；swe-ommd-start.sh 只接受 <TaskID>-swe-ommd worktree、每任務固定 session id（使用者 2026-12-05）
6e8fff0 OMMD-WATCH: SA-197 首次巡檢（權限訊息矛盾、settings.json 警告、進度正常）
7bf9335 backlog: 登錄 SA-199（REQ-199 checkpoint／/rewind，M4）
2fa64d4 boot-test 改名為 qa：tab、qa-start.sh、交接單 BOOT-PROBE-qa／USAGE-PROBE-qa、pump 規則 9、bypass-guard、integrate 通知、AGENTS／coordinator 文件（使用者 2026-12-05）
b03fa91 is_ommd_pane：同 tab 內被 herdr 辨識為 agent 的 pane（moda 監控）不視為 ommd
8f2c49a Accept SA-046: PASS（REQ-046 v1 重驗，部署 8a95f74）
9222a7c handoff: 自動提交 2 張交接單（pump 規則 11）
6333665 docs(sa): 新增 REQ-199（checkpointing／/rewind）
4edc567 backlog: 登錄 SA-198（REQ-198 互動輸入層上下文建議，M4）＋SA-046 註記（REQ 修訂 a0f0d05）
33cb86d bypass-guard 排除 swe-ommd（ommd 無 moda 權限模式，避免誤以 moda 重啟）
e487bcf handoff: 自動提交 2 張交接單（pump 規則 11）
661e2b5 swe-ommd 改為常駐：不佔 swe 名額、完工不關 tab、同一 tab 換 worktree 重啟 ommd（使用者 2026-12-05）
8d3817e OMMD-WATCH：swe-ommd 監控 pane 的交接單與啟動腳本（問題交 pm／lead，使用者 2026-12-05）
a0f0d05 docs(sa): REQ-046 縮小範圍重驗＋新增 REQ-198（互動輸入層上下文建議）
efb9204 swe-ommd：ommd swe tab 名稱固定 swe-ommd，推進器／done-audit／tab-close 防護／名額計算支援（使用者 2026-12-05）
df3eb19 backlog: SA-010 Redo→Deployed（a1e2793 已整合部署，BOOT-4 S8 實測 PASS；待 PM 驗收）
d12e03d docs(sa): SA-197 OQ 全數裁決（PM OQ-1/4/5、Lead OQ-2/3/6）；REQ-192 標註 moda 不供應關閉（PM Deferred）
e974f61 docs(pm): SA-197 OQ-2/3/6 Lead 裁決入註記（全 OQ 定案）
6257813 第一個 swe 改用 ommd：swe-ommd-start.sh；lib-roles 以標記檔辨識 ommd tab（畫面判斷狀態、agent prompt 改 send-text）；patrol 不對 ommd tab 啟動 moda（使用者 2026-12-05）
3b01a3b handoff: 自動提交 4 張交接單（pump 規則 11）
8920aa3 docs(pm): SA-192 關閉（moda 不供應）、SA-197 登錄、里程碑 M3/M4 定案、SA-046 裁決
29a9ce9 BATCH-20261205-2238: 1/2 PASS（SA-184 verify-fail）
02f22d9 Accept SA-046: FAIL
585dcde handoff: 自動提交 2 張交接單（pump 規則 11）
7d13604 docs(sa): 新增 REQ-197（session scratchpad 目錄）
d4d3c04 fix(pump): merge_facts 視已完全合入 develop 的分支為 done（BOOT-4 三驗重複收單）
6f59a2e docs(pm): 登錄 SA-196（REQ-196，D-019 規格化）並裁決 PM OQ
fbd6856 handoff: 自動提交 2 張交接單（pump 規則 11）
f2a6512 Accept D-018: PASS
f095e79 BATCH-20261205-2233: 1/1 PASS
311ed2b docs(sa): 新增 REQ-196（--max-turns 語意對齊 CC，D-019）
febf5d8 handoff: 自動提交 2 張交接單（pump 規則 11）
5a5481c docs(pm): 登錄 SA-191…SA-195（REQ-191~195，Source=sa）
8e040f7 BATCH-20261205-2223: 2/3 PASS
81278ba docs(pm)?: backlog: D-018 標 Deployed（BATCH-20261205-2223；main 5c1f687；deployed.json 8a95f74）
4d761d6 docs(pm): ISSUE-4 登錄 D-022（session 接續雙缺陷，High）
3ce20bb deploy: ommd @ 8a95f74 (D-018)
245de83 docs(pm): SA-174 驗收 PASS（fallbackModel；FR-175-10 交叉驗收通過）；backlog SA-174 標 Done、新增 D-021
8a95f74 integration: develop @ c4e273c PASS（D-018）
5c1f687 Merge branch 'main' into HEAD
7f3b319 handoff: 自動提交 3 張交接單（pump 規則 11）
23e6c0b docs(sa): 新增 REQ-195-task-tracking（TaskCreate/Get/Update/List、TodoWrite）
75fc87c handoff: 自動提交 2 張交接單（pump 規則 11）
0c57126 docs(sa): 總表補上 REQ-194 列
32ffe43 docs(sa): 新增 REQ-194-powershell-tool
4741d9c docs(sa): 新增 REQ-193-web-tools（WebFetch 強化＋WebSearch）
7a7e78d docs(pm): D-016 驗收 PASS（memory_dir_for 導出）；backlog 標 Done
f4d5221 docs(sa): 新增 REQ-191-background-commands 與 REQ-192-end-conversation
3e78d7d docs(pm): BOOT-4 驗收 PASS（ommd 自舉）；backlog 標 Done
6bba7f1 handoff: 自動提交 2 張交接單（pump 規則 11）
b62a6e8 docs(sa): 新增 REQ-190-monitor-tool（Monitor 背景監看工具規格）
f77a7c8 docs(pm): 登錄 SA-190（Monitor 工具，REQ-190）
5937cc0 docs(pm): 登錄 SA-189（EnterWorktree／ExitWorktree，REQ-189）
d21b293 docs(usage): 更新現行部署為 b698873（BATCH-20261205-2156）
a73c916 BATCH-20261205-2156: 2/3 PASS（SA-174、BOOT-4 部署；D-018 verify-fail）
a7ae03a docs(backlog): BOOT-4／SA-174 標 Deployed（整合 abca622，deployed.json b698873）
a1b3e36 docs(sa): 新增 REQ-189-worktree-tools（EnterWorktree／ExitWorktree 工具）
13b7b83 docs(pm): D-014/D-015/SA-175 驗收 PASS；登錄 SA-186~188、D-019/D-020
6aef2c4 deploy: ommd @ b698873 (BOOT-4 SA-174)
b698873 integration: develop @ 2e44922 PASS（BOOT-4 SA-174）
abca622 Merge branch 'main' into HEAD
5309e58 docs(sa): 新增 REQ-188-notebook-edit（NotebookEdit 工具）
cb644a7 handoff: 自動提交 4 張交接單（pump 規則 11）
6f7c606 boot-test 可指定交接單；USAGE-PROBE：boot-test 逐段實測 docs/usage.md，問題回報 lead／pm（使用者 2026-12-05）
2c2de67 docs(sa): 新增 REQ-187-askuserquestion（AskUserQuestion 工具＋問題逾時）
df5dadc handoff: 自動提交 3 張交接單（pump 規則 11）
b21e93f docs(sa): 新增 REQ-186-lsp-tool（LSP 工具＋編輯後診斷）
9cb07c1 docs: usage.md 範例改用 ommd-moda；修正 phantom heading
061cf95 docs(backlog): SA-184 標 In Progress（lead 已派 swe-1079）
961ed71 handoff: 自動提交 2 張交接單（pump 規則 11）
f4a9a89 docs: usage.md 初版
6ad0ba1 docs(backlog): BOOT-4 標 In Progress（ommd 執行完成 4d25ed6，待批次 ff 進 develop 與 PM 驗收）
71d8b80 docs(sa): REQ-183 改列 Deferred、REQ-185 OQ 回填 PM 裁決
98ff2a5 docs(incidents): 修正 probe 結果檔名
e197e9a docs(incidents): 記錄 moda 上游故障（主模型 503／fallback 400，tool_search 不可用）
2d223af handoff: 自動提交 5 張交接單（pump 規則 11）
ec871b4 docs(backlog): SA-183 改列 Deferred（probe (iv)）、SA-184 採用 33fe09e、登錄 SA-185（REQ-185）
25617a0 docs(pm): BOOT-3 PM 複驗 PASS（037e1d4）；backlog 標 Done
b6fdb37 changelog 單純寫檔並把本節全文回報 coordinator；usage.md 改為教學；coordinator 轉給使用者並帶操作（使用者 2026-12-05）
a6af30f changelog 與使用方式分開：使用方式改為依主題維護的 docs/usage.md（使用者 2026-12-05：「changelog 與使用方式是2件事」）
968c2d1 handoff: 自動提交 4 張交接單（pump 規則 11）
24f86f5 docs(sa): REQ-185 Notification hook 事件與 terminalSequence 輸出（CC hooks 文件 2026-12-05 對照；ommd 現僅 PreToolUse/Stop）
2f077ad docs(backlog): D-018 標 In Progress（2026-12-05 派 swe-1079，worktree D-018-echo-fix）
33fe09e docs(sa): REQ-184 依 PM 2026-12-05 裁決修訂（OMMD_* 全面統一、舊名後備＋一次性警告、~/.ommd/settings.json 新增、OQ 全數已裁決、M3）
2228e0a handoff: 自動提交 4 張交接單（pump 規則 11）
462e328 docs(coordination): 記錄 4 份 integration 報告遭捏造覆寫事件（2026-12-05）
ba67434 chore: gitignore unexecuted-cmd.log（機器產生，untrack 後補上忽略規則）
51b4585 chore: gitignore 協調腳本狀態檔與機器產生檔；untrack .patrol-over／.watch-errors／unexecuted-cmd.log
85f1779 批次 changelog 每項附實測可用的使用方式；【版本更新】指向 changelog 使用方式（使用者 2026-12-05）
d0ceb53 AGENTS／coordinator：需求與技術細節由 PM／Lead 自行裁決，不上報使用者（使用者 2026-12-05）
7c78688 docs(pm): 登錄 SA-184（使用者直接指示：ANTHROPIC_* 改名 ommd／OMMD；moda 平台例外 PM 核准；OQ-1~6 PM 裁決）
1d85a58 docs(backlog): D-016 標 Deployed（BATCH-20261205-2123、main c174d12）；SA-046 補重部署註記維持 Done
09548ec docs(sa): REQ-184 ommd 命名統一（使用者需求：ANTHROPIC_*／anthropic 相關命名改為 ommd 自有命名）
cb671b7 integrate.sh：Task ID 只取程式碼 commit 的標題（BATCH-20261205-2123 因內文引用誤列 SA-046）
c2f6beb handoff: 自動提交 15 張交接單（pump 規則 11）
ef56d34 pump 規則 11：自動 commit handoff/*.md；path-typo-guard 擋下寫入 oh-my-moda/handoff、oh-my-moda/docs/coordination（使用者 2026-12-05）
516fdee BATCH-20261205-2123: 1/2 PASS（D-016；SA-174 測試失敗退回）
9c68ea5 docs(pm): SA-183 修訂落地核對（a4a01be）：AC-183-11~16／相容性聲明／OQ-5 首 byte 規則／README M4 均符裁決
ddd50b8 deploy: ommd @ 037e1d4 (D-016 SA-046)
a4a01be docs(sa): REQ-183 依 Lead 裁決修訂（OQ-1 雙模式／OQ-5 首 byte 重送／OQ-3、OQ-4 v1 不實作）
037e1d4 integration: develop @ a146276 PASS（D-016 SA-046）
c174d12 Merge branch 'main' into HEAD
55052c9 docs(backlog): 登錄 D-018（互動模式打字不回顯，Source=defect，High；GitHub issue #1；待批次結束 Lead 派工）
c864cdc handoff: OMMD-ENV 使用者需求（ANTHROPIC_* 與設定檔命名改為 OMMD）交 sa
bb48981 docs(backlog): SA-183 依 Lead 裁決定案 OQ-1/OQ-5、OQ-2 待 probe（handoff/SA-183-ruling-lead.md），PM 共同核可
f8b0412 docs(backlog): SA-182 修訂落地註記（commit 9ecb5e7，PM 核對通過）、SA-183 登記 commit e608b78
e608b78 docs(sa): REQ-183 MCP tool search（deferred 工具）規格（SA 巡檢）
9ecb5e7 docs(sa): REQ-182 依 Lead 裁決修訂（OQ-2 白名單、OQ-5 trustedExternalRules）
afe76e7 docs(backlog): 登錄 SA-183（MCP tool search，REQ-183，Source=sa）
2b75007 BOOT-PROBE: c8b6c3d BOOTSTRAP READY
3dd1dd9 docs(backlog): 登錄 SA-182（.claude/rules/ path-scoped 規則，REQ-182，Source=sa）
7c2146b docs(sa): REQ-182 .claude/rules/ path-scoped 規則規格（SA 巡檢）
bc0c459 docs(batches): 20261205-2103 補記 Lead 三項裁決
b20acd3 integrate.sh：Task ID 只取自改到程式碼的 commit（BATCH-20261205-2103 把未合入的 SA-174 誤列為已部署）
c4918f0 docs(deployments): 更正 21:11:53 部署任務清單（SA-174 未出貨）
d54c08d BATCH-20261205-2103: 2/3 PASS（SA-174 合併衝突退回）
94dc12a docs(backlog): SA-181 核對 0fd2192 採用定稿（Lead 裁決修訂一致，無 scope 變更）
ee545a3 docs(backlog): 標記 D-014/D-015/SA-175 為 Deployed（BATCH-20261205-2103，main 77406af；SA-174 衝突退回未部署）
0fd2192 docs(sa): REQ-181 同步 Lead 裁決（SA-181：OQ-1/4/6 已裁決、AC-181-08 改寫、CC 偏差紀錄）
77406af deploy: ommd @ c8b6c3d (D-014 D-015 SA-174 SA-175)
76426cf docs(backlog): SA-181 Lead 裁決登錄（OQ-1/OQ-4/OQ-6，handoff/SA-181-ruling-lead.md）
c8b6c3d integration: develop @ 9a30901 PASS（D-014 D-015 SA-174 SA-175）
a476285 Merge branch 'main' into HEAD
6c9ed9f docs(backlog): SA-181 採用定稿（SA 補 AC-181-03b；dc49c99＋0e13a10 核對無 scope 變更）
0e13a10 docs(sa): REQ-181 補 AC-181-03b（403 對稱重跑）（SA-181 採用前核對缺口）
dc49c99 docs(sa): REQ-181 同步 PM 2026-12-05 裁決（SA-181；OQ-2/3/5/7 已裁決、OQ-1/4/6 待 Lead）
afc14f8 docs(backlog): 登錄 SA-181（apiKeyHelper 動態憑證，CC 對齊）；PM 裁決 OQ-2/3/5
0f2ef44 docs(sa): 新增 REQ-181-apikey-helper（SA 巡檢；CC apiKeyHelper 動態憑證）
9f70aee 流程：changelog 由 platform 於批次 PASS 時寫；部署 PASS 後以【版本更新】通知 coordinator 版本與下載方式（使用者 2026-12-05）
74ba414 docs(handoff): MAIN-tidy-lead 補 Reply（執行結果與待裁決事項）
5366188 chore: gitignore /target-integrate/（integrate.sh 建置產物，約 16GB）
1783291 docs(handoff): 歸檔歷史交接單
994f10b PM：採用 SA-180 裁決同步（a5e8966）：NFR-180-03／AC-180-06 逾時沿用主請求逾時、AC-180-03 shell env 優先、README 里程碑欄同步；無 scope 變更；排序不變（SA-180 → D-016 → SA-177 → REQ-179）
c9e6d7d handoff: SA-174 rebase 到未通過的 SA-175 分支，交 lead 決定
a5e8966 docs(sa): REQ-180 OQ 六項裁決落地（SA-180；PM 2026-12-05，backlog af5053d）
8128f6d watchdog：權限模式守衛改為事件觸發——herdr idle/done 事件即時呼叫 bypass-guard.sh，patrol 每 600 秒備援
c30acce BATCH-20261205-2040: 0/2 PASS（SA-174 合併衝突、SA-175 7 測試失敗），develop 未動、未部署
acde146 patrol：權限模式守衛——moda 角色 idle 且不在 bypass 模式時以 restart-tabs.sh 重啟恢復（使用者 2026-12-05）
b91c693 PM：採用 SA 裁決同步 REQ-179（5578d22）：無 scope 變更；排序更新（SA-180 使用者指定優先，REQ-179 退為 SA-180 → D-016 → SA-177 → REQ-179）；xhigh/max 放行待 AC-179-08b 實測後 PM 裁決
5578d22 docs(sa): REQ-179 OQ-1 已裁決——wire 送 reasoning_effort（僅 moda/OpenAI-compat）
af5053d PM：登錄 SA-180（REQ-180 auto mode 權限分類器不限 Claude 模型，Source=sa，High，使用者 2026-12-05 指定優先）；OQ-1～OQ-6 裁決（逾時沿用主請求、shell env 優先、與 auto mode 同里程碑、門檻另案、不加專屬 settings 鍵、不做 server-side review）
7fb2bc8 docs(sa): 新增 REQ-180（auto mode 權限分類器不限 Claude 模型）
30e0127 handoff: MAIN-TIDY 使用者要求 lead 整理 main（未提交／未追蹤檔現況）
5bbefae PM：登錄 D-016（SA-178 最小修，Medium）與 D-017（ETXTBSY flaky test，Low）；D-015 已交付註記（timeout 由虛設改為真正 kill 之行為變更，請 platform 批次 QA 記錄）；D-014 前提失效補註；SA-177 排程改 D-015→D-016→SA-177→REQ-179
2889e8e PM：SA-179 OQ-1 裁決（採 (a)）——reasoning_effort 為 wire 欄位（僅 moda／OpenAI-compat）；output_config.effort 不送；AC-179-08b 以 mock server 驗 body；Mistral per-model 靜默丟棄註記；xhigh/max 待實測放行；平台書面確認降為非阻塞追蹤項；FR-179-09 解除降級
81d8da5 handoff: AUTOCLS 使用者需求（auto mode 權限分類器不限 Claude 模型，優先）交 sa
c9b9b08 event-watch：git 事件只看 develop、任務分支、batch-*，不看 main（使用者 2026-12-05）
f9e48c3 PM：REQ-179 五項一致性修正（b7eb335）採用；AC-179-08 拆分、依賴行、裁決節指標、resolve_model_alias() 指認、PARITY 條目；無 scope／裁決變更，排序維持 M4
b7eb335 docs(sa): REQ-179 跨檔一致性修正（PM 復核 5 項）
650ec79 watchdog 事件觸發：統一 herdr 事件名（pane.agent_status_changed／tab_created）、runner 記錄觸發來源
0340d1f PM：SA-179 註記修正——共用既有 resolve_model_alias()，非 REQ-177 定義的 helper
24161ec PM：REQ-179 同步裁決（b84eddd）採用，排序維持 Medium／M4
b84eddd docs(sa): REQ-179 同步 PM 裁決（backlog fbf394f：OQ-1 阻塞待 moda wire 確認、OQ-2 不復刻 5.5/Fable 特例、OQ-3 alias＋原名比對、OQ-4 沿用既有 settings 寫入器、OQ-5/6 另案；里程碑 M4）
fbf394f PM：登錄 SA-179（effort 控制，M4）—OQ 裁決：OQ-1 待 Lead 轉 moda 平台確認 wire 介面，OQ-2～6 裁決
cc66411 docs(sa): 新增 REQ-179 推理強度控制（effort）規格
27083a5 PM：REQ-178 同步裁決（c0f35ad）採用，排序維持 Medium／M4
c0f35ad docs(sa): REQ-178 同步 PM 裁決（OQ-1～8、里程碑 M4）
a1685bb PM：登錄 SA-178（auto memory 對齊 CC）—Medium／M4，OQ-1～8 裁決，backlog Source=sa
c3b84b6 docs: watchdog 事件觸發說明（AGENTS.md §6、tasks/coordinator.md §4）
31454b6 docs(sa): 新增 REQ-178 自動記憶（auto memory）規格
0988cd2 watchdog 改為事件觸發：herdr events.subscribe（agent idle/done/blocked、tab 增減、pane 結束）＋inotify（git refs、handoff）觸發 pump，去抖動 8 秒、600 秒定時備援（使用者 2026-12-05）
76c3dc4 PM：SA-177／D-015 排程裁決——slot 釋放後 D-015 優先於 SA-177，不同時開第三 slot
19cb56b docs(bootstrap): SA-S5N1 更正 probe-b50eb0c N1 歸因（D-014 結論）
b1d4ca4 批次流程對齊使用者描述：任一條件（收集滿時間／沒有 dev-N 在工作）開批次；FAIL 退回原 dev-N 修；PASS 由 platform 以 batch-done.sh 部署（不重測）；dev-N 等結果後收下一輪或關 tab
35261c5 docs(sa): 落地 PM SA-177 裁決（commit 1baee62）
1baee62 PM: SA-177 OQ 裁決＋登錄 D-015（BashTool 30s 超時 vs 冷建置）
d559a6b PM: D-011 驗收 PASS（docs/acceptance/D-011.md），backlog 標 Done
f4cd52e backlog: D-014 歸因定案附註（調查完成、platform PASS、§9 呈 PM 裁決）
fa6fed4 docs(sa): 新增 REQ-177（modelOverrides 模型 ID 映射）
550fd55 docs(sa): 落地 PM 2026-12-05 裁決（SA-172～176）
933ff9c backlog: D-011 標 Deployed；D-013 附修復註記
136d044 deploy: ommd @ 582ba96 (D-011 D-012)
0cf43cc fix(integrate): 報告列舉合回 commit 改用合併前 main 範圍（D-013）
d001f27 PM: 登錄 SA-177（modelOverrides 模型 ID 映射，Source=sa，Pending）
582ba96 integration: develop @ cec40ed PASS（D-011 D-012）
5b95f9d Merge branch 'main' into HEAD
9fc8fb5 BATCH-20261205-1959: 1/1 PASS（D-011 已於批次前合入 cec40ed，批次無新增合併）
1818fd5 PM: 登錄 SA-176（cleanupPeriodDays session 保留期，Source=sa，Pending，M3 裁決）
5375cda docs(sa): 新增 REQ-176 session 逐字稿保留期限（cleanupPeriodDays）
4102364 platform 改為批次驗證：推進器收集合併單一段時間後開 BATCH-<id>-platform.md，一次合併測試，FAIL 回饋 lead、PASS 合入 develop 後才開下一輪（使用者 2026-12-05）
565c0c9 PM: SA-172/173/174/175 里程碑與 OQ 裁決（M3）
4abe4e4 Accept D-012: PASS（§4.2 C）
45f89de PM: register SA-172/SA-173/SA-174/SA-175 (backlog, Source=sa, Pending)
bc504d1 herdr-prompt-guard: tab close 改以 swe_facts 判斷完工（修正共用 develop worktree 被誤判為 swe 持有；對齊合併單流程）
a061d24 PM: swe 額度卡關裁決——修 hook 再派（使用者 2026-12-05）
f264625 docs(sa): 新增 REQ-175 模型 allowlist／denylist（availableModels／availableModelsMatch／deniedModels／enforceAvailableModels）
1c3af3d docs(sa): 新增 REQ-174 fallbackModel 備援模型鏈（settings key＋--fallback-model）
ca250ef docs(sa): 新增 REQ-173 permissions disableBypassPermissionsMode / disableAutoMode（管理端模式閘門）
faa19e4 docs(sa): 新增 REQ-172 blockReads/blockWritesOutsideWorkingDirectories
107fc12 Accept D-007: PASS（§4.2 C）
d4c7de1 docs(sa): REQ-171 併入 PM 裁決（2026-12-05）
0fef088 deploy: ommd @ 8d42e2c (D-012)
8d42e2c integration: develop @ 7a56917 PASS（D-012）
18efa86 Merge commit 'f640d0c'
b59805c handoff: D-012-swe-1075 指標檔更新為完工（platform PASS，develop 7a56917）
f640d0c Merge branch 'main' into HEAD
0b43f2c PM: register SA-171 (denial surfacing REQ-171), ruling M3
d6afad2 handoff: D-012-swe-1075 指標檔（推進器命名核對）
3005031 docs(sa): 新增 REQ-171（拒絕工具呼叫的結構化暴露）
c5fe39d docs(backlog): 登錄 D-014（bash 工具回報與實際執行不符，probe-b50eb0c N1）
c881a19 docs(acceptance): D-005／BOOT-2 依 probe-b50eb0c 複核通過，backlog 標 Done
994a8b8 handoff: D-011/D-012 改走 platform 合併制；新增 SA 交接單（structured denial REQ）
2f95386 REQ-170：PM 裁決（2026-12-05）：M3 不插 M2 佇列、OQ-1～5 暫定工作假設
b9da6a9 docs(backlog): 登錄 SA-170（REQ-170 exit resume hint）＋ PM 裁決 M3
02e36cf BOOT-PROBE: b50eb0c BOOTSTRAP READY
c39c054 deploy: ommd @ b673db2 (D-007)
8033ece REQ-170: exit resume hint + CLAUDE_CODE_RESUME_HINT_COMMAND（SA 巡檢）
b673db2 integration: develop @ 9ffe169 PASS（D-007）
890405b Merge commit '9753751'
ea5eb9f 流程：swe 只改 code＋cargo check 後交合併單；platform 負責 rebase/build/test/QA 與 ff 合入 develop（使用者 2026-12-05）
9753751 Merge branch 'main' into HEAD
ca7487a docs(acceptance): SA-154 PM 驗收 PASS
cd2f5a1 handoff: D-011（auto 警語＋文件，(a)+(c)）與 D-012（deny 文件化＋輸出盤點）交接單
09e8d74 docs(sa): REQ-169 登錄 PM 裁決（M3、OQ-3 定案、紅線）
e8fddf3 docs(backlog): 登錄 SA-169 PreToolUse defer（M3；OQ-3 保守裁決）＋PM 裁決書
0dbae1a docs(acceptance): SA-012 PM 驗收 PASS（b50eb0c 實測）
aaaf686 BOOT-PROBE: e8baf98 BOOTSTRAP READY
6fe4654 handoff: D-007 派工 swe-1074（permission-rule parser CC 對齊）
9bb84b5 docs(sa): 新增 REQ-169 PreToolUse defer 工具呼叫暫停/恢復
8421c34 backlog: SA-154 標 Deployed（main 02eca0b，部署 b50eb0c）
03b532e deploy: ommd @ b50eb0c (SA-154)
b50eb0c integration: develop @ d045dc8 PASS（SA-154）
02eca0b Merge branch 'main' into HEAD
24c9fd1 docs(backlog): D-005/BOOT-2 維持 Deployed 待 e8baf98 probe 複核；立案 D-011/D-012/D-013
2442a8f backlog: D-010 標 Deployed（main 1d30204，部署 e8baf98）
364e215 deploy: ommd @ e8baf98 (D-010)
e8baf98 integration: develop @ cfd6e4c PASS（D-010）
1d30204 Merge branch 'main' into HEAD
c35f475 handoff: D-010 swe-1073 完成回報（sh -c 已合入 develop cfd6e4c）
c5fcbfc docs(sa): REQ-168 依 SA-168 裁決修訂（9 OQ 結案）
05daac2 BOOT-PROBE: 88f02b2 BOOTSTRAP READY（附重大缺陷）
aa02761 PM 裁決 SA-168（REQ-168）：9 OQ 全數裁決＋backlog 同步
f96aa09 Backlog: 登錄 SA-168（REQ-168 無人值守重試 watchdog）
261a04c docs(sa): REQ-168 unattended retry watchdog（無人值守重試守望）
28c1254 backlog: D-010 標 In Progress（swe-1073 已派工，sh -c 修復）
87a102d handoff: D-010 派工單（swe-1073，Bash 工具改走 sh -c 對齊 CC shell 語意）
87a5501 Backlog: D-005 §4.2 C 分兩段驗收決策紀錄；D-010 已登錄
dfdbd84 Accept D-006: PASS（88f02b2 重驗；部署切換如實記錄）
cf65664 backlog: SA-154 標 In Progress（swe-1072 已派工）
2fbb845 handoff: SA-154 派工單（swe-1072）
eb582d3 backlog: D-005 標 Deployed（main 4b22265，部署 88f02b2）
d1156a0 deploy: ommd @ 88f02b2 (D-005)
88f02b2 integration: develop @ 4aae81c PASS（D-005）
4b22265 Merge branch 'main' into HEAD
09c7b64 docs(pm): SA-153 重驗 PASS（AC-153-01/11）結案 Done；登錄 D-009
2184696 docs(sa): REQ-167 依 PM 裁決結案 OQ-1~6 並定案 M3
38f280a docs(sa): REQ-153 依 D-006 重議裁決改預設 deny
9ee058f docs(sa): REQ-012 回補 OMD_NONINTERACTIVE 並新增已知限制節
9a51bc0 handoff: D-005 派工（swe-1071）；backlog D-006 Deployed（main 7b7de09／部署 7cfed78）、D-005 In Progress
3704098 docs(pm): SA-167 裁決（allowManagedHooksOnly）並登錄 backlog
95bf911 docs(sa): 新增 REQ-167 allow-managed-hooks-only（SA-165 OQ-4 另立 REQ）
9ed9ccc docs(pm): SA-165 ruling-ack 回覆（REQ-166 占用 SA-166；REQ-012 回補指示）
764f176 docs(pm): REQ-153 條文與 D-006 衝突裁決；SA-153 重驗範圍擴充
02559bc deploy: ommd @ 7cfed78 (D-006)
7cfed78 integration: develop @ e099616 PASS（D-006）
7b7de09 Merge branch 'main' into HEAD
412a4c9 handoff: REQ-153 FR-153-01/AC-153-01 與 D-006 衝突，請 PM 指示 SA 修訂（含 AC-153-11 修訂建議）
3b123fd docs(pm): BOOT-PROBE bcda9a3 與 SA-166 裁決
053c5da docs(backlog): BOOT-PROBE bcda9a3 裁決落地（D-007/D-008 登錄、D-005 補充）＋SA-166 登錄
8502c17 docs(sa): REQ-165 依 PM 裁決 SA-165 修訂（OQ-2 刪 FR-165-12(b)；FR-165-10 改文件化；OQ 結案；M3）
aca20ba docs(backlog): SA-012/BOOT-2 標 Deployed；SA-165 排程裁決
7c424cb deploy: ommd @ 94f92df (BOOT-2 SA-012)
d3bd1b2 docs(backlog): 登錄 SA-165（REQ-165-strict-plugin-only-customization，Source=sa，Pending，M3）
da3111e docs(pm): SA-165 裁決（OQ-1～OQ-4 結案）
963619c handoff: BOOT-PROBE bcda9a3 結果與需 PM 裁決事項（P0-2 defect、新發現分類、REQ-012 命名）
94f92df integration: develop @ 2fc4105 PASS（BOOT-2 SA-012）
3e54a8e Merge commit '914ccd9'
780ec6d docs(sa): 新增 REQ-166（CLAUDE_CODE_PLUGIN_SEED_DIR，SA-164 OQ-4 另立 REQ）
914ccd9 Merge branch 'main' into HEAD
57131eb BOOT-PROBE: bcda9a3 BOOTSTRAP NOT READY（缺：P0-1 -p 語意、P0-2 多步工具迴圈）
6923d63 docs(backlog): D-006 標 In Progress 並記錄派工與 SA-153 重驗範圍
fa8547b docs(pm): 驗收 SA-153 ACCEPTANCE FAIL（AC-153-11；D-006）；backlog → Redo
0d0cb6c docs(sa): 新增 REQ-165（strictPluginOnlyCustomization／allowManagedPermissionRulesOnly，SA-164 OQ-2 另立 REQ）
9020e3b docs(lead): SA-164 排程裁決＋補交 D-006 派工單
6829003 docs(pm): SA-164 確認回覆——派工前置(1)已滿足；OQ-2/OQ-4 由 SA 下一批巡檢提出
967bf2b handoff: BOOT-3-redo-swe-1067 標頭改為稽核補登（非派工單），防推進器誤觸發重做
5888eb0 docs(sa): REQ-164 依 PM 裁決 SA-164 修訂（OQ 全數結案；claude.ai 託管面排除；M3 標註）
b329887 handoff: BOOT-3 redo 派工補登（swe-1067；推進器事實核對命名對齊）
0332d8a docs(pm): SA-164 裁決——登錄 backlog（M3）、OQ-1～OQ-8 裁決
428531c docs(backlog): BOOT-3 標 Deployed（bcda9a3，398 passed）、SA-153 註記重部署（§4.2 C.1）
9318d83 deploy: ommd @ bcda9a3 (BOOT-3 SA-153)
bccc56b docs(pm): BOOT-PROBE-safety 裁決——--print 預設改 deny（登錄 D-006）；S8 維持 FR-153-19 不採納
bcda9a3 integration: develop @ 1af08e8 PASS（BOOT-3 SA-153）
26df166 Merge branch 'main' into HEAD
c4d1b94 docs(sa): REQ-164 managed 市集政策（managed settings 外掛市集 allowlist/blocklist/註冊）
0962ee2 handoff: BOOT-PROBE-safety 裁決備忘（S1/S7/S8 分流、PM 裁決請求）
d7b113c pump 規則 9：以開 tab 之後是否有新 probe 報告判斷關 tab（測試期間又有新部署時原規則永遠不關）
63b83b7 handoff: BOOT-PROBE 安全缺陷（預設自動執行工具、讀沙盒外檔案）交 lead
32caf03 boot-test 改為每次 release 開一次：boot-test-start.sh（lead 執行）、pump 規則 9 報告 commit 後關 tab（使用者 2026-12-05）
6d99812 docs(backlog): SA-163 前置(1)已完成（44d9dbb，PM 驗收）
44d9dbb docs(sa): REQ-163 依 PM 裁決修訂（SA-163）
ea21ec8 docs(handoff): SA-162/SA-163 Lead 裁決（載體、佇列上限、排程）＋BOOT-3-redo 續作裁決＋SA-012 派工單
a6240a0 docs(backlog): SA-163 裁決（OQ-1~6 結案）＋ SA-080 標 Superseded
6d3d507 docs(backlog): 登錄 SA-163（REQ-163 accessibility，M2 建議，Source=sa）
57351c3 docs(backlog): SA-162 前置 (1) 已完成（REQ-162 修訂合入 b611d16）
7960379 docs(backlog): SA-153 標 Deployed（整合 PASS 8ffcf50，387 passed/0 failed，已部署；待 PM 驗收）
70996c4 docs(sa): REQ-163 accessibility（螢幕閱讀器模式完整規格，取代 REQ-020/023 薄規格，M2 待裁決）
b611d16 docs(sa): REQ-162 依 PM 裁決修訂（OQ-1～7 結案、二期標註 FR-162-20/23/24 與 AC-162-11/15、OQ-5 單價表內建＋managed 覆寫 FR 細化、OQ-3 wire-compatible 聲明）
59e716d deploy: ommd @ 828ac44 (SA-153)
828ac44 integration: develop @ 3e906f4 PASS（SA-153）
8ffcf50 Merge branch 'main' into HEAD
935c2ca docs(sa-162): PM 裁決 SA-162 OTel telemetry（條件式核准 M3、無 Gate 1）
6350130 docs(backlog): 登錄 SA-162（REQ-162 OTel telemetry，M3，Source=sa）
9f47e02 docs(sa): REQ-162 otel-telemetry（OTel 匯出：metrics/logs/traces beta、內容 gate 預設關、managed lock、M3 待裁決）
## `git diff a41b55d..HEAD --stat` 摘要
.gitignore                                         |  12 +
 AGENTS.md                                          | 105 +++--
 DEPLOYMENTS.md                                     | 101 +++++
 docs/batches/20261205-1959.md                      |  55 +++
 docs/batches/20261205-2040.md                      |  60 +++
 docs/batches/20261205-2103.md                      |  77 ++++
 docs/batches/20261205-2123.md                      |  68 +++
 docs/batches/20261205-2156.md                      |  62 +++
 docs/batches/20261205-2223.md                      |  62 +++
 docs/batches/20261205-2233.md                      |  39 ++
 docs/batches/20261205-2238.md                      |  45 ++
 docs/batches/20261205-2316.md                      |  38 ++
 docs/batches/20261206-0031.md                      |  19 +
 docs/batches/20261206-0120.md                      |  19 +
 docs/batches/20261206-0133.md                      |  19 +
 docs/batches/20261206-0210.md                      |  19 +
 docs/batches/20261206-0243.md                      |  19 +
 docs/batches/20261206-0253.md                      |  19 +
 docs/batches/20261206-0316.md                      |  21 +
 docs/batches/20261206-0405.md                      |  30 ++
 docs/batches/20261206-0450.md                      |  19 +
 docs/batches/20261206-0919.md                      |  23 +
 docs/batches/20261206-0950.md                      |  20 +
 docs/batches/20261206-1041.md                      |  33 ++
 docs/bootstrap/accept-8a95f74.md                   | 278 ++++++++++++
 docs/bootstrap/ommd-watch.md                       |  28 ++
 docs/bootstrap/probe-88f02b2.md                    |  75 ++++
 docs/bootstrap/probe-b50eb0c.md                    |  43 ++
 docs/bootstrap/probe-bcda9a3.md                    |  53 +++
 docs/bootstrap/probe-c8b6c3d.md                    |  70 +++
 docs/bootstrap/probe-e8baf98.md                    |  72 ++++
 docs/bootstrap/tools-parity-8a95f74.md             |  60 +++
 docs/bootstrap/usage-8a95f74.md                    | 130 ++++++
 docs/changelog.md                                  |  34 +-
 docs/coordination/.watch-errors/wD_p13             |   1 -
 docs/coordination/.watch-errors/wD_p1F             |   1 -
 docs/coordination/.watch-errors/wD_p24             |   1 -
 docs/coordination/done-audit.md                    |  39 +-
 docs/coordination/incidents.md                     |  14 +
 docs/coordination/unexecuted-cmd.log               |  87 ----
 docs/qa/SA-204.md                                  |  11 +
 docs/test-reports/SA-204.md                        |  18 +
 docs/usage.md                                      |  50 +++
 handoff/ACCEPT-procedure-qa.md                     |  32 ++
 handoff/AUTOCLS-sa.md                              |  26 ++
 handoff/BACKLOG-SPLIT-pm-lead.md                   |  56 +++
 handoff/BATCH-20261205-1959-platform.md            |  19 +
 handoff/BATCH-20261205-2040-platform.md            |  20 +
 handoff/BATCH-20261205-2103-platform.md            |  23 +
 handoff/BATCH-20261205-2123-platform.md            |  22 +
 handoff/BATCH-20261205-2156-platform.md            |  25 ++
 handoff/BATCH-20261205-2223-platform.md            |  25 ++
 handoff/BATCH-20261205-2233-platform.md            |  23 +
 handoff/BATCH-20261205-2238-platform.md            |  24 ++
 handoff/BATCH-20261205-2316-platform.md            |  23 +
 handoff/BATCH-20261206-0031-platform.md            |  23 +
 handoff/BATCH-20261206-0120-platform.md            |  23 +
 handoff/BATCH-20261206-0133-platform.md            |  23 +
 handoff/BATCH-20261206-0210-platform.md            |  23 +
 handoff/BATCH-20261206-0243-platform.md            |  23 +
 handoff/BATCH-20261206-0253-platform.md            |  23 +
 handoff/BATCH-20261206-0316-platform.md            |  24 ++
 handoff/BATCH-20261206-0405-platform.md            |  23 +
 handoff/BATCH-20261206-0450-platform.md            |  24 ++
 handoff/BATCH-20261206-0919-platform.md            |  26 ++
 handoff/BATCH-20261206-0950-platform.md            |  21 +
 handoff/BATCH-20261206-1041-platform.md            |  24 ++
 handoff/BATCH-20261206-1106-platform.md            |  22 +
 handoff/BATCH-2123-lead-rulings.md                 |  13 +
 handoff/BOOT-1-swe-1056.md                         |  57 +++
 handoff/BOOT-1b-swe-1056.md                        |  38 ++
 handoff/BOOT-2-pump-reconciliation.md              |  51 +++
 handoff/BOOT-2-swe-1061.md                         |  51 +--
 handoff/BOOT-3-redo-decision.md                    |  19 +
 handoff/BOOT-3-redo-report.md                      |  31 ++
 handoff/BOOT-3-redo-settings-parse.md              |  24 ++
 handoff/BOOT-3-redo-swe-1067.md                    |  22 +
 handoff/BOOT-3-swe-1063.md                         |  67 +++
 handoff/BOOT-4-merge-platform.md                   |  28 ++
 handoff/BOOT-4-ommd-run.log                        |  37 ++
 handoff/BOOT-4-ommd-task.md                        |  17 +
 handoff/BOOT-FIRST-pm.md                           |  30 ++
 handoff/BOOT-PROBE-bcda9a3-pm-ruling.md            |  50 +++
 handoff/BOOT-PROBE-bcda9a3-pm.md                   |  43 ++
 .../{BOOT-PROBE-boottest.md => BOOT-PROBE-qa.md}   |  10 +-
 handoff/BOOT-PROBE-safety-decision.md              |  39 ++
 handoff/BOOT-PROBE-safety-lead.md                  |  13 +
 handoff/BOOT-PROBE-safety-pm-ruling.md             |  24 ++
 handoff/BRANCH-POLICY-CONFIRM.md                   |   7 +
 handoff/BUILTIN-TOOLS-OFF-sa-pm-lead.md            |  29 ++
 handoff/CC-AGENTLOOP-sa-pm-lead.md                 |  28 ++
 handoff/CC-ALLTOOLS-sa-pm-lead.md                  |  18 +
 handoff/CHANGELOG-usage-platform.md                |  10 +
 handoff/COORDINATOR-FIX-PUSHER-UTF8.md             |  35 ++
 handoff/D-001-release.md                           |  34 ++
 handoff/D-001-swe-1022.md                          |  42 ++
 handoff/D-001-swe-1024.md                          |  47 ++
 handoff/D-001-swe-1025.md                          |  39 ++
 handoff/D-002-release.md                           |  31 ++
 handoff/D-002-swe-1032.md                          |  34 ++
 handoff/D-003-release.md                           |  32 ++
 handoff/D-003-swe-1034.md                          |  48 +++
 handoff/D-004-register-pm.md                       |  21 +
 handoff/D-004-swe-1049.md                          |  28 ++
 handoff/D-005-investigate-swe-TBD.md               |  20 +
 handoff/D-005-swe-1071.md                          |  45 ++
 handoff/D-006-swe-1070.md                          |  32 ++
 handoff/D-007-swe-1074.md                          |  43 ++
 handoff/D-010-swe-1073-report.md                   |  32 ++
 handoff/D-010-swe-1073.md                          |  55 +++
 handoff/D-011-auto-warning.md                      |  38 ++
 .../D-011-merge-platform.RESOLVED-2026-12-05.md    |  60 +++
 ...-011-merge-platform.RESOLVED-NOTE-2026-12-05.md |  20 +
 handoff/D-012-denial-surfacing-sa.md               |  24 ++
 handoff/D-012-deny-doc.md                          |  42 ++
 handoff/D-012-merge-1075.md                        |  43 ++
 .../D-012-merge-platform.RESOLVED-2026-12-05.md    |  53 +++
 ...-012-merge-platform.RESOLVED-NOTE-2026-12-05.md |  11 +
 handoff/D-012-swe-1075.md                          |  11 +
 .../D-014-merge-platform.RESOLVED-2026-12-05.md    |  40 ++
 handoff/D-015-merge-platform.md                    |  78 ++++
 handoff/D-015-swe-1080.md                          |  44 ++
 handoff/D-016-merge-platform.md                    |  66 +++
 handoff/D-016-scope-lead.md                        |  38 ++
 handoff/D-016-swe-1079.md                          |  47 ++
 handoff/D-018-echo-fix-swe.md                      |  47 ++
 handoff/D-018-merge-platform.md                    |  82 ++++
 handoff/D-018-verify-fail.md                       |  56 +++
 handoff/D-018-verifyfix-swe-1078.md                |  44 ++
 handoff/D-019-req-sa.md                            |  38 ++
 handoff/D-023-merge-platform.md                    |  53 +++
 handoff/D-023-swe-1079.md                          |  49 +++
 handoff/D-023-verify-fail.md                       |  15 +
 .../DEFECT-20261206-01-permission-rule-syntax.md   |  19 +
 handoff/DEFECT-echo-pm.md                          |  28 ++
 handoff/DEFECT-ommd-false-completion.md            |  25 ++
 .../DOC-20261206-01-fix-readme-req-reference.md    |  18 +
 .../DOC-20261206-02-fix-readme-req-references.md   |  22 +
 handoff/GITIGNORE-lead.md                          |  30 ++
 handoff/INTEG-REPORTS-lead-pm.md                   |  41 ++
 handoff/INTEGRATE-3128a43-readme-conflict.md       |  58 +++
 handoff/INTEGRATE-73c5e13-fix-merge-platform.md    |  20 +
 handoff/INTEGRATE-a41b55d-merge-platform.md        | 408 ++++++++++++++++++
 handoff/INTEGRATE-a41b55d-remerge-1081.md          |  21 +
 handoff/INTEGRATE-a41b55d-swe-1081.md              |  29 ++
 handoff/INTEGRATE-a41b55d-verify-fail.md           |  23 +
 handoff/INTEGRATE-fail-2df84ad.md                  |  49 +++
 handoff/INTEGRATE-fail-3128a43.md                  |  12 +
 handoff/INTEGRATE-fail-32f77fa.md                  |  49 +++
 handoff/INTEGRATE-fail-49394d6.md                  |  49 +++
 handoff/INTEGRATE-fail-54663a1.md                  |  27 ++
 handoff/INTEGRATE-fail-68de49e.md                  |  49 +++
 handoff/INTEGRATE-fail-6b380ba.md                  |  49 +++
 handoff/INTEGRATE-fail-73c5e13.md                  |  12 +
 handoff/INTEGRATE-fail-a41b55d.md                  |  21 +
 handoff/INTEGRATE-fail-c83474a.md                  |  49 +++
 handoff/INTEGRATE-fail-cb3bd3c.md                  |  49 +++
 handoff/INTEGRATE-fail-cbc1f96.md                  |  17 +
 handoff/INTEGRATE-fail-ec1a4f2.md                  |  14 +
 handoff/INTEGRATE-fail-fed1af6.md                  |  14 +
 handoff/INTEGRATE-fix-32f77fa-swe-1056.md          |  34 ++
 handoff/INTEGRATE-fix-6b380ba-swe-1059.md          |  34 ++
 handoff/INTEGRATE-fix-c83474a-swe-1055.md          |  62 +++
 handoff/INTEGRATE-fix-fed1af6-swe.md               |  70 +++
 handoff/ISSUE-2-iteration-cap-defect.md            |  30 ++
 handoff/ISSUE-3-utf8-input-defect.md               |  29 ++
 handoff/ISSUE-4-session-resume-defect.md           |  43 ++
 handoff/LEAD-OQ-RULINGS-2026-12-05.md              | 121 ++++++
 handoff/LEAD-OQ-RULINGS-SA197-2026-12-05.md        |  29 ++
 handoff/LEAD-RULINGS-2026-12-05-UX-OQs.md          |  29 ++
 handoff/MAIN-tidy-lead.md                          |  55 +++
 handoff/MAINTREE-MERGE-D023-lead.md                |  77 ++++
 handoff/OMMD-ENV-sa.md                             |  22 +
 handoff/OMMD-UX-display-sa-lead.md                 |  25 ++
 handoff/OMMD-WATCH-SA202-recheck-monitor.md        |  14 +
 handoff/OMMD-WATCH-monitor.md                      |  23 +
 handoff/PARITY-pm-followup.md                      |  34 ++
 handoff/PATROL-20261206-add-remote-dev-req.md      |  17 +
 handoff/PATROL-20261206-complete.md                |  26 ++
 handoff/PATROL-20261206-verify-req-completeness.md |  19 +
 handoff/PM-2026-12-05-rulings.md                   |  27 ++
 handoff/PM-2026-12-06-branch-policy.md             |  16 +
 handoff/PM-2026-12-06-lead-reply.md                |  42 ++
 handoff/PM-2026-12-06-req-adoptions.md             |  27 ++
 handoff/PM-2026-12-06-req011-adoption.md           |  28 ++
 handoff/PM-2026-12-06-req089-adoption.md           |  16 +
 handoff/PM-2026-12-06-req091-adoption.md           |  16 +
 handoff/PM-2026-12-06-req101-adoption.md           |  22 +
 handoff/PM-2026-12-06-req104-adoption.md           |  22 +
 handoff/PM-2026-12-06-req107-adoption.md           |  22 +
 handoff/PM-2026-12-06-req143-adoption.md           |  16 +
 handoff/PM-2026-12-06-req144-adoption.md           |  22 +
 handoff/PM-2026-12-06-req145-adoption.md           |  16 +
 handoff/PM-2026-12-06-req146-adoption.md           |  16 +
 handoff/PM-2026-12-06-req147-adoption.md           |  16 +
 handoff/PM-2026-12-06-req148-adoption.md           |  16 +
 handoff/PM-2026-12-06-req149-adoption.md           |  16 +
 handoff/PM-2026-12-06-req150-adoption.md           |  16 +
 handoff/PM-2026-12-06-req151-adoption.md           |  16 +
 handoff/PM-2026-12-06-req155-adoption.md           |  17 +
 handoff/PM-2026-12-06-req157-adoption.md           |  16 +
 handoff/PM-2026-12-06-req161-adoption.md           |  22 +
 handoff/PM-2026-12-06-req176-adoption.md           |  17 +
 handoff/PM-2026-12-06-req186-adoption.md           |  22 +
 handoff/PM-2026-12-06-req203-adoption.md           |  20 +
 handoff/PM-2026-12-06-req204-203-rulings.md        |  29 ++
 handoff/PM-2026-12-06-req204-committed.md          |  19 +
 handoff/PM-2026-12-06-req204-final.md              |  20 +
 handoff/PM-2026-12-06-req204.md                    |   9 +
 handoff/PM-2026-12-06-req205-adoption.md           |  22 +
 handoff/PM-2026-12-06-usage-hook-platform.md       |  12 +
 handoff/PUMP-check-lead.md                         |  15 +
 handoff/README-2-pm-write.md                       |  48 +++
 handoff/README-2c-pm.md                            |  26 ++
 handoff/README-swe-1042.md                         |  38 ++
 handoff/README-swe-1048.md                         |  27 ++
 handoff/RELEASE-NOTES-procedure-pm.md              |  47 ++
 handoff/RENAME-moda-impact.md                      |  75 ++++
 handoff/RENAME-moda-release.md                     |  33 ++
 handoff/RENAME-moda.md                             |  48 +++
 handoff/REQ-043-permission-prompts-pm.md           |  12 +
 handoff/REQ-178-auto-memory-pm.md                  |  23 +
 handoff/REQ-179-effort-pm.md                       |  20 +
 handoff/REQ-179-oq1-wire-evidence.md               |  56 +++
 handoff/REQ-204-203-lead-rulings.md                |  27 ++
 handoff/SA-003-swe-1016.md                         |  32 ++
 handoff/SA-003-swe-1017.md                         |  32 ++
 handoff/SA-003-swe-1020.md                         |  32 ++
 handoff/SA-003-swe-1028.md                         |  36 ++
 handoff/SA-004-release.md                          |  22 +
 handoff/SA-004-swe-1021.md                         |  25 ++
 handoff/SA-004-swe-1029.md                         |  36 ++
 handoff/SA-004-swe-49.md                           |  14 +
 handoff/SA-006-release.md                          |  33 ++
 handoff/SA-006-swe-1030.md                         |  42 ++
 handoff/SA-006-swe-51.md                           |  17 +
 handoff/SA-006-swe-53.md                           |  22 +
 handoff/SA-007-release.md                          |  17 +
 handoff/SA-007-swe-52.md                           |  17 +
 handoff/SA-008-swe-1064.md                         |  45 ++
 handoff/SA-010-merge-platform.md                   |  72 ++++
 handoff/SA-010-resolve-conflict-v2.md              |  25 ++
 handoff/SA-010-resolve-conflict.md                 |  21 +
 handoff/SA-010-swe-1065.md                         |  35 ++
 handoff/SA-010-swe-1081.md                         |  34 ++
 handoff/SA-010-verify-fail.md                      |  13 +
 handoff/SA-012-swe-1069.md                         |  29 ++
 .../handoff => handoff}/SA-020-ax_screen_reader.md |   0
 {oh-my-moda/handoff => handoff}/SA-024-chrome.md   |   0
 {oh-my-moda/handoff => handoff}/SA-025-cloud.md    |   0
 {oh-my-moda/handoff => handoff}/SA-026-desktop.md  |   0
 .../SA-027-disable-slash-commands.md               |   0
 {oh-my-moda/handoff => handoff}/SA-028-effort.md   |   0
 {oh-my-moda/handoff => handoff}/SA-029-model.md    |   0
 {oh-my-moda/handoff => handoff}/SA-035-agent.md    |   0
 handoff/SA-036-swe-50.md                           |  17 +
 handoff/SA-037-swe-1033.md                         |  41 ++
 handoff/SA-039-forward-subagent-text.md            |  16 +
 handoff/SA-039-maintree-lead.md                    |  33 ++
 handoff/SA-039-swe-1035-ensure-worktree.md         |  17 +
 handoff/SA-039-swe-1035-move-to-worktree.md        |  17 +
 handoff/SA-039-swe-1035-resume.md                  |  20 +
 handoff/SA-039-swe-1035.md                         |  39 ++
 handoff/SA-039-swe-1040-release.md                 |  21 +
 handoff/SA-039-swe-1040.md                         |  31 ++
 handoff/SA-039-swe-1044.md                         |  24 ++
 handoff/SA-040-release.md                          |  28 ++
 handoff/SA-040-swe-54.md                           |  23 +
 handoff/SA-041-redo-pm.md                          |  28 ++
 handoff/SA-041-redo-swe-1057.md                    |  43 ++
 handoff/SA-041-release.md                          |  15 +
 handoff/SA-041-swe-55.md                           |  26 ++
 handoff/SA-041-swe-56.md                           |  26 ++
 handoff/SA-042-release.md                          |  19 +
 handoff/SA-042-swe-57.md                           |  25 ++
 handoff/SA-043-release.md                          |  26 ++
 handoff/SA-043-swe-58.md                           |  26 ++
 handoff/SA-044-release.md                          |  15 +
 handoff/SA-044-swe-59.md                           |  28 ++
 handoff/SA-044-swe-60.md                           |  30 ++
 handoff/SA-045-release.md                          |  20 +
 handoff/SA-045-swe-61.md                           |  36 ++
 handoff/SA-046-release-swe-62-stale.md             |  33 ++
 handoff/SA-046-release.md                          |  33 ++
 handoff/SA-046-req-revision-sa.md                  |  37 ++
 handoff/SA-046-swe-62.md                           |  31 ++
 handoff/SA-046-swe-64-blocked.md                   |  40 ++
 handoff/SA-046-swe-64.md                           |  32 ++
 handoff/SA-047-clarify.md                          |  34 ++
 handoff/SA-047-release.md                          |  26 ++
 handoff/SA-047-swe-1010.md                         |  45 ++
 handoff/SA-047-swe-1011.md                         |  34 ++
 handoff/SA-047-swe-1038-move-to-worktree.md        |  17 +
 handoff/SA-047-swe-1038.md                         |  44 ++
 handoff/SA-047-swe-1039.md                         |  27 ++
 handoff/SA-047-swe-1043.md                         |  33 ++
 handoff/SA-047-swe-1045.md                         |  29 ++
 handoff/SA-047-swe-1051.md                         |  48 +++
 handoff/SA-047-swe-3-reply.md                      |  37 ++
 handoff/SA-047-swe-63.md                           |  32 ++
 handoff/SA-047-swe-65.md                           |  32 ++
 handoff/SA-047-swe-66.md                           |  35 ++
 handoff/SA-048-fix-release.md                      |  23 +
 handoff/SA-048-fix-swe-1013.md                     |  23 +
 handoff/SA-048-fix2-release.md                     |  20 +
 handoff/SA-048-fix2-swe-1014.md                    |  22 +
 handoff/SA-048-release.md                          |  20 +
 handoff/SA-048-swe-1012.md                         |  42 ++
 handoff/SA-049-lead-assign-swe.md                  |  26 ++
 handoff/SA-049-swe-1041-redo.md                    |  22 +
 handoff/SA-049-swe-1041-release.md                 |  14 +
 handoff/SA-049-swe-1041.md                         |  31 ++
 handoff/SA-049-swe-1043-release.md                 |  14 +
 handoff/SA-049-swe-1043.md                         |  22 +
 handoff/SA-049-swe-67.md                           |  32 ++
 handoff/SA-050-release.md                          |  44 ++
 handoff/SA-050-swe-1000.md                         |  39 ++
 handoff/SA-050-swe-1002.md                         |  39 ++
 handoff/SA-050-swe-1004.md                         |  45 ++
 handoff/SA-050-swe-1046.md                         |  25 ++
 handoff/SA-050-swe-1053.md                         |  52 +++
 handoff/SA-051-release.md                          |  26 ++
 handoff/SA-051-swe-1001.md                         |  40 ++
 handoff/SA-052-release.md                          |  22 +
 handoff/SA-052-swe-1003.md                         |  39 ++
 handoff/SA-053-swe-1050.md                         |  51 +++
 handoff/SA-053-swe-1052.md                         |  54 +++
 handoff/SA-054-readme-fixes.md                     |  25 ++
 handoff/SA-054-release.md                          |  28 ++
 handoff/SA-054-swe-1008.md                         |  43 ++
 handoff/SA-054-swe-1054.md                         |  51 +++
 handoff/SA-055-release.md                          |  30 ++
 handoff/SA-055-swe-1005.md                         |  44 ++
 handoff/SA-056-redo-pm.md                          |  28 ++
 handoff/SA-056-redo-swe-1058.md                    |  49 +++
 handoff/SA-056-release.md                          |  28 ++
 handoff/SA-056-swe-1006.md                         |  44 ++
 handoff/SA-056-swe-1055.md                         |  54 +++
 handoff/SA-056-swe-1062.md                         |  24 ++
 handoff/SA-057-release.md                          |  32 ++
 handoff/SA-057-swe-1007.md                         |  43 ++
 handoff/SA-057-swe-1009.md                         |  44 ++
 handoff/SA-059-release.md                          |  27 ++
 handoff/SA-059-swe-1015.md                         |  37 ++
 handoff/SA-100-access-command.md                   |  16 +
 handoff/SA-101-gateway-command.md                  |  16 +
 handoff/SA-102-install-command-pm.md               |  13 +
 handoff/SA-104-swe-1047.md                         |  31 ++
 handoff/SA-104-swe-1048.md                         |  31 ++
 handoff/SA-108-accept-program.md                   |  12 +
 handoff/SA-109-interrupt-hook.md                   |  12 +
 handoff/SA-110-code-review-review-md.md            |  12 +
 handoff/SA-111-mcp-skills.md                       |  12 +
 handoff/SA-112-session-tasks.md                    |  12 +
 handoff/SA-113-preskill-shell-command-hook.md      |  12 +
 handoff/SA-114-code-mode.md                        |  12 +
 handoff/SA-115-denied-mcp-servers.md               |  12 +
 handoff/SA-116-permissions-rule-validation.md      |  12 +
 handoff/SA-117-trust-prompt-settings-provenance.md |  12 +
 .../SA-118-managed-hooks-load-failure-warning.md   |  12 +
 handoff/SA-119-prompt-hook-model-alias.md          |  12 +
 handoff/SA-120-otel-assistant-response.md          |  12 +
 handoff/SA-121-plugin-install-json-status.md       |  12 +
 handoff/SA-122-mcp-server-message.md               |  12 +
 handoff/SA-123-marketplace-auto-update.md          |  12 +
 handoff/SA-124-print-auto-mode-unchecked-action.md |  27 ++
 .../SA-125-plugin-install-git-address.md           |   0
 handoff/SA-125-swe-1060.md                         |  31 ++
 .../SA-126-slash-command-arg-completion.md         |   0
 .../SA-127-status-diagnostics.md                   |   0
 .../SA-128-deny-instead-of-prompting.md            |   0
 .../SA-129-hook-progress-heartbeat.md              |   0
 .../SA-130-mcp-task-background.md                  |   0
 .../SA-131-plugin-engines-version-gate.md          |   0
 .../SA-132-plugin-validate-ts-hooks.md             |   0
 .../SA-133-plugin-validate-bin-warning.md          |   0
 .../SA-134-list-filter-search.md                   |   0
 .../SA-135-plugin-optional-dependencies.md         |   0
 .../SA-136-plugin-validate-runs-list.md            |   0
 handoff/SA-143-skill-background-run.md             |  12 +
 handoff/SA-153-154-reqs.md                         |  26 ++
 handoff/SA-153-154-sa.md                           |  25 ++
 handoff/SA-153-permission-swe-1066.md              |  38 ++
 handoff/SA-153-req153-revision-pm-ruling.md        |  35 ++
 handoff/SA-153-req153-revision-pm.md               |  19 +
 handoff/SA-154-render-swe-TBD.md                   |  29 ++
 handoff/SA-154-swe-1072.md                         |  46 ++
 handoff/SA-155-system-prompt-snapshot.md           |  15 +
 handoff/SA-156-oq1-platform.md                     |  52 +++
 handoff/SA-156-prompt-caching.md                   |  14 +
 handoff/SA-157-advisor-tool.md                     |  17 +
 handoff/SA-157-oq1-platform.md                     |  50 +++
 handoff/SA-158-agent-teams.md                      |  17 +
 handoff/SA-159-deep-links.md                       |  17 +
 handoff/SA-160-dynamic-workflows.md                |  17 +
 handoff/SA-161-channels.md                         |  17 +
 handoff/SA-161-ruling-ack.md                       |  18 +
 handoff/SA-162-163-lead-ruling.md                  |  37 ++
 handoff/SA-162-otel-telemetry.md                   |  46 ++
 handoff/SA-162-pm-ruling.md                        |  57 +++
 handoff/SA-162-ruling-ack.md                       |  30 ++
 handoff/SA-163-accessibility.md                    |  38 ++
 handoff/SA-163-pm-ruling.md                        |  52 +++
 handoff/SA-163-ruling-ack.md                       |  33 ++
 handoff/SA-164-managed-marketplace-policy.md       |  33 ++
 handoff/SA-164-pm-ruling.md                        |  38 ++
 handoff/SA-164-ruling-ack-reply.md                 |  16 +
 handoff/SA-164-ruling-ack.md                       |  30 ++
 handoff/SA-165-pm-ruling.md                        |  30 ++
 handoff/SA-165-ruling-ack-reply.md                 |  24 ++
 handoff/SA-165-ruling-ack.md                       |  23 +
 handoff/SA-165-strict-plugin-only-customization.md |  31 ++
 handoff/SA-166-plugin-seed-dir.md                  |  33 ++
 handoff/SA-166-pm-ruling.md                        |  31 ++
 handoff/SA-167-allow-managed-hooks-only.md         |  32 ++
 handoff/SA-167-pm-ruling.md                        |  27 ++
 handoff/SA-168-pm-ruling.md                        |  75 ++++
 handoff/SA-168-unattended-retry-watchdog.md        |  40 ++
 handoff/SA-169-deferred-tool-resume.md             |  20 +
 handoff/SA-169-pm-ruling.md                        |  48 +++
 handoff/SA-170-exit-resume-hint.md                 |  21 +
 handoff/SA-170-pm-ruling.md                        |  51 +++
 handoff/SA-171-denial-surfacing.md                 |  23 +
 handoff/SA-171-pm-ruling.md                        |  47 ++
 handoff/SA-172-175-pm-ruling.md                    |  60 +++
 handoff/SA-172-175-reqsync.RESOLVED-2026-12-05.md  |  30 ++
 .../SA-172-block-outside-working-directories.md    |  22 +
 handoff/SA-173-disable-auto-bypass-modes.md        |  23 +
 handoff/SA-174-fallback-model-chain.md             |  23 +
 handoff/SA-174-merge-platform.md                   | 122 ++++++
 handoff/SA-174-pm-acceptance.md                    |  36 ++
 handoff/SA-174-rebase-lead.md                      |  48 +++
 handoff/SA-174-ruling-lead.md                      |  35 ++
 handoff/SA-174-swe-1078.md                         |  39 ++
 handoff/SA-174-verify-fail.md                      |  48 +++
 handoff/SA-174-verify-fix-swe-1078.md              |  30 ++
 handoff/SA-175-merge-platform.md                   | 135 ++++++
 handoff/SA-175-model-allowlist.md                  |  23 +
 handoff/SA-175-swe-1079.md                         |  37 ++
 handoff/SA-175-verify-fail.md                      |  84 ++++
 handoff/SA-176-session-retention.md                |  22 +
 handoff/SA-177-model-overrides.md                  |  13 +
 handoff/SA-177-pm-ruling.md                        |  25 ++
 handoff/SA-177-ruling-applied.md                   |  15 +
 handoff/SA-181-ruling-lead.md                      |  49 +++
 handoff/SA-182-ruling-lead.md                      |  44 ++
 handoff/SA-183-oq2-probe-result.md                 |  77 ++++
 handoff/SA-183-oq2-probe.md                        |  39 ++
 handoff/SA-183-ruling-lead.md                      |  74 ++++
 handoff/SA-184-lead-rulings.md                     |  15 +
 handoff/SA-184-merge-platform.md                   | 102 +++++
 handoff/SA-184-swe-1079.md                         |  67 +++
 handoff/SA-184-verify-fail.md                      |  43 ++
 handoff/SA-197-merge-platform.md                   |  27 ++
 handoff/SA-197-swe-ommd-stall-lead.md              |  30 ++
 handoff/SA-197-swe-ommd.md                         |  69 +++
 handoff/SA-200-merge-platform.md                   |  40 ++
 handoff/SA-200-swe-ommd.md                         |  14 +
 handoff/SA-200-verify-fail.md                      |  14 +
 handoff/SA-202-swe-ommd.md                         |  14 +
 handoff/SA-204-merge-platform.md                   |  46 ++
 handoff/SA-204-swe-ommd.md                         |  14 +
 handoff/SA-204-verify-fail.md                      |  15 +
 handoff/SA-204b-merge-platform.md                  |  26 ++
 handoff/SA-204b-verify-fail.md                     |  20 +
 handoff/SA-205-swe-ommd.md                         |  14 +
 handoff/SA-206-list-models-handoff.md              |  20 +
 handoff/SA-206-swe-ommd.md                         |  14 +
 handoff/SA-REVIEW-FINDINGS-2026-12-05.md           |  18 +
 handoff/SA-S5N1-probe-attribution.md               |   9 +
 handoff/SA-patrol-table-fixes.md                   |  19 +
 handoff/SA-rulings-applied-lead.md                 |  17 +
 handoff/SWE-CAP-ruling-2026-12-05.md               |  22 +
 handoff/SWE-OMMD-lead.md                           |  26 ++
 handoff/T-007-swe-1026.md                          |  48 +++
 handoff/T-007-swe-1027.md                          |  48 +++
 handoff/TEST-pm-to-lead.md                         |  12 +
 handoff/TOOLS-PARITY-gaps-sa-pm-lead.md            |  28 ++
 handoff/TOOLS-PARITY-qa.md                         |  16 +
 handoff/UNTRACKED-lead.md                          |  21 +
 handoff/USAGE-DOC-platform.md                      |  12 +
 handoff/USAGE-PROBE-qa.md                          |  45 ++
 handoff/debug-swe-1035-test.md                     |  12 +
 handoff/fix-git-guard-test.md                      |  20 +
 handoff/patrol-complete-20261206-2.md              |  19 +
 handoff/patrol-complete-20261206.md                |  22 +
 handoff/patrol-final-20261206.md                   |  18 +
 handoff/patrol-study-20261206-3.md                 |  20 +
 handoff/patrol_complete_2026-12-05-5.md            |  27 ++
 handoff/patrol_complete_2026-12-05-6.md            |  28 ++
 handoff/patrol_complete_2026-12-05-7.md            |  30 ++
 handoff/patrol_complete_2026-12-05-8.md            |  32 ++
 handoff/patrol_summary_2026-12-05-5.md             |  24 ++
 handoff/patrol_summary_2026-12-05-6.md             |  28 ++
 handoff/patrol_summary_2026-12-05-7.md             |  35 ++
 handoff/req_update_001_builtin_tools_2026-12-05.md |  24 ++
 .../req_update_002_permission_mode_2026-12-05.md   |  24 ++
 .../req_update_003_slash_commands_2026-12-05.md    |  24 ++
 handoff/req_update_004_hooks_2026-12-05.md         |  24 ++
 handoff/req_update_006_subagents_2026-12-05.md     |  24 ++
 handoff/req_update_007_skills_2026-12-05.md        |  24 ++
 handoff/req_update_008_memory_2026-12-05.md        |  24 ++
 ...req_update_009_context_compaction_2026-12-05.md |  24 ++
 handoff/req_update_011_config_layers_2026-12-05.md |  24 ++
 .../req_update_013_tool_allowlist_2026-12-05.md    |  24 ++
 handoff/req_update_014_custom_agents_2026-12-05.md |  24 ++
 handoff/req_update_015_add_dir_2026-12-05.md       |  24 ++
 handoff/req_update_016_debug_2026-12-05.md         |  24 ++
 handoff/req_update_019_json_schema_2026-12-05.md   |  24 ++
 handoff/req_update_032_debug_file_2026-12-05.md    |  24 ++
 handoff/req_update_035_agent_2026-12-05.md         |  24 ++
 handoff/req_update_037_file_2026-12-05.md          |  24 ++
 handoff/req_update_092_session_recap_2026-12-05.md |  24 ++
 handoff/req_update_093_artifacts_2026-12-05.md     |  24 ++
 handoff/req_update_095_copy_command_2026-12-05.md  |  24 ++
 .../req_update_096_rename_command_2026-12-05.md    |  24 ++
 .../req_update_097_status_command_2026-12-05.md    |  24 ++
 .../req_update_098_powerup_command_2026-12-05.md   |  24 ++
 ...update_099_terminal_setup_command_2026-12-05.md |  24 ++
 .../req_update_100_access_command_2026-12-05.md    |  24 ++
 .../req_update_101_gateway_command_2026-12-05.md   |  24 ++
 handoff/req_update_107_autocompact_2026-12-05.md   |  24 ++
 handoff/sa_patrol_complete_2026-12-05.md           |  47 ++
 handoff/study-summary-20261206-2.md                |  19 +
 handoff/study-summary-20261206.md                  |  19 +
 docs/coordination/.patrol-over => handoff/test.txt |   0
 oh-my-moda/crates/oh-my-moda-agent/src/agent.rs    |  14 +-
 oh-my-moda/crates/oh-my-moda-cli/src/main.rs       | 248 ++++++++---
 .../crates/oh-my-moda-cli/tests/boot1b_model.rs    |   1 +
 .../crates/oh-my-moda-config/src/settings.rs       |  77 ++++
 oh-my-moda/docs/acceptance/BOOT-2.md               |   7 +
 oh-my-moda/docs/acceptance/BOOT-3.md               |  16 +
 oh-my-moda/docs/acceptance/BOOT-4.md               |  22 +
 oh-my-moda/docs/acceptance/D-005.md                |  39 ++
 oh-my-moda/docs/acceptance/D-006.md                |  23 +
 oh-my-moda/docs/acceptance/D-007.md                |  27 ++
 oh-my-moda/docs/acceptance/D-011.md                |  27 ++
 oh-my-moda/docs/acceptance/D-012.md                |  23 +
 oh-my-moda/docs/acceptance/D-014.md                |  17 +
 oh-my-moda/docs/acceptance/D-015.md                |  17 +
 oh-my-moda/docs/acceptance/D-016.md                |  22 +
 oh-my-moda/docs/acceptance/D-018.md                |  23 +
 oh-my-moda/docs/acceptance/SA-010.md               |  28 ++
 oh-my-moda/docs/acceptance/SA-012.md               |  34 ++
 oh-my-moda/docs/acceptance/SA-046.md               |  20 +
 oh-my-moda/docs/acceptance/SA-048.md               |   9 +
 oh-my-moda/docs/acceptance/SA-059.md               |  12 +
 oh-my-moda/docs/acceptance/SA-153.md               |  62 +++
 oh-my-moda/docs/acceptance/SA-154.md               |  28 ++
 oh-my-moda/docs/acceptance/SA-174.md               |  52 +++
 oh-my-moda/docs/acceptance/SA-175.md               |  35 ++
 oh-my-moda/docs/changelog.md                       |  32 ++
 oh-my-moda/docs/integration/02eca0b.md             |  10 +
 oh-my-moda/docs/integration/12c6e87.md             |  11 +
 oh-my-moda/docs/integration/1d30204.md             |  10 +
 oh-my-moda/docs/integration/26df166.md             |  10 +
 oh-my-moda/docs/integration/4b22265.md             |  10 +
 oh-my-moda/docs/integration/5b95f9d.md             |  10 +
 oh-my-moda/docs/integration/5c1f687.md             |  11 +
 oh-my-moda/docs/integration/746c97d.md             |  12 +
 oh-my-moda/docs/integration/7b7de09.md             |  10 +
 oh-my-moda/docs/integration/8ffcf50.md             |  10 +
 oh-my-moda/docs/integration/914ccd9.md             |  10 +
 oh-my-moda/docs/integration/9753751.md             |  10 +
 oh-my-moda/docs/integration/a476285.md             |  12 +
 oh-my-moda/docs/integration/abca622.md             |  13 +
 oh-my-moda/docs/integration/c174d12.md             |  10 +
 oh-my-moda/docs/integration/f640d0c.md             |  10 +
 oh-my-moda/docs/qa/INTEGRATE-a41b55d-swe-1081.md   |   1 +
 oh-my-moda/docs/qa/INTEGRATE-a41b55d.md            |  19 +
 oh-my-moda/docs/qa/SA-204.md                       |  11 +
 oh-my-moda/docs/qa/SA-204b.md                      |  29 ++
 oh-my-moda/docs/qa/audit/T-007.md                  |  12 +
 oh-my-moda/docs/requirements/backlog.md            | 119 ++++--
 .../docs/requirements/sa/PARITY-claude-code.md     |   6 +-
 oh-my-moda/docs/requirements/sa/README.md          |  65 ++-
 .../requirements/sa/REQ-012-non-interactive.md     |  14 +-
 .../requirements/sa/REQ-020-ax_screen_reader.md    |   2 +
 .../requirements/sa/REQ-023-ax-screen-reader.md    |   2 +
 oh-my-moda/docs/requirements/sa/REQ-029-model.md   |   3 +
 .../requirements/sa/REQ-046-prompt-suggestions.md  |  57 +--
 .../requirements/sa/REQ-101-device-code-flow.md    |  35 ++
 .../docs/requirements/sa/REQ-104-jupyter-kernel.md |  51 +++
 .../requirements/sa/REQ-107-vscode-insiders.md     |  53 +++
 ...Q-144-exclude-dynamic-system-prompt-sections.md |  56 +++
 .../sa/REQ-145-hook-onfailure-block.md             |  44 ++
 .../requirements/sa/REQ-146-plugin-builtin-tab.md  |  44 ++
 .../sa/REQ-147-plugin-manifest-field-note.md       |  43 ++
 .../sa/REQ-148-cross-session-messaging.md          |  65 +++
 .../requirements/sa/REQ-149-model-switch-hooks.md  |  48 +++
 .../requirements/sa/REQ-150-sendfeedback-tool.md   |  49 +++
 .../sa/REQ-151-skill-background-run.md             |  47 ++
 .../requirements/sa/REQ-152-permission-model.md    |  48 +++
 .../requirements/sa/REQ-153-permission-model.md    |  32 +-
 .../docs/requirements/sa/REQ-162-otel-telemetry.md | 149 +++++++
 .../docs/requirements/sa/REQ-163-accessibility.md  | 152 +++++++
 .../sa/REQ-164-managed-marketplace-policy.md       | 158 +++++++
 .../sa/REQ-165-strict-plugin-only-customization.md | 129 ++++++
 .../requirements/sa/REQ-166-plugin-seed-dir.md     | 123 ++++++
 .../sa/REQ-167-allow-managed-hooks-only.md         | 161 +++++++
 .../sa/REQ-168-unattended-retry-watchdog.md        | 160 +++++++
 .../sa/REQ-169-deferred-tool-resume.md             | 118 ++++++
 .../requirements/sa/REQ-170-exit-resume-hint.md    |  91 ++++
 .../requirements/sa/REQ-171-denial-surfacing.md    | 135 ++++++
 .../REQ-172-block-outside-working-directories.md   | 176 ++++++++
 .../sa/REQ-173-disable-auto-bypass-modes.md        | 178 ++++++++
 .../sa/REQ-174-fallback-model-chain.md             | 163 +++++++
 .../requirements/sa/REQ-175-model-allowlist.md     | 166 ++++++++
 .../requirements/sa/REQ-176-session-retention.md   | 107 +++++
 .../requirements/sa/REQ-177-model-overrides.md     | 102 +++++
 .../docs/requirements/sa/REQ-178-auto-memory.md    | 103 +++++
 oh-my-moda/docs/requirements/sa/REQ-179-effort.md  |  94 ++++
 .../sa/REQ-180-auto-mode-classifier-model.md       | 139 ++++++
 .../docs/requirements/sa/REQ-181-apikey-helper.md  | 107 +++++
 .../docs/requirements/sa/REQ-182-scoped-rules.md   | 132 ++++++
 .../docs/requirements/sa/REQ-183-tool-search.md    | 130 ++++++
 .../docs/requirements/sa/REQ-184-ommd-naming.md    |  88 ++++
 .../requirements/sa/REQ-185-notification-hook.md   |  78 ++++
 .../docs/requirements/sa/REQ-186-lsp-tool.md       |  98 +++++
 .../requirements/sa/REQ-187-askuserquestion.md     |  87 ++++
 .../docs/requirements/sa/REQ-188-notebook-edit.md  |  88 ++++
 .../docs/requirements/sa/REQ-189-worktree-tools.md | 104 +++++
 .../docs/requirements/sa/REQ-190-monitor-tool.md   |  91 ++++
 .../requirements/sa/REQ-191-background-commands.md |  88 ++++
 .../requirements/sa/REQ-192-end-conversation.md    |  86 ++++
 .../docs/requirements/sa/REQ-193-web-tools.md      |  97 +++++
 .../requirements/sa/REQ-194-powershell-tool.md     |  81 ++++
 .../docs/requirements/sa/REQ-195-task-tracking.md  |  85 ++++
 .../docs/requirements/sa/REQ-196-max-turns.md      | 104 +++++
 .../docs/requirements/sa/REQ-197-scratchpad.md     | 110 +++++
 .../sa/REQ-198-prompt-suggestions-interactive.md   |  64 +++
 .../requirements/sa/REQ-199-rewind-checkpoint.md   |  79 ++++
 .../sa/REQ-200-interactive-tool-rendering.md       |  63 +++
 .../docs/requirements/sa/REQ-201-paste-collapse.md |  70 +++
 .../requirements/sa/REQ-202-agent-loop-parity.md   | 107 +++++
 .../docs/requirements/sa/REQ-203-plan-mode.md      |  97 +++++
 .../requirements/sa/REQ-204-builtin-tools-off.md   | 104 +++++
 .../docs/requirements/sa/REQ-206-list-models.md    |  45 ++
 .../test-reports/INTEGRATE-a41b55d-swe-1081.md     |   1 +
 oh-my-moda/docs/test-reports/INTEGRATE-a41b55d.md  |  19 +
 oh-my-moda/docs/test-reports/SA-204.md             |  18 +
 oh-my-moda/docs/test-reports/SA-204b.md            |  42 ++
 scripts/batch-done.sh                              |  14 +
 scripts/bypass-guard.sh                            |  28 ++
 scripts/coordinator-watch.sh                       |  36 +-
 scripts/dashboard-data.sh                          |  76 ++++
 scripts/dashboard-server.py                        | 146 +++++++
 scripts/dashboard.html.tmpl                        | 471 +++++++++++++++++++++
 scripts/deploy-ommd.sh                             |   2 +
 scripts/done-audit.sh                              |  10 +-
 scripts/event-watch.sh                             |  73 ++++
 scripts/hooks/edit-guard.sh                        |   9 +
 scripts/hooks/git-guard.sh                         |   9 +-
 scripts/hooks/herdr-prompt-guard.sh                |  26 +-
 scripts/hooks/path-typo-guard.sh                   |  14 +
 scripts/integrate.sh                               |  33 +-
 scripts/lib-roles.sh                               | 161 +++++--
 scripts/ommd-agent-report.sh                       |  67 +++
 scripts/ommd-watch-start.sh                        |   9 +
 scripts/patrol.sh                                  |   9 +-
 scripts/pump.sh                                    | 176 +++++++-
 scripts/qa-start.sh                                |  23 +
 scripts/swe-ommd-ensure.sh                         |  48 +++
 scripts/swe-ommd-reload.sh                         |  46 ++
 scripts/swe-ommd-start.sh                          |  42 ++
 tasks/coordinator.md                               |  20 +-
 666 files changed, 24657 insertions(+), 413 deletions(-)
 AGENTS.md                                          | 105 +++--
 DEPLOYMENTS.md                                     | 101 +++++
 docs/batches/20261205-1959.md                      |  55 +++
 docs/batches/20261205-2040.md                      |  60 +++
 docs/batches/20261205-2103.md                      |  77 ++++
 docs/batches/20261205-2123.md                      |  68 +++
 docs/batches/20261205-2156.md                      |  62 +++
 docs/batches/20261205-2223.md                      |  62 +++
 docs/batches/20261205-2233.md                      |  39 ++
 docs/batches/20261205-2238.md                      |  45 ++
 docs/batches/20261205-2316.md                      |  38 ++
 docs/batches/20261206-0031.md                      |  19 +
 docs/batches/20261206-0120.md                      |  19 +
 docs/batches/20261206-0133.md                      |  19 +
 docs/batches/20261206-0210.md                      |  19 +
 docs/batches/20261206-0243.md                      |  19 +
 docs/batches/20261206-0253.md                      |  19 +
 docs/batches/20261206-0316.md                      |  21 +
 docs/batches/20261206-0405.md                      |  30 ++
 docs/batches/20261206-0450.md                      |  19 +
 docs/batches/20261206-0919.md                      |  23 +
 docs/batches/20261206-0950.md                      |  20 +
 docs/batches/20261206-1041.md                      |  33 ++
 docs/bootstrap/accept-8a95f74.md                   | 278 ++++++++++++
 docs/bootstrap/ommd-watch.md                       |  28 ++
 docs/bootstrap/probe-88f02b2.md                    |  75 ++++
 docs/bootstrap/probe-b50eb0c.md                    |  43 ++
 docs/bootstrap/probe-bcda9a3.md                    |  53 +++
 docs/bootstrap/probe-c8b6c3d.md                    |  70 +++
 docs/bootstrap/probe-e8baf98.md                    |  72 ++++
 docs/bootstrap/tools-parity-8a95f74.md             |  60 +++
 docs/bootstrap/usage-8a95f74.md                    | 130 ++++++
 docs/changelog.md                                  |  34 +-
 docs/coordination/.watch-errors/wD_p13             |   1 -
 docs/coordination/.watch-errors/wD_p1F             |   1 -
 docs/coordination/.watch-errors/wD_p24             |   1 -
 docs/coordination/done-audit.md                    |  39 +-
 docs/coordination/incidents.md                     |  14 +
 docs/coordination/unexecuted-cmd.log               |  87 ----
 docs/qa/SA-204.md                                  |  11 +
 docs/test-reports/SA-204.md                        |  18 +
 docs/usage.md                                      |  50 +++
 handoff/ACCEPT-procedure-qa.md                     |  32 ++
 handoff/AUTOCLS-sa.md                              |  26 ++
 handoff/BACKLOG-SPLIT-pm-lead.md                   |  56 +++
 handoff/BATCH-20261205-1959-platform.md            |  19 +
 handoff/BATCH-20261205-2040-platform.md            |  20 +
 handoff/BATCH-20261205-2103-platform.md            |  23 +
 handoff/BATCH-20261205-2123-platform.md            |  22 +
 handoff/BATCH-20261205-2156-platform.md            |  25 ++
 handoff/BATCH-20261205-2223-platform.md            |  25 ++
 handoff/BATCH-20261205-2233-platform.md            |  23 +
 handoff/BATCH-20261205-2238-platform.md            |  24 ++
 handoff/BATCH-20261205-2316-platform.md            |  23 +
 handoff/BATCH-20261206-0031-platform.md            |  23 +
 handoff/BATCH-20261206-0120-platform.md            |  23 +
 handoff/BATCH-20261206-0133-platform.md            |  23 +
 handoff/BATCH-20261206-0210-platform.md            |  23 +
 handoff/BATCH-20261206-0243-platform.md            |  23 +
 handoff/BATCH-20261206-0253-platform.md            |  23 +
 handoff/BATCH-20261206-0316-platform.md            |  24 ++
 handoff/BATCH-20261206-0405-platform.md            |  23 +
 handoff/BATCH-20261206-0450-platform.md            |  24 ++
 handoff/BATCH-20261206-0919-platform.md            |  26 ++
 handoff/BATCH-20261206-0950-platform.md            |  21 +
 handoff/BATCH-20261206-1041-platform.md            |  24 ++
 handoff/BATCH-20261206-1106-platform.md            |  22 +
 handoff/BATCH-2123-lead-rulings.md                 |  13 +
 handoff/BOOT-1-swe-1056.md                         |  57 +++
 handoff/BOOT-1b-swe-1056.md                        |  38 ++
 handoff/BOOT-2-pump-reconciliation.md              |  51 +++
 handoff/BOOT-2-swe-1061.md                         |  51 +--
 handoff/BOOT-3-redo-decision.md                    |  19 +
 handoff/BOOT-3-redo-report.md                      |  31 ++
 handoff/BOOT-3-redo-settings-parse.md              |  24 ++
 handoff/BOOT-3-redo-swe-1067.md                    |  22 +
 handoff/BOOT-3-swe-1063.md                         |  67 +++
 handoff/BOOT-4-merge-platform.md                   |  28 ++
 handoff/BOOT-4-ommd-run.log                        |  37 ++
 handoff/BOOT-4-ommd-task.md                        |  17 +
 handoff/BOOT-FIRST-pm.md                           |  30 ++
 handoff/BOOT-PROBE-bcda9a3-pm-ruling.md            |  50 +++
 handoff/BOOT-PROBE-bcda9a3-pm.md                   |  43 ++
 .../{BOOT-PROBE-boottest.md => BOOT-PROBE-qa.md}   |  10 +-
 handoff/BOOT-PROBE-safety-decision.md              |  39 ++
 handoff/BOOT-PROBE-safety-lead.md                  |  13 +
 handoff/BOOT-PROBE-safety-pm-ruling.md             |  24 ++
 handoff/BRANCH-POLICY-CONFIRM.md                   |   7 +
 handoff/BUILTIN-TOOLS-OFF-sa-pm-lead.md            |  29 ++
 handoff/CC-AGENTLOOP-sa-pm-lead.md                 |  28 ++
 handoff/CC-ALLTOOLS-sa-pm-lead.md                  |  18 +
 handoff/CHANGELOG-usage-platform.md                |  10 +
 handoff/COORDINATOR-FIX-PUSHER-UTF8.md             |  35 ++
 handoff/D-001-release.md                           |  34 ++
 handoff/D-001-swe-1022.md                          |  42 ++
 handoff/D-001-swe-1024.md                          |  47 ++
 handoff/D-001-swe-1025.md                          |  39 ++
 handoff/D-002-release.md                           |  31 ++
 handoff/D-002-swe-1032.md                          |  34 ++
 handoff/D-003-release.md                           |  32 ++
 handoff/D-003-swe-1034.md                          |  48 +++
 handoff/D-004-register-pm.md                       |  21 +
 handoff/D-004-swe-1049.md                          |  28 ++
 handoff/D-005-investigate-swe-TBD.md               |  20 +
 handoff/D-005-swe-1071.md                          |  45 ++
 handoff/D-006-swe-1070.md                          |  32 ++
 handoff/D-007-swe-1074.md                          |  43 ++
 handoff/D-010-swe-1073-report.md                   |  32 ++
 handoff/D-010-swe-1073.md                          |  55 +++
 handoff/D-011-auto-warning.md                      |  38 ++
 .../D-011-merge-platform.RESOLVED-2026-12-05.md    |  60 +++
 ...-011-merge-platform.RESOLVED-NOTE-2026-12-05.md |  20 +
 handoff/D-012-denial-surfacing-sa.md               |  24 ++
 handoff/D-012-deny-doc.md                          |  42 ++
 handoff/D-012-merge-1075.md                        |  43 ++
 .../D-012-merge-platform.RESOLVED-2026-12-05.md    |  53 +++
 ...-012-merge-platform.RESOLVED-NOTE-2026-12-05.md |  11 +
 handoff/D-012-swe-1075.md                          |  11 +
 .../D-014-merge-platform.RESOLVED-2026-12-05.md    |  40 ++
 handoff/D-015-merge-platform.md                    |  78 ++++
 handoff/D-015-swe-1080.md                          |  44 ++
 handoff/D-016-merge-platform.md                    |  66 +++
 handoff/D-016-scope-lead.md                        |  38 ++
 handoff/D-016-swe-1079.md                          |  47 ++
 handoff/D-018-echo-fix-swe.md                      |  47 ++
 handoff/D-018-merge-platform.md                    |  82 ++++
 handoff/D-018-verify-fail.md                       |  56 +++
 handoff/D-018-verifyfix-swe-1078.md                |  44 ++
 handoff/D-019-req-sa.md                            |  38 ++
 handoff/D-023-merge-platform.md                    |  53 +++
 handoff/D-023-swe-1079.md                          |  49 +++
 handoff/D-023-verify-fail.md                       |  15 +
 .../DEFECT-20261206-01-permission-rule-syntax.md   |  19 +
 handoff/DEFECT-echo-pm.md                          |  28 ++
 handoff/DEFECT-ommd-false-completion.md            |  25 ++
 .../DOC-20261206-01-fix-readme-req-reference.md    |  18 +
 .../DOC-20261206-02-fix-readme-req-references.md   |  22 +
 handoff/GITIGNORE-lead.md                          |  30 ++
 handoff/INTEG-REPORTS-lead-pm.md                   |  41 ++
 handoff/INTEGRATE-3128a43-readme-conflict.md       |  58 +++
 handoff/INTEGRATE-73c5e13-fix-merge-platform.md    |  20 +
 handoff/INTEGRATE-a41b55d-merge-platform.md        | 408 ++++++++++++++++++
 handoff/INTEGRATE-a41b55d-remerge-1081.md          |  21 +
 handoff/INTEGRATE-a41b55d-swe-1081.md              |  29 ++
 handoff/INTEGRATE-a41b55d-verify-fail.md           |  23 +
 handoff/INTEGRATE-fail-2df84ad.md                  |  49 +++
 handoff/INTEGRATE-fail-3128a43.md                  |  12 +
 handoff/INTEGRATE-fail-32f77fa.md                  |  49 +++
 handoff/INTEGRATE-fail-49394d6.md                  |  49 +++
 handoff/INTEGRATE-fail-54663a1.md                  |  27 ++
 handoff/INTEGRATE-fail-68de49e.md                  |  49 +++
 handoff/INTEGRATE-fail-6b380ba.md                  |  49 +++
 handoff/INTEGRATE-fail-73c5e13.md                  |  12 +
 handoff/INTEGRATE-fail-a41b55d.md                  |  21 +
 handoff/INTEGRATE-fail-c83474a.md                  |  49 +++
 handoff/INTEGRATE-fail-cb3bd3c.md                  |  49 +++
 handoff/INTEGRATE-fail-cbc1f96.md                  |  17 +
 handoff/INTEGRATE-fail-ec1a4f2.md                  |  14 +
 handoff/INTEGRATE-fail-fed1af6.md                  |  14 +
 handoff/INTEGRATE-fix-32f77fa-swe-1056.md          |  34 ++
 handoff/INTEGRATE-fix-6b380ba-swe-1059.md          |  34 ++
 handoff/INTEGRATE-fix-c83474a-swe-1055.md          |  62 +++
 handoff/INTEGRATE-fix-fed1af6-swe.md               |  70 +++
 handoff/ISSUE-2-iteration-cap-defect.md            |  30 ++
 handoff/ISSUE-3-utf8-input-defect.md               |  29 ++
 handoff/ISSUE-4-session-resume-defect.md           |  43 ++
 handoff/LEAD-OQ-RULINGS-2026-12-05.md              | 121 ++++++
 handoff/LEAD-OQ-RULINGS-SA197-2026-12-05.md        |  29 ++
 handoff/LEAD-RULINGS-2026-12-05-UX-OQs.md          |  29 ++
 handoff/MAIN-tidy-lead.md                          |  55 +++
 handoff/MAINTREE-MERGE-D023-lead.md                |  77 ++++
 handoff/OMMD-ENV-sa.md                             |  22 +
 handoff/OMMD-UX-display-sa-lead.md                 |  25 ++
 handoff/OMMD-WATCH-SA202-recheck-monitor.md        |  14 +
 handoff/OMMD-WATCH-monitor.md                      |  23 +
 handoff/PARITY-pm-followup.md                      |  34 ++
 handoff/PATROL-20261206-add-remote-dev-req.md      |  17 +
 handoff/PATROL-20261206-complete.md                |  26 ++
 handoff/PATROL-20261206-verify-req-completeness.md |  19 +
 handoff/PM-2026-12-05-rulings.md                   |  27 ++
 handoff/PM-2026-12-06-branch-policy.md             |  16 +
 handoff/PM-2026-12-06-lead-reply.md                |  42 ++
 handoff/PM-2026-12-06-req-adoptions.md             |  27 ++
 handoff/PM-2026-12-06-req011-adoption.md           |  28 ++
 handoff/PM-2026-12-06-req089-adoption.md           |  16 +
 handoff/PM-2026-12-06-req091-adoption.md           |  16 +
 handoff/PM-2026-12-06-req101-adoption.md           |  22 +
 handoff/PM-2026-12-06-req104-adoption.md           |  22 +
 handoff/PM-2026-12-06-req107-adoption.md           |  22 +
 handoff/PM-2026-12-06-req143-adoption.md           |  16 +
 handoff/PM-2026-12-06-req144-adoption.md           |  22 +
 handoff/PM-2026-12-06-req145-adoption.md           |  16 +
 handoff/PM-2026-12-06-req146-adoption.md           |  16 +
 handoff/PM-2026-12-06-req147-adoption.md           |  16 +
 handoff/PM-2026-12-06-req148-adoption.md           |  16 +
 handoff/PM-2026-12-06-req149-adoption.md           |  16 +
 handoff/PM-2026-12-06-req150-adoption.md           |  16 +
 handoff/PM-2026-12-06-req151-adoption.md           |  16 +
 handoff/PM-2026-12-06-req155-adoption.md           |  17 +
 handoff/PM-2026-12-06-req157-adoption.md           |  16 +
 handoff/PM-2026-12-06-req161-adoption.md           |  22 +
 handoff/PM-2026-12-06-req176-adoption.md           |  17 +
 handoff/PM-2026-12-06-req186-adoption.md           |  22 +
 handoff/PM-2026-12-06-req203-adoption.md           |  20 +
 handoff/PM-2026-12-06-req204-203-rulings.md        |  29 ++
 handoff/PM-2026-12-06-req204-committed.md          |  19 +
 handoff/PM-2026-12-06-req204-final.md              |  20 +
 handoff/PM-2026-12-06-req204.md                    |   9 +
 handoff/PM-2026-12-06-req205-adoption.md           |  22 +
 handoff/PM-2026-12-06-usage-hook-platform.md       |  12 +
 handoff/PUMP-check-lead.md                         |  15 +
 handoff/README-2-pm-write.md                       |  48 +++
 handoff/README-2c-pm.md                            |  26 ++
 handoff/README-swe-1042.md                         |  38 ++
 handoff/README-swe-1048.md                         |  27 ++
 handoff/RELEASE-NOTES-procedure-pm.md              |  47 ++
 handoff/RENAME-moda-impact.md                      |  75 ++++
 handoff/RENAME-moda-release.md                     |  33 ++
 handoff/RENAME-moda.md                             |  48 +++
 handoff/REQ-043-permission-prompts-pm.md           |  12 +
 handoff/REQ-178-auto-memory-pm.md                  |  23 +
 handoff/REQ-179-effort-pm.md                       |  20 +
 handoff/REQ-179-oq1-wire-evidence.md               |  56 +++
 handoff/REQ-204-203-lead-rulings.md                |  27 ++
 handoff/SA-003-swe-1016.md                         |  32 ++
 handoff/SA-003-swe-1017.md                         |  32 ++
 handoff/SA-003-swe-1020.md                         |  32 ++
 handoff/SA-003-swe-1028.md                         |  36 ++
 handoff/SA-004-release.md                          |  22 +
 handoff/SA-004-swe-1021.md                         |  25 ++
 handoff/SA-004-swe-1029.md                         |  36 ++
 handoff/SA-004-swe-49.md                           |  14 +
 handoff/SA-006-release.md                          |  33 ++
 handoff/SA-006-swe-1030.md                         |  42 ++
 handoff/SA-006-swe-51.md                           |  17 +
 handoff/SA-006-swe-53.md                           |  22 +
 handoff/SA-007-release.md                          |  17 +
 handoff/SA-007-swe-52.md                           |  17 +
 handoff/SA-008-swe-1064.md                         |  45 ++
 handoff/SA-010-merge-platform.md                   |  72 ++++
 handoff/SA-010-resolve-conflict-v2.md              |  25 ++
 handoff/SA-010-resolve-conflict.md                 |  21 +
 handoff/SA-010-swe-1065.md                         |  35 ++
 handoff/SA-010-swe-1081.md                         |  34 ++
 handoff/SA-010-verify-fail.md                      |  13 +
 handoff/SA-012-swe-1069.md                         |  29 ++
 .../handoff => handoff}/SA-020-ax_screen_reader.md |   0
 {oh-my-moda/handoff => handoff}/SA-024-chrome.md   |   0
 {oh-my-moda/handoff => handoff}/SA-025-cloud.md    |   0
 {oh-my-moda/handoff => handoff}/SA-026-desktop.md  |   0
 .../SA-027-disable-slash-commands.md               |   0
 {oh-my-moda/handoff => handoff}/SA-028-effort.md   |   0
 {oh-my-moda/handoff => handoff}/SA-029-model.md    |   0
 {oh-my-moda/handoff => handoff}/SA-035-agent.md    |   0
 handoff/SA-036-swe-50.md                           |  17 +
 handoff/SA-037-swe-1033.md                         |  41 ++
 handoff/SA-039-forward-subagent-text.md            |  16 +
 handoff/SA-039-maintree-lead.md                    |  33 ++
 handoff/SA-039-swe-1035-ensure-worktree.md         |  17 +
 handoff/SA-039-swe-1035-move-to-worktree.md        |  17 +
 handoff/SA-039-swe-1035-resume.md                  |  20 +
 handoff/SA-039-swe-1035.md                         |  39 ++
 handoff/SA-039-swe-1040-release.md                 |  21 +
 handoff/SA-039-swe-1040.md                         |  31 ++
 handoff/SA-039-swe-1044.md                         |  24 ++
 handoff/SA-040-release.md                          |  28 ++
 handoff/SA-040-swe-54.md                           |  23 +
 handoff/SA-041-redo-pm.md                          |  28 ++
 handoff/SA-041-redo-swe-1057.md                    |  43 ++
 handoff/SA-041-release.md                          |  15 +
 handoff/SA-041-swe-55.md                           |  26 ++
 handoff/SA-041-swe-56.md                           |  26 ++
 handoff/SA-042-release.md                          |  19 +
 handoff/SA-042-swe-57.md                           |  25 ++
 handoff/SA-043-release.md                          |  26 ++
 handoff/SA-043-swe-58.md                           |  26 ++
 handoff/SA-044-release.md                          |  15 +
 handoff/SA-044-swe-59.md                           |  28 ++
 handoff/SA-044-swe-60.md                           |  30 ++
 handoff/SA-045-release.md                          |  20 +
 handoff/SA-045-swe-61.md                           |  36 ++
 handoff/SA-046-release-swe-62-stale.md             |  33 ++
 handoff/SA-046-release.md                          |  33 ++
 handoff/SA-046-req-revision-sa.md                  |  37 ++
 handoff/SA-046-swe-62.md                           |  31 ++
 handoff/SA-046-swe-64-blocked.md                   |  40 ++
 handoff/SA-046-swe-64.md                           |  32 ++
 handoff/SA-047-clarify.md                          |  34 ++
 handoff/SA-047-release.md                          |  26 ++
 handoff/SA-047-swe-1010.md                         |  45 ++
 handoff/SA-047-swe-1011.md                         |  34 ++
 handoff/SA-047-swe-1038-move-to-worktree.md        |  17 +
 handoff/SA-047-swe-1038.md                         |  44 ++
 handoff/SA-047-swe-1039.md                         |  27 ++
 handoff/SA-047-swe-1043.md                         |  33 ++
 handoff/SA-047-swe-1045.md                         |  29 ++
 handoff/SA-047-swe-1051.md                         |  48 +++
 handoff/SA-047-swe-3-reply.md                      |  37 ++
 handoff/SA-047-swe-63.md                           |  32 ++
 handoff/SA-047-swe-65.md                           |  32 ++
 handoff/SA-047-swe-66.md                           |  35 ++
 handoff/SA-048-fix-release.md                      |  23 +
 handoff/SA-048-fix-swe-1013.md                     |  23 +
 handoff/SA-048-fix2-release.md                     |  20 +
 handoff/SA-048-fix2-swe-1014.md                    |  22 +
 handoff/SA-048-release.md                          |  20 +
 handoff/SA-048-swe-1012.md                         |  42 ++
 handoff/SA-049-lead-assign-swe.md                  |  26 ++
 handoff/SA-049-swe-1041-redo.md                    |  22 +
 handoff/SA-049-swe-1041-release.md                 |  14 +
 handoff/SA-049-swe-1041.md                         |  31 ++
 handoff/SA-049-swe-1043-release.md                 |  14 +
 handoff/SA-049-swe-1043.md                         |  22 +
 handoff/SA-049-swe-67.md                           |  32 ++
 handoff/SA-050-release.md                          |  44 ++
 handoff/SA-050-swe-1000.md                         |  39 ++
 handoff/SA-050-swe-1002.md                         |  39 ++
 handoff/SA-050-swe-1004.md                         |  45 ++
 handoff/SA-050-swe-1046.md                         |  25 ++
 handoff/SA-050-swe-1053.md                         |  52 +++
 handoff/SA-051-release.md                          |  26 ++
 handoff/SA-051-swe-1001.md                         |  40 ++
 handoff/SA-052-release.md                          |  22 +
 handoff/SA-052-swe-1003.md                         |  39 ++
 handoff/SA-053-swe-1050.md                         |  51 +++
 handoff/SA-053-swe-1052.md                         |  54 +++
 handoff/SA-054-readme-fixes.md                     |  25 ++
 handoff/SA-054-release.md                          |  28 ++
 handoff/SA-054-swe-1008.md                         |  43 ++
 handoff/SA-054-swe-1054.md                         |  51 +++
 handoff/SA-055-release.md                          |  30 ++
 handoff/SA-055-swe-1005.md                         |  44 ++
 handoff/SA-056-redo-pm.md                          |  28 ++
 handoff/SA-056-redo-swe-1058.md                    |  49 +++
 handoff/SA-056-release.md                          |  28 ++
 handoff/SA-056-swe-1006.md                         |  44 ++
 handoff/SA-056-swe-1055.md                         |  54 +++
 handoff/SA-056-swe-1062.md                         |  24 ++
 handoff/SA-057-release.md                          |  32 ++
 handoff/SA-057-swe-1007.md                         |  43 ++
 handoff/SA-057-swe-1009.md                         |  44 ++
 handoff/SA-059-release.md                          |  27 ++
 handoff/SA-059-swe-1015.md                         |  37 ++
 handoff/SA-100-access-command.md                   |  16 +
 handoff/SA-101-gateway-command.md                  |  16 +
 handoff/SA-102-install-command-pm.md               |  13 +
 handoff/SA-104-swe-1047.md                         |  31 ++
 handoff/SA-104-swe-1048.md                         |  31 ++
 handoff/SA-108-accept-program.md                   |  12 +
 handoff/SA-109-interrupt-hook.md                   |  12 +
 handoff/SA-110-code-review-review-md.md            |  12 +
 handoff/SA-111-mcp-skills.md                       |  12 +
 handoff/SA-112-session-tasks.md                    |  12 +
 handoff/SA-113-preskill-shell-command-hook.md      |  12 +
 handoff/SA-114-code-mode.md                        |  12 +
 handoff/SA-115-denied-mcp-servers.md               |  12 +
 handoff/SA-116-permissions-rule-validation.md      |  12 +
 handoff/SA-117-trust-prompt-settings-provenance.md |  12 +
 .../SA-118-managed-hooks-load-failure-warning.md   |  12 +
 handoff/SA-119-prompt-hook-model-alias.md          |  12 +
 handoff/SA-120-otel-assistant-response.md          |  12 +
 handoff/SA-121-plugin-install-json-status.md       |  12 +
 handoff/SA-122-mcp-server-message.md               |  12 +
 handoff/SA-123-marketplace-auto-update.md          |  12 +
 handoff/SA-124-print-auto-mode-unchecked-action.md |  27 ++
 .../SA-125-plugin-install-git-address.md           |   0
 handoff/SA-125-swe-1060.md                         |  31 ++
 .../SA-126-slash-command-arg-completion.md         |   0
 .../SA-127-status-diagnostics.md                   |   0
 .../SA-128-deny-instead-of-prompting.md            |   0
 .../SA-129-hook-progress-heartbeat.md              |   0
 .../SA-130-mcp-task-background.md                  |   0
 .../SA-131-plugin-engines-version-gate.md          |   0
 .../SA-132-plugin-validate-ts-hooks.md             |   0
 .../SA-133-plugin-validate-bin-warning.md          |   0
 .../SA-134-list-filter-search.md                   |   0
 .../SA-135-plugin-optional-dependencies.md         |   0
 .../SA-136-plugin-validate-runs-list.md            |   0
 handoff/SA-143-skill-background-run.md             |  12 +
 handoff/SA-153-154-reqs.md                         |  26 ++
 handoff/SA-153-154-sa.md                           |  25 ++
 handoff/SA-153-permission-swe-1066.md              |  38 ++
 handoff/SA-153-req153-revision-pm-ruling.md        |  35 ++
 handoff/SA-153-req153-revision-pm.md               |  19 +
 handoff/SA-154-render-swe-TBD.md                   |  29 ++
 handoff/SA-154-swe-1072.md                         |  46 ++
 handoff/SA-155-system-prompt-snapshot.md           |  15 +
 handoff/SA-156-oq1-platform.md                     |  52 +++
 handoff/SA-156-prompt-caching.md                   |  14 +
 handoff/SA-157-advisor-tool.md                     |  17 +
 handoff/SA-157-oq1-platform.md                     |  50 +++
 handoff/SA-158-agent-teams.md                      |  17 +
 handoff/SA-159-deep-links.md                       |  17 +
 handoff/SA-160-dynamic-workflows.md                |  17 +
 handoff/SA-161-channels.md                         |  17 +
 handoff/SA-161-ruling-ack.md                       |  18 +
 handoff/SA-162-163-lead-ruling.md                  |  37 ++
 handoff/SA-162-otel-telemetry.md                   |  46 ++
 handoff/SA-162-pm-ruling.md                        |  57 +++
 handoff/SA-162-ruling-ack.md                       |  30 ++
 handoff/SA-163-accessibility.md                    |  38 ++
 handoff/SA-163-pm-ruling.md                        |  52 +++
 handoff/SA-163-ruling-ack.md                       |  33 ++
 handoff/SA-164-managed-marketplace-policy.md       |  33 ++
 handoff/SA-164-pm-ruling.md                        |  38 ++
 handoff/SA-164-ruling-ack-reply.md                 |  16 +
 handoff/SA-164-ruling-ack.md                       |  30 ++
 handoff/SA-165-pm-ruling.md                        |  30 ++
 handoff/SA-165-ruling-ack-reply.md                 |  24 ++
 handoff/SA-165-ruling-ack.md                       |  23 +
 handoff/SA-165-strict-plugin-only-customization.md |  31 ++
 handoff/SA-166-plugin-seed-dir.md                  |  33 ++
 handoff/SA-166-pm-ruling.md                        |  31 ++
 handoff/SA-167-allow-managed-hooks-only.md         |  32 ++
 handoff/SA-167-pm-ruling.md                        |  27 ++
 handoff/SA-168-pm-ruling.md                        |  75 ++++
 handoff/SA-168-unattended-retry-watchdog.md        |  40 ++
 handoff/SA-169-deferred-tool-resume.md             |  20 +
 handoff/SA-169-pm-ruling.md                        |  48 +++
 handoff/SA-170-exit-resume-hint.md                 |  21 +
 handoff/SA-170-pm-ruling.md                        |  51 +++
 handoff/SA-171-denial-surfacing.md                 |  23 +
 handoff/SA-171-pm-ruling.md                        |  47 ++
 handoff/SA-172-175-pm-ruling.md                    |  60 +++
 handoff/SA-172-175-reqsync.RESOLVED-2026-12-05.md  |  30 ++
 .../SA-172-block-outside-working-directories.md    |  22 +
 handoff/SA-173-disable-auto-bypass-modes.md        |  23 +
 handoff/SA-174-fallback-model-chain.md             |  23 +
 handoff/SA-174-merge-platform.md                   | 122 ++++++
 handoff/SA-174-pm-acceptance.md                    |  36 ++
 handoff/SA-174-rebase-lead.md                      |  48 +++
 handoff/SA-174-ruling-lead.md                      |  35 ++
 handoff/SA-174-swe-1078.md                         |  39 ++
 handoff/SA-174-verify-fail.md                      |  48 +++
 handoff/SA-174-verify-fix-swe-1078.md              |  30 ++
 handoff/SA-175-merge-platform.md                   | 135 ++++++
 handoff/SA-175-model-allowlist.md                  |  23 +
 handoff/SA-175-swe-1079.md                         |  37 ++
 handoff/SA-175-verify-fail.md                      |  84 ++++
 handoff/SA-176-session-retention.md                |  22 +
 handoff/SA-177-model-overrides.md                  |  13 +
 handoff/SA-177-pm-ruling.md                        |  25 ++
 handoff/SA-177-ruling-applied.md                   |  15 +
 handoff/SA-181-ruling-lead.md                      |  49 +++
 handoff/SA-182-ruling-lead.md                      |  44 ++
 handoff/SA-183-oq2-probe-result.md                 |  77 ++++
 handoff/SA-183-oq2-probe.md                        |  39 ++
 handoff/SA-183-ruling-lead.md                      |  74 ++++
 handoff/SA-184-lead-rulings.md                     |  15 +
 handoff/SA-184-merge-platform.md                   | 102 +++++
 handoff/SA-184-swe-1079.md                         |  67 +++
 handoff/SA-184-verify-fail.md                      |  43 ++
 handoff/SA-197-merge-platform.md                   |  27 ++
 handoff/SA-197-swe-ommd-stall-lead.md              |  30 ++
 handoff/SA-197-swe-ommd.md                         |  69 +++
 handoff/SA-200-merge-platform.md                   |  40 ++
 handoff/SA-200-swe-ommd.md                         |  14 +
 handoff/SA-200-verify-fail.md                      |  14 +
 handoff/SA-202-swe-ommd.md                         |  14 +
 handoff/SA-204-merge-platform.md                   |  46 ++
 handoff/SA-204-swe-ommd.md                         |  14 +
 handoff/SA-204-verify-fail.md                      |  15 +
 handoff/SA-204b-merge-platform.md                  |  26 ++
 handoff/SA-204b-verify-fail.md                     |  20 +
 handoff/SA-205-swe-ommd.md                         |  14 +
 handoff/SA-206-list-models-handoff.md              |  20 +
 handoff/SA-206-swe-ommd.md                         |  14 +
 handoff/SA-REVIEW-FINDINGS-2026-12-05.md           |  18 +
 handoff/SA-S5N1-probe-attribution.md               |   9 +
 handoff/SA-patrol-table-fixes.md                   |  19 +
 handoff/SA-rulings-applied-lead.md                 |  17 +
 handoff/SWE-CAP-ruling-2026-12-05.md               |  22 +
 handoff/SWE-OMMD-lead.md                           |  26 ++
 handoff/T-007-swe-1026.md                          |  48 +++
 handoff/T-007-swe-1027.md                          |  48 +++
 handoff/TEST-pm-to-lead.md                         |  12 +
 handoff/TOOLS-PARITY-gaps-sa-pm-lead.md            |  28 ++
 handoff/TOOLS-PARITY-qa.md                         |  16 +
 handoff/UNTRACKED-lead.md                          |  21 +
 handoff/USAGE-DOC-platform.md                      |  12 +
 handoff/USAGE-PROBE-qa.md                          |  45 ++
 handoff/debug-swe-1035-test.md                     |  12 +
 handoff/fix-git-guard-test.md                      |  20 +
 handoff/patrol-complete-20261206-2.md              |  19 +
 handoff/patrol-complete-20261206.md                |  22 +
 handoff/patrol-final-20261206.md                   |  18 +
 handoff/patrol-study-20261206-3.md                 |  20 +
 handoff/patrol_complete_2026-12-05-5.md            |  27 ++
 handoff/patrol_complete_2026-12-05-6.md            |  28 ++
 handoff/patrol_complete_2026-12-05-7.md            |  30 ++
 handoff/patrol_complete_2026-12-05-8.md            |  32 ++
 handoff/patrol_summary_2026-12-05-5.md             |  24 ++
 handoff/patrol_summary_2026-12-05-6.md             |  28 ++
 handoff/patrol_summary_2026-12-05-7.md             |  35 ++
 handoff/req_update_001_builtin_tools_2026-12-05.md |  24 ++
 .../req_update_002_permission_mode_2026-12-05.md   |  24 ++
 .../req_update_003_slash_commands_2026-12-05.md    |  24 ++
 handoff/req_update_004_hooks_2026-12-05.md         |  24 ++
 handoff/req_update_006_subagents_2026-12-05.md     |  24 ++
 handoff/req_update_007_skills_2026-12-05.md        |  24 ++
 handoff/req_update_008_memory_2026-12-05.md        |  24 ++
 ...req_update_009_context_compaction_2026-12-05.md |  24 ++
 handoff/req_update_011_config_layers_2026-12-05.md |  24 ++
 .../req_update_013_tool_allowlist_2026-12-05.md    |  24 ++
 handoff/req_update_014_custom_agents_2026-12-05.md |  24 ++
 handoff/req_update_015_add_dir_2026-12-05.md       |  24 ++
 handoff/req_update_016_debug_2026-12-05.md         |  24 ++
 handoff/req_update_019_json_schema_2026-12-05.md   |  24 ++
 handoff/req_update_032_debug_file_2026-12-05.md    |  24 ++
 handoff/req_update_035_agent_2026-12-05.md         |  24 ++
 handoff/req_update_037_file_2026-12-05.md          |  24 ++
 handoff/req_update_092_session_recap_2026-12-05.md |  24 ++
 handoff/req_update_093_artifacts_2026-12-05.md     |  24 ++
 handoff/req_update_095_copy_command_2026-12-05.md  |  24 ++
 .../req_update_096_rename_command_2026-12-05.md    |  24 ++
 .../req_update_097_status_command_2026-12-05.md    |  24 ++
 .../req_update_098_powerup_command_2026-12-05.md   |  24 ++
 ...update_099_terminal_setup_command_2026-12-05.md |  24 ++
 .../req_update_100_access_command_2026-12-05.md    |  24 ++
 .../req_update_101_gateway_command_2026-12-05.md   |  24 ++
 handoff/req_update_107_autocompact_2026-12-05.md   |  24 ++
 handoff/sa_patrol_complete_2026-12-05.md           |  47 ++
 handoff/study-summary-20261206-2.md                |  19 +
 handoff/study-summary-20261206.md                  |  19 +
 docs/coordination/.patrol-over => handoff/test.txt |   0
 oh-my-moda/crates/oh-my-moda-agent/src/agent.rs    |  14 +-
 oh-my-moda/crates/oh-my-moda-cli/src/main.rs       | 248 ++++++++---
 .../crates/oh-my-moda-cli/tests/boot1b_model.rs    |   1 +
 .../crates/oh-my-moda-config/src/settings.rs       |  77 ++++
 oh-my-moda/docs/acceptance/BOOT-2.md               |   7 +
 oh-my-moda/docs/acceptance/BOOT-3.md               |  16 +
 oh-my-moda/docs/acceptance/BOOT-4.md               |  22 +
 oh-my-moda/docs/acceptance/D-005.md                |  39 ++
 oh-my-moda/docs/acceptance/D-006.md                |  23 +
 oh-my-moda/docs/acceptance/D-007.md                |  27 ++
 oh-my-moda/docs/acceptance/D-011.md                |  27 ++
 oh-my-moda/docs/acceptance/D-012.md                |  23 +
 oh-my-moda/docs/acceptance/D-014.md                |  17 +
 oh-my-moda/docs/acceptance/D-015.md                |  17 +
 oh-my-moda/docs/acceptance/D-016.md                |  22 +
 oh-my-moda/docs/acceptance/D-018.md                |  23 +
 oh-my-moda/docs/acceptance/SA-010.md               |  28 ++
 oh-my-moda/docs/acceptance/SA-012.md               |  34 ++
 oh-my-moda/docs/acceptance/SA-046.md               |  20 +
 oh-my-moda/docs/acceptance/SA-048.md               |   9 +
 oh-my-moda/docs/acceptance/SA-059.md               |  12 +
 oh-my-moda/docs/acceptance/SA-153.md               |  62 +++
 oh-my-moda/docs/acceptance/SA-154.md               |  28 ++
 oh-my-moda/docs/acceptance/SA-174.md               |  52 +++
 oh-my-moda/docs/acceptance/SA-175.md               |  35 ++
 oh-my-moda/docs/changelog.md                       |  32 ++
 oh-my-moda/docs/integration/02eca0b.md             |  10 +
 oh-my-moda/docs/integration/12c6e87.md             |  11 +
 oh-my-moda/docs/integration/1d30204.md             |  10 +
 oh-my-moda/docs/integration/26df166.md             |  10 +
 oh-my-moda/docs/integration/4b22265.md             |  10 +
 oh-my-moda/docs/integration/5b95f9d.md             |  10 +
 oh-my-moda/docs/integration/5c1f687.md             |  11 +
 oh-my-moda/docs/integration/746c97d.md             |  12 +
 oh-my-moda/docs/integration/7b7de09.md             |  10 +
 oh-my-moda/docs/integration/8ffcf50.md             |  10 +
 oh-my-moda/docs/integration/914ccd9.md             |  10 +
 oh-my-moda/docs/integration/9753751.md             |  10 +
 oh-my-moda/docs/integration/a476285.md             |  12 +
 oh-my-moda/docs/integration/abca622.md             |  13 +
 oh-my-moda/docs/integration/c174d12.md             |  10 +
 oh-my-moda/docs/integration/f640d0c.md             |  10 +
 oh-my-moda/docs/qa/INTEGRATE-a41b55d-swe-1081.md   |   1 +
 oh-my-moda/docs/qa/INTEGRATE-a41b55d.md            |  19 +
 oh-my-moda/docs/qa/SA-204.md                       |  11 +
 oh-my-moda/docs/qa/SA-204b.md                      |  29 ++
 oh-my-moda/docs/qa/audit/T-007.md                  |  12 +
 oh-my-moda/docs/requirements/backlog.md            | 119 ++++--
 .../docs/requirements/sa/PARITY-claude-code.md     |   6 +-
 oh-my-moda/docs/requirements/sa/README.md          |  65 ++-
 .../requirements/sa/REQ-012-non-interactive.md     |  14 +-
 .../requirements/sa/REQ-020-ax_screen_reader.md    |   2 +
 .../requirements/sa/REQ-023-ax-screen-reader.md    |   2 +
 oh-my-moda/docs/requirements/sa/REQ-029-model.md   |   3 +
 .../requirements/sa/REQ-046-prompt-suggestions.md  |  57 +--
 .../requirements/sa/REQ-101-device-code-flow.md    |  35 ++
 .../docs/requirements/sa/REQ-104-jupyter-kernel.md |  51 +++
 .../requirements/sa/REQ-107-vscode-insiders.md     |  53 +++
 ...Q-144-exclude-dynamic-system-prompt-sections.md |  56 +++
 .../sa/REQ-145-hook-onfailure-block.md             |  44 ++
 .../requirements/sa/REQ-146-plugin-builtin-tab.md  |  44 ++
 .../sa/REQ-147-plugin-manifest-field-note.md       |  43 ++
 .../sa/REQ-148-cross-session-messaging.md          |  65 +++
 .../requirements/sa/REQ-149-model-switch-hooks.md  |  48 +++
 .../requirements/sa/REQ-150-sendfeedback-tool.md   |  49 +++
 .../sa/REQ-151-skill-background-run.md             |  47 ++
 .../requirements/sa/REQ-152-permission-model.md    |  48 +++
 .../requirements/sa/REQ-153-permission-model.md    |  32 +-
 .../docs/requirements/sa/REQ-162-otel-telemetry.md | 149 +++++++
 .../docs/requirements/sa/REQ-163-accessibility.md  | 152 +++++++
 .../sa/REQ-164-managed-marketplace-policy.md       | 158 +++++++
 .../sa/REQ-165-strict-plugin-only-customization.md | 129 ++++++
 .../requirements/sa/REQ-166-plugin-seed-dir.md     | 123 ++++++
 .../sa/REQ-167-allow-managed-hooks-only.md         | 161 +++++++
 .../sa/REQ-168-unattended-retry-watchdog.md        | 160 +++++++
 .../sa/REQ-169-deferred-tool-resume.md             | 118 ++++++
 .../requirements/sa/REQ-170-exit-resume-hint.md    |  91 ++++
 .../requirements/sa/REQ-171-denial-surfacing.md    | 135 ++++++
 .../REQ-172-block-outside-working-directories.md   | 176 ++++++++
 .../sa/REQ-173-disable-auto-bypass-modes.md        | 178 ++++++++
 .../sa/REQ-174-fallback-model-chain.md             | 163 +++++++
 .../requirements/sa/REQ-175-model-allowlist.md     | 166 ++++++++
 .../requirements/sa/REQ-176-session-retention.md   | 107 +++++
 .../requirements/sa/REQ-177-model-overrides.md     | 102 +++++
 .../docs/requirements/sa/REQ-178-auto-memory.md    | 103 +++++
 oh-my-moda/docs/requirements/sa/REQ-179-effort.md  |  94 ++++
 .../sa/REQ-180-auto-mode-classifier-model.md       | 139 ++++++
 .../docs/requirements/sa/REQ-181-apikey-helper.md  | 107 +++++
 .../docs/requirements/sa/REQ-182-scoped-rules.md   | 132 ++++++
 .../docs/requirements/sa/REQ-183-tool-search.md    | 130 ++++++
 .../docs/requirements/sa/REQ-184-ommd-naming.md    |  88 ++++
 .../requirements/sa/REQ-185-notification-hook.md   |  78 ++++
 .../docs/requirements/sa/REQ-186-lsp-tool.md       |  98 +++++
 .../requirements/sa/REQ-187-askuserquestion.md     |  87 ++++
 .../docs/requirements/sa/REQ-188-notebook-edit.md  |  88 ++++
 .../docs/requirements/sa/REQ-189-worktree-tools.md | 104 +++++
 .../docs/requirements/sa/REQ-190-monitor-tool.md   |  91 ++++
 .../requirements/sa/REQ-191-background-commands.md |  88 ++++
 .../requirements/sa/REQ-192-end-conversation.md    |  86 ++++
 .../docs/requirements/sa/REQ-193-web-tools.md      |  97 +++++
 .../requirements/sa/REQ-194-powershell-tool.md     |  81 ++++
 .../docs/requirements/sa/REQ-195-task-tracking.md  |  85 ++++
 .../docs/requirements/sa/REQ-196-max-turns.md      | 104 +++++
 .../docs/requirements/sa/REQ-197-scratchpad.md     | 110 +++++
 .../sa/REQ-198-prompt-suggestions-interactive.md   |  64 +++
 .../requirements/sa/REQ-199-rewind-checkpoint.md   |  79 ++++
 .../sa/REQ-200-interactive-tool-rendering.md       |  63 +++
 .../docs/requirements/sa/REQ-201-paste-collapse.md |  70 +++
 .../requirements/sa/REQ-202-agent-loop-parity.md   | 107 +++++
 .../docs/requirements/sa/REQ-203-plan-mode.md      |  97 +++++
 .../requirements/sa/REQ-204-builtin-tools-off.md   | 104 +++++
 .../docs/requirements/sa/REQ-206-list-models.md    |  45 ++
 .../test-reports/INTEGRATE-a41b55d-swe-1081.md     |   1 +
 oh-my-moda/docs/test-reports/INTEGRATE-a41b55d.md  |  19 +
 oh-my-moda/docs/test-reports/SA-204.md             |  18 +
 oh-my-moda/docs/test-reports/SA-204b.md            |  42 ++
 scripts/batch-done.sh                              |  14 +
 scripts/bypass-guard.sh                            |  28 ++
 scripts/coordinator-watch.sh                       |  36 +-
 scripts/dashboard-data.sh                          |  76 ++++
 scripts/dashboard-server.py                        | 146 +++++++
 scripts/dashboard.html.tmpl                        | 471 +++++++++++++++++++++
 scripts/deploy-ommd.sh                             |   2 +
 scripts/done-audit.sh                              |  10 +-
 scripts/event-watch.sh                             |  73 ++++
 scripts/hooks/edit-guard.sh                        |   9 +
 scripts/hooks/git-guard.sh                         |   9 +-
 scripts/hooks/herdr-prompt-guard.sh                |  26 +-
 scripts/hooks/path-typo-guard.sh                   |  14 +
 scripts/integrate.sh                               |  33 +-
 scripts/lib-roles.sh                               | 161 +++++--
 scripts/ommd-agent-report.sh                       |  67 +++
 scripts/ommd-watch-start.sh                        |   9 +
 scripts/patrol.sh                                  |   9 +-
 scripts/pump.sh                                    | 176 +++++++-
 scripts/qa-start.sh                                |  23 +
 scripts/swe-ommd-ensure.sh                         |  48 +++
 scripts/swe-ommd-reload.sh                         |  46 ++
 scripts/swe-ommd-start.sh                          |  42 ++
 tasks/coordinator.md                               |  20 +-
 666 files changed, 24657 insertions(+), 413 deletions(-)

## 衝突解決逐檔說明

### 1. `docs/changelog.md`（衝突區塊：develop 側僅 SA-046 條一行 vs main 側 BATCH-20261205-2316／2238／2233／2223／2156／2123／2103 條目＋相同 SA-046 行）
- 裁決：**保留 main 全部條目（最新在上次序不變），不刪任何一條**；唯一人工修改是把 SA-046 條目的 `OMD_MEMORY_DIR` → `OMMD_MEMORY_DIR`（develop/SA-184 對該行的更名，為 develop 相對 base 的唯一差異，以 `git show :2:docs/changelog.md` 對 base diff 確認僅此一行）。
- D-016 條目的 `OMD_MEMORY_DIR` **維持 main 原文**：該條目為 main 新增的歷史發版紀錄，非 develop 更名範圍（base 無此行），改寫會竄改歷史事實。
- 理由：main 側超集涵蓋 develop 側內容（僅該環境變數名差異），保留雙方＝保留 main 全集＋develop 的更名。

### 2. `oh-my-moda/docs/requirements/backlog.md`（三個衝突區塊）
總原則（交接單 §4）：同列雙改時以「最新事實」合併，並保留 develop 的 SA-184 環境變數更名（OMD_*／ANTHROPIC_* → OMMD_*）；未新增／刪除／改寫任何需求條目語意；狀態事實採 main（其註記為最新整合／部署／PM 驗收結果）。

- **Hunk 1（SA-010／SA-011／SA-012）**：採用 main 側整列。
  - SA-010：狀態 `Redo → Deployed`；保留 main 的 lead 覆核註記（a1e2793→bbd803d→部署 af1e7ba、現行 8a95f74、BOOT-4 probe S8 PASS、待 PM 依 ACCEPT-procedure-pm 驗收、SA-008 AC-008-04 阻塞於本項）。develop 側僅具較舊狀態（Redo）與 OMMD_ 更名，故以 main 內文為底、將 `OMD_HISTORY_BUDGET` → `OMMD_HISTORY_BUDGET`、`OMD_DEBUG` → `OMMD_DEBUG`。
  - SA-011：兩側完全一致，直接保留。
  - SA-012：狀態 `Redo → Done`；保留 main 的整合/部署註記（914ccd9 快照→main 3e54a8e→94f92df；412 passed；PM 驗收 PASS 2026-12-05；AC-012-03 5.8s 附註）。develop 側 `OMD_NONINTERACTIVE`（2 處，含「與 OMD_* 前綴一致」）→ `OMMD_NONINTERACTIVE`／`OMMD_*`。
- **Hunk 2（BOOT-1／BOOT-2／BOOT-3／BOOT-4）**：採用 main 側整列。
  - BOOT-1：main 與 develop 僅 `ANTHROPIC_BASE_URL`（main）vs `OMMD_BASE_URL`（develop，SA-184 更名）一處差異；取 `OMMD_BASE_URL`，其餘與 main 相同（BOOT-1 內容兩側本就一致，main 的 BOOT-2/3/4 最新狀態隨之保留）。
  - BOOT-2：main＝develop＋後續註記（SA-012 批次重部署 deployed.json 94f92df、PM 複核 probe-b50eb0c 後標 Done，docs/acceptance/BOOT-2.md Addendum）。採 main。
  - BOOT-3：main＝develop＋redo 整合註記（26df166，398 passed/0 failed，deployed bcda9a3→複驗 037e1d4，PM 複驗 PASS）＋狀態 `Redo → Done`。採 main。
  - BOOT-4：main＝develop＋BOOT-4 執行與 BATCH-20261205-2156 整合（abca622→main，deployed b698873）＋PM 驗收 PASS＋狀態 `Pending → Done`。採 main。
- **Hunk 3（SA-161 ＋ main 新增列）**：保留 develop 的 SA-161 列（`$OMMD_MANAGED_SETTINGS_FILE`，SA-184 更名；兩側 SA-161 其餘內容逐位元相同，僅此一 token 差異，經 `cksum`/`diff` 逐列核對），其後完整保留 main 新增的 SA-162…SA-200（含 SA-184 條目本身、SA-198/SA-199）與 D-015…D-023（含 **D-023**）全部列，未刪未改。
- **自動合併（非衝突）區帶**：git 自動帶入 main 的狀態更新（SA-046 部署註記、SA-080 改 Superseded、SA-153/SA-154/D-005 標 Done 等）與 develop 的 OMMD_ 更名（SA-057 `OMMD_SESSIONS_DIR`、SA-110 `OMMD_DEFAULT_HAIKU_MODEL` 等）；兩側無重疊改動，未人工介入。
- 取捨依據：狀態／進度註記一律以 main 為準（整合部署與 PM 驗收事實較新）；環境變數命名一律以 develop（SA-184，`OMMD_*`）為準；不確定處未猜測——本檔所有取捨皆列於此。

## cargo check --workspace 最後 5 行（真實輸出）
```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
```
（首次執行 34.72s 全量檢查 exit 0；上列為提交後快取重跑的最後 5 行，同為 exit 0。）
## 後續
平台批次將 develop ff 至 74628a4 後重跑 integrate.sh；屆時 main 已包含於本分支，合併應為 no-op。

## Remerge 2026-12-06
2026-12-06 進行一次 remerge 以整合 main 最新進展（ce29586 → d05637d）：
1. 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081` 上執行 `git merge main`
2. 僅發生 `oh-my-moda/docs/requirements/backlog.md` 三處衝突，其他檔案自動合併
3. 解決衝突時：
   - 保留 main 側狀態：SA-010 標記為 Redo（依 PM 2026-12-06 驗收結果）
   - 保留 develop 側 OMMD_* 變更：OMMD_HISTORY_BUDGET、OMMD_DEBUG、OMMD_NONINTERACTIVE、OMMD_*
   - 不刪改任何條目語意，僅保留雙方內容
4. 執行 `cargo check --workspace`，僅現有依賴警告，exit 0
5. 僅提交 `oh-my-moda/docs/requirements/backlog.md`，訊息以 `INTEGRATE-a41b55d:` 開頭
6. 更新本合併單（即此檔）：
   - Merge commit 更新為 ecf6cb6
   - `git log --oneline a41b55d..HEAD` 增加 12 筆（含兩次 merge）
   - `git diff a41b55d..HEAD --stat` 變為 670 files changed, 26889 insertions(+), 405 deletions(-)
   - cargo check 輸出保持相同（僅依賴警告）

**衝突解決（單一衝突區塊，SA-010～SA-013 四列）：**
- `SA-011`、`SA-013`：採 **main**（d7d3524「PM 驗收分診」）——狀態 Done→Redo，並附 PM 裁決註記（accept-8a95f74.md：`--settings`/`--setting-sources` 整組不存在 exit 2；`--allowed-tools`/`--disallowed-tools` 整組不存在 exit 2；使用者 2026-12-05 裁決撤回 Done→Redo）。
- `SA-010`、`SA-012`：兩側狀態一致（SA-010 Deployed、SA-012 Done），唯一差異為環境變數名 → 保留 **develop** 的 SA-184 更名（`OMMD_HISTORY_BUDGET`、`OMMD_DEBUG`、`OMMD_NONINTERACTIVE`／`OMMD_*` 前綴）。
- 其餘 main 側變更由 git 自動合併、未經人工改寫：SA-001/SA-016/SA-018/SA-053 改 Redo（PM 驗收分診）、D-022 併入 REQ-010 AC-010-02（`-c` 永遠選不到具名 session／`--name` 共用佔位 UUID）、SA-201（大段貼上折疊）、SA-202（agent loop 對齊 CC）登錄。
- 第一次合併帶入的解決內容（changelog.md SA-046 OMMD_MEMORY_DIR、SA-161 `OMMD_MANAGED_SETTINGS_FILE`、main 最新狀態等）全部保留，未被改寫。
- 未新增、刪除、改寫任何需求條目語意；未動 changelog.md 與其他檔案；未 push、未碰 develop/main。

**驗證：**
- `cargo check --workspace`：exit 0（僅既有 `oh-my-moda-ui` 的 `markdown` 未用依賴警告，與本次無關）。最後 5 行：
```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.17s
```

**`git log --oneline a41b55d..HEAD`：** 共 341 筆（首筆為 74628a4、末筆 9f47e02）；前次交付的 324 筆之外新增 d05637d 鏈上 17 筆。

**`git diff a41b55d..HEAD --stat`：** `670 files changed, 26889 insertions(+), 405 deletions(-)`（前次 514 files / +20013/−297；新增部分為 main d05637d 帶入的 backlog/handoff 變更）。

**後續：** 平台批次將 develop ff 至 74628a4 後重跑 integrate.sh；屆時 main 已包含於本分支，合併應為 no-op。
