**Task ID:** INTEGRATE-54663a1
**From:** integrate.sh（自動）
**To:** lead
**Background:** develop @ 54663a1 整合失敗：main 合入 develop 快照時衝突。main 未變動。包含的任務：INTEGRATE-a41b55d
**Scope:** 由 lead 決定修法：派 swe 從 develop 開新分支修正後合入 develop（develop 有新 commit 後推進器自動重跑整合）。develop worktree 只接受 ff 合入，不在裡面 revert／reset。
**Evidence（integrate-last.log 最後 40 行：）**
```
diff --cc oh-my-moda/docs/requirements/backlog.md
index 52edf86,0072c3c..0000000
--- a/oh-my-moda/docs/requirements/backlog.md
+++ b/oh-my-moda/docs/requirements/backlog.md
@@@ -28,9 -31,9 +31,13 @@@
  | SA-007 | sa | Skills | Done | Medium | lead | merged 42cd95f; deployed ommd @ 42cd95f (DEPLOY PASS, 2026-12-04 15:09)；PM 驗收 PASS 2026-12-04（ommd @ a153fcc，fixture 黑箱：AC-007-01~04 全過；見 docs/acceptance/SA-007.md） |
  | SA-008 | sa | Memory | Redo | Medium | lead (flow line) | 2026-12-05 PM 裁決 Redo（PARITY §8／⚠️ 清單）：CLAUDE.md 未載入（magic-marker 測試未命中）、CC 階層合併（user→project→local）無規格、memory 格式未對齊（ommd memory 輸出與 CC auto-memory 目錄結構不符）；需求：REQ-008 補階層合併順序與覆寫規則、載入注入方式、memory 格式對齊或明文宣告 moda 專用格式；原 Done（SA self-driven）與實測不符；2026-12-05 PM 核編 Redo 稿（commit 417ba25，SA wD:p18）：(1) memory 格式採**方案 A**（對齊 CC：`~/.claude/projects/<slug>/memory/`、MEMORY.md 索引、與 CC `/memory` 互通）；方案 B（moda 例外）不啟用，日後如需啟用須另案附理由＋PM 書面核准；(2) 階層衝突不加優先級標記，串接順序即語義（user→project→local，FR-008-06），不偵測不報錯；(3) CLAUDE.md 修改**不即時重載**，僅會話建立時注入一次（含 resume/continue），`/memory reload` 另案；(4) subagent／Agent 迴圈注入與主會話**完全一致**，resume 子代理亦同（FR-008-07、AC-008-07）；(5) auto-memory 自動寫入本次不實作，觸發條件另案定義且須 PM 核准，不得自行發明；其餘開放問題（token 上限／截斷、`/memory reload`、moda 例外）維持原文開放；`.claude/CLAUDE.md` vs `./CLAUDE.md` 順序暫按 REQ 暫定（./CLAUDE.md 先），實測不符再修正；2026-12-05 整合 PASS（develop 630df4b → 快照 71fda55，passed=279/failed=0/ignored=10），main 合回 71fda55，部署 hash 21c50e8（deployed.json tasks=SA-008），2026-12-05 PM 驗收 FAIL（docs/acceptance/SA-008.md）：AC-008-04 阻塞於 REQ-010（SA-010）未部署（--resume 不存在；等價 session reload 注入路徑 PASS），AC-008-01/02/03/05/06/07 全 PASS；待 SA-010 部署後 PM 重驗 AC-008-04 即可 Done；非 SA-008 實作缺陷 |
  | SA-009 | sa | Context compaction | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-009-context-compaction.md |
++<<<<<<< HEAD
 +| SA-010 | sa | Session resume | Deployed | Medium | lead (flow line) | 2026-12-05 PM 裁決 Redo（PARITY §9／⚠️ 清單）：--session-id 可建/載但歷史未注入模型（模型回 `None`）；--continue/--resume 旗標不存在；FR 缺歷史注入方式與上限、--continue/--resume 語意；SA-042 維持 Done（範圍僅 --session-id 建立/載入）；2026-12-05 PM 核准 Redo 派工（REQ-010 修訂版，commit f4b7d93），裁決：(1) --continue 維持 cwd 限定、對齊 CC，--continue --all 不納入本 REQ；(2) 歷史注入預算預設 min(context_window×50%, 32000 tokens)，設定鍵 OMMD_HISTORY_BUDGET（環境變數整數，0=不限），不動 settings.json schema；(3) 不釘選首則使用者訊息，截斷沿用 FR-010-09 整組丟棄＋標記；(4) --resume <name> 啟用（REQ-056 已部署）：精確比對、唯一命中載入、零命ne not-found exit 1、多重命中列候選要求改用 ID（exit 2）不猜測；(5) 選擇器不支援搜尋過濾 --resume <terms>，--resume <x> 一律視為 id 或 name；(6) 除錯輸出鍵名沿用 OMMD_DEBUG=1 輸出至 stderr；(7) 會話保留期限／背景資源／多設備共享／儲存位置不納入本 REQ，另立 REQ；(8) --session-id 優先於 --continue 於 stderr 提示，維持 FR-010-10；2026-12-05 lead 覆核：Redo 實作早已落地——commit a1e2793（2026-12-05 16:27）→ 整合 bbd803d → 部 dowód af1e7ba，現行部署 8a95f74 含之；BOOT-4 probe S8（ommd -c / --resume 載入後注入實測）PASS；swe-1081 複驗 worktree 與 develop 零差異（不製造空 commit），狀態 Redo→Deployed；待 PM 依 ACCEPT-procedure-pm 對 8a95f74 驗收（AC-010-01/06/11 互動分支無自動化測試，見 docs/qa/SA-010.md），PASS 後標 Done；SA-008 驗收 AC-008-04 阻塞於本項，PM 可一併重驗 AC-008-04 即可 Done；非 SA-008 實作缺陷 |
++=======
+ | SA-010 | sa | Session resume | Redo | Medium | lead (flow line) | 2026-12-06 PM 驗收（docs/acceptance/SA-010.md，ACCEPTANCE FAIL）：AC-010-02 未通過——`--resume not-a-uuid` 實測（部署 8a95f74）回 `Error: session not found: not-a-uuid`、exit 1，規範（REQ-010 AC-010-02）要求格式錯誤 exit 2；unknown-uuid 分支 exit 1 ✅；AC-010-01/03/04/05/06/09/11/12 全數通過（AC-010-04 以 OMD_HISTORY_BUDGET=1 行為探針＋budget 單元/整合測試實證；AC-010-09 原始碼＋OMD_DEBUG 互證；AC-010-11 pty 實測選單 ID 前綴＋時間＋摘要、選取後載入；AC-010-12 tool 組不切割單測通過）。AC-010-02 缺陷併入 D-022 同窗修復（2026-12-05 裁決）；修復部署後重驗 AC-010-02 全分支，其餘 AC 不重跑（附帶 sanity check AC-010-06/11）即可 Done。SA-008 驗收 AC-008-04 仍阻塞於本項 |
++>>>>>>> main
  | SA-011 | sa | Config layers | Redo | Medium | lead (flow line) | SA self-driven: study & implement per REQ-011-config-layers.md | 2026-12-05 SA 驗收（accept-8a95f74.md）：--settings/--setting-sources 旗組不存在（exit 2）；2026-12-05 PM 裁決撤回 Done→Redo |
 -| SA-012 | sa | Non-interactive | Done | Medium | lead (flow line) | 2026-12-05 PM 裁決 Redo（PARITY §1／§10）：`-p/--print` 為帶值旗標，與 Claude Code（boolean＋位置參數）不一致，產品原則以 CC 為準（或 moda 例外需 PM 核准並記錄）；`--output-format` 不存在（FR-012-03 未達成）；stream-json 逐事件規格與 `--include-partial-messages` 併入本 Redo（原 PARITY 待寫清單 #1）；AC 隨修訂一併交 PM 核准；2026-12-05 PM 核准 Redo 派工（REQ-012 修訂版，commit ab03f03），裁決：(1) 遷移方案採 A（布林 -p/--print＋位置參數；--print <value> 保留為 deprecated alias，stderr 警告且 stdout/exit code 不變，BOOT-2 行為不變；0.2.0 起 deprecated、0.3.0 移除）；方案 B/C 否決（B=破壞已部署行為、C=違反產品原則且無 PM 明文例外核准）；(2) json 欄位集以 CC 實測樣本校準，total_cost_usd 等無法取得時填 0 並於文件與測試報告註明，REQ 所列欄位集為下限；(3) 環境變數定名 OMD_NONINTERACTIVE=1（與 OMMD_* 前綴一致），SA 須同步修訂 REQ-012 FR-012-05／AC-012-04 與文件；(4) stream-json 事件序列依 REQ 規格實作（system(init)→(assistant|user|stream_event)*→result，恰一 result）；(5) --replay-user-messages、--json-schema、--input-format 不在本 REQ，另立 REQ；(6) 錯誤 subtype 對映依 CC 實測樣本定，文件記錄對映表；2026-12-05 整合 PASS（develop 2fc4105 → 快照 914ccd9 → main 3e54a8e；integration commit 94f92df；DEPLOY PASS，deployed.json hash 94f92df @ 17:36:51，tasks=BOOT-2 SA-012，412 passed/0 failed；docs/integration/914ccd9.md），§4.2 C.1 標 Deployed；2026-12-05 PM 驗收 PASS（docs/acceptance/SA-012.md；部署 b50eb0c 實測，AC-012-01～10 全通過，AC-012-03 附註：字面 5s 未達（5.8s，模型往返延遲所致，無互動提示、exit 0），判通過），§4.2 C.3 標 Done |
  | SA-013 | sa | Tool allowlist | Redo | Medium | lead (flow line) | SA self-driven: study & implement per REQ-013-tool-allowlist.md | 2026-12-05 SA 驗收（accept-8a95f74.md）：--allowed-tools/--disallowed-tools 整組不存在（exit 2）；2026-12-05 PM 論撤回 Done→Redo |
  | SA-014 | sa | Custom agents | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-014-custom-agents.md |
  | SA-015 | sa | Add dir | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-015-add-dir.md |
```
**Notes:** 不要載入任何 skill；lead 不自己改程式碼（§8.3）；不用通知 coordinator。
## Reply

**不需修：** develop 分支已於 2026-12-07 退役，main 為主幹。此為 develop 上的舊整合失敗，不阻礙 main 部署，無需修復。
**Assign to:** 無（無需動作）
**Handoff file path:** N/A
**Verification:** develop 已退役，main 最新部署（210bfe5db）正常，無需進一步驗證。
