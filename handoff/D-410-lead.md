**Task ID:** D-410
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** High（deny 規則會被清掉）；可派，一個 commit

# 設定檔解析失敗時被當成空檔覆寫

規格與實測：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-410」一節（四條路徑、改法、測試表）；證據在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/D-410/`。

## 裁決

1. 四條路徑同一個規則：檔案不存在或全空白視為空物件；讀取失敗、解析失敗、頂層不是物件，一律回錯誤、結束碼非零、**不寫入**。
2. 沿用 `local_rules.rs` 的 `read_object`、`write_atomic`，需要時移到共用位置，不另寫一套。注意 D-375 會把受沙箱保護的檔案改為原地寫入：若 D-375 已合入，以它的寫入函式為準。
3. 錯誤訊息只含路徑與行列，不含檔案內容；憑證檔尤其如此。
4. `accepted_programs` 的檢查端維持現行（壞檔等於不放行），只改寫入端。

## 步驟與限制

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。先寫 `cli/tests/it/d410_no_overwrite.rs` 並確認修正前失敗，再改。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-410:` 開頭，只加明確檔案。
- 一律隔離 HOME 與假憑證；不讀取真實的 `~/.claude`、`~/.moda`、`~/.ommd`。
- 本機不跑 `cargo test`、`cargo build`；測試用 `quick_test.py test oh-my-moda-cli d410_`，項數要大於 0。不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-410.md`。
- hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262788**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-410-swe-20262788`（單內的 `<wt>`）。優先於 SA-138。
