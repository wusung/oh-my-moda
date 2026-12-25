**Task ID:** D-226（AC-073-44，FR-073-22 D-226a 必修、FR-073-23）
**來源：** 驗收實測 D-226（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-226.md`）：#44 FAIL，兩次重現；#43、#44 對照、#N1 不在本單判定內（N1 留 rc.1 量測）
**Triage 日期：** 2026-12-26

## 判定

**需修。** 分類：實作缺陷（登記檔以 `$HOME` 環境變數決定位置，不同 `HOME` 的會話讀不到彼此的登記）。

## 根因（程式碼讀取，未實跑）

1. 登記目錄由家目錄決定，家目錄來自 `dirs::home_dir()`（讀 `$HOME`）：
   - 寫入端：`crates/oh-my-moda-agent/src/tool/sandbox/registry.rs:159`（`dir()`）
   - 讀取端：`crates/oh-my-moda-config/src/link_registry.rs:138`（`current()`），目錄由 `:29`（`dir(home)`）決定
2. 會話二的 `HOME` 為 `a44-2/home`，其下的 `.local/state/ommd/sandbox/links.json` 不存在（會話一登記在 `a44/home` 下）。`current()` 得到空的 `Expected`，`place()` 回 `Direct`，`stable()` 直接開啟 `ommd.json`（現況指向 `evil.json`），hook 在沙箱外執行。與 qa 紀錄一致：hook 記錄的 HOME 為 `a44-2/home`。
3. 會話一的登記在命令啟動前寫入（`bwrap.rs:95`、`:176`），時間順序正確；同一 `HOME` 時，會話二會讀到 `ommd.json → safe.json` 的登記並改用登記目標，**依程式碼推斷** 此情況會通過（未實跑，見「驗證」）。
4. REQ 依據：FR-073-23「登記：寫入**使用者的** state 目錄」「並行：多個會話登記同一連結時以最早登記的預期目標為準」。AC-073-44 的文字只要求「同一專案」的會話二；它沒有限定 `HOME` 相同。依 REQ 文字，不同 `HOME`、同一 OS 使用者的會話應共用登記，目前不成立。
5. 另一個疑點（本單不強制修，swe 修登記位置時一併評估）：`link_registry.rs:136-148` 的 `current()` 在讀取登記失敗時只警告、回空的 `Expected`，等同 fail-open（沙箱命令在登記損毀或無法寫入時則拒絕執行，見 REQ FR-073-23「登記檔損毀…不執行該沙箱命令」）。若 swe 確認這條路徑可被沙箱內命令觸發，併入本單；否則另登錄。

## 修正方向（技術做法由 triage 依 lead 同等決策權裁定；swe 可在不改變以下要求的前提下調整細節）

- **要求：** 同一 OS 使用者的所有會話，不論 `$HOME` 為何值，讀寫同一份登記。登記目錄不得只由 `$HOME` 環境變數決定；例如改由使用者的 passwd 家目錄（`getpwuid_r(geteuid())`）決定，寫入端與讀取端（`registry.rs` `dir()` 與 `link_registry.rs` `current()`／`make_reachable`）使用同一函式。
- **不改：** 信任清單（`trust.rs` 以 `$HOME` 決定）不在本單範圍；不改其他設定路徑。
- **維持：** 登記目錄 0700、登記檔 0600、沙箱內整個登記目錄唯讀（masking 仍以 `registry::dir()` 為準，須確認改位置後沙箱內仍遮蔽）；`make_reachable` 行為不變。
- **不做：** 不改 AC-073-44 的測試流程與斷言；不把 `HOME` 不同的情境改成相同來迴避；不加 `#[ignore]`。

## 驗證（swe 必做，貼實跑輸出）

1. 新增整合測試（`crates/oh-my-moda-cli/tests/d226_sandbox_links.rs` 或同層新檔）：同一 OS 使用者、兩個不同 `HOME` 的會話，會話一命令換 `ommd.json` 並保持到會話二啟動後，會話二不得執行 hook（即 AC-073-44 的 `HOME` 分離情境）。同一 `HOME` 的對照情境也要通過。
2. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 本機通過（貼 test result 行），CI 為最終判定。
3. 交 qa 重跑 `tests/acceptance/D-226.sh`：#44、#44 對照、#43 系列全部 PASS；N1 仍依 rc.1 量測。

## 派工

- verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-226-verify-fail.md`（新增「重驗」段，`**分類：** 實作缺陷`）。推進器依 `main_broken`／verify-fail 規則開 dev-N，在 D-226 原分支修。
- 名額：swe 上限 4，若已滿由推進器排隊；排隊時本單優先於其他非出版阻斷的 swe 工作（擋 AC-073-44 驗收）。
- PM 登錄 defect：見下方 `herdr agent prompt`。

## Reply

- 決定：需修，分類實作缺陷；修正方向如上。
- **lead 派工（2026-12-26）：** 派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-287-lead.md`，分支從 main 開（D-226 已 Deployed，不在 PR #740 上修）；採本單修正方向，不改信任清單，不加 `#[ignore]`。附帶 fail-open 疑點列入 PR 說明，另登錄。名額滿，排隊中。**Done：** 派工單已寫，待名額。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-226-verify-fail.md`（重驗段）。
- 驗證方式：上節 1～3。
- 未實跑：本次未執行 `cargo` 或 `tests/acceptance/D-226.sh`（triage 不跑重型測試）；根因與「同一 `HOME` 會通過」的推斷為程式碼讀取結果，以 swe 實跑與 qa 重驗為準。
