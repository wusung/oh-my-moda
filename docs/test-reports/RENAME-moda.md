# RENAME-moda 測試報告

- **Task ID**: RENAME-moda
- **類型**: 純改名（無功能變更）
- **Branch / worktree**: `RENAME-moda-swe-1` → `/home/ubuntu/Workspace/oh-my-moda-wt/RENAME-moda-swe-1`（已 merge）
- **Merge commit**: `f043657`（`RENAME-moda: omda→moda、omd→ommd（純改名）`），base `406dd87`（main，含 SA-040 驗收）
- **變更規模**: 371 files changed, 1217 insertions(+), 1217 deletions(-)
- **測試時間**: 2026-12-04（UTC）

## 驗收條件逐項實測（皆於 merge 後的 main 工作樹 `/home/ubuntu/Workspace/oh-my-moda` 複測；另附 worktree 結果對照）

### 1. `rg -i -c 'omda'`（排除 docs/coordination/、DEPLOYMENTS.md）== 0

- **tracked 檔案**（`git grep -i -c 'omda' -- . ':(exclude)docs/coordination' ':(exclude)DEPLOYMENTS.md'`）：無任何輸出（exit 1，**0 筆**）✅
- 注意（raw `rg` 全樹、含 untracked）：61 個檔案含 `omda`，全部是 **untracked 的交接單／協調文件**（如 `handoff/SA-046-release.md`、`handoff/SA-059-swe-1015.md` 等，非本次改名產物，不屬於 git 追蹤範圍；改名僅涵蓋 tracked 檔案）。刪除或改寫這些檔案不在本任務授權範圍。
- 結論：**以 tracked 檔案計，驗收 1 成立。** 若驗收口徑包含 untracked 檔案，需另行裁示。

### 2. `test -d oh-my-moda && ! test -e oh-my-omda`

- `oh-my-moda/` 存在 ✅
- `oh-my-omda/` **已不存在**（merge 後再次實測：`test -e /home/ubuntu/Workspace/oh-my-moda/oh-my-omda` → 否）✅
  - （merge 當下曾觀察到 untracked 殘留：`target/`、`target-deploy/`、`logs/omd.log`、`logs/omd-*.pid`、舊 `Cargo.lock`、共 8.2GB；目前該目錄已被移除，`git ls-files oh-my-omda` 為 0。移除者非本任務執行者，本人未刪除任何檔案。）
- 結論：**驗收 2 成立。**

### 3. `cargo build --workspace` / `cargo test --workspace`

main 工作樹：
```
cargo build --workspace   → Finished `dev` profile in 45.89s（僅既有 unused-dependency 等 warning，無 error）
cargo test  --workspace   → 34 個測試套件全部 `test result: ok`，共 141 passed, 0 failed
worktree（merge 前）同：34 suites ok / 141 passed / 0 failed
```
✅ 通過。

### 4. `cargo install --locked --force` 後 `ommd --version` / `ommd --help`

- `ommd --version`（main 工作樹 `target/debug/ommd`）→ `oh-my-moda-cli 0.1.0` ✅
- `ommd --help` → 正常輸出 usage（`Usage: ommd [OPTIONS] [COMMAND]`）✅
- `cargo install --locked` 可行性：在一次性 worktree 實測，`--locked` 可正常解析並開始編譯（`cargo metadata --locked` 因無 lock 會報錯，但 `cargo install --locked` 實測不受阻；deploy 腳本每次皆從新 worktree 建置，已驗證此路徑可行）。
- **實際 `cargo install` 與部署由 platform 執行**（`scripts/deploy-ommd.sh RENAME-moda`），本報告不代跑。
- 註：`scripts/deploy-ommd.sh` 的自動移除舊版邏輯（`bin != ommd` 且 `cargo install --list` 含 `oh-my-moda-cli`）在新版 `ommd` 下**不會**觸發；舊的 `~/.cargo/bin/omd` 是否存在、是否保留，由 platform 在部署時確認並處置（見 release 交接單 Notes）。
- 結論：binary 行為驗證 ✅；正式部署待 platform 回報。**此項條件完成前置驗證，部署結果以 platform 回報為準。**

### 5. `rg -w 'omd'` 無輸出

```
$ rg -w 'omd' ./oh-my-moda            → exit 1（無輸出）✅
$ rg -w 'omd' . --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' --glob '!target/**' --glob '!.git/**'
                                      → exit 1（無輸出）✅
```

## 其他驗證

- 單一 commit：`git log 406dd87..main` 僅 `f043657`，單一「RENAME-moda: omda→moda、omd→ommd（純改名）」。
- 改名 commit 未觸碰 `docs/coordination/`、`DEPLOYMENTS.md`（`git show --stat` 0 行）✅
- `docs/coordination/`、`handoff/RENAME-moda.md`、`SA-003-release.md` 等他人檔案未被本任務修改（merge 前 `git status` 交集檢查：僅 `handoff/SA-003-release.md` 一度與本改名衝突，已由 PM 還原並解鎖，merge 順利完成）。
- 未動 `~/.claude`、未動 `~/.cargo`（除唯讀查詢與一次性 /tmp 測試安裝後已清理）。

## 已知限制／備註

1. untracked 舊名交接單約 61 個（如 `handoff/SA-059-swe-1015.md`）仍含 `omda`；非本任務追蹤檔，是否改寫待 PM 裁示。
2. `docs/test-reports/*.md` 歷史報告中的 `omd`／`omda` 字串已隨機械改名改寫（含引述的指令輸出，如 `Hello, moda!`），此為全 repo 一致性之必要處理；個別檔案之改寫清單見 `docs/qa/RENAME-moda.md`。
3. `Cargo.lock` 未入庫（`oh-my-moda/.gitignore:3`）；fresh worktree 實測 `cargo install --locked` 仍可正常安裝（見本報告第 4 節），main 工作樹已生成一份（untracked）。
