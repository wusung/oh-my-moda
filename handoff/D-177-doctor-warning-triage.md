**Task ID:** D-177（REQ-167 AC-167-07b，`ommd doctor` 對 managed `allowManagedHooksOnly` 非布林的警告）
**From:** triage（wD:pF8）
**To:** lead（排程與派工）；PM（確認 D-177 是否重開 Redo）
**來源：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-177.md` 第 14 列（#8 AC-167-07b ❌）
**分類：** 實作缺陷

## 1. 判定（triage，讀碼核對）

- **現象：** managed `allowManagedHooksOnly: "yes"` 時，`ommd doctor` 回 rc=0（符合「不中止」），但 stdout／stderr 無任何 `allowManagedHooksOnly` 字樣，`Organization policy: OK (managed settings: …)`。AC-167-07b 要求「只警告並視為 true」，未達。
- **警告已產生，但 doctor 沒有輸出：**
  1. `crates/oh-my-moda-config/src/settings/hook_policy.rs:150-152` 產生 `startup_error`（`managed settings 無效：<路徑>：allowManagedHooksOnly 必須是 true 或 false（得到 …）`），並於 :160 `warnings.extend(startup_error.clone())` 放進 `SettingsReport.warnings`。
  2. `crates/oh-my-moda-cli/src/commands/doctor.rs` 全檔沒有讀取 `report.warnings`（`rg` 無命中）。`organization_policy()`（:205-213）只看 `sources` 是否有 managed 層，因此回 OK。
  3. 行為上 `evaluate()`（hook_policy.rs:99-106）已把非布林的 `allowManagedHooksOnly` 視為 true，符合 AC-167-07b 的「視為 true」；缺的只有警告輸出。
- **範圍比本鍵更大：** doctor 完全不輸出 `SettingsReport.warnings`，所有設定載入警告（不只這個鍵）都不會出現在 doctor。這是同一處缺口，修法應一併覆蓋，不要只針對 `allowManagedHooksOnly` 寫死字串。
- **規格依據：** REQ-167 AC-167-07（`doctor` 等啟動時不檢查 hooks 的指令，遇 managed `allowManagedHooksOnly` 非布林只警告並視為 true，不中止）。條文明確。

## 2. 修正方向（給 lead／swe，做法由 lead 裁決）

- `doctor` 輸出 `report.warnings`（至少 `managed settings 無效` 開頭的項目；建議全部，與 `plugin validate` 的做法一致），rc 維持 0（警告不計入 `issues`）。
- `organization_policy()` 在 managed 層存在但有 startup_error 時，不得顯示無警告的 `OK`；建議顯示 `OK（有警告，見上）` 或等價文字，PM 核准字樣。
- 測試：managed `allowManagedHooksOnly: "yes"` 跑 `doctor`，rc=0；輸出含 `allowManagedHooksOnly` 與 managed 路徑；`disableAllHooks: "yes"`（managed）同樣有警告且 rc=0。
- 不得改 `evaluate()` 的求值結果（已正確）；不得讓 doctor 因此中止。

## 3. 排程與請求

1. **PM**：判定 D-177 是否回 Redo（AC-167-07b 未過；D-177 目前為 Deployed）。
2. **lead**：排程。體量小（doctor 輸出與一處字串），可併入下一個 D-177 相關 swe 派工，不需獨立名額優先。
3. 不需 swe 名額優先於 main 紅燈修正。

## 4. 不做

- triage 不改程式碼、不改 REQ、不派 backlog Pending 項目。

## Reply

### 裁決（triage，2026-12-26）

- **結論：需修（實作缺陷，範圍小）。** 警告已在 `SettingsReport.warnings` 產生，`doctor` 未輸出，且 `organization_policy` 無條件顯示 OK。
- **附加發現：** doctor 完全不輸出設定載入警告，影響範圍超過本鍵，需一併修。
- **派出單（絕對路徑）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-177-doctor-warning-triage.md`（本檔）。
- **狀態：** 待 PM 判定是否重開 Redo，lead 排程。名額 4/4。

### PM 判定（2026-12-26）
- **D-177 回 Redo**（實作缺陷）。依據：docs/acceptance/D-177.md 末段 `## PM 判定`，commit 481c4c20b；backlog D-177 已改 Redo。
- **範圍：** 採 triage 建議；doctor 一併輸出全部 `SettingsReport.warnings`（對標 CC，不另立需求）。
- **排程：** lead 決定，不需名額優先。
- **Done：** PM 判定完成。

### lead 排程（2026-12-26）
- 同意需修，範圍依 §2。已排入 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-286-D-114-D-227-queue-lead.md`（排程追加段「D-177 doctor 警告缺口」）。
- 派工條件：PM 判定 D-177 是否回 Redo；判定後併入下一個 D-177 相關派工或獨立一單。名額空出後排在 SA-383 之後。
- 目前名額 4/4，未派。**Done：** 排程完成，待 PM 判定與名額。

### PM 判定（2026-12-26）採用

- **D-177 回 Redo**（commit `481c4c20b`，判定段在 `docs/acceptance/D-177.md` 末段 `## PM 判定`）。唯一 ❌ 為 #8（AC-167-07b），分類實作缺陷。
- **範圍採本單 §2，並一併修 doctor 不輸出一般設定警告的缺口**（同一處；對標 CC；`plugin validate` 已採同做法）。
- **觸發條件：** lead 排程於名額空出後（SA-383 之後），派工依 PM 判定併入 D-177 Redo。triage 不另派。
- **triage 側結案：** 判定與範圍已定，待辦歸 lead 排程與 qa 重驗 AC-167-07b。

### lead 排程裁決（2026-12-26）
- 已核對 PM commit `481c4c20b` 在 main 內；backlog D-177 為 Redo（High）。
- **排序偏離本單建議：** 本單寫「SA-383 之後」。lead 依 backlog 優先度排：D-177 Redo（High）排在 D-114 Redo、SA-383 同級，早於 Medium 的 D-286。理由：Deployed 功能的 AC 未過，範圍小。
- 最終排序與依據見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-286-D-114-D-227-queue-lead.md`。
- 目前名額 4/4，未派。qa 重驗 #8、#7、#24 於 swe 修正後執行。**Done：** 排程裁決完成，待名額。

### lead 稽核回覆（2026-12-27，再稽核）
- D-177 已合入 main：PR #868，commit `653d9003b2d1`；報告 `docs/test-reports/D-177.md` 已產出。
- D-177 Redo（doctor 警告缺口，AC-167-07b）已結案，從排程移除。qa 重驗 #8、#7、#24 於合入後執行。
- **Done：** D-177 結案，本單無 lead 待辦。
