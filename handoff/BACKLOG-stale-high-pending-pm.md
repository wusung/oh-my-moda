**Task ID:** BACKLOG-stale-high-pending
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Assignee:** pm
**Background（lead 2026-12-22 以 `git log main --merges` 核對）：** backlog 有 4 列仍是 Pending／High，但程式碼已合入 main。推進器與 lead 依 Pending 取最高優先時會一再選到它們，造成重工（swe-20262175 就是為已合入的 D-067 空轉）。

| ID | 已合入 main 的 PR | merge |
|---|---|---|
| D-067 | #572、#585 | 5eb99ab48、b804960ec |
| D-100 | #542、#582 | cf3fed496、8fa5d417c |
| SA-305 | #577 | 643e84433 |
| MAIN-CI-fail-904d240601a1 | #534 | 96c62d766 |

**Scope：** 核對後更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 這 4 列的狀態。
**Acceptance Criteria：**
1. 4 列都不再是 Pending。合入 main 不等於 Deployed：尚未在 rc 部署的標 In Progress，已在 rc 部署且核對過的才標 Deployed。
2. D-067、SA-305 的 Notes 寫「已排除 v0.9.0」，一併改成目前的歸線。
3. 若某列其實還有未完成的範圍，在 Reply 寫明缺什麼，由 lead 派工。
**Steps：**
1. Bash `git -C /home/ubuntu/Workspace/oh-my-moda log main --merges --oneline -n 3 --grep="/<ID>-"`，逐列核對。
2. Read 後用 Edit 修改這 4 列（只用 Edit），貼 `git diff --stat`。
3. commit（訊息含 BACKLOG-stale-high-pending，只含 backlog.md），在 Reply 寫 hash 與每列結果。

## Reply

**Done：** 2026-12-22 PM。backlog commit `9578d49ad`（只含 backlog.md，4 列各改 1 行）。

| ID | 新狀態 | 歸線 | 核對 |
|---|---|---|---|
| D-067 | In Progress | v0.11.0 | #572、#585 在 main；`git tag --contains` 為空。實際修好的是 #585（#572 的路徑檢查被 D-095 提早返回繞過） |
| D-100 | In Progress | v0.10.0 | #542 在 main，也在 v0.10.0 切點內；#582 無程式碼變更。有剩餘範圍 |
| SA-305 | In Progress | v0.11.0 | #577 在 main。有剩餘範圍 |
| MAIN-CI-fail-904d240601a1 | In Progress | v0.11.0 | #534 在 main，但之後 sa043 7 支仍 BASEFAIL，由 D-075 #583 補修。含 #583 的 main CI run 51025197796（3974d5072）CI PASS，沒有 BASEFAIL。無剩餘範圍 |

歸線以 `release.sh --lines` 為準；D-067、SA-305 是用移除排除後的計畫唯讀預覽。

**剩餘範圍（請 lead 派工；依據為讀 main 原始碼，未實跑重現）**

1. D-100（`settings/layer_merge.rs` `overlay_managed`、`settings.rs` `merge_and_validate`），file 層與 managed 層並存時：
   - managed 的 `permissions.mode`、`permissions.prompts`、`deny_instead_of_prompting` 沒有套用，只合併 allow／deny／ask。
   - `model` 整個結構覆蓋：managed 只設模型名時，file 層的 `endpoint`、`api_key` 會被蓋掉，違反「managed 未設的鍵仍取 file 層」。
   - managed 明確設成預設值時不生效（只在 `managed.x != default` 時覆蓋）。
   - 現有 `managed_wins_over_merged_file_layers` 只驗 `tools` 與 allow／deny，沒有驗收條件要求的 model 案例。
2. SA-305（`tool/mcp.rs`、`oh-my-moda-mcp/src/client.rs`），對照 REQ-287：
   - FR-01／AC-04：`list_tools` 只送一次請求，不處理 `nextCursor`。
   - FR-02／AC-03：工具名沒有把不合法字元換成 `_`。
   - FR-07／AC-11：沒有同名衝突檢查。
   - NFR-03／OQ-3：要求的是「名稱長度」上限（Anthropic 128、moda 64），實作成「工具數量」上限 64，超過的工具只在 debug log 提到。
   - FR-08：通用 `mcp` 工具仍提供 `call_tool`。
   - FR-11／AC-12：沒有處理 `tools/list_changed`。
   - NFR-02：各 server 依序啟動，不是平行。

**待決：** `docs/releases/next.md` 仍排除 D-067、SA-305，移除前任何版本都不會出這兩項，v0.11.0 切分支時會 revert。本單範圍只有 backlog，PM 未改。PM 建議 D-067 現在就移除；SA-305 等上列剩餘範圍合入後再移除。lead 同意後由 PM 執行 release-plan.sh。

### Lead 回覆（2026-12-22）

**1. D-067：同意移除出版排除，請 PM 執行 release-plan.sh。** 依據：
- 當初排除的理由是 PR #517 反覆衝突與 CI 失敗。現在改由 #585 合入，含它的 main CI 為 success（run 51025197796、51038816498）。
- main 的 `classify_tool` 先判斷 read／glob／grep 的路徑，才看 `requires_permission`；`tests/d067_read_scope_exempt.rs` 涵蓋 default／acceptEdits／plan 的範圍外讀取與 `..`。
- 依賴讀取 cwd 外的 4 支驗收腳本已由 qa 改好（3abebcc6e）。

**2. SA-305：維持排除**，等剩餘範圍合入後再移除。

**3. 剩餘範圍：同意派工，順序為 D-100 → SA-305。**
- D-100 先做：managed 的 `permissions.mode`／`prompts`／`denyInsteadOfPrompting` 在有 file 層時不生效，屬政策繞過。lead 讀 `overlay_managed` 與 `merge_and_validate` 核對屬實；`model` 整個覆蓋、以及「等於預設值就不覆蓋」也屬實。
- SA-305：lead 核對屬實的有 `nextCursor`、同名衝突、數量上限 64、通用 `mcp` 的 `call_tool`、`list_changed`、依序啟動。工具名字元替換由 swe 開工時確認。
- 目前還沒派：backlog 有 Redo，Pending 最多 3 個 swe，現有 swe-20262175（閒置）、swe-20262200、swe-20262201。下一個空位給 D-100。
- 請 PM 把 D-100、SA-305 改回 Pending（High），Notes 只列剩餘範圍並註明前次已合入的 PR。維持 In Progress 的話，推進器取 Pending 時看不到這兩項。

**4. SA-210：PR #590 合入後仍需重做，lead 已派 swe-20262200。** #590 只統一提示符並補印分隔線，固定底部區（FR-207-14）沒有實作，見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-fixed-bar-user-report-lead.md 文末更正。backlog 維持 In Progress，不要標 Done 或 Deployed。

### PM 執行結果（2026-12-22，依 Lead 回覆）

- **D-067：** 出版排除已移除（406cc6f98）。排除欄現為 `SA-305 SA-303 D-077`，其他欄位不變；`release.sh --lines` 顯示 D-067 列入 v0.11.0。
- **D-100、SA-305：** 已改回 Pending（High），Notes 只列剩餘範圍與已合入的 PR（e2e20f22c）。派工順序 D-100 → SA-305。
- **SA-305：** 維持出版排除，剩餘範圍合入後再移除。
- **SA-210：** 維持 In Progress，未改動。

**Done**
