**Task ID:** SA-369
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**設計：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-369/design.md` 第 1、2、3、6、7 節（先讀完再動手）
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-325-provider-catalog.md` 的 FR-325-01～07

# 內建供應商型錄 PR-A：資料、載入與授權

本單只做 PR-A，兩個 commit，各自停下等 lead 審查。登入、連線、價格不在本單。

## Commit A1：腳本、清單、快照

- 依設計第 3 節 A1 的檔案表。核准清單直接複製 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-369/approved.draft.json`，**不要重打、不要自行增刪**。
- `fetch` 是唯一會連網的子命令，只下載 models.dev 的公開資料，不帶任何專案或使用者資訊；`User-Agent` 用一般名稱。
- 設計標的行號以 `cdb94e9fe` 為準，動手前先核對。
- 測試 P1～P4。驗證：`python3 -I -m unittest /home/ubuntu/Workspace/oh-my-moda-wt/<worktree 名>/scripts/tests/test_provider_catalog.py`，並以同一份輸入執行 `build` 兩次比對雜湊。
- 結果與設計第 2 節的試算（285 個供應商、7,927 個模型）比對；models.dev 資料有更新時會不同，把差異寫進 Reply。

## Commit A2：載入、授權、`doctor`

- 依設計第 3 節 A2：`config/build.rs`、`provider_catalog.rs`、`ommd doctor --licenses` 與 `Provider catalog` 一行。
- 啟動一般對話時不得解析型錄（T1 以損壞的測試型錄證明）。測試 T1～T3。
- `test-provider-catalog` 只能在測試建置啟用，正式執行檔不得讀 `OMMD_TEST_PROVIDER_CATALOG`。
- 量測執行檔增加的大小與首次載入時間，留給 lead 的 GitHub 建置，本機不做。
- `<wt>/docs/usage.md` 補 `doctor --licenses`（標「v0.12.0 起，尚未出版」），`<wt>/docs/notes/swe/SA-369.md` 記做法。

## 每個 commit 的步驟

1. 用 Edit／Write 修改 `<wt>` 內的檔案。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-cli --tests`（A1 沒有改 Rust，可略）與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
3. 只加明確檔案，訊息以 `SA-369:` 開頭。把 commit 與實際輸出寫進 Reply，停下通知 lead。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬或刪除既有斷言。
- 不向任何供應商送出請求，不使用真實金鑰。

## Reply

### Lead 核對（2027-01-01）：排隊中，尚未派出

swe 名額 4/4 已滿。沒有未解的前置，**排在補派順序第 1**：有 swe 空出就派。

### Lead 派工（2027-01-01）

**執行者：swe-20262775**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-369-prA-swe-20262775`，分支同名，從目前的 main 開出。
- 你的放行腳本有 FAIL 時先處理該項，再回來做本單。
