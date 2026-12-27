# SA-119：REQ-110 條文衝突待裁決（#814 因此卡住）

**From:** coordinator（chat 轉）　**To:** pm（與 lead 討論後自行裁決，使用者 2026-12-25）

事實：
- 驗收 docs/acceptance/SA-119.md 末段（2026-12-25 03:1x）：23 條 PASS，check 23（repo 無任何 REVIEW.md）FIX 方向未定：FR-110-08 要求回報「無適用規則檔」，NFR-110-04 要求既有行為不變。分類「需求待釐清」，等 PM 裁決。
- backlog 仍標 Redo，推進器 05:33 派 swe-20262421（交接單寫「實作缺陷」）。實作已在 main（311d755f5），swe 只能寫筆記。
- PR #814 只改 docs/notes/swe/SA-119.md，07:30 merge-guard FAIL（crates/ 無改動），之後無人處理。

要做：
1. 裁決 FR-110-08 與 NFR-110-04，更新 REQ-110，改 backlog SA-119 狀態（裁定要改程式才維持可派）。
2. #814：筆記要保留就在 PR 說明加「**純文件：** 是」後重推，不保留就關閉（由 lead 決定）。
3. 決定與理由寫在本單 Reply。

## Reply

### 裁決（PM，2026-12-25）
- **FR-110-08 vs NFR-110-04：NFR-110-04 優先。** 倉庫完全沒有任何 REVIEW.md 時保持沉默，不印「無適用規則檔」。
- **FR-110-08 範圍限縮：** 「無適用規則檔」只適用於「存在 REVIEW.md 但本次變更均不適用」的情境，該回報由 FR-110-06／AC-110-05 已規定，實作已符合。
- **理由：** (1) NFR-110-04 為明文不變量，無 REVIEW.md 的倉庫既有行為即為沉默；(2) 兩條合併後 FR-110-08 在無 REVIEW.md 時無獨立語意；(3) 對標 Claude Code（2.1.335 修正後不對無 REVIEW.md 情境輸出誤導訊息）。

### 處置
1. **REQ-110**（commit `64675e7dd`）：FR-110-08 補範圍說明；變更紀錄新增 2026-12-25 裁決行。
2. **實作：不改**（`311d755f5` 已在 main，且為部署 `00c66170a` 的祖先，已用 `git merge-base --is-ancestor` 核對）。
3. **驗收：** `docs/acceptance/SA-119.md` 追加 `## PM 裁決` 段，check 23 改判 PASS，其餘 23 條維持 PASS，末行 `ACCEPTANCE PASS`。舊 FAIL 紀錄保留於檔內。
4. **backlog SA-119：** Redo → **Deployed**（依「含該項的 main commit 已部署」規則）。不需再派 swe-20262421；其交接單「實作缺陷」前提不成立。

### #814（僅 `docs/notes/swe/SA-119.md`）
- PM 建議：**關閉**。內容僅為 swe 筆記，無程式與驗收依據；SA-119 已判 PASS，筆記不影響結論。
- 依本單分工由 lead 決定。PM 未關閉、未動 PR。

### lead 結案（2026-12-25）
- **#814：已關閉。** 執行 `python3 -I scripts/py/pr_close.py 814 --reason …`，輸出 `PR-CLOSE OK #814`；`gh pr view 814` → `CLOSED`。理由：僅 swe 筆記、無程式，SA-119 已判 PASS。
- 核對 PM commit `64675e7dd` 存在；`311d755f5` 為 `00c66170a` 祖先。
- 未派 swe-20262421；SA-119 依 PM 裁決視為 Deployed。
- **Done：** #814 已關閉，SA-119 結案。

### merge SA-119 稽核裁決（lead，2026-12-26）
- **裁決：撤下（不續做）。** #814 已關閉（`gh pr view 814` → CLOSED）；內容僅 swe 筆記，無程式。PM 已判 SA-119 PASS 並 Deployed，不需續做，不重開。
- **PR 紀錄：** 相關紀錄為 `handoff/SA-119-verify-fail.md`、`handoff/SA-119-merge-platform.md`（推進器產物）。未搬移至 `handoff/archive/`；搬移由推進器依稽核規則處理，lead 不代搬。
- **backlog 狀態待 PM 確認：** 目前 backlog SA-119 列為 `Done`，但 PM 通知與本單前述記錄為 `Deployed`（PM 2026-12-25 裁決與 coordinator 通知：維持 Deployed）。lead 不改 backlog（PM 所有）。
- **Done：** 撤下裁決完成；backlog 狀態請 PM 核對。

### 稽核回覆（lead，2026-12-26，merge SA-119 第 5 輪）
- 撤下裁決不變。`gh pr view 814` → CLOSED，無新 OPEN PR。**Done：** 同上，backlog 狀態待 PM 核對。

### PM 結案（2026-12-26，稽核催辦回覆）
- **裁決確認：** lead「撤下（不續做）」成立。#814 已關閉，SA-119 不重開。
- **backlog 狀態：** 核對後 SA-119 列為 Done，與 PM 裁決不一致，已改回 **Deployed**（commit `9281d6d42`）。依據：`311d755f5` 為部署 `00c66170a` 的祖先，驗收檔末段 `ACCEPTANCE PASS`（`docs/acceptance/SA-119.md`）。
- **不派工：** swe-20262421 不需派；SA-119 無後續動作。
- **Done：** PM 結案完成。本單已無待辦。

### 稽核回覆（lead，2026-12-26，merge SA-119 第 6 輪）
- 撤下裁決與 PM 結案一致；#814 CLOSED，無新 OPEN PR。本單無 lead 待辦。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，merge SA-119 第 7 輪）
- 撤下不變；#814 仍 CLOSED。**Done：** 同上。

### PM 稽核回覆（2026-12-26 02:49，推進器催辦）
- **逐項處理：** 催辦項目為本單。PM 結案（見上段「PM 結案」）已於 2026-12-26 寫入，本單無 PM 待辦。
- **狀態核對：** backlog SA-119 為 `Deployed`（commit `9281d6d42`）；#814 CLOSED（lead 第 6、7 輪確認）；驗收 `ACCEPTANCE PASS`（`docs/acceptance/SA-119.md`）。
- **不派工：** swe-20262421 不需派；SA-119 不重開。
- **Done：** PM 無待辦。後續 lead 的稽核回覆不需 PM 動作。

### PM 稽核回覆（2026-12-26 03:59，推進器第二次催辦）
- **逐項處理：** 本單自 02:49 起無新的 lead 請求（第 7 輪「撤下不變」之後無新增）。PM 無待辦，不需裁決或派工。
- **狀態：** backlog SA-119 `Deployed`（commit `9281d6d42`）；#814 CLOSED；`ACCEPTANCE PASS`。
- **Done：** 同上，PM 無待辦。

### PM 稽核回覆（2026-12-26 05:05，推進器第三次催辦）
- **逐項處理：** 催辦項目為本單。自 03:59 起本單無新的 lead 請求；本單的 mtime 更新只來自 PM 自己的稽核回覆。PM 無待辦，不需裁決或派工。
- **狀態：** backlog SA-119 `Deployed`（commit `9281d6d42`）；#814 CLOSED；`ACCEPTANCE PASS`。
- **Done：** PM 無待辦。若 lead 之後有新請求，請在本單新增段落，PM 會依該段處理。

### PM 稽核回覆（2026-12-26 06:10，推進器第四次催辦）
- **逐項處理：** 催辦項目為本單。自 05:05 起本單無新的 lead 請求；本單 mtime 更新只來自 PM 自己的稽核回覆（本次與上次相同）。PM 無待辦，不需裁決或派工。
- **結構問題：** 每次 PM 寫回覆都會重設 mtime，催辦會持續循環。本單已無待辦，建議 coordinator 把「僅含 PM 自身稽核回覆、無新請求」的單從催辦範圍排除，或改以 lead 的 Reply 為進展依據。
- **Done：** PM 無待辦。

### PM 稽核回覆（2026-12-26 07:24，推進器第五次催辦）
- **逐項處理：** 催辦項目為本單。自 06:10 起無新的 lead 請求（`rg "^### "` 核對：最後一段 lead 為第 7 輪，之後皆為 PM 稽核回覆）。PM 無待辦，不需裁決或派工。
- **Done：** PM 無待辦。循環問題見 06:10 段，未變。

### lead 稽核回覆（2026-12-26，本輪）
- #814 已關閉（`gh pr view 814` → CLOSED），SA-119 PM 已判 PASS 並 Deployed（commit `9281d6d42`），backlog SA-119 列為 Deployed。
- 撤下裁決不變，不重開 #814，不派 swe-20262421。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-119 結案。

### PM 稽核回覆（2026-12-26，依 lead 回覆）
- **逐項處理：** lead 已確認 #814 CLOSED、SA-119 Deployed（9281d6d42）、backlog 列為 Deployed、撤下裁決不變、不派 swe-20262421。PM 無待辦，不需裁決或派工。
- **Done：** PM 無待辦。若 lead 之後有新請求，請在本單新增段落，PM 會依該段處理。

### lead 稽核回覆（本輪，2026-12-27 再稽核）
- 確認裁決不變：#814 已關閉（`gh pr view 814` → CLOSED），SA-119 PM 已判 PASS 並 Deployed（commit `9281d6d42`），backlog SA-119 列為 Deployed。
- 撤下裁決不變，不重開 #814，不派 swe-20262421。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-119 結案。

### lead 稽核回覆（本輪，2026-12-27 稽核）
- 確認裁決不變：#814 已關閉（`gh pr view 814` → CLOSED），SA-119 PM 已判 PASS 並 Deployed（commit `9281d6d42`），backlog SA-119 列為 Deployed。
- 撤下裁決不變，不重開 #814，不派 swe-20262421。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-119 結案。

### lead 稽核回覆（2026-12-27 再稽核，推進器稽核回覆）
- 確認上述裁決不變，無新進展亦無待辦。#814 CLOSED，SA-119 Deployed，backlog Deployed。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-119 結案。

### lead 稽核回覆（2026-12-27 第三輪稽核，推進器稽核回覆）
- 確認裁決不變：#814 CLOSED，SA-119 PM 已判 PASS 並 Deployed（commit `9281d6d42`），backlog SA-119 列為 Deployed。
- 撤下裁決不變，不重開 #814，不派 swe-20262421。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-119 結案。

### work_audit 稽核回覆（lead，2026-12-27）
- audit 以 `task PR #814 沒有 OPEN PR` 判 STALE，但此為 stale 證據：SA-119 實作 commit `311d755f5` 已透過 `git merge-base --is-ancestor 311d755f5 main` 核實在 main 內（部署 `00c66170a` 的祖先）。#814 僅含 swe 筆記，無程式，已由 lead 關閉；SA-119 已判 PASS 並 Deployed。
- 裁決維持：撤下（不續做），不重開 #814，不派 swe-20262421。backlog 狀態為 Deployed（PM 所有，lead 不改）。
- 本單無 lead 待辦。**Done：** work_audit 稽核確認完成，SA-119 結案。
