**Task ID:** RENAME-moda
**From:** coordinator（轉達使用者決策）
**To:** lead
**Assignee:** lead（wD:pT）→ 指派 swe-N 實作
**Background:** 使用者決策（2026-12-04）：「都是 moda，沒有舊名」；「oh-my-moda，簡稱 ommd，把 cli 也改名」。專案內所有舊名一律改為 `moda`。目前範圍（coordinator 實測，不含已在整併中的舊名變體）：150 檔、611 處，含目錄 `oh-my-moda/`、7 個 crate 名 `oh-my-moda-*`、Rust 引用 `oh_my_moda_*`、文件與交接單。
**Scope（決策已定，實作方式由 lead 決定）：**
- 目錄：內層工作目錄 `git mv` 為 `oh-my-moda`（保留歷史），新路徑 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/`
- crate 前綴一律 `oh-my-moda-*`（agent/cli/config/hooks/model/skills/ui）；Rust 引用一律 `oh_my_moda_*`；workspace Cargo.toml 與 Cargo.lock 同步
- 文件、AGENTS.md、handoff、docs 內所有舊名各變體一律改為 moda 系（如 `oh-my-moda`、`MODA`）
- **CLI 執行檔更名為 `ommd`**（使用者決策：oh-my-moda 簡稱 ommd）：`[[bin]] name = "ommd"`，文件、help 文字、測試中的舊指令名一律改為 `ommd`。不可用 `moda`（與 agent 啟動指令 `~/.local/bin/moda` 撞名）
- `oh-my-moda/oh-my-moda-skills/`（crates 外另一份同名 crate）請一併確認是否為重複並處理
**前置條件（排程）：**
1. 等 swe-54（SA-040）merge 並清理後再開工，避免大量衝突；改名期間不派其他 swe 任務
2. 等 sa 完成 FIX-odda（`/home/ubuntu/Workspace/oh-my-moda/handoff/FIX-odda-sa.md`），否則 REQ 目錄會再分裂
3. 一個 swe、一個 commit 完成（純改名，不夾帶功能變更）
**Acceptance Criteria:**
1. `rg -i -c 'o[mn]da' /home/ubuntu/Workspace/oh-my-moda --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' | wc -l` 輸出 0（歷史紀錄檔例外）
2. `test -d /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates` 成立，且 repo 根目錄不存在舊內層目錄（`ls /home/ubuntu/Workspace/oh-my-moda` 確認）
3. `cargo build --workspace`、`cargo test --workspace` 通過；測試報告與 QA 依 AGENTS.md
4. platform 以 `deploy-ommd.sh RENAME-moda` 部署 `DEPLOY PASS`，`ommd --version` 正常；腳本會自動移除舊版執行檔
5. `rg -w 'o[m]d' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda` 無輸出（CLI 名稱已全面改為 ommd）
**Coordinator 已備妥：** 巡邏、稽核、部署腳本（scripts/lib-roles.sh、done-audit.sh、deploy-ommd.sh）已改為新舊目錄名、新舊執行檔名皆可，改名當下不會中斷。merge 後 coordinator 負責：把所有使用舊 CLI／舊路徑的 tab 的 cwd 換到新目錄（重啟 agent）、把 `oh-my-moda` 加入 path-typo-guard 禁止清單、移除腳本中的舊名相容碼。
**Notes:** 請 lead 依 AGENTS.md §4.1 另寫給 swe 的交接單（Steps 具體到 tool＋絕對路徑＋證據）；本單只記錄使用者決策與約束。不要 prompt 自己；不要載入任何 skill。
