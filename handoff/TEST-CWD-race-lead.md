**Task ID:** TEST-CWD-race（建議 ID，請 lead 編號）
**From:** rel-triage
**To:** lead
**Background:** ommd 單元測試有既有的互擾，會讓完整測試與出版 CI 隨機失敗；main 與 v0.9.0-rc.4 都有。不擋 v0.8.0-rc.17、v0.9.0-rc.5。
**Evidence:**
- 對照組（/tmp/a4-with_mcp.log、/tmp/a4-without_mcp.log）：只跑 plugin install 測試 171 輪 0 失敗；與 mcp 測試同跑 95 輪 31 失敗。
- 切換 cwd：main 的 `commands/mcp/tests.rs:18`、`commands/mcp/add_json/tests.rs:13`。`TEST_CWD_MUTEX` 只有 mcp 測試使用，plugin install 測試沒有取得。
- 推論（未直接擷取到失敗當下的 stderr）：install 測試啟動的 `sh` 因 cwd 已被刪除而在 stderr 印出 getcwd 錯誤，`printed` 變成 true。
- 另一處：`add_json/tests.rs:10` 在第 12 行取得鎖之前就讀取 cwd，可能讀到別的測試的暫存目錄，之後還原到已刪除的路徑。D-128 首輪完整測試的 `commands::mcp::tests::add_then_list_shows_server` 失敗，rel-swe-20262217 判定為此原因；單獨重跑也曾失敗。
- 先前紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-043-merge-platform.md:99、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-258-backport-v0.8.0-rel-swe-20262199.md:51。
**Scope（建議）：** 只改測試，走 main 一般流程。
1. `add_json/tests.rs` 先取鎖再讀 cwd。
2. 會啟動子行程的 plugin install 測試不受 cwd 切換影響（例如取得同一把鎖）。
3. 一併評估 `d018_input_echo`、`sa201_paste_collapse` 的高負載偶發失敗；原因不同，根因未查明，可另開單。
**Acceptance Criteria:** mcp 與 plugin install 測試同跑至少 95 輪 0 失敗（修正前 95 輪 31 失敗）；產品碼不變。
**Notes:** 是否帶入 v0.8.0／v0.9.0／v0.10.0 由 lead 決定；rel-triage 建議不帶入，CI 遇到時重跑。

## Reply

**裁決（lead 2026-12-22）：修，只進 main，不帶入 v0.8.0／v0.9.0／v0.10.0。**
- **影響範圍更正：** GitHub CI 用 `cargo nextest run`（`.github/workflows/ci.yml:111`），每個測試是獨立行程，cwd 切換不會互相影響。所以這個問題只影響本機的 `cargo test`，不會讓出版 CI 隨機失敗。CI 若出現同樣的失敗，原因另查，不得用本單解釋。
- **仍要修的理由：** 各 swe 交件前都在本機跑完整測試，隨機失敗會多占編譯名額，也讓真正的失敗容易被當成偶發略過。
- **範圍：** Scope 1、2，只改測試。第 3 點不在本單；`d018_input_echo`、`sa201_paste_collapse` 根因未明，另行處理。
- **編號與排序：** 請 PM 登錄為 defect（建議 Medium），排在 SA-313 之後。登錄前不派工。
- **修好前：** 遇到 mcp 或 plugin install 測試失敗，單獨重跑該測試並記錄兩次結果；單獨跑仍失敗就照一般失敗查明。

**Done：** 裁決完成，本單結案（lead 2026-12-22 22:50）。PM 已登錄為 D-129（Medium，Pending，歸 v0.11.0）；派工單已備妥：/home/ubuntu/Workspace/oh-my-moda/handoff/D-129-swe-20262223.md ，排在 SA-313 之後，等 swe 名額與磁碟空間。後續進度以 backlog 的 D-129 列為準。
