**Task ID:** D-213（FR-315-06、AC-315-06 第 8 項）
**來源：** 驗收實測 D-213（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-213.md`）：FR315-06-esc FAIL，其餘 7 項 PASS
**Triage 日期：** 2026-12-26

## 判定

**需修。** 分類：實作缺陷。

## 根因（程式碼讀取，未實跑）

1. `crates/oh-my-moda-cli/src/markdown/inline.rs` `backtick_runs()`（約 `:78`）把段落內**所有**反引號串登記為可配對位置，包含前面有反斜線的。
2. `scan()` 遇到 `\` 時交給 `escape()`（約 `:141`）；`\` 後接反引號只輸出該字元、不作為定界符。但登記表沒有排除這個反引號，所以 `code()`（約 `:152`）把前面未跳脫的 ` 與被跳脫的 \` 配成一對。
3. 結果：`段落 ` 內 \` 段落` 的 `` ` 內 \ `` 成為程式碼，反引號消失、`\` 留下。這正是 qa 紀錄的症狀。
4. 不一致：`\*`、`\_` 等跳脫在 `escape()` 中整個吃掉，不會成為定界符；反引號卻因登記表而例外。
5. 規格依據：FR-315-06「沒有配對的符號原樣顯示」。跳脫的反引號沒有配對對象，第一個反引號也沒有，兩者應原樣顯示。

## 與 CommonMark 的差異（已評估）

CommonMark 把 `` `a\`b` `` 視為程式碼 `a\`，跳脫的反引號可以結束程式碼區段。本專案 FR-315-06 的「沒有配對的符號原樣顯示」與既有 `\*` 的處理一致，採「跳脫的反引號不是定界符」。因此 `段落 ` 內 \` 段落` 不會配成程式碼。程式碼區塊內的反斜線照常是字面文字。

## 修正方向

- `backtick_runs()` 排除前面有奇數個反斜線跳脫的反引號（在段落文字層級判定，不進入已開啟的程式碼區段時才適用，swe 須確認與 `escape()` 的判定一致）。
- 期待輸出：`段落 ` 內 \` 段落` → `段落 ` 內 ` 段落`；`段落 a \`` b \` c` 與 `段落 \` 段落` 依 `escape()` 規則逐一寫出，swe 在測試中寫明預期。
- 既有 `markdown/tests/hostile.rs` `backticks_after_an_escaped_one`：期待值若因規則改變而不同，swe 在 Reply 逐條列出差異與理由，不得為讓測試通過而改其他邏輯。
- 不改 D-224 已合入的其他行為（`4f211da2c`）。

## 驗證（swe 必做，貼實跑輸出）

1. 新增 qa 四個最小案例的測試，預期輸出逐一寫明。
2. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
3. 交 qa 重跑 `tests/acceptance/D-213.sh`，FR315-06-esc PASS，其餘 PASS 不退步。

## 派工

- verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-213-verify-fail.md`（新增「重驗」段，`**分類：** 實作缺陷`）。推進器依 verify-fail 規則開 dev-N，在 D-213 原分支修。
- swe 名額滿時由推進器排隊。
- PM 登錄 defect：見下方 `herdr agent prompt`。

## Reply

- 決定：需修，實作缺陷；修正方向如上。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-213-verify-fail.md`（重驗段）。
- 未實跑：本次未執行 `cargo` 或 `tests/acceptance/D-213.sh`；根因為程式碼讀取結果，以 swe 實跑與 qa 重驗為準。
- **lead 派工（2026-12-26）：** 派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-288-lead.md`，分支從 main 開；採本單修正方向，與 CommonMark 差異已依本單裁定。名額滿，排隊中（Medium，排在 D-287 與 High 項之後）。**Done：** 派工單已寫，待名額。
- 與 CommonMark 不同的結果（`` `a\`b` `` 顯示程式碼 `a\`b`）已由本單裁定採用；swe 若實作結果不同，須在 Reply 說明，不另行決定。
