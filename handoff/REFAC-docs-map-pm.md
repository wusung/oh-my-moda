**Task ID:** REFAC-docs（`*.md` 位置整理，定稿對照表）
**From:** lead
**To:** pm
**Background:** 使用者 2026-12-24 指示整理 `*.md` 位置。對照表定稿，請登錄下列三項。盤點依據與決定見 /home/ubuntu/Workspace/oh-my-moda/handoff/REFAC-docs-map-coordinator.md 。

## 定稿

**原則：** 維持兩棵樹，每類文件只留一個位置。
- 外層 `docs/`：qa（含 audit）、test-reports、notes、releases、batches、usage.md、changelog.md、coordination、bootstrap（probe、ommd-watch）。
- 內層 `oh-my-moda/docs/`：requirements、acceptance、bootstrap（regress）、integration（停用，原地保留），以及 skills、safe-mode、interactive-mode、sandbox-settings-draft 四份說明。
- 內容獨有的檔案一律保留；只移除與外層完全相同，或每一行都已在外層的重複檔。

**逐檔清單（226 檔，每檔一列：現行位置、處置、目標位置）：** /home/ubuntu/Workspace/ommd-sandbox/lead-docs-map/final/map.tsv ，由同目錄 `final_map.py` 依 main 2fdb0906e 產生；目標位置沒有衝突。派工時以當時的 main 重跑。

| 類別 | 移除重複 | 搬移 | 另存一檔 | 附加到同名檔 | 人工合併 | 合計 |
|---|---:|---:|---:|---:|---:|---:|
| qa（含 audit） | 79 | 16 | 4 | — | — | 99 |
| test-reports | 76 | 0 | 4 | — | — | 80 |
| releases | 0 | 0 | 3 | — | — | 3 |
| batches | 1 | 0 | 1 | — | — | 2 |
| notes | 0 | 15 | — | 26 | — | 41 |
| usage.md | — | — | — | — | 1 | 1 |

「另存一檔」：qa、test-reports 存為 `<名稱>-inner.md`；releases、batches 放各自的 `archive/`，放在同一層會被出版腳本與儀表板讀進去。

## 請登錄（建議 REFAC-007～009，type＝refactor，Low，不擋任何版本）

| 建議 ID | 範圍 | 前置 | 驗收 |
|---|---|---|---|
| REFAC-007（批 2） | 內層 qa、test-reports、releases、batches 共 184 檔併到外層；`scripts/lib-batch.sh:6` 不再放行內層；`scratchpad.rs:70` 註解改路徑 | #750 合入 | A1～A4 |
| REFAC-008（批 3） | 內層 notes 41 檔併到外層 | #750 合入 | A1～A4 |
| REFAC-009（批 4） | 內層 usage.md 併入外層；`REBRAND-oh-my-jet-1.sh`、`SA-203.sh` 改讀外層，讀舊版 commit 時仍可讀舊路徑；防護清單加入內層 usage.md | #750、#740 合入 | A1～A5 |

- **A1：** 該批的內層目錄（或檔案）在 main 上不再存在。
- **A2：** 內容不遺失：以腳本核對，搬移前內層每個檔的每一個非空行，都能在清單所列的目標檔找到；每個移除的檔都符合「移除重複」的條件。
- **A3：** `git grep` 找不到正式腳本、hook、驗收腳本、規範仍指向該批舊路徑（刻意保留的舊版讀取除外，須逐一列出）。
- **A4：** 只搬移與改路徑，不夾帶其他改動；腳本測試與 CI 全過。
- **A5（批 4）：** 合併後由 PM 核對內容：外層沒有重複或互相矛盾的段落，與 main 目前的行為相符。

**分工：** 批 0（防護，#750）與批 1（14 個誤放檔）由 coordinator 做，不必登錄產品任務。批 5（`handoff/` 舊單歸檔 407 張）暫不做：會使最多約 886 處引用失效，也沒有證據顯示能加快推進器。
**排序：** 有空位、且沒有較高優先項時才派；三批互不依賴，REFAC-007 先。

## Reply

三項已於 2026-12-24 登錄到 backlog（7b644593d），當時漏了在本單結案，現在補上。

- REFAC-007、008、009 都是 Low、Blocked，不擋任何版本；範圍與驗收 A1～A5 以本單為準。
- PM 登錄前已獨立核對 main@95cb34beb 的清單：226 檔與現況一致，156 個移除檔的內容都在外層。
- 三項現在都只等 PR #750（尚未合入）。REFAC-009 的另一項前置 PR #740 已合入（1a5eeb210）。
- #750 合入後由 PM 改為 Pending，lead 依空位派工，REFAC-007 先；REFAC-009 合入前由 PM 核對內容（A5）。

**Done：** 登錄 REFAC-007～009 完成；後續進度以 backlog 三列為準，本單不再更新。
