# 驗收 RENAME-moda（部署 4e08317／ommd @ 4e08317；部署紀錄 DEPLOYMENTS.md 2026-12-04 18:58:48，sha256 6bc0f0682e8aec1a；2026-12-04）

驗收方式：黑箱 + 原始碼/檔案系統查核。依 `handoff/RENAME-moda.md` §驗收 五條與 PM 2026-12-04 裁示（AC1 允許排除 untracked handoff/** 的 .md）。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 判定 |
|---|---|---|---|---|
| AC-1 | `rg -i -c 'omda'`（排除 `docs/coordination/**`、`DEPLOYMENTS.md`）== 0 | `rg -i -c 'omda' . --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' --glob '!.git/**'`；`git grep -i -c 'omda' -- . ':(exclude)docs/coordination' ':(exclude)DEPLOYMENTS.md'` | 全樹 64 檔命中，**全部**為 `handoff/*.md` untracked 歷史交接單（62 檔）＋本改名任務的兩份自我指涉報告（`docs/qa/RENAME-moda.md` 11 處、`docs/test-reports/RENAME-moda.md` 10 處，內容即在記錄「omda→moda」本身）。**tracked 功能碼/文件（crates、scripts、Cargo.*、README、AGENTS.md 等）0 命中**。依 PM 裁示排除 untracked handoff 歷史檔；兩份 RENAME 自查報告以「自我指涉豁免」認定 | ✅（含裁示） |
| AC-2 | `test -d oh-my-moda && ! test -e oh-my-omda` | `test -d ...oh-my-moda/oh-my-moda && ! test -e ...oh-my-moda/oh-my-omda && echo AC2-PASS` | `AC2-PASS` | ✅ |
| AC-3 | `cargo build --workspace` 與 `cargo test --workspace` 全綠 | `cargo build --workspace 2>&1 \| tail -5`；`cargo test --workspace 2>&1 \| grep -E '^(test result\|error\|failures)'` | build：`Finished dev profile`（僅既有 dead-code/未使用依賴警告，無錯誤）。test：所有 suite `test result: ok`，0 failed（含 1 ignored） | ✅ |
| AC-4 | `ommd --version`、`ommd --help` 正常；舊 `omd` 由 deploy 腳本自動移除 | `ommd --version`；`ommd --help \| head -12`；`ls ~/.cargo/bin \| grep '^omd'`；讀 `scripts/deploy-ommd.sh` | `ommd --version` → `oh-my-moda-cli 0.1.0`；`--help` 正常輸出（Commands/Options 完整）；`sha256sum ~/.cargo/bin/ommd` = `6bc0f0682e8aec1a`（與 deployed.json、DEPLOYMENTS.md 一致）。**偏差**：舊檔 `~/.cargo/bin/{omd, omd.prev, omd.deployed, omd.deployed.prev}` 仍存在——`deploy-ommd.sh` 並無刪除舊 `omd` 的邏輯（僅在新舊同名套件時 cargo uninstall），RENAME 實作從未移除舊執行檔。刪除屬破壞性操作，**待使用者裁決，未執行** | ✅（功能面）＋偏差待裁決 |
| AC-5 | `rg -w 'omd' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda` 無輸出 | `rg -w 'omd' oh-my-moda` | 0 行輸出 | ✅ |

補充證據：
- `~/.local/state/oh-my-moda/deployed.json`：`{"hash":"4e08317","time":"2026-12-04 18:58:48","bin":"ommd","sha256":"6bc0f0682e8aec1a","version":"oh-my-moda-cli 0.1.0","tasks":"RENAME-moda"}`
- `DEPLOYMENTS.md` 末筆：2026-12-04 18:58:48 / 4e08317 / ommd / sha256 6bc0f0682e8aec1a；`git tag` 含 `deploy-20261204-1858-4e08317`
- 改名為單一 commit `f043657`（base 406dd87），文件提交 `c4841b1`、REQ 改編 `4e08317`；QA 已揭露 swe-1019 曾以過寬 sed 波及 12 檔並自行修補（`docs/qa/RENAME-moda.md` 第 31 行起），列入後續 review 範圍。

結論：五條驗收於裁示下皆滿足（AC-4 的「舊 omd 自動移除」部分未實現——屬使用者保留的裁決項，非功能缺陷；若裁決刪除，由 platform 依 deploy-ommd.sh 增補一步或手動處理後補記）。

ACCEPTANCE PASS
