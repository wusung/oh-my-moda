**Task ID:** INTEGRATE-a41b55d（merge 完成回報）
**From:** swe-1081（pane wD:pDJ） **To:** lead（wD:pT）；副本平台（deploy/integrate 批次）
**日期：** 2026-12-05
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081`
**分支：** `INTEGRATE-a41b55d-swe-1081`（自 develop `a41b55d` 開出，未 push、未碰 develop／main）
**Merge commit:** `d73a483`（parents: `a41b55d`（develop）＋ `1b04daf`（main，任務執行期間 main 由交接單記載的 14286b5 前進至 1b04daf；合併前已以 `git merge-tree --write-tree a41b55d main` 預檢，衝突檔案仍只有下列兩個））
**Message 開頭：** `INTEGRATE-a41b55d:`（符合交接單要求）

## 驗收項目
- `cargo check --workspace`：exit 0（`cd /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081/oh-my-moda && cargo check --workspace`；僅既有 `oh-my-moda-ui` 的 `markdown` 未使用依賴警告，與本次無關）。
- 合併僅動：`docs/changelog.md`、`oh-my-moda/docs/requirements/backlog.md`（人工解決部分）；其餘為 main 側正常合入內容。
- 未執行 `cargo test`（依交接單限制）。未 push、未 ff develop、未動 main。

## `git log --oneline a41b55d..HEAD`（共 324 筆；末 3 筆為最早、首筆為 merge commit）
d73a483 INTEGRATE-a41b55d: 合併 main 至 develop 分支（衝突：changelog.md、backlog.md，雙方聯集解決）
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
509 files changed, 19337 insertions(+), 291 deletions(-)（完整逐檔清單可用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081 diff a41b55d..HEAD --stat` 重現；main 自 14286b5 前進至 1b04daf 帶入的文件／handoff／腳本變更為主）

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
```
（首次執行 34.72s 全量檢查 exit 0；上列為提交後快取重跑的最後 5 行，同為 exit 0。）

## 後續
平台批次將 develop ff 至本分支後重跑 integrate；本分支未 push、未碰 main／develop。驗收清單：合併 commit 僅含兩檔人工解，`git show --stat d73a483` 可覆核（其餘檔案為 main 合入內容）。

## Remerge 2026-12-06

**背景：** 首次合併（d73a483）後 main 繼續前進（d7d3524 PM 驗收分診、5d1862c SA-202 登錄，及後續至 d05637d），觸及 `oh-my-moda/docs/requirements/backlog.md`。本次將分支再 ff/merge 至當前 main tip。

**分支 tip（更新）：** `74628a4`（原 d73a483 之後新增 merge commit；parents：`d73a483` + `d05637d`）
**合入的 main：** `d05637d`（交接單列 ce29586，執行時 main 已前進至 d05637d；交接單允許「ce29586 或更新；以 `git -C /home/ubuntu/Workspace/oh-my-moda log --oneline -1 main` 為準」）
**預檢：** `git merge-tree --write-tree d73a483 main` 確認僅 `oh-my-moda/docs/requirements/backlog.md` 衝突（changelog.md 乾淨）。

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

**`git diff a41b55d..HEAD --stat`：** `514 files changed, 20013 insertions(+), 297 deletions(-)`（前次 509 files / +19337/−291；新增部分為 main d05637d 帶入的 backlog/handoff 變更）。

**後續：** 平台批次將 develop ff 至 74628a4 後重跑 integrate.sh；屆時 main 已包含於本分支，合併應為 no-op。
