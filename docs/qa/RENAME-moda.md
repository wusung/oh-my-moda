# RENAME-moda QA 自審報告

- **Task ID**: RENAME-moda
- **類型**: 純改名（無功能變更）
- **Merge commit**: `f043657`（`RENAME-moda: omda→moda、omd→ommd（純改名）`），base `406dd87`
- **審查者**: swe（本任務執行者自審；非獨立稽核）
- **日期**: 2026-12-04
- **對照**: `handoff/RENAME-moda.md`（步驟 10）、`handoff/RENAME-moda-lead.md`（驗收條件）

## 驗收條件逐項裁決

| # | 條件（出自 handoff） | 裁決 | 證據 |
|---|---|---|---|
| 1 | ripgrep 舊名零殘留（排除 `docs/coordination/`、`DEPLOYMENTS.md`） | ✅（tracked 範圍） | `git grep -i -c 'omda'`：0 命中（exit 1）。untracked 交接單約 61 檔含舊名，非本任務產物，列待裁示（見「已知限制」） |
| 2 | `test -d oh-my-moda && ! test -e oh-my-omda` | ✅ | 2026-12-04 複測：`oh-my-moda/` 存在；`oh-my-omda` 不存在（merge 後曾見 8.2GB untracked 殘留，後已被外部移除，本人未執行刪除；`git ls-files oh-my-omda` = 0） |
| 3 | `cargo build --workspace`、`cargo test --workspace` 綠燈 | ✅ | main 工作樹實測：build 45.89s 完成（僅既有 warning）；test 34 suites / 141 passed / 0 failed；worktree 同結果 |
| 4 | `cargo install --locked --force` 後 `ommd --version` / `--help` 正常 | ⚠️ 前置驗證通過、正式部署未完成 | `ommd --version` → `oh-my-moda-cli 0.1.0`；`--help` 正常；無 lockfile 下 `cargo install --locked` 實測可安裝（/tmp 微型 crate 實測 + fresh worktree 實測到 Compiling 階段）。**實際安裝與部署由 platform 執行**（`scripts/deploy-ommd.sh RENAME-moda`），以 DEPLOY PASS 為準 |
| 5 | `rg -w 'omd'` 無輸出 | ✅ | `rg -w 'omd' ./oh-my-moda` 與全樹（排除 target/.git/coordination）皆 exit 1（無輸出） |

**總裁決：4 ✅ / 1 ⚠️（第 4 項待 platform 部署結果）。無 ❌。**

## 單一 commit 與範圍稽核

- `git log 406dd87..main` → 僅 `f043657`（371 files, +1217/−1217）
- 改名 commit 對 `docs/coordination/`、`DEPLOYMENTS.md`：0 行（`git show --stat` 核對）
- 未改動 SA-003／SA-004 等進行中任務之檔案；merge 前與 PM 檔案（`handoff/SA-003-release.md` 等）之衝突已由 PM 還原解鎖後 ff-only merge
- `docs/acceptance/SA-037/039/040.md`：PM 的 ACCEPTANCE FAIL 內容逐字保留，僅套機械改名

## 手動改寫檔案清單（完整，12 檔）

白名單替換（`oh-my-omda→oh-my-moda`、`oh_my_omda→oh_my_moda`、`OMDA→MODA`、`OhMyOmda→OhMyModa`、`\bomd\b→ommd`）覆蓋者不列。以下為因**過度廣泛的 `s/omda/moda/` 造成語意破壞、由本人手動修補**者（絕對路徑以 main 工作樹為準）：

| # | 檔案 | 改了什麼（語意） |
|---|---|---|
| 1 | `/home/ubuntu/Workspace/oh-my-moda/handoff/README-lead.md` | 「不得出現 `moda`／`ommd`」→「不得出現舊稱／舊 CLI 名」；README 驗收指令改為 `rg -i -w 'o[mn]da\|o[m]d'` |
| 2 | `/home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-lead.md` | 「都是 moda，沒有 moda」→「沒有舊名」；「所有 moda 一律改為 moda」→「所有舊名一律改為 moda」；「oh-my-odda」→「舊名變體」；目錄 `git mv` 敘述改寫；crate 前綴敘述改寫；「CLI 執行檔 ommd→ommd」→「更名為 ommd」；「測試中的 ommd 一併改為 ommd」→「測試中的舊指令名一律改為 ommd」；驗收指令改 `rg -i -c 'o[mn]da'`；驗收 2 改為 `test -d …/crates`＋`ls` 確認無舊內層目錄；「自動移除舊的 ommd」→「自動移除舊版執行檔」；`rg -w 'ommd'` → `rg -w 'o[m]d'`；「把所有 moda tab 的 cwd」→「把所有使用舊 CLI／舊路徑的 tab 的 cwd」 |
| 3 | `/home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-impact-lead.md` | 兩處指令改 bracket 防誤匹配形式（`'o[mn]da'`、`'o[m]d'`），語意不變 |
| 4 | `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-req-updates-push.md` | 「改名準備（moda→moda）」→「改名準備（舊名改 moda）」 |
| 5 | `/home/ubuntu/Workspace/oh-my-moda/handoff/USER-backfill-pm.md` | 「專案全面改名 moda→moda」→「專案全面更名為 oh-my-moda」；「都是 moda，沒有 moda」→「都是 moda，沒有名變體」 |
| 6 | `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` | 同上兩句（RENAME-moda 列）；SA-059 列 `omd @ a153fcc`→`ommd @ a153fcc`、`oh-my-omda-cli`→`oh-my-moda-cli`；三次 rebase 衝突均保留 PM 側裁決（SA-036 Done／SA-037、SA-039、SA-040 Redo），僅套機械改名 |
| 7 | `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs` | `"Hello, omda!"`→`"Hello, moda!"`（使用者可見字串，L~908） |
| 8 | `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-skills/src/lib.rs` | doc comment「Oh-my-omda Skills Crate」→「Oh-my-moda Skills Crate」 |
| 9 | `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/test-reports/SA-077.md` | 報告引述之 `Hello, omda!`→`Hello, moda!`（歷史報告內容被改寫） |
| 10 | `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-037.md` | 機械改名（`omd --file`→`ommd --file`、`~/.omd/`→`~/.ommd/`、`oh-my-omda-cli`→`oh-my-moda-cli`）；PM 的 ACCEPTANCE FAIL 內容未動 |
| 11 | `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-039.md` | 同上處理；PM 的 FAIL 內容未動 |
| 12 | `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-040.md` | 隨 rebase 由 git 自動搬移路徑，內容套機械改名（`omd --from-pr`、`~/.cargo/bin/omd` 等）；PM 的 FAIL 內容未動 |

（其餘被過度 sed 波及的檔案若其最終 diff 僅等於白名單替換結果，則不列為手動改寫；上表 12 檔為唯一需要人工語意介入者。）

## 過程事件與揭露（全部如實記錄）

1. **過度廣泛 sed（已修復）**：執行了一次超出白名單的 `s/omda/moda/g`，破壞上表 12 檔語意；全部手動修復並以 `rg` 驗證無殘留（`moda→moda`、`ommd→ommd`、`沒有 moda` 等模式均 0 命中）。
2. **多次 rebase 衝突**：main 在改名期間被 PM 連續推進 6 個 commit；backlog.md 與 SA-037/039/040 驗收檔三次衝突。裁決：保留 PM 側內容＋套機械改名；未改動任何裁決結果。
3. **SA-003-release.md 衝突**：改名 rebase 曾與 PM 之 SA-003-release.md 衝突；依使用者裁示由 PM 還原後解鎖，merge 完成；本任務未改該檔。
4. **Cargo.lock 未入庫**：`oh-my-moda/.gitignore:3` 忽略 lockfile；未改 ignore 規則（非改名範圍）。實測無 lockfile 時 `cargo install --locked` 仍可工作。
5. **deploy 腳本自動移除舊版邏輯不觸發**：`deploy-ommd.sh` 的移除條件（bin≠ommd 且 list 含 `oh-my-moda-cli`）在新版 `ommd` 下不會成立；舊 `~/.cargo/bin/omd` 需 platform 部署時確認（見 release 交接單 Notes）。未擅自修改部署腳本。

## 已知限制

1. untracked 舊名交接單約 61 個仍含 `omda`（如 `handoff/SA-059-swe-1015.md`）；非本任務追蹤檔，是否改寫待 PM 裁示。
2. `docs/test-reports/*.md` 歷史報告中的舊名字串已隨機械改名改寫（含引述之指令輸出）。
3. 驗收 4 的最終判定以 platform 部署結果為準（DEPLOY PASS/FAIL）。

## 結論

RENAME-moda 純改名在 tracked 範圍內完成且可重現：build/test 綠、grep 驗收達標、無功能變更。第 4 項待 platform 部署回報；其餘驗收條件皆有實測證據。
