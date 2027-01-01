**Task ID:** D-441
**From:** lead（triage 擬稿）　**To:** swe-20262775
**執行者：swe-20262775**
**優先度：** Medium
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-441-swe-20262775`（`<wt>`，分支 `D-441-swe-20262775`，從 main 建）

# `/code-review` 在 main 上只有未提交改動時不送審查

## 問題與根因（讀碼，未執行；`<wt>/oh-my-moda/crates/oh-my-moda-agent/src/code_review/`）

- `target.rs`（約 232-247）：無 target 時跑 `git diff <merge-base> HEAD`。在 main 上 diff 為空。
- `engine.rs`（約 225-227）：空 diff 直接回空 findings、不呼叫模型，輸出 `Code review found no issues.`（假的通過）。
- 依據：REQ-276 FR-276-03、AC-276-02（`f786e3c71` 更正）。CC 2.1.358 會送審查並納入 `git diff HEAD`。

## 修法

只改「`/code-review` 無 target」這條路：`command.rs`（約 55）改呼叫 `target.rs` 的新函式，`DefaultBranch` 用 `git diff <merge-base>`（比到工作樹）；其他 target 轉給 `collect`。`ultra.rs` 不改。標頭的 `committed changes since` 與 `target.rs:3` 註解同步改。

| 情形 | 範圍 |
|---|---|
| main／預設分支，只有工作樹或已 stage 的改動 | 納入、送審查 |
| 功能分支，有 commit 也有未提交的已追蹤改動 | 兩者都納入 |
| 沒有未提交改動 | 與現在相同 |
| 只有未追蹤檔 | 仍送請求，不帶檔案內容，畫面告知數量（見末節） |
| detached HEAD | REQ 未載，沿用同一邏輯（問 sa） |
| 沒有任何 commit、找不到預設分支 | 維持現行錯誤（問 sa） |
| 分支、範圍、PR target、`ultra`／`ultrareview` | 不變。路徑 target 納入未提交的已追蹤改動（見末節） |
| `--comment` | 範圍不縮小；無法對應到 PR diff 的 finding 印在終端並註明未發布（見末節） |

## git 安全

- 一律經 `ReviewEnv::git`（`repo_git`），不直接開 `Command`。
- `git_diff`（`target.rs:160`）現在只有 `--no-ext-diff`：加 `--no-textconv`、`--src-prefix=a/`、`--dst-prefix=b/`（避免 `diff.mnemonicPrefix`／`noprefix` 影響 `review_rules::changed_files`）。
- `untracked_diff`（`target.rs:170`）兩個停用旗標都沒有：加 `--no-ext-diff --no-textconv`。
- 未受信任且 repo 設有 filter／textconv 等：`repo_git` 拒絕，指令必須失敗，**不得退回只審已提交**。
- 已信任資料夾的工作樹 diff 會照 git 慣例跑 clean filter（例如 LFS），本單不改。

## 大小與 `--fix`

- 沿用 `engine.rs` 的 200,000 字元上限。單一 diff 依路徑排序，大量未提交改動可能把已提交部分擠出，寫進筆記。
- `fix.rs` 不改；修正會套到含未提交改動的工作樹，`usage.md` 要寫明。
- D-439 第 1 段做法 4 改 `fix.rs`，與本單不同檔，先後不限。

## 與 SA-050 第 2 批（`SA-050-swe-20262795`）

- 它不改 `target.rs`、`command.rs`、`git.rs`、`engine.rs`、`fix.rs`，**可並行，合入順序不限**。
- 相鄰但本單不碰：`review_rules.rs` `collect`、`ultra.rs` `with_repo_rules`、`repo_git.rs` `command_at`（`--restricted` 時即使已信任也走受限路徑）。
- 兩邊都改 `docs/usage.md`、`cli/tests/it/main.rs`，後合者解衝突。

## 行數

`target.rs` 259、`command.rs` 120、`code_review_command_test.rs` 302；`code_review` 各檔不在 module-baseline。

## 前提失效的既有測試（`agent/tests/it/code_review_command_test.rs`）

- `ac02_default_target_reviews_all_commits_not_uncommitted`（約 41-49）：改名，改為斷言含 `BUG three`（AC 已改）。
- `max_findings_persists_until_default`（約 172-174）：findings 2 → 3，`1 more` → `2 more`。
- `ac11_ultra…` 與 `ultrareview_test.rs` 不改；失敗代表誤改了 ultra。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/d441_code_review_uncommitted.rs`（依字母序登記），`-p`、127.0.0.1 stub、檢查審查請求內容；寫法參考 `d138_`、`d114_support`。

| `d441_` 斷言 | 對照（只差一個條件） |
|---|---|
| main 工作樹改動：有審查請求且含標記 | 還原該檔：有請求但不含標記，畫面沒有 `Code review found no issues.` |
| main 新檔已 `git add`：含標記 | 未 `git add`：有請求但不含標記與檔案內容，畫面有未追蹤檔數量與「未納入，可先 `git add`」 |
| 功能分支：已提交與未提交標記都在 | 無未提交：只有已提交標記 |
| repo 設 textconv、已信任：標記程式未執行 | 同一 repo 直接 `git diff`：有執行 |
| 未受信任、repo 設 clean filter：失敗、未執行、0 請求 | 拿掉 filter：審查成功 |
| `--fix`：未提交的 bug 被修正 | 模型回不可套用的 patch：工作樹不變 |
| `--comment`（假 `gh`）：未提交的 finding 印在終端、註明未發布，不送出 | 已提交且在 PR diff 內的 finding：發布 1 則 |

filter 那項修正前可能就通過，照實回報。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-441:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d441_`（項數大於 0），另跑 `d138_`、`d114_`、`d088_` 與 agent 的 code review 測試。
- 不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。
- 文件：`<wt>/docs/usage.md`（約 4230、4249 行，標版本與「尚未出版」）、`<wt>/docs/notes/swe/D-441.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead）

1. `--comment` 只審已提交：不退步，但與 FR-276-03 字面有出入，需請 sa 補條文。
2. 單一 diff（`git diff <merge-base>`，行號與工作樹一致）或照 CC 兩段：未提交改動抵銷某 commit 時，單一 diff 看不到那段。取單一。
3. ultra／`ultrareview` 是否納入未提交：REQ-060 FR-060-04 不明確，取不改。

## 要問 sa

只有未追蹤檔與完全乾淨時（CC 都送 1 次請求，ommd 為 0 次，FR 未寫）；路徑 target 是否納入未提交；detached HEAD、無 commit、找不到預設分支；diff 截斷時是否告知使用者。

## Reply

### Lead 定案（2027-01-01）

1. （`--comment` 已由末節 PM 裁決取代）
2. 採單一 diff，行號與工作樹一致；抵銷的情形寫進筆記與使用說明。
3. ultra／`ultrareview` 不改。
4. （完全乾淨或只有未追蹤檔的做法見末節）

### Lead 更新（2027-01-01；依 REQ-276 末節實測 `29ba457e2`）

CC 不自己計算 diff，由模型執行 git，所以任何情境都會送請求。ommd 由程式先取 diff，不能完全照搬，定案如下：

| 情境 | 本單做法 |
|---|---|
| 路徑 target | **改為納入未提交的已追蹤改動**，與 CC 一致；取代上文「不變」。加一項測試，對照為沒有未提交改動 |
| detached HEAD | 沿用同一邏輯，納入未提交改動；加一項測試 |
| 完全乾淨 | 見末節：仍送請求 |
| 只有未追蹤檔 | 見末節：仍送請求 |
| 沒有任何 commit、找不到預設分支 | 維持錯誤，不可印成沒有問題 |
| diff 截斷 | 截斷時告知使用者哪些檔案沒有審到；現況若已有提示就只補測試 |
| `--comment` | 見末節 PM 裁決 |

（完全乾淨與只有未追蹤檔兩項已由 pm 裁決照 CC，見末節。）

### PM 裁決（2027-01-01，REQ-276 FR-276-03、08）：`--comment` 不改審查範圍

取代本單所有「`--comment` 只審已提交」的說法。

1. 審查範圍與沒有 `--comment` 時相同，未提交的改動照樣納入。
2. target 沒有對應的 PR／MR：照常審查，finding 印在終端，並說明 `--comment` 已忽略；不報錯。
3. 有 PR 時，`comment.rs` 的 `post` 目前遇到第一筆失敗就中止，要改為先分類再發布：
   - **可發布：** 該檔沒有未提交改動，且檔案與行號在 PR diff 內。
   - **不發布，印在終端並註明原因：** 該檔有未提交改動（行號會對錯行，也會把尚未公開的內容送上 GitHub），或不在 PR diff 內。
   - PR diff 用既有的 `gh pr diff` 取得；取得失敗時一則都不發，全部印在終端並說明。
   - 單筆發布失敗：印出該筆與原因，繼續下一筆，最後回報發布、略過、失敗的數量；重試不得重複發布（NFR-276-03）。
   - GitLab 套用同一規則。
4. 測試（假 `gh`）：同時有可發布、檔案有未提交改動、不在 PR diff 內三筆 → 只送出 1 則，另兩筆在終端且各有原因；第 1 筆失敗時第 2 筆仍發布；沒有 PR → 送出 0 則、審查成功並有說明。斷言送出的參數不含未提交內容的標記字串。

### PM 定稿（2027-01-01，REQ-276 FR-276-03 現文 `2682bd8f7`）：以此為準

1. **完全乾淨或只有未追蹤檔：照 CC，仍送出請求。** `engine.rs` 對空 diff 直接回空 findings 的那條路，在無 target 時不可再走。
   - 提示寫明沒有已追蹤的改動；不放未追蹤檔的內容。
   - 只有未追蹤檔時，畫面顯示數量與「未納入，可先 `git add`」。
   - 這兩種情形審查結果為空時，顯示「沒有可審查的改動」，不得顯示 `Code review found no issues.`。
2. 有未提交改動的檔案，其 finding 一律印在終端、不發布，與上一節第 3 點相同。
3. diff 截斷時，告知未審到的檔案。
4. 沒有任何 commit、找不到預設分支：維持現行錯誤，本單不處理。

本單前文與本節不同時，以本節為準。

## Reply

**Done：**（lead 2027-01-01）審查通過，已開 PR #1206（head `8b942829019b`），等 review 與合併；PR 紀錄 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-441-merge-platform.md`。

### Commit 已完成（2027-01-01）

**commit:** 60120539f `D-441: /code-review 無 target 時納入未提交改動並送審查`

**檔案：**
- `code_review.rs`：+1 行（導入 scope）
- `code_review/command.rs`：無 target 時呼叫 collect_for_review，DefaultBranch 用 `git diff <merge-base>` 與工作樹比較
- `code_review/comment.rs`：CommentReport 增加 failed，單筆失敗不中止，記錄原因
- `code_review/engine.rs`：unreviewed_files(diff)
- `code_review/target.rs`：新增 collect_for_review（pub(super)）、read_pr（pub(super)）；git_diff / untracked_diff 增加 --no-ext-diff --no-textconv --src-prefix=a/ --dst-prefix=b/
- `code_review/scope.rs`（新）：NO_TRACKED_CHANGES、NOTHING_TO_REVIEW、untracked_note、truncation_note、diff_lines、split()/publish()
- `tests/it/code_review_command_test.rs`：ac02 改為含 BUG three（count 2→3）；comment_without_pr 改為含 BUG one + 註解
- `tests/it/code_review_gh_test.rs`：--comment 調整
- `tests/it/main.rs`：mod d441_code_review_uncommitted（依字母序）
- `tests/it/d441_code_review_uncommitted.rs`（新）：7 個整合測試

**驗收：**
- `cargo check -p oh-my-moda-agent -p oh-my-moda-cli`：通過（無錯誤，僅警告）
- `module_lint.py`：唯一違規為預存在的 `tool_render.rs`（非 D-441 更改）
- 已依字母序登記 mod d441_code_review_uncommitted 於 tests/it/main.rs

**下一步：** 本機不跑 cargo test，請 lead 透過 GitHub Actions 執行 quick_test d441_、d138_、d114_、d088_ 與 agent code review 測試；通過後由 lead 裁決是否合入。不執行 task_pr.py、不合併、不開 PR。

停下等審查。

### lead 稽核（2027-01-01）

未結。本單 1 個 commit 在 `swe-20262775` 的 worktree，無 PR。下一步（lead）：審查，跑 `d441_`、`d138_`、`d114_`、`d088_` 與 agent code review 測試，通過後放行。

### Lead 審查 `60120539f3`（2027-01-01）：通過，放行中

差異與裁決一致。放行腳本 `/tmp/lead-pr3/d441/run.sh` 已在背景執行（併 main、lint、測試、通過才開 PR）。

### Lead 退回：1 個測試失敗（2027-01-01，給 swe-20262775）

放行腳本已併 main。其餘全過；`d441_` 8 過 1 敗：`d441_comment_posts_only_what_the_pull_request_contains`（`tests/it/d441_code_review_uncommitted.rs:286`，CI run 53078032269）。

原因在測試：留言內容含換行，假 `gh` 用 `printf '%s '` 寫 `gh.log`，`posts()` 按行切割，`path=a.rs` 落到下一行，不以 `api ` 開頭而被丟掉。產品端 `code_review/comment.rs` 有傳 `-f path=`。

只改測試：假 `gh` 寫紀錄時讓一次呼叫成為一筆（例如把參數內的換行換成空白，或用不會出現在內容裡的分隔字元），`posts()` 對應調整。斷言不得放寬（`path=a.rs` 必須在、`secret` 不得在）。修完 commit，不跑 `task_pr.py`，回報 lead。手上的 D-383 做完再接。

### swe 修正：假 gh 紀錄一次呼叫佔一行（2027-01-01）

commit f43859bf8c `D-441: 假 gh 紀錄一次呼叫佔一行，修正 posts() 過濾`
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d441_code_review_uncommitted.rs`：fake_gh 以 `printf '%s' "$@" | tr '\n' ' '` 寫 gh.log，一次呼叫佔一行；posts() 維持 `lines().filter(starts_with("api "))`，可取得完整的 `api ...` 呼叫（含 `path=a.rs`）。斷言未放寬（`path=a.rs` 必須在、`secret` 不得在）。
- 驗收：cargo-limit.sh check（-p oh-my-moda-agent -p oh-my-moda-cli --tests）通過；module_lint.py MODULE-LINT OK 1680。
- GitHub quick_test 全部 QUICK PASS：d441_ 9 passed、d138_ 13 passed、d114_ 63 passed、d088_ 4 passed、agent code_review 28 passed，0 failed。

不執行 task_pr.py、不合併、不開 PR。停下等審查。
