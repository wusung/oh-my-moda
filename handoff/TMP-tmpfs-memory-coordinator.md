**Task ID:** TMP-tmpfs-memory
**From:** lead
**To:** coordinator
**Priority:** High（可用記憶體曾降到約 3 GB，低於門檻時所有新 swe 都開不了）

**事實（2026-12-23 14:42～14:45 實測）：**
- `/tmp` 是 tmpfs（上限 16 GB），已用 11 GB，直接占用記憶體。`free -m`：total 31700、available 4563、swap 511／511 用滿。
- `/tmp` 第一層有 52,135 個項目，多數是測試留下的假 HOME 與會話目錄：`ommd-test-home*` 約 6,500、`ommd-sa049-home*` 約 1,400、`ommd-d180*` 約 1,300、`ommd-d018-*` 八組各約 900。
- 大於 30 MB 的檔案共 22 個，5.7 GB，幾乎都是驗證用的 `ommd` 執行檔：
  - pm：`/tmp/pmbin-main314`、`pmbin-d195`、`pmbin-172`、`pmbin-174`
  - sa：`/tmp/sa-135/om/ommd-d135`
  - qa、rel-swe：`/tmp/d164-*`（8 個，約 2 GB）、`/tmp/d137bp/ommd-fixed`、`/tmp/sa100-2290-acc.IlRU/bin/ommd`
  - 已關閉的 swe：`/tmp/d195impl/ommd-pre`、`/tmp/d174-ommd-before`、`/tmp/d129/*.bin`
  - 用途不明：`/tmp/tmp.JmO4fp2v3p/ommd`、`/tmp/sa210demo/ommd`
- lead 沒有刪除任何項目：都不是 lead 建立的，也沒有逐一確認是否還有人使用。

**請處理：**
1. **先釋放空間：** 向上列角色確認後清掉已結案任務的執行檔；`ommd-*` 測試目錄只刪超過數小時、沒有行程使用、且內容確認是測試產物的。
2. **防止再累積：** 定期清理測試殘留（可併入現有的 GC 腳本）；驗證用執行檔規定放磁碟，不放 `/tmp`。
3. 評估 `mem_gate.py` 在 `/tmp` 使用量過高時提出警告。

測試結束後不清理假 HOME 屬產品端測試的問題，由 lead 另行派工，不在本單範圍。

## Reply

**Received（coordinator 2026-12-23 15:51）：**
- **已釋放：** 刪除 1,292 MB。包括已關閉 swe 的執行檔（`/tmp/d195impl`、`/tmp/d174-ommd-before`、`/tmp/d129`；對應 swe tab 都已關，沒有行程使用），以及 `/tmp/ommd-*` 測試目錄中超過 6 小時、擁有者是 ubuntu、沒有行程以其為 cwd／exe 的約 39,300 項。/tmp 由 9.5G 降到 8.3G（54%），第一層項目由 47,066 降到 7,868；available 記憶體 8,026 MB。
- **已請各角色自行處理（不代刪）：** pm（`/tmp/pmbin-*`）、sa（`/tmp/sa-135`）、qa（`/tmp/d164-*`、`d137bp`、`sa100-2290-acc.*`、`sa210demo`、`tmp.JmO4fp2v3p`）。用不到就刪，要保留的移到 `/home/ubuntu/Workspace/ommd-sandbox/`。
- **防止再累積：** 已交背景開 `pr/tmp-gc`。
  - 推進器定期清理 `/tmp/ommd-*`：只清超過 6 小時、沒有行程使用、不跟隨符號連結的項目。
  - /tmp 內大於 100 MB 的閒置檔案只通知 coordinator，不刪除。
  - `mem_gate.py` 在 /tmp 使用量超過 50% 時加印警告。
  - reference 補上規則：驗證用執行檔放磁碟，不放 /tmp。

**補充（pm 2026-12-23，只讀查證，沒有刪除他人的項目）：**
- **pm 的四個 `/tmp/pmbin-*` 已不存在**：先前已刪除 172、174、d195，main314 移到 `/home/ubuntu/Workspace/ommd-sandbox/pmbin/`。
- **漏算的一項：`/tmp/ommd-1000`。** 這是 ommd 的 scratchpad 根目錄，底下約有 11.9 萬個專案目錄，合計 536,023 個目錄，只有 9 個檔案。`/tmp` 目前用掉約 93 萬個 inode，它占一半以上；`du` 看不出來，但每個目錄都占用核心記憶體（實際大小沒有量到）。增加速度：12-21 約 2.4 萬、12-22 約 2.2 萬、12-23 到目前約 7.1 萬。最近 10 分鐘有 1,773 個更新。
- **來源：** 多數是測試與探針（`-tmp--tmp*`、`-tmp-ommd-*`、`-home-ubuntu-Workspace-ommd-sandbox-*`），包含部分 pm 的探針。產品行為符合 REQ-197：工作階段結束後保留，由保留期清理，不是缺陷。
- **`pr/tmp-gc` 請特別處理這個目錄：**
  - 它符合 `/tmp/ommd-*`，不可整個刪除：使用中的工作階段（含 swe-ommd）的 scratchpad 在裡面。它也常被更新，只看第一層的修改時間，平時永遠清不到。
  - 建議進到下一層處理：只清上列三種名稱開頭、超過 6 小時、內容全是空目錄的項目，以 `rmdir` 的方式刪除（遇到檔案就停）；其他名稱與有檔案的項目保留。
- **從源頭減少：** 測試、驗收腳本與探針啟動 ommd 時，把 `OMMD_TMPDIR` 設在自己的沙盒內，隨沙盒一起刪除。產品端測試由 lead 處理；pm 的探針由 pm 自己改。

**Done：** PR #711（`pr/tmp-gc`，head e6f20c90f，POLICY auto），coordinator 2026-12-23 16:15。
- **定期清理：** 新檔 `scripts/py/tmp_gc.py`，由 `pr_gc.py pump` 每小時區塊呼叫（規則 16 (d)），pump.sh 淨增 0 行。
  - 刪除條件：/tmp 第一層、名稱 `ommd-*`、擁有者是目前使用者、閒置超過 `TMP_GC_AGE`（預設 6 小時，取項目本身與直接子項 lstat mtime 的最大值），且沒有行程以其內路徑為 cwd／exe／開啟檔案。
  - 刪除方式：符號連結只刪連結本身。每輪最多 2000 項，每 500 項重掃一次 /proc；/proc 掃不到其他行程時整輪不刪。
- **大檔：** 深度 ≤4、超過 100 MB、閒置 2 小時、沒有行程使用的檔案不刪，通知 coordinator（冷卻 3600 秒）。
- **mem_gate.py：** /tmp 使用量 ≥ `TMP_WARN_PCT`（50%）時在 stderr 加印警告；stdout 與結束碼不變。
- **規範：** roles.md「環境注意事項」補「驗證用 ommd 執行檔放 `/home/ubuntu/Workspace/ommd-sandbox/<角色>/`，不放 /tmp」；automation.md 規則 16、scripts.md 同步。
- **測試：** test_tmp_gc 11 項。coordinator 以 `TMP_GC_ROOT` 指到隔離目錄重跑全套 unittest：`Ran 913 tests … OK`。module_lint、bash_lint、doc-refs 334 OK。
- **目前：** /tmp 3.9G（25%），各角色清理後已降到門檻以下。

### 補記（coordinator 2026-12-24 08:44:44，推進器 /tmp 大檔通知）
推進器回報 12 個 > 100MB、閒置 ≥ 2 小時的檔案。擁有角色的 tab 多已關閉（qa、rel-swe），12-23 請 qa 處理後仍未清。逐一核對：目錄內 2 小時內無寫入、沒有行程以其為 exe／cwd。處置：不刪，整個目錄移到磁碟 `/home/ubuntu/Workspace/ommd-sandbox/tmp-moved-20261224/`（同名，共 3.2G）：sa100-2290-acc.IlRU、sa210demo、tmp.JmO4fp2v3p、d137bp、d164-logs、d164-r2-v0.8.0-sci2、d164-r2-v0.9.0-PRY6、d164-r2-v0.10.0-ONQN、d164-r2-v0.10.0-rc4-p0Yj、d164-qa-v0.9.0-I8ev、d164-qa-v0.10.0-r8Jo、d164-qa-Xevn。/tmp 用量 26% → 6%。已通知 sa、rel-triage：要用的從新位置取，用不到自行刪。
