# D-291 試用：部署版 cf294370a 上重現 `plugin details` 對本機安裝外掛的 `Path: default` → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26
**Task:** 持續試用。D-291（PM 2026-12-26 登錄，Pending）：`ommd plugin details <名稱>` 對本機安裝外掛顯示 `Path: default` 與 `Plugin path 'default' does not exist`。本次只做重現，確認缺陷在部署版是否仍存在。
**性質：試用（重現）。** 只跑已部署的執行檔，不改任何程式碼、不 commit、不 push、不開 PR、不改 backlog、不通知 lead／platform。成果不進系統。
**部署版：** cf294370a（`ommd --version` 應顯示 `0.0.0-main.gcf294370a`）。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-291-trial-swe-ommd`（分支 `D-291-trial-swe-ommd`，基準 4207dd7ad，已建好）。
**沙盒：** `/home/ubuntu/Workspace/ommd-sandbox/d291-trial`。`home/` 內已有一個本機安裝的外掛 `demo`（D-266 試用安裝）。產物都放這裡，不放 /tmp，不放 worktree 內。不要改 `home/`。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行，貼真實輸出；寫在回覆裡不算執行。
- 不跑 cargo、不 build、不 git stash／fetch／push、不改 worktree 內任何檔案。
- 每條 ommd 指令前設 `HOME=/home/ubuntu/Workspace/ommd-sandbox/d291-trial/home`，並加 `timeout 60`，接 `</dev/null`。
- 結束碼一律用 `set -o pipefail` 後取得，或不經管線：先把 ommd 輸出存到檔案，再用 `echo "exit=$?"` 緊接在 ommd 命令之後。不要用 `| head ...; echo exit=$?` 的寫法（那取到的是管線最後一段）。
- 輸出用 `cat -v` 呈現，不要把含控制字元的原文直接印到終端機。
- 不要用 Read tool 開 usage.md。所有路徑用完整絕對路徑。

## 步驟 1：確認執行檔版本
Bash：`timeout 20 ommd --version </dev/null 2>&1 | head -1`
應為 `0.0.0-main.gcf294370a`。不是的話在 Reply 寫明實際版本，然後停止。

## 步驟 2：確認外掛已安裝
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d291-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d291-trial/home timeout 60 ommd plugin list </dev/null > out-list.txt 2>&1; echo "exit=$?"; cat -v out-list.txt`
應看到 `demo`。

## 步驟 3：執行 plugin details，存檔並檢視
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d291-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d291-trial/home timeout 60 ommd plugin details demo </dev/null > out-details.txt 2>&1; echo "exit=$?"; cat -v out-details.txt`
檢查：`Path:` 那一行的值。若為 `default`，且出現 `Plugin path 'default' does not exist`，即重現 D-291。

## 步驟 4：找出外掛實際安裝路徑（用來對照）
Bash：`find /home/ubuntu/Workspace/ommd-sandbox/d291-trial/home -name plugin.json -path "*demo*" 2>/dev/null | head -5`
預期能找到 `demo` 的 `.claude-plugin/plugin.json`（安裝後的副本）。只列路徑，不要改它。貼原始輸出。

## 步驟 5：統計與結論
Bash：`grep -c "Path: default" /home/ubuntu/Workspace/ommd-sandbox/d291-trial/out-details.txt; grep -c "does not exist" /home/ubuntu/Workspace/ommd-sandbox/d291-trial/out-details.txt`
貼原始輸出。

## 步驟 6：確認 worktree 乾淨
Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-291-trial-swe-ommd status --short`
必須沒有輸出。

## 步驟 7：寫入 Reply
用 Edit tool 把本檔最後一行 `REPLY-PENDING` 換成下列內容（照實填）：
- 步驟 1 版本原始輸出
- 步驟 2、3 的 exit code 與 cat -v 原文（details 完整貼出）
- 步驟 3 的 Path 值，是否出現 `does not exist`
- 步驟 4 的安裝副本路徑
- 步驟 5 統計原始輸出
- 步驟 6 worktree 狀態
- 結論：D-291 在 cf294370a 上「仍存在／已不存在」
- 「未跑 cargo test、未改程式碼、成果不進系統」

## Reply
（OMMD-WATCH 代寫：swe-ommd 已在 pane 完成所有步驟並給出結論，但沒有把內容寫入本檔。以下依其畫面報告與原始輸出整理。）

- 步驟 1：版本 `0.0.0-main.gcf294370a`，符合預期。
- 步驟 2：`plugin list` exit=0，列出 `demo (v1.0.0\u{1b}[2J) [enabled] source=default`。
- 步驟 3：`plugin details demo` exit=1，輸出含 `Path: default` 與 `✗ Plugin path 'default' does not exist`。
- 步驟 4：沙盒 HOME 內沒有 `demo` 的安裝副本；`registry.json` 把 `demo` 的 path 記為 `/home/ubuntu/Workspace/ommd-sandbox/d266-trial/src/demo`（D-266 試用時的來源目錄，因監看端複製 HOME 而帶過來）。這一點不影響重現結論：details 顯示的是 `source` 標籤 `default`，不是實際路徑。
- 步驟 5：`Path: default` 計 1、`does not exist` 計 1。
- 步驟 6：worktree 乾淨（exit=0，無輸出）。
- 結論：D-291 在 cf294370a 上「仍存在」。
- 未跑 cargo test、未改程式碼、成果不進系統。
