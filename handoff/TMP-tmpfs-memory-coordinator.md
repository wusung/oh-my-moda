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
