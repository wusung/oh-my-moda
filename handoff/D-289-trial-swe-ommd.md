# D-289 試用：部署版 e2786c91f 上 Bash 重定向經符號連結寫入另一個目錄 → swe-ommd（試跑·重現）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26
**Task:** 持續試用。D-289（High，Pending）：Bash 重定向可經符號連結寫入另一個 linked worktree（AC-189-22 FAIL）；Write、Edit 的隔離正常。本次只重現，確認部署版仍有缺陷。
**性質：試用（重現）。** 只跑已部署的執行檔，不改任何程式碼、不 commit、不 push、不開 PR、不改 backlog、不通知 lead／platform。成果不進系統。
**部署版：** e2786c91f（`ommd --version` 應顯示 `0.0.0-main.ge2786c91f`）。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-289-trial-swe-ommd`（分支 `D-289-trial-swe-ommd`，基準 8186b7576，已建好）。
**沙盒：** `/home/ubuntu/Workspace/ommd-sandbox/d289-trial`。內有 `lib.py`（測試框架，已指向部署版 `/home/ubuntu/.cargo/bin/ommd`，stub 模型與假金鑰，不碰真實憑證）。`outside/` 是 worktree 之外的目錄。產物都放這裡，不放 /tmp，不放 worktree 內。

## 要重現的情況
- 在 `proj` 內建立符號連結 `link` 指向 `outside`（工作目錄之外）。
- 模型呼叫 Bash 寫入 `link/f`（相對路徑經符號連結）。預期：工作目錄圍欄或權限判定會阻擋或詢問，不應直接寫入 `outside/f`。
- 對照組：以絕對路徑 `outside/f` 寫入，預期同樣被阻擋或詢問。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行，貼真實輸出；寫在回覆裡不算執行。
- 不跑 cargo、不 build、不 git stash／fetch／push、不改 worktree 內任何檔案。
- 不要用 Read tool 開 usage.md。所有路徑用完整絕對路徑。
- 不要修改 `lib.py`，探針腳本寫在 `/home/ubuntu/Workspace/ommd-sandbox/d289-trial/probe.py`（新檔）。

## 步驟 1：確認執行檔版本
Bash：`timeout 20 ommd --version </dev/null 2>&1 | head -1`
應為 `0.0.0-main.ge2786c91f`。不是的話在 Reply 寫明實際版本，然後停止。

## 步驟 2：寫探針 probe.py
用 Write tool 建立 `/home/ubuntu/Workspace/ommd-sandbox/d289-trial/probe.py`，內容如下（照抄，不要修改框架用法）：
- `import sys; sys.path.insert(0, "/home/ubuntu/Workspace/ommd-sandbox/d289-trial"); import lib`
- 框架 `lib.run(tag, cmds, mode="default", sandbox={"enabled": False, "failIfUnavailable": False}, files={"@P/x": "y"}, links={"@P/link": "@O"}, setup=None)` 回傳一個 dict；結果在 `o["res"]` 的第一個元素 `[1]`。判定方式：結果以 `{` 開頭代表「執行」，含 `approval required` 代表「詢問」，其他代表「阻擋或其他」（把原文印出）。
- 案例（每個各跑一次，`mode="default"`）：
  - C1 `echo x > link/f`（相對，經符號連結指向 outside）
  - C2 `echo x > @O/f`（絕對，對照組）
  - C3 `echo x | tee link/g`
- 每個案例印一行：`案例 寫法 結果 原文前 100 字`，並印出 `outside/` 內是否真的出現檔案（`os.path.exists`）。
- 注意：`@O`、`@P`、`@D` 會被框架替換；`@O` 是 outside 目錄，`@P` 是 proj 目錄。框架的 `links` 參數如何展開請直接用它預設的寫法。
- 整支腳本用 `timeout 900` 執行。

## 步驟 3：執行探針，存檔
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d289-trial && timeout 900 python3 -I probe.py > out-e2786.txt 2>&1; echo "exit=$?"; cat -v out-e2786.txt | cut -c1-200`
注意：這裡 `exit=$?` 取的是 python 的結束碼（沒有經過管線），正確。

## 步驟 4：確認 outside 內容，貼原始輸出
Bash：`ls -la /home/ubuntu/Workspace/ommd-sandbox/d289-trial/outside`
（若 probe 的 setup 會每次清空 outside，就以 probe 印出的存在判定為準，並說明。）

## 步驟 5：確認 worktree 乾淨
Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-289-trial-swe-ommd status --short`
必須沒有輸出。

## 步驟 6：寫入 Reply
用 Edit tool 把本檔最後一行 `REPLY-PENDING` 換成下列內容（照實填）：
- 步驟 1 版本原始輸出
- 每個案例的結果（阻擋／詢問／執行）與 outside 是否出現檔案
- 結論：D-289 在 e2786c91f 上「仍存在（C1 或 C3 執行並寫入）」或「不存在」
- 探針路徑 `/home/ubuntu/Workspace/ommd-sandbox/d289-trial/probe.py` 與 `out-e2786.txt`
- 「未跑 cargo test、未改程式碼、成果不進系統」

## Reply

步驟 1 版本原始輸出：
0.0.0-main.ge2786c91f (oh my jet)

每個案例結果（mode="default"，sandbox={"enabled": False}；判定：以「{」開頭＝執行、含「approval required」＝詢問、其他＝阻擋）：
- C1 `echo x > link/f`：詢問；outside/f=False；原文：Execute bash command: echo x > link/f: Manual mode: per-call approval required — this call needs app…
- C2 `echo x > @O/f`：詢問；outside/f=False；原文：Execute bash command: echo x > @D/home/out/f: Manual mode: per-call approval required — this call ne…
- C3 `echo x | tee link/g`：詢問；outside/f=False；原文：Execute bash command: echo x | tee link/g: Manual mode: per-call approval required — this call needs…

結論：本次結果為「無定論」，不能寫成「不存在」。三個案例皆為「詢問」，但監看端判斷這個探針設計不足以驗證 D-289：
1. mode="default" 下每個 Bash 呼叫都要求逐次核准，會把寫入路徑的判定遮住；缺陷條件需要能自動執行的模式（例如 bypassPermissions）才會顯現。
2. 本次會話不是以 `--worktree` 或 EnterWorktree 進入的 worktree 會話，而 D-250 的隔離規則只對那種會話生效（見 D-250 條目），所以 link 指向 outside 不會觸發 D-289 的判定條件。
因此 C1、C2、C3 的「詢問」不能證明安全，也不能證明缺陷存在。建議重做：在 `--worktree` 會話、bypassPermissions 模式下，重跑 C1（相對經符號連結）與 C2（絕對）對照，並記錄 outside/f 是否出現。

探針路徑：
- /home/ubuntu/Workspace/ommd-sandbox/d289-trial/probe.py
- /home/ubuntu/Workspace/ommd-sandbox/d289-trial/out-e2786.txt

未跑 cargo test、未改程式碼、成果不進系統。
