**Task ID:** RENAME-moda
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Date:** 2026-12-04
**依據:** handoff/RENAME-moda-lead.md（使用者決策）、AGENTS.md §4.2 B（變更控制）。本檔為派工前影響評估，不含任何程式碼改動。

## ① 範圍（數字皆為實測，指令附後）

| 項目 | 實測值 | 指令 |
|---|---|---|
| 含 `omda`（不分大小寫）的檔案數 | **244** | `rg -i -c omda --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' . \| wc -l`（repo 根目錄執行） |
| 上述檔案的命中總行數 | **812** | `rg -i omda --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' . \| wc -l` |
| `omd`（獨立字）在 crates/ 的命中數 | **84 處** | `rg -n -w omd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda/crates \| wc -l` |
| 上述命中的檔案數 | **16** | `rg -l -w omd …/crates \| wc -l` |
| tracked 檔案（oh-my-omda/ 下） | **236** | `git ls-files oh-my-omda \| wc -l` |

> 備註：coordinator 先前估 150 檔／611 處；repo 自那時起又合入多批 commit，現值以本次實測為準。

改名內容（依 lead 交接單，不可拆批合併）：
- 目錄 `oh-my-omda/` → `oh-my-moda/`（`git mv` 保留歷史）
- 7 個 crate `oh-my-omda-{agent,cli,config,hooks,model,skills,ui}` → `oh-my-moda-*`；Rust crate 名 `oh_my_omda_*` → `oh_my_moda_*`；workspace Cargo.toml／Cargo.lock 同步
- CLI 執行檔 `omd` → **`ommd`**（`[[bin]] name` + 測試中的 `cargo_bin("omd")`/`Command::new("omd")` + README/docs/help 文字）；不可用 `moda`（與 `~/.local/bin/moda` 撞名）
- 文件／AGENTS.md／handoff／docs 內 `omda`（含 `Oh-My-ODA` 等大小寫變體、`OMDA`）→ `moda`
- workspace 根既有 stray 檔案需一併裁決（見②）：`oh-my-omda/main.rs`（cbbef58 已提交，cargo virtual workspace 根不該有 bin 進入點，疑似 SA-047 事故殘留）、`oh-my-omda/oh-my-omda-skills/`（crates 外第二份同名 crate，tracked，20K，Cargo.toml 與 `crates/oh-my-omda-skills` 不同）、`oh-my-omda/handoff/`（SA-020… 舊版交接單，tracked）
- `scripts/deploy-ommd.sh` 已（2026-12-04 15:19 版）支援雙目錄（`oh-my-moda`/`oh-my-omda`）與雙執行檔名自動偵測，部署端不需等改名；改名成功後它會自動卸載舊 `oh-my-omda-cli` 套件
- coordinator 負責改名後把 moda tab cwd 切到新目錄、path-typo-guard 加禁止清單、移除腳本舊名相容碼

## ② 衝突

進行中／殘留的 worktree（`git worktree list` 實測，2026-12-04）：

| Worktree / 分支 | 狀態 | 對改名的影響 |
|---|---|---|
| `SA-059-swe-1015` @ 1c3de4b | SA-059 已 merge 進 main（1c3de4b）；worktree 移除中、分支已不存在；tab 待 swe 自清後關閉 | 無實質衝突；**須等其清理完成再動工** |
| `SA-048-fix2-swe-1014` | 已 merge（905430e）、分支已刪、worktree 已移除、tab 已關（2026-12-04） | 無 |
| `SA-047-swe-1010` @ 20c8c14 | **stale**：含未 merge 的 SA-047 echo 實作（20c8c14 不在 main 上，前次已裁定不採用其內容） | 改名若動工，此 worktree 基於舊 main，事後必與主線大幅分歧；**須先裁決：刪除或明示保留** |
| `T-015b-swe-9` @ b875a83 | **stale**，長期未動 | 同上 |

衝突判定：改名觸及 244 檔含所有 crate manifest 與全部測試，任何並行 swe 的 diff 必然衝突或迷路（交接單內絕對路徑全部失效）。**改名期間（從分支建立到 merge + deploy PASS）暫停派發任何新 swe。**

已排隊但未派的交接單受路徑過時影響：`handoff/SA-003-swe-1016.md`（SA-003 Redo，含 30+ 處舊路徑）。**SA-003 Redo 必須排在改名完成之後，且交接單需先更新路徑**，否則 swe 會對不存在的路徑動手。

## ③ 前置條件

1. swe-1015 完成清理（worktree 移除、tab 關閉）— 預計即將完成，派工前再次 `git worktree list` 確認。
2. 使用者裁決兩個 stale worktree（`SA-047-swe-1010`、`T-015b-swe-9`）：刪除，或明示保留並承受分歧。
3. FIX-odda 已 Done（backlog line 112；`6162df2`）✓（SA 需求目錄不再分裂的前置已滿足）。
4. SA-040 前置已滿足（SA-040 已 merge/部署，見 release 記錄）。
5. 單一 swe、單一 commit（純改名、無夾帶功能變更）；不得分批 merge。
6. 改名 swe 的範圍決策（需 pm/使用者知悉）：`oh-my-omda/main.rs`、`oh-my-omda/oh-my-omda-skills/`、`oh-my-omda/handoff/` 三項 stray：建議 ① `main.rs` 刪除（cbbef58 誤提交的分析殘留檔，非 workspace 成員）② 重複 skills crate 刪除（crates/oh-my-omda-skills 為正式位置）③ `oh-my-omda/handoff/` 舊交接單保留但隨目錄一併改名。如不同意請回覆，否則依此執行。
7. 部署前：`cargo build --workspace && cargo test --workspace` 全綠；冒煙 `ommd --version`、`ommd --help`；merge 後由 platform 以 `deploy-ommd.sh RENAME-moda` 部署並確認自動移除舊 `oh-my-omda-cli`。

## ④ 建議排程

1. **現在 → swe-1015 收尾完成**：不派新 swe；swe-999 空 tab 已於 2026-12-04 全部關閉（spawner 仍會再產生，出現即關）。
2. **T0 = 使用者裁決 stale worktrees + swe-1015 關 tab 後**：pm 把 RENAME-moda 標 Pending，lead 派單一 swe-N 執行改名。預估工時：改名機械操作＋全 workspace build/test/clippy＋冒煙約 1–3 小時；**期間 swe 上限 = 0**（唯一例外：無）。
3. **T0 + merge**：lead 確認 `git log -3`、`cargo test --workspace`、`rg -i -c 'omda' … | wc -l` == 0，再請 platform 部署；`DEPLOY PASS` 後 pm 依 §4.2 C 驗收（RENAME 驗收條件即 RENAME-moda-lead.md 的 5 條）才可 Done。
4. **改名完成後**：更新 `SA-003-swe-1016.md` 路徑 → 派發 SA-003 Redo（在此之前不得派）。所有未派交接單同理。
5. 預告（不在本次範圍）：改名後所有 moda tab 的 cwd、watchdog、patrol 設定需指向新路徑——由 coordinator 執行。

## ⑤ 回滾方式

1. **程式碼**：`git revert <rename-commit>`（單一 commit，前提：改名必須是單一 commit）；若改名後已有其他 commit 疊上，先 `git revert <後續>…` 再 revert 改名 commit，或改走前滾修復（不建議硬 revert 造成歷史地震）。**嚴禁** `reset --hard`。
2. **部署**：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --rollback` —— 依 `~/.local/state/oh-my-moda/deployed.json` 的 `.bin` 與 `.prev` 還原上一版（腳本已內建新舊目錄/執行檔名相容）；回滾後以 `omd --version`（或還原後的執行檔）驗證。
3. **部署後驗證**：`deploy-ommd.sh --status` 應顯示回滾後 hash；`cargo install --list | grep -i -E 'om(da|md)'` 確認無雙套殘留。
4. **最壞情況**：改名 commit 已污染面太廣 → 以 revert commit 釋出修正版，功能面不受影響（純機械改名，runtime 行為不變）；不做資料面遷移（無資料格式變更）。
5. **驗收閘門**：platform `DEPLOY PASS` 前，舊 `omd` 仍留在 `~/.cargo/bin/omd.prev` 由 deploy 腳本維護，隨時可還原。

## 附：驗收條件對照（引用 RENAME-moda-lead.md，pm 驗收時用）

1. `rg -i -c 'omda' /home/ubuntu/Workspace/oh-my-moda --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' | wc -l` == 0
2. `test -d /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && ! test -e /home/ubuntu/Workspace/oh-my-moda/oh-my-omda`
3. `cargo build --workspace`、`cargo test --workspace` 通過 + 測試報告/QA 依 AGENTS.md 落檔
4. `deploy-ommd.sh RENAME-moda` → `DEPLOY PASS`，`ommd --version` 正常，舊 `oh-my-omda-cli` 自動移除
5. `rg -w 'omd' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda` 無輸出
