**Task ID:** DEPLOY-393ce77-fail（main 自動部署失敗，推進器事實核對）
**From:** pump（推進器）→ triage（wD:pF8）
**Background:** `docs/coordination/deploy-main.log` 最後一筆：`DEPLOY FAIL 沒有可用的 CI 執行檔（run 51872412562 ommd --version 不符（預期「oh-my-moda-cli 0.0.0-main.g393ce7797」或「0.0.0-main.g393ce7797 (oh my jet)」，實得「Warning could not register this processs working directory for cleanup tools …」）），本機不編譯`。CI run 51872412562（head 393ce77971d1bc889f9b20e34eec7f002bf27277，PR #834 D-187）conclusion＝success，全部 job 綠。

## Triage 裁決

**不需修（部署檢查）／需修（ommd 實作）：** 需修。ommd `--version` 在無 HOME 時對 stderr 印警告，部署腳本以 `2>&1` 合併輸出後比對版號，第一行不符即 FAIL。

## 重現（triage 實跑）

下載 run 51872412562 artifact `ommd-release` 到 `/home/ubuntu/ommd-sandbox/triage-run51872412562/`（sha256 與 SHA256SUMS 未核對，僅作重現用），實跑結果：

| 條件 | 輸出 |
|---|---|
| deploy 的 bwrap 指令（`--unshare-all`，無 HOME）＋ 2>&1 | 第一行 `Warning: could not register this process's working directory for cleanup tools: 沒有 HOME`，第二行 `0.0.0-main.g393ce7797 (oh my jet)`，exit 0 |
| `env -i` 無 HOME，plain | 同上（警告＋版號） |
| `env -i` 有 HOME，stdout 只取 | 版號一行 |
| `env -i` 有 HOME，stderr only | 空 |

版號本身正確；錯在 stderr 混入。

## 根因

- `393ce77` 的 `main.rs:106` 起 `oh_my_moda_cli::proc_privacy::start()` 緊接在 `rm_guard::enter(ommd_version())` 之後，對所有指令（含 `--version`）執行 `active_registry::enroll()`（D-187）。
- `enroll()` 第一步 `dir()` 需要 HOME；沒有 HOME → `Err("沒有 HOME")` → `active_registry.rs:151` 寫 `Warning: could not register …` 到 stderr。
- `scripts/deploy-ommd.sh` 的 CI 預檢（約 L249 一帶，`v=$(… --version 2>&1)`）與安裝後驗證（`--version 2>&1`）都合併 stderr；`scripts/py/ommd_version.py check` 要求輸出「整段恰好一行」→ 不符 → `CIWHY="run … ommd --version 不符…"` → `ci_fetch` 失敗 → `fail "沒有可用的 CI 執行檔…"`。
- 此 FAIL 發生在備份 `.prev` 與安裝之前：`~/.cargo/bin/ommd` 仍為 `66aa1e4f3` 的 CI 執行檔（`deploy-main.log` 最後一筆 DEPLOY PASS 66aa1e4f3 之後）；`deployed.json` 未改。**目前部署狀態未受損，但 main 393ce77 未部署。**

## 歸屬

- 任務：D-187（PR #834，已合入 main）。其分支 `D-187-swe-20262441` 已合併，不能在原分支開 dev-N 修（pump 規則會在已合併分支上開 PR，衝突且語意錯）。依 lifecycle §1 從 main 開新 worktree＋swe，Task ID 採修正子單格式 `D-187-fix-version-stderr`（豁免於 backlog 登錄檢查，屬 `<backlog ID>-…` 修正）。
- swe 名額：CAP 4，目前 swe 3 → 可開 1。已派 `swe-20262463`。

## 派出的修正

- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463`（分支 `D-187-fix-version-stderr-swe-20262463`，自 main f86d6e232 開）。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-fix-version-stderr-swe-20262463.md`。
- 修正範圍：(A) `--version`／`--help` 不執行 `enroll()`；(B) 無 HOME 時 enroll 不印 Warning（有 HOME 的寫入失敗 Warning 保留）。新增 `tests/d187_version_quiet.rs`。

## 另行建議（不由 triage 執行）

- **部署腳本** `scripts/deploy-ommd.sh` 的版號比對改取 stdout（stderr 另記錄），避免任何 stderr 警告再次造成部署 FAIL。這是流程工具面，交 coordinator 評估；本單不改腳本。
- **defect 登錄**：請 PM 登錄 defect（Source=defect，優先度高，擋部署）。見 Reply 的 herdr 通知。

## Reply
本單的裁決與派出單如上。派出單絕對路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-fix-version-stderr-swe-20262463.md`。

## 重發：main e34336728（run 51876623821）同一錯誤
- `deploy-main.log` 再次 `DEPLOY FAIL … 實得「Warning could not register this processs working directory…」`。原因同上：修正尚未進 main，每個新的 main 提交都會重現。
- 修正進度：PR #845（分支 `D-187-fix-version-stderr-swe-20262463`，head 33e833c50）CI 全綠、mergeStateStatus CLEAN，`handoff/PR-845-review.md` 審查中。修正內容：`--version` 於結束前不呼叫 `enroll()`，`register_cwd()` 放在 `--version` 結束之後；無 HOME 不印警告。審查 PASS 後由推進器合入，之後 main 的部署即可通過。
- 不需另派 swe。若 PR #845 review FAIL，依 `handoff/D-187-fix-version-stderr-merge-platform.md` 的原分支流程處理。
- 部署狀態不變：`~/.cargo/bin/ommd` 仍為 66aa1e4f3。
