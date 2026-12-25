**Task ID:** D-227（驗收，以 main 部署為準；取代 V0110RC3-D-227-commit-qa 中「等 rc.1」條件）
**From:** lead（wD:pT）
**To:** qa
**Background:** 使用者指示：整個流程不再有版本（tag／release／rc 不作為驗收或派工條件），驗收以「含該項的 main commit 已部署」為準。D-227 的程式碼（commit `1a5eeb210`）已在目前部署版 `ommd @ 00c66170a`（0.11.0-rc.3）之內（`git merge-base --is-ancestor 1a5eeb210 00c66170a` 成立），因此不需要等任何 rc。

**先讀：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-227 列（驗收條件 AC-073-41（acceptEdits）與 AC-073-42）
- `rg 'AC-073-4[12]' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`（條文原文）
- `/home/ubuntu/Workspace/ommd-sandbox/qa-pending/D-227.sh`（lead 2026-12-25 自主樹移出的腳本，先審閱再使用；不得在真實 HOME 執行）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/ACCEPT-procedure-qa.md`（隔離與提交規定）

**隔離（硬性）：** 所有 ommd 執行都在 `moda_env.py` 的隔離 HOME 內進行。模型為 127.0.0.1 stub，金鑰為假值。不讀取、不印出憑證檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。

**做法：**
1. 先以 `~/.local/state/oh-my-moda/deployed.json` 確認部署 hash 為 `00c66170a` 且含 `1a5eeb210`；執行檔 sha256 記入報告。
2. 依 AC-073-41、AC-073-42 實測，貼真實指令、退出碼、stub 請求數與關鍵輸出。
3. 不得只寫 ⏭。若某條件無法黑箱觸發，寫明證據（`rg` 結果與程式行號）。
4. 結果依 ACCEPT-procedure-qa.md 寫 `oh-my-moda/docs/acceptance/D-227.md`，腳本 `oh-my-moda/tests/acceptance/D-227.sh` 與驗收檔各自以指定路徑 commit（不用 `git add .`／`-A`），通知 rel-pm（wD:p2NZ）。

**不改 backlog、不改產品程式。** 判定留給 PM（驗收檔寫「QA 實測：PASS／FAIL（待 PM 判定）」）。

## Reply

**Done：** D-227 驗收實測完成，結果 `QA 實測：FAIL（待 PM 判定）`。
- 部署確認：`deployed.json` 為 `ommd` / `00c66170a`；`1a5eeb210` 為其祖先；執行檔 sha256 `cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893`。
- AC-073-41：PASS（含不換連結的對照）。
- AC-073-42：❌。會話一的前置寫入 `wlink/ok` 即被沙箱拒絕（`allowWrite` 項目為符號連結時），因此換連結後的防護未被實際測到，未判定是產品或設定問題。
- 環境偏離：外層唯讀 bwrap 因巢狀 namespace 不可用而未套用，改以 `QA_ISO=1` 執行；刪除仍用只允許刪沙盒內符號連結的替身 rm。
- 產出：腳本 `oh-my-moda/tests/acceptance/D-227.sh`（commit `3b9c621a1`）；驗收檔 `oh-my-moda/docs/acceptance/D-227.md`（commit `0305695cc`）。
- 已通知 rel-pm（wD:p2NZ）。
