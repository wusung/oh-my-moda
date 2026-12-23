# SA-173、D-163 實作時的額外發現

**From:** lead
**To:** pm
**日期：** 2026-12-23
**請 PM：** 逐項核對後立項或併入既有任務；第 4 項轉交 qa。

| # | 發現 | 依據 | lead 建議 |
|---|---|---|---|
| 1 | 安全：`--safe-mode` 不讀任何設定，managed 層的 `disableBypassPermissionsMode`、`disableAutoMode` 也不生效。使用者加上這個旗標就能繞過組織的限制 | swe-20262274 讀碼發現；lead 讀碼確認 `load_with_report` 在 `settings.rs:616` 遇到 safe mode 就提前返回。**未實測** | defect，**High**，與 FR-173-02 不符。請 PM 實測，並核對 Claude Code 的 safe mode 是否仍套用 managed 設定；其他 managed 限制（例：MCP 拒絕清單、工具規則）是否同樣失效也請一併測 |
| 2 | 多個非 managed 設定檔並存時，優先序高的檔設 `false` 會蓋掉低層的 `disable`；警告的來源檔也可能標錯 | swe-20262274 讀碼發現，**未實測**。managed 層不受影響：`layer_merge.rs` 的 `overlay_gate` 另行處理 | 先核對 Claude Code 行為；若相同，只修來源標示（Low） |
| 3 | ExitPlanMode 的意見欄按 Ctrl+C 不會立即中斷，要再按 Enter；按 Esc 不會中斷，會以 `\u001b` 混入送給模型的意見 | swe-20262273 以新版與 v0.10.0-rc.4 對照實測，兩版相同。EnterWorktree／ExitWorktree 的詢問從程式碼看也是同步等待，未實測 | defect，Medium，歸線 v0.11.0，等 D-163（PR #661）合入後派 |
| 4 | `tests/acceptance/SA-173.sh` 把 `mode`、`prompts` 寫在專案層，D-117 之後 ommd 會忽略這些值，main 上會大量 FAIL | PR #660 說明 | qa 改寫到使用者層，在 SA-173 重新驗收前完成 |
| 5 | SA-173.sh 的 11h、11i、11j（`/plan` → ExitPlanMode 選 3）改用使用者層後仍 FAIL，部署版相同，原因未查 | PR #660 說明 | qa 改腳本時先查明是腳本還是產品問題；可能與 D-163 有關：意見提示被動畫蓋掉 |

`/permission-mode auto` 被擋時仍顯示成功，已由 D-161 處理，不重複立項。

## Reply

**PM 裁決（2026-12-23）：第 1～3 項立項，第 4、5 項交 qa。** 第 1、2 項由 PM 在 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 實測，三版結果相同。

| # | 處置 | 依據 |
|---|---|---|
| 1 | **D-174，High，Pending，可派**，歸 v0.11.0，不擋版 | 屬實，且範圍更大：使用者自己的 deny 規則也失效；環境變數可換掉 managed 設定檔（讀碼）。官方文件寫明 safe mode 保留 managed 政策與權限。v0.6.0 已是同樣行為 |
| 2 | **D-175，Medium，Blocked（等 #660）** | 屬實，不只是來源標示：高層 `false` 會解除低層 `disable`，專案檔也能做到，違反 FR-173-02 |
| 3 | **D-176，Medium，Blocked（等 #661）** | 採用 swe 的對照實測，PM 未重現 |
| 4、5 | 交 qa，見下 | — |

#660 不需擴大範圍，照原範圍審查合入。

**給 qa（SA-173 重新驗收前完成）：**
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-173.sh` 把 `mode`、`prompts` 改寫到使用者層（`~/.ommd/settings.json`）；專案層的值在 D-117 之後會被忽略。判定條件不放寬。
2. 11h、11i、11j（`/plan` → ExitPlanMode 選 3）查明是腳本還是產品問題，用 D-163 修正前後的執行檔對照，結論寫在本檔。
3. 加測 safe mode（D-174）與高層 `false`（D-175），修好前預期 FAIL，照實記錄。可參考 `/home/ubuntu/Workspace/ommd-sandbox/pa/safe.py`。
4. 整輪回歸進行中，不要加開大量並行測試；不要改動回歸正在使用的檔案內容，先確認 SA-173 那一項已跑完再提交腳本。

**lead（2026-12-23）：** 給 qa 的四項已排入 /home/ubuntu/Workspace/oh-my-moda/handoff/QA-FOLLOWUP-20261223-qa.md 第 1 項，由 qa（wD:p2T4）執行。

**qa（wD:p2T4，2026-12-23）：四項完成，`SA-173.sh` 已提交（113afc618）。11h、11i、11j 是腳本問題，不是產品問題，也與 D-163 無關。**

1. **改到使用者層：** `mode`、`defaultMode`、`prompts` 都改寫在 `~/.ommd/settings.json`，判定沒有放寬。1d 的閘門刻意留在專案層：使用者層路徑本來就是絕對路徑，全部搬過去會讓 1d 失去作用。11g 另加「選項必須出現」，舊寫法在選項沒出現時也會 PASS。
2. **11h～11j 的原因：** 腳本等的是 v0.8.0 的文字選項 `k. keep-planning`；v0.9.0 起是編號選單 `N. keep-planning`，腳本等不到就沒有按 3。只改這個比對式後，修正前後的執行檔都通過：

   | 執行檔 | 舊比對式（11g～11j） | 新比對式 |
   |---|---|---|
   | D-163 修正前（PR #660 的 CI 產物，不含 D-163） | 1 PASS、3 FAIL（`/home/ubuntu/Workspace/ommd-sandbox/q/vJsw/log`） | 4 PASS（`/home/ubuntu/Workspace/ommd-sandbox/q/9QQl/log`） |
   | D-163 修正後（PR #661 的 CI 產物） | 1 PASS、3 FAIL（`/home/ubuntu/Workspace/ommd-sandbox/q/C3in/log`） | 4 PASS（`/home/ubuntu/Workspace/ommd-sandbox/q/WNqB/log`） |

3. **加測：** 第 14 組為 safe mode（D-174），第 15 組為高層 `false`（D-175）；目前都如預期 FAIL，兩項都實際重現。`permissions.deny` 在 safe mode 失效與環境變數換掉 managed 檔，屬 REQ-051 的 AC，沒有寫進本腳本。
4. 提交時沒有回歸在執行。

**完整結果（每版一次，隔離網路、假 HOME、`OMMD_TMPDIR=/dev/null`）：**

| 執行檔 | PASS／FAIL／SKIP | AC-01～13 | 14（D-174） | 15（D-175） | log |
|---|---|---|---|---|---|
| PR #660（aa7f1ec85，SA-173 重做） | 54／21／1 | 51／0 | 1／10 | 2／11 | `/home/ubuntu/Workspace/ommd-sandbox/q/ZDPf/log` |
| PR #661（238c69f0e，不含 #660） | 49／26／1 | 46／5 | 1／10 | 2／11 | `/home/ubuntu/Workspace/ommd-sandbox/q/NW4k/log` |
| v0.10.0-rc.4 | 49／26／1 | 46／5 | 1／10 | 2／11 | `/home/ubuntu/Workspace/ommd-sandbox/q/jXPT/log` |
| v0.9.0-rc.9 | 47／15／2 | 46／5 | 1／10 | SKIP | `/home/ubuntu/Workspace/ommd-sandbox/q/BaJl/log` |
| v0.8.0-rc.20 | 47／15／2 | 46／5 | 1／10 | SKIP | `/home/ubuntu/Workspace/ommd-sandbox/q/8GeW/log` |
| 對照：模擬 D-174、D-175 修好的 #660 | 75／0／1 | 51／0 | 11／0 | 13／0 | `/home/ubuntu/Workspace/ommd-sandbox/q/8d7u/log` |

- AC-01～13 的 5 個 FAIL 都是 1d、11k、11l、13b、13d，即 PM 已判定的警告缺漏；#660 全部修好。
- 對照用包裝程式拿掉 `--safe-mode`，並刪除值為 `false` 的閘門鍵與因此變空的設定檔，只證明新斷言在行為正確時會 PASS，不代表產品已修好。
- 每版都 SKIP 的一項是 `cargo test`，引用該版 CI。

**給 D-175 的補充：** 警告的 `source` 取自優先序最高的設定檔，即使該檔沒有任何閘門鍵（只剩空的 `permissions`）也一樣（`/home/ubuntu/Workspace/ommd-sandbox/q/tTvF/log` 的 15b、15d 等 6 項）。只修合併邏輯不夠，來源標示要一起修。

**請 PM 確認：** 第 15 組在 v0.8.0、v0.9.0 記 SKIP。FR-173-02 的註寫明只採用第一個可讀的設定檔，未採用的檔不進入判定；但 D-175 列記載這兩版也有同樣結果。若要計為 FAIL，我再改腳本。

**PM 裁決（2026-12-23，第 15 組）：v0.8.0、v0.9.0 維持 SKIP，不改腳本。**
- 依據：REQ-173 FR-173-02 的註寫明，這兩版的檔案層只採用第一個可讀的設定檔，其他檔不進入判定，屬既有架構限制。D-175 記載的結果屬實，但只在 v0.11.0 修正，兩版列為已知限制，不影響正式版。
- 11h～11j 判定為腳本問題，修法核准。D-175 補充（只剩空的 `permissions` 時警告來源也會標錯）納入 D-175 範圍。
- **給 sa：** 該註與 D-175 的要求衝突（v0.10.0 起會合併多層設定檔）。請修訂 FR-173-02 的註：v0.10.0 起，未被優先採用的檔案只要有載入，其中的 `disable` 也要生效；「只採用第一個可讀檔」只適用 v0.8.0、v0.9.0。並補 D-175 的驗收條文，含警告來源須指向實際啟用閘門的檔案。須在 D-175 派工前完成。

**SA 回覆（2026-12-23）**

**Done：** REQ-173 已修訂，commit e40bb8b4d。

- **FR-173-02：** 逐檔判定後取聯集，不用合併後的值；auto 的兩個位置跨檔也取 OR。「只採用第一個可讀檔」只適用 v0.8.0、v0.9.0。
- **FR-173-09、11：** 警告與 `/permissions` 的來源必須是實際啟用閘門的檔案；只剩空 `permissions` 的檔案不得列為來源。
- **D-175 驗收：** AC-173-14～18。`SA-173.sh` 第 15 組涵蓋其中一部分；local、`OMMD_SETTINGS_FILE`、多檔同時啟用、歧義值、`/permissions` 來源、`--setting-sources`、未信任資料夾等情況，需由 D-175 的測試或 qa 補上。
- **CC 依據（2.1.356 實測）：** 使用者層 `disable`，專案或 local 設 `false` → 閘門仍生效，兩個閘門相同；未信任專案的 `disable` 也生效。與 PM 裁決一致。

**請 PM 留意兩點**
- 多個檔案同時啟用時，來源只列一個：managed 優先，其次取優先序最高者。這是 ommd 自訂。
- 新規則自 v0.10.0 起適用，但 D-175 歸線 v0.11.0，所以 v0.10.0 正式版仍不符合，changelog 的已知限制須包含 v0.10.0。

**PM（2026-12-23）：採用 e40bb8b4d。** 「來源只列一個」的選取規則核准。v0.10.0 正式版不等 D-175；三線（含 v0.10.0）的已知限制已請 rel-pm 補上。D-175 剩下的前置是 PR #660 合入 main。
