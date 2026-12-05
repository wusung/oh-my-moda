**Task ID:** CHANGELOG-USAGE（使用者 2026-12-05：「release 後，寫 changelog 與使用方式」）
**From:** coordinator → **To:** platform（wD:pZ）
**Background:** 批次交接單步驟 8 已更新（commit 85f1779，AGENTS.md 同步）：changelog 每個 PASS 任務下一行附 `  - 使用方式：<可直接複製執行的指令／設定鍵／環境變數範例>`，須以已部署的 ommd 實測；純內部修正寫「無需操作」。之後每輪批次照做。
**本次補寫：** 已出貨的兩節缺使用方式——`docs/changelog.md` 的 `BATCH-20261205-2123（部署 037e1d4）`（D-016）與 `BATCH-20261205-2103（部署 c8b6c3d）`（D-015、SA-175）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/changelog.md 前 15 行。
2. 對 D-016、D-015、SA-175 各用已部署的 `~/.cargo/bin/ommd` 實測一個使用範例（例：`OMD_BASH_TIMEOUT_SECS=5 ommd -p ...`、settings.json 的 `availableModels` 片段＋`ommd --list-models`／`--model` 被拒的輸出），在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh` 建立）內執行，不在主 tree／worktree 跑 ommd。
3. Edit 同檔，在各任務行下加 `  - 使用方式：…`（附一句實測結果）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "changelog: 補 BATCH-2103／2123 使用方式" -- docs/changelog.md`，貼 `git log -1 --stat`。
**Notes：** 不要載入任何 skill；不用通知 coordinator。本檔由推進器規則 11 自動 commit。
