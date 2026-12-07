# 出版

## 分支與標記
- **main**：主幹（程式碼＋文件）。程式碼只由 `batch-done.sh` 合入。
- **release/vX.Y.Z**：`release.sh` 從 main 切出（worktree `oh-my-moda-wt/release-vX.Y.Z`，唯讀給其他人）。
- **vX.Y.Z-rc.N**：候選版——release 分支 build＋test PASS 並已部署。
- **vX.Y.Z**：正式版（對外）——在同一 commit 上打。
- develop 已退役（唯讀）；`deploy-*` tag 停用（GitHub 上已刪，本機保留）；`integrate.sh` 只印 SKIP。

## 版號計畫（PM）
```bash
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh 0.1.4 D-023 SA-011   # 定版號＋排除
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --clear                # 回到自動 PATCH
```
- 產生並只 commit `docs/releases/next.md`；最後一行 `PLAN OK …` 必須貼進決議。不手寫計畫檔。
- 沒有計畫：沿用「已出 rc 未正式」的版號，否則最新正式版 +PATCH。MINOR 一律由 PM 指定。
- **排除＝revert 該任務的 `Merge branch '<TaskID>-…'`**，跨版延續直到從計畫移除；有相依的任務會 revert 衝突 → RELEASE FAIL。

## 功能凍結
**功能凍結**（使用者 2026-12-07：「當版本進入有 rc 時，就不應該加新功能，新功能應該在下一個版本加」）：版號一出 rc，本版任務只限已出過的 rc 列出的任務（同一 Task ID 的修正照常納入）；之後新合入 main 的任務由 release.sh 自動排除（revert，報告記「凍結排除」），正式版後自動列入下一版。PM 破例：計畫檔 `**納入：** <TaskID…>` 並寫理由。
新需求一律排下一個版號；PM 不需要為此手動加排除。

## 候選版（release.sh）
觸發：`batch-done.sh` 背景呼叫；推進器規則 1 補啟動——main 有未出版程式碼、沒有進行中批次、沒有收尾中的合併單（或已等超過 `RELEASE_MAX_WAIT`＝3600 秒），且 `release.sh --dry-check` 回 `RELEASE WOULD-RUN`。
1. cadence 檢查：`docs/releases/cadence.md` 的 `**候選版最短間隔（分鐘）：**`（預設 120）；hotfix 例外＝上一個 tag 之後新增了 RELEASE-fail／REGRESS triage 單（只看檔案時間，不看是否已結），或 `RELEASE_NOW=1`。
2. 同一「程式碼＋Cargo.toml＋計畫」指紋只出一次（`.release-done`／`.release-failed`）。
3. 切 release 分支 → revert 排除項 → `cargo build --workspace` → `cargo test --workspace --no-fail-fast`。
4. PASS：`DEPLOY_REF=<hash> SEMVER_SET=X.Y.Z-rc.N deploy-ommd.sh`（失敗自動 `--rollback`）→ tag `vX.Y.Z-rc.N` → `docs/releases/vX.Y.Z-rc.N.md` → 通知 lead 標 Deployed → 背景 `push-remote.sh`。
5. FAIL：`handoff/RELEASE-fail-vX.Y.Z-rc.N-triage.md`，**卡出版**，triage 優先。

## 正式版（release.sh --promote，推進器規則 1b 每輪）
全部成立才打 `vX.Y.Z`：
1. 部署中的是 rc
2. 已過 cadence 的 `**正式版時間（每天幾點後）：**`（預設 18），且今天沒打過正式版
3. 該部署的回歸報告沒有新失敗（基準＝上一個正式版的回歸；尚未 ACCEPTANCE PASS 的任務不算新失敗）
4. 本版任務在 backlog 都是 Done 或 Redo（Redo 不擋）

打完：計畫檔歸檔為 `docs/releases/vX.Y.Z-plan.md`、背景 push、通知 lead 與 PM（PM 在 changelog 補正式版標記）。正式版執行檔的 `--version` 仍顯示 `X.Y.Z-rc.N`。

**查狀態用 `bash scripts/release-status.sh`（唯讀）**；`release.sh --promote [--now]` 會在條件成立時真的打 tag。

## changelog 與版本更新（PM）
部署 PASS 後推進器規則 14 偵測 `docs/changelog.md` 沒有該 hash 段落 → 推 PM 執行 `RELEASE-NOTES-procedure-pm.md`：`changelog-<hash>` worktree 改 changelog → 主 tree `git merge --ff-only` → 刪 worktree／分支 → 送 coordinator `【版本更新】`。

## push 到 GitHub
- 只有 `scripts/push-remote.sh`（main＋`v*` tag；gitleaks 掃描；不 force、不 fetch）。agent 一律不得 push（pre-push hook 要求 `OMMD_PUSH_OK`，git-guard 擋 agent 設定）。
- 推進器規則 1c 每輪 `push-preflight.sh` 檢查未推送範圍（憑證、>50MB）→ 問題寫 `PREPUSH-<hash>-triage.md`；改寫歷史屬破壞性操作，上報使用者。
- GitHub Release 頁面未啟用（對外發布待使用者決定）。
