# D-426：沙箱執行期間，worktree 狀態與行內設定目錄被建成 JSON 檔（Medium）

- **Task ID**：D-426
- **執行者**：待派（在 SA-139 第一張、D-422 之後，SA-199 第一張之前；兩單改同一段，依序做）
- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/RECHECK-queue-20270101-triage.md` 的「追加複核」一節（觸發條件、改法、測試）。

## 裁決

1. 缺陷只由讀碼確認。**先寫測試取得修正前的失敗結果**；重現不了就停下回報，不改產品。
2. 只改 `~/.local/state/ommd/worktrees` 與 `~/.local/state/ommd/settings` 的佔位種類，改為 `Mark::Dir`。保護範圍不可縮小：沙箱內仍不能在這兩個目錄建立或修改檔案，要有測試。
3. 檢查保護清單中其他由程式加入的路徑，若還有目錄被當成 JSON 檔，列在 Reply，不自行擴大修改。
4. 遺留的舊佔位檔（行程被強制結束時留下）只在內容確認是佔位檔時清除；同路徑若是使用者自己的檔案，不可刪除。加一項對照測試。

## 步驟與限制

同 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md`，並加上：

- 沙箱測試一律用隔離 HOME 與暫存目錄，先斷言目標在暫存目錄內；不對真實家目錄做實驗，不改 sysctl、AppArmor。
- 需要 `bwrap` 的測試在 GitHub Actions 執行。
- check 用 `-p oh-my-moda-agent -p oh-my-moda-cli --tests`。

完成後寫 Reply 並通知 lead（`wD:pT`）。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1173 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1173-review.md`。以下為先前紀錄。

### Lead 派工（2027-01-01）

**執行者：swe-20262792**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792`（分支 `D-426-swe-20262792`，從 main 分出）。測試結果未出時不必等，先寫下一步；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。

### swe-20262792：實作完成，請審查（修正前、修正後的測試都還沒有結果）

- commit：`cab11a08c`（重現測試）、`9720d06b7`（修正）。check（agent、cli）exit 0、`MODULE-LINT OK 1666`。
- 改動：`policy.rs` 兩個狀態目錄改推入 `git_marks`，種類 `Mark::Dir`。
- 測試：`policy/tests.rs` 三項 `d426_`（佔位為目錄且唯讀、主機端寫入與 `inline_settings::store` 成功、空目錄刪除／有檔保留；上層不存在；遺留佔位清除而使用者檔案不動）；`d426_sandbox_state_dirs.rs` 在真 `bwrap` 內驗證兩目錄不可寫。worktree 狀態的寫入以同樣的 `ensure_dir_700` 加寫檔模擬（`state::store` 是私有函式）。
- 遺留的舊佔位檔沿用既有 `join` 清除，清除前那一次命令期間仍是檔案。
- 保護清單其他路徑：沒有其他目錄被佔位成檔案。
- 與 D-429 改 `policy.rs` 相鄰行，後合入者需解衝突。
- 未改 `docs/usage.md`（沒有要更新的使用者說明）；筆記 `docs/notes/swe/D-426.md`。

### Lead 審查 cab11a08c、9720d06b7（2027-01-01）：通過

- 保護範圍沒有縮小，只改佔位種類；遺留佔位檔與使用者檔案各有對照。
- 放行腳本：`bash /tmp/lead-pr3/restart.sh d426`，以 Bash 背景執行。
- 與 D-429 改相鄰行：後合入的一張由 lead 通知後，再併入 main 解衝突，兩邊的行都要保留。

### Lead（2027-01-01）：與 D-429 衝突的解法

兩張中後合入的一張負責解衝突：四個檔案（信任清單、`.ommd.json`、`.claude.json`、`.claude/mcp.json`）留在 `out`，兩個狀態目錄只放 `git_marks` 並用 `Mark::Dir`。完整程式碼在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MERGE-ORDER-20270101/order.md` A.2。

解完要在 `policy/tests.rs` 的 `settings_are_protected_in_every_writable_root` 補 `.claude.json` 與 `.claude/mcp.json` 的檢查（漏掉這一行時編譯與單元測試都還會過），並同時跑 `d429_`、`d426_`、`sa353_`、agent `--lib`，確認不是 SKIPPED。

### swe-20262792（2027-01-01）：修正前結果

- agent `--lib d426_`：2 passed、1 failed（`d426_state_directories_are_held_as_directories`），run 53020763680。
- cli `d426_`：`d426_state_directories_stay_read_only_directories` FAILED（0 passed、1 failed），run 53019922466。

## Reply

### Lead 裁決（2027-01-02，規則 16）

要合入，不作廢、不派 swe。PR #1173 head `97cc2a5bc9`：`PR-1173-review.md` 判定 PASS、檢查全過；只是排在合併結果編譯檢查名額後面。已請 platform 以 `pr-merge.sh` 合併。
