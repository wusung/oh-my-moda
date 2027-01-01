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

**合入：** PR #1143 已合入 main（`4e02ec6715ff`），報告 `docs/test-reports/SA-369-prA.md`。backlog 維持 In Progress：PR-B（4 個 commit）等 SA-366（PR #1097）合入後派，PR-C 等 PR-B。

**Done：**（lead 2027-01-01 08:40 結案）PR #1143 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1143-review.md`。以下為先前紀錄。

### Lead 核對（2027-01-01）：排隊中，尚未派出

swe 名額 4/4 已滿。沒有未解的前置，**排在補派順序第 1**：有 swe 空出就派。

### Lead 派工（2027-01-01）

**執行者：swe-20262775**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-369-prA-swe-20262775`，分支同名，從目前的 main 開出。
- 你的放行腳本有 FAIL 時先處理該項，再回來做本單。

### swe-20262775：Commit A1 `b2fdd99c1`（2027-01-01）

- 快照用 2026-12-31 下載的同一份 `api.json`（SHA-256 `d6340bc8…617b601`，與設計試算相同），`--date 2026-12-31`：285 個供應商、7,927 個模型，各略過原因數量與 `probe-output.txt` 完全相同。檔案 1,318,259 bytes，`gzip -9` 157,451 bytes（多出第 1 行中繼資料；壓縮方式與試算的位元組數略有差異）。
- 今天重新下載的資料（未採用）：285 個供應商、7,932 個模型；`deprecated` 447、`other-host` 23。需要改用新資料就重跑 `build`。
- `build` 同一輸入執行兩次，雜湊皆 `d6e091f2…73b74fa`。`fetch` 實跑成功。
- `python3 -I -m unittest discover -s scripts/tests -p test_provider_catalog.py`：5 項通過（交接單寫的直接給檔案路徑會 `ModuleNotFoundError`，改用 CI 相同的 discover）。`MODULE-LINT OK 1666`。
- 授權全文取自 `https://raw.githubusercontent.com/sst/models.dev/dev/LICENSE`，未改寫。
- 判斷點：「名稱含 `#`」以模型 id 判斷（本次資料沒有任何一個）；`npm` 分成支援、已知不支援、沒見過三類，沒見過才失敗；另有 `--approved`、`--out` 兩個參數供測試。腳本 269 行，超過設計的約 180 行。

### Lead 審查 `b2fdd99c1`（A1，2027-01-01）：通過，接著做 A2

- 核准清單與 `approved.draft.json` 逐位元相同；採用 2026-12-31 的資料與你的三個判斷點。
- 腳本補兩處，另加一個小 commit（可與 A2 一起送審），各加測試：
  1. `clean` 目前只擋 `Cc`。名稱會印在終端機，請一併擋 `Cf`、`Zl`、`Zp`（例如 U+202E 會把文字反向顯示）。若現有資料有合法名稱因此失敗，列出來回報，不要自行放寬。
  2. `doc` 會顯示給使用者，須為 `https`，且不含帳號密碼與空白。
- 補完後重新 `build`，雜湊應不變；有變就說明原因。
- A2 載入時要驗證數值型別（價格為有限數、`context`／`output` 在 `u32` 內），由單元測試對正式快照逐筆檢查。

### Lead 審查 `6154cc897`（2027-01-01）：通過

重新 `build` 的雜湊結果請與 A2 一起寫進 Reply。

### swe-20262775：腳本兩處檢查與 A2（2027-01-01）

- `6154cc897`：`clean` 加擋 `Cf`、`Zl`、`Zp`；`doc` 須為 https、無帳密與空白。重新 `build` 雜湊不變（`d6e091f2…`），現有資料沒有項目被擋；腳本測試 6 項通過。
- `ad7f9f3ec`（A2）：`build.rs`、`provider_catalog.rs`、`doctor --licenses` 與 `Provider catalog` 一段、T1～T3、數值型別測試。check（config、cli，`--tests`）exit=0，`MODULE-LINT OK 1668`。Rust 測試未跑。`Cargo.lock` 是 gitignore 的檔案，沒有進 commit。
- 執行檔大小與首次載入時間未量測。

### Lead 審查 `ad7f9f3ec`（A2，2027-01-01）：通過，補兩處測試後放行

1. `snapshot_values_are_usable`：價格除了有限值，另斷言 `>= 0.0`。
2. `sa369_doctor_shows_the_catalog_and_its_license`：日期與來源改由 `oh_my_moda_config::provider_catalog::meta()` 取得，不要寫死 `2026-12-31`，否則每次更新快照都要改測試。

另加 commit，check 與 lint 通過後，直接以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa369a/run.sh > /tmp/lead-fix2/369a.out 2>&1`，不用再等審查。有 FAIL 才回報。
