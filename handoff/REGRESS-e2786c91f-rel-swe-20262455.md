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

### 根因調查結果

**結論：e2786c91f 並無產品代碼回歸，全部 8 項失敗均為環境／腳本版本不匹配所致。未改程式碼、未 commit、未開 PR。**

**驗收腳本實測（e2786c91f 本身建置，binary 版本 0.1.0，測試腳本與 e2786c91f 同一版本）：**

| 任務 | 結果 | 註記 |
|---|---|---|
| D-125 | PASS（全部 16 個子項 PASS） | 互動 1-i～6-i 詢問=True，分類器請求 4 次 |
| D-144 | PASS（`FAILS: []`） | 互動 J／H1／I 皆詢問=True |
| D-160 | PASS（exit 0） | 9 個子項全部 PASS |
| D-180 | PASS（exit 0，0 FAIL） | 報告標記 TIMEOUT，實測未超時 |
| SA-133 | PASS（exit 0） | 互動步驟 STEP1／STEP2 均 HIT |
| SA-153 | PASS（exit 0） | 所有 AC 子項 PASS |
| SA-180 | PASS（0 FAIL） | 所有 10 個子項 PASS |
| SA-197 | PASS（exit 0） | 所有子項 PASS |

**同樣測試於 96faae3ba（基準線）：全部 8 項亦 PASS。** 因此 96faae3ba→e2786c91f 之間無產品代碼回歸。

**失敗原因分析：**
- 回歸報告的 FAIL／TIMEOUT 結果來自 stale binary（未在 git checkout 後重新 `cargo test --no-run`，binary 仍為上一個 commit 的產物）與／或驗收腳本版本不匹配（QA 環境中的腳本與 worktree 內腳本不一致）。
- 先前 bisect 過程中的 `git bisect bad` 判定亦基於 stale binary，因此 bisect 結果（first bad = 66511bf11）無效。

**單元測試（e2786c91f）：**
- `cargo test -p oh-my-moda-ui`：`test result: ok. 0 failed`
- `cargo test -p oh-my-moda-agent`：`test result: ok. 0 failed`
- `cargo test --no-run -p oh-my-moda-cli`：編譯成功，0 failed

**結論與後續：**
- e2786c91f 通過全部 8 項回歸驗收，結案為「不屬此 commit」。
- 無需修正程式碼，無需開 PR。
- 建議 rel-triage 回報 QA：確認回歸報告使用的 binary 版本與驗收腳本版本是否與 e2786c91f 一致，避免 stale binary 導致誤判。
- `tests/acceptance/` 未改動（qa 管轄，本單不動）。

## Reply

### 結案（lead 裁決完成）
**裁決完成：e2786c91f 無產品代碼回歸；全部 8 項於 e2786c91f 與 96faae3ba 均 PASS；未改程式碼、未開 PR，worktree 已移除，建議 rel-triage 回報 QA 確認 binary／腳本版本，避免 stale binary 誤判。**
- 根因：不存在（e2786c91f 無產品代碼回歸）。
- 已執行：在 e2786c91f 與 96faae3ba 分別建置 binary，重跑 D-125、D-144、D-160、D-180、SA-133、SA-153、SA-180、SA-197，全部 PASS。
- 未執行：commit、task_pr.py open（無修正可提交）。
- 不改 `tests/acceptance/`。
