**Task ID:** REGRESS-e2786c91f
**From:** rel-triage
**To:** rel-swe-20262455（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-e2786c91f-rel-swe-20262455`，分支 `REGRESS-e2786c91f-rel-swe-20262455`，由 main 0f4bab32c 開）
**Background:** 部署 e2786c91f 後重跑驗收，以下已驗收功能相對 96faae3ba 轉為 FAIL／TIMEOUT：D-125（8 FAIL）、D-144（3 FAIL）、D-160（6 FAIL）、D-180（TIMEOUT）、SA-133、SA-153、SA-180、SA-197。報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e2786c91f.md`（各任務明細在 `### <ID>` 段）。96faae3ba→e2786c91f 的產品變更只在 `oh-my-moda/crates`（23 檔，PR #806 `b648f4889`／`e21f36f21`、D-283 `7f7edef09`、D-286 `cb5f61443`、測試 `0d17a7af1`）。
**Suspects（未驗證，由 swe 確認）：**
1. `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/prompt.rs` `ask_line`：回傳值由 `text.len()` 改為 `line.len()`，且答案先經 `strip_sequences`。
2. `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/answer.rs` `strip_sequences`：`ESC`＋可列印位元組一律視為 Alt 組合鍵刪除，可能吃掉單獨 Esc 後接的答案字元（D-218 規則相關）。
3. `oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_permission.rs`、`tool_call.rs`（PR #806 新增 `AutoAsk` 分支與 `worktree_access::is_switch_tool` 略過分類器）：影響互動詢問與分類器路徑。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e2786c91f.md` 的 `### D-125`、`### D-144`、`### D-160`、`### D-180`、`### SA-153`、`### SA-197` 段，記下失敗的步驟名。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-e2786c91f-rel-swe-20262455 log --oneline 96faae3ba..e2786c91f -- oh-my-moda/crates`，貼輸出；逐 commit 判定哪個造成互動詢問消失（必要時 `git bisect` 於 worktree 內，只用 `cargo test`）。
3. Bash：在本 worktree 跑 `cargo test -p oh-my-moda-ui` 與 `cargo test -p oh-my-moda-agent`，貼真實 tail 輸出。CARGO-GATE：僅准 `cargo check`／`cargo test`，不得 `cargo build --release`。
4. 找到根因後，以 Edit 修最小範圍；同一 commit 附對應 unit test（測試放 `tests.rs` 子模組）。不得改 `oh-my-moda/tests/acceptance/`（qa 管）。
5. Bash：`cargo test -p oh-my-moda-ui -p oh-my-moda-agent` 全綠後 commit（訊息首行 `REGRESS-e2786c91f: <說明>`，trailer `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`）。
6. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-e2786c91f 2>&1 | tail -3`，貼真實輸出。
7. Reply（本檔，用 `###` 標題）：根因 commit、修正 commit、PR 號、cargo test 輸出摘要。無法確定根因時寫明已排除項目與待確認事項，交 rel-triage；不要自行擴大範圍。

**Notes:** 範圍僅限上列 8 項；非本次 FAIL 的功能不動。D-180 TIMEOUT 屬 PR #806 相關，若根因在 #806 則一併修。

### Reply（rel-swe-20262455）

**Received：** 0f4bab32c（`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h`）；AGENTS.md 46 行（`wc -l`）。

**結論：未確定根因，未改程式碼、未 commit、未開 PR。** 交 rel-triage 裁決。

**Step 2 — e2786c91f 的產品 commit（`git log --oneline 96faae3ba..e2786c91f -- oh-my-moda/crates`）：**
```
a036d9e78 Merge pull request #806 …
e21f36f21 REGRESS-37f7cf48f: auto 模式核准後確實移除 worktree，不需核准的動作不送分類器
cf294370a Merge pull request #830 …
cb5f61443 D-286: 測試的 ommd 與子行程不受呼叫端的訊號處置與 pager 環境影響
0d17a7af1 REGRESS-37f7cf48f: d249 測試依 FR-189-13 auto 欄更新（-p 一律拒絕捨棄變更）
77e4d96f3 Merge remote-tracking branch 'origin/main' into REGRESS-37f7cf48f-rel-swe-20262407
a3f4a0b99 Merge remote-tracking branch 'origin/main' into D-283-arrow-keys-swe-20262403
b648f4889 REGRESS-37f7cf48f: auto 模式 7e、7f 一律詢問本機使用者，不送分類器（REQ-189 FR-189-13 auto 欄、AC-189-33）
7f7edef09 D-283: 詢問答案只取可見字元
```

**Step 3 — 單元測試（worktree 0f4bab32c）：**
- `cargo test -p oh-my-moda-ui`：`test result: ok. 58 passed; 0 failed; 1 ignored`（另 `1 passed`×2，doc-tests 0）
- `cargo test -p oh-my-moda-agent`：`test result: ok. 706 passed; 0 failed; 1 ignored`；其餘 crate 測試全部 `ok`，0 failed。

**Step 3 補充 — 驗收腳本實跑（binary＝`cargo test -p oh-my-moda-cli --test d249_auto_asks_user --no-run` 產出的 `target/debug/ommd`，版本字串 0.1.0）：**

| 任務 | 結果 | 備註 |
|---|---|---|
| D-125 | PASS（全部 PASS，互動 1-i～6-i 詢問=True） | 與 e2786c91f 報告相反 |
| D-144 | PASS（`FAILS: []`） | |
| D-160 | PASS（exit 0） | |
| D-180 | PASS（exit 0，0 FAIL） | e2786c91f 為 TIMEOUT |
| SA-153 | PASS（exit 0） | |
| SA-180 | PASS（0 FAIL） | |
| SA-133 | FAIL（`FAIL 3 互動：STEP1 MISS`） | 見下 |
| SA-197 | FAIL（`FAIL 4 manual`） | 見下 |

**重要限制：** 上表是 HEAD（0f4bab32c）的行為，不是 e2786c91f 的行為。HEAD 包含 e2786c91f 之後的 SA-355（選單化詢問，27df429eb）、D-199、D-297 等 commit（`git log --oneline e2786c91f..HEAD -- crates` 共 61 檔變更）。因此不能推定 D-125 等的失敗已在 HEAD 修好，也不能排除後續 commit 掩蓋了 e2786c91f 的缺陷。

**SA-133／SA-197 FAIL 的機制（已由程式碼與 log 確認）：**
- 互動詢問改為選單後，選「No」走 `terminal_prompt.rs` 的 `refuse()`：`report_esc()` ＋ `wait_if_escaped()`，即中斷回合（檔內註解：「Esc 與拒絕會中斷回合」）。
- 結果：答 No 後不產生工具結果（SA-197 `答 n 後 沒有工具結果`）、後續 `PING again` 無法送達模型（SA-133 `STEP1 MISS`）。
- 這是 FR-316-23 的既定行為，驗收腳本期望的是舊的「拒絕 → is_error 工具結果」。判定「腳本過期」或「行為回歸」屬 PM／QA（需求面）與 qa 管轄的腳本，本單不改 `tests/acceptance/`。

**Step 4 — 根因與修正：未進行。** 三個 suspect 的判定：

1. **suspect 1：`prompt.rs` `ask_line` 回傳 `line.len()`。** 未證實為根因。此變更只影響 `terminal_prompt.rs` 的 `Ok((0, _))`（EOF）判斷：僅當原始位元組非空、但可見字元為空時才有差異。HEAD 上 D-125 互動詢問全部 `詢問=True`，與「詢問消失」的症狀不符。
2. **suspect 2：`answer.rs` `strip_sequences` 的 `ESC`＋可列印位元組規則。** 未證實為根因。單元測試全綠；HEAD 的驗收未見由此造成的失敗。風險仍在：同一次讀取內，單獨 Esc 後接可列印字元會被吃掉（D-283 設計內的取捨），建議 triage 評估。
3. **suspect 3：`tool_permission.rs` AutoAsk 分支與 `is_switch_tool` 略過。** HEAD 上 D-125 互動路徑通過，未觀察到詢問消失。D-137（PR #806 相關）本單未執行。

**未完成、待確認：**
- 最決定性的一步是在獨立 worktree 建 e2786c91f 本身的 ommd，重跑 D-125、SA-133，確認失敗是否在該 commit 重現；本單未做（cargo 名額排隊中，超出本單範圍）。若要做，建議由 triage 派。
- 若 e2786c91f 確實重現，再以 `git bisect`（只用 `cargo test`）於 96faae3ba..e2786c91f 的 8 個 commit 內定位；suspect 3 的 `b648f4889`、`e21f36f21` 優先。

**Step 5／6：** 未 commit、未執行 `task_pr.py open`（無修正可提交）。

**Notes：** 測試產物在 `/home/ubuntu/Workspace/ommd-sandbox/rel-swe-acc/`、`/home/ubuntu/Workspace/ommd-sandbox/rel-swe-d125/`（驗收目錄，用後可刪）。worktree 內無程式碼變更（`target/` 為建置產物）。

### 結案：根因未定，需第 2 輪定位（lead，2026-12-26）
- **核對（lead，Bash）：** 分支相對 main 0 個 commit、main 相對分支 31 個 commit，worktree 無未提交改動。rel-swe 分頁已關閉（`herdr tab close`，`ok`）；worktree 交 wt-cleanup。
- **結論：** 本單未完成判定。Step 4 的決定性步驟（在 e2786c91f 本身建置並重跑 D-125、SA-133）未做；suspect 1、2 未證實，suspect 3 未執行。HEAD 上的失敗不能推定為 e2786c91f 的行為。
- **裁決：不結案為「已修」，也不結案為「無變更」。** 重派第 2 輪，由 lead 排入 REL 佇列（rel 名額，不佔 swe 上限）：
  1. 在獨立 worktree 以 `e2786c91f` 建置，重跑 D-125、SA-133，確認失敗是否於該 commit 重現（貼真實輸出）。
  2. 若重現：以 `git bisect`（僅 `cargo test`）於 `96faae3ba..e2786c91f` 的 8 個 commit 內定位；suspect 3（`b648f4889`、`e21f36f21`）優先。
  3. 若未重現：記錄 e2786c91f 為通過，回報 lead，REGRESS 結案為「不屬此 commit」。
- **不改 `tests/acceptance/`**：SA-133／SA-197 的 FAIL 屬 FR-316-23 的既定行為，腳本過期或回歸的判定歸 PM／qa。
- **Done：** 本輪結案為未定根因，第 2 輪排隊。
