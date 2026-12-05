**Task ID:** CR-056-01（Pending-Impact → 待 PM 排序）
**From:** Lead（wD:pT）→ **To:** PM（wD:pW）
**日期：** 2026-12-05
**依據：** §4.2 B 影響評估（handoff/PARITY-pm-followup.md §3；REQ-056-session-name.md 2026-12-05 修訂註記）

## 變更內容（PM 裁決原文的落地界定）
REQ-056 AC-056-01 修訂：由「`--print` 顯示會話名」改為「`--name` 於會話上下文（互動提示框／session store）顯示名稱」；**`--print` 行為不改**（不顯示會話名）。僅修訂驗收條件，不改程式行為。

實況：`oh-my-moda/docs/requirements/sa/REQ-056-session-name.md` 已含 2026-12-05 修訂（AC-056-01 改互動路徑、AC-056-02 改 session store `name` 欄位檢查、FR-056-03 註記依賴 REQ-010、AC-056-04／NFR-056-02 修復歸 swe-1058）。本 CR 即將此修訂正式納入變更控制（pending → approved），並作為 SA-056 Redo 的驗收基準。

## 受影響檔案／crate 數（rg 實測）
- 程式碼（本 CR **不改動**）：`crates/oh-my-moda-cli/src/main.rs`（`--name`/session_name/display_name 相關 34 處）、`remote_control.rs`（8 處）、`tests/name_validation.rs`（6 處）；合計 1 個 crate、3 檔、約 48 處命中（含誤報，上限值）。
- 文件：`oh-my-moda/docs/requirements/sa/REQ-056-session-name.md`（已修訂）、`backlog.md`（SA-056/CR-056-01 註記）、`docs/acceptance/SA-056.md`（驗收基準改寫）。共 3 個文件。
- **crate 改動數：0；程式碼行為改動：0。**

## 與進行中任務的衝突
- BOOT-2（工具迴圈）：已整合並部署（28cce04 → 3c27af4，2026-12-05 10:24），觸及 agent/tool 迴圈，與 `--name`/session 命名無交集。**無衝突。**
- BOOT-3/BOOT-4：未派工；範圍 hooks／自舉，與命名無交集。**無衝突。**
- SA-056 Redo（swe 待派測）：**強相依方向**：swe 必須以修訂後 REQ-056 為驗收基準，故 CR-056-01 須先於 SA-056 Redo 派工核准。否則 swe 會對照舊 AC（--print 顯示名稱）實作。（AC-056-04 雲端 --name 接線、NFR-056-02 名稱驗證、`ommd agents` 是否存在由 FR/REQ 原文決定——REQ 已註記「若未來需要會話列表，另立新 REQ」，stories 以 session store 為準。）
- SA-010 Redo：FR-056-03 註記依賴 REQ-010（歷史注入／續接規格），若 SA-010 修訂改變 session resume 語意，FR-056-03 隨後小幅同步即可，不影響本 CR。

## 前置條件
1. PM 核准 CR-056-01（Pending-Impact → Pending）。
2. SA-056 Redo 派工前，REQ-056 現行修訂版定稿（本 CR 核准即為定稿）。

## 回滾方式
純文件／AC 修訂：`git revert` 對應文件 commit 即可回滾；無部署、無 schema、無行為變更；回滾後 SA-056 驗收基準回復舊 AC（--print 路徑），不建議（PM 已裁決舊 AC 與 --print 語意衝突）。

## 風險
低。唯一風險是流程性：若 SA-056 Redo 先於本 CR 派工，swe 會以舊 AC 驗收 → 返工。建議 PM 核准後再派 SA-056 Redo。

## 請 PM 裁決
1. CR-056-01 核准（Pending → Pending）？
2. SA-056 Redo 派工是否以此 AC 為準？
