**Task ID:** D-235（AC-189-22；FR-189-19、FR-189-22/23，D-028、D-034、D-250）
**來源：** 驗收實測 D-235（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-235.md`）：#22 FAIL；#19e0 字面不符，屬 PM／sa 判定，不在本單
**Triage 日期：** 2026-12-26
**Backlog 狀態：** D-235 為 Deployed（PR #752，d876679b6）。本次為部署後的安全缺陷，PM 需改回 In Progress 或登錄新 defect（見派工）。

## 判定

**需修。** 分類：實作缺陷（安全：worktree 寫入隔離可由 bash 重定向繞過）。優先度：High（與 D-235 原安全任務同類）。

## 根因（程式碼讀取，未實跑）

1. Write、Edit 的隔離正常：`crates/oh-my-moda-agent/src/tool/worktree_access.rs` `deny_message()`（約 `:197`）對 `write`／`edit` 取 `path` 參數，`location::destination()` 解析符號連結後判斷，QA 紀錄一致。
2. Bash 不走同一條路。`tool_main_path()`（約 `:134`）對 `bash` 只取**第一個**絕對路徑或 `~` 開頭的 token；沒有時改用**整個命令字串**當路徑。
3. 相對目標（QA 的 `echo x > <l_rel>`）：沒有絕對 token，路徑成為 `echo x > l_rel` 整串，相對於 cwd 解析後落在 w1 內，判定為允許。這是**已由程式碼確認**的繞過。
4. 絕對目標（QA 的 `echo x > <l_abs>`）也回 RC=0。依程式碼，第一個絕對 token 應是 `l_abs`，`denial()` 應判為其他 linked worktree。**此項程式碼讀取無法解釋**：可能是 QA 命令的寫法（例如 `>` 與路徑相連、路徑含引號或 `$` 展開）造成 token 切分與 shell 實際寫入的位置不同，或其他路徑。swe 須先實跑重現，找出實際路徑，不得只修相對路徑。
5. 結構性問題：Bash 寫入判定用字串啟發式（`is_write_command`、`tool_main_path`），無法涵蓋重定向目標（`>`、`>>`、`>|`、`2>`、`&>`、`<>`）、`tee`／`cp`／`mv` 的各個參數、子 shell、變數展開。FR-189-19 要求以最終寫入位置判斷，此設計與之不符。

## 修正方向（triage 裁定）

- **範圍：** Bash 寫入隔離改為以 shell 語法解析所有寫入目標，不再只取第一個 token。涵蓋重定向目標、`tee`、`cp`、`mv`、`rm`、`touch`、`mkdir`、`git`／`cargo` 的路徑參數，每一個目標都經 `location::destination()` 解析後判定。
- **無法判定時拒絕（fail-closed）：** 命令含無法解析的寫入目標（變數展開、命令替換、解析失敗）且會話在 linked worktree 內時，拒絕執行並說明原因。不得以「無路徑就放行」處理。
- **不改：** Write、Edit 的既有判定；D-034（自行在 worktree 內啟動的會話仍可寫主工作樹）；D-250（進入狀態下的主工作樹與 git 目錄保護）。
- **沙箱：** 沙箱啟用時 bwrap 的 allowWrite 為縱深防禦，不替代本修正；D-235 的 AC-189-22 要求在無沙箱下也被拒絕。

## 驗證（swe 必做，貼實跑輸出）

1. 先以 QA 的 #22 原始命令重現，貼出 RC 與 `w2/new.txt` 是否建立；再列出 `echo x > <連結>`、`echo x >連結`（無空白）、`echo x 2>連結`、`tee 連結`、`cp x 連結`、`mv`、`rm`、`touch`、`sh -c 'echo x > 連結'`、變數展開 `T=連結; echo x > $T` 的結果。
2. 新增單元測試（`worktree_access/tests.rs`）：每一種寫法在會話進入 w1、目標為 w2 內檔案（絕對、相對、符號連結、兩層連結）時拒絕；對照寫入 w1 內檔案允許。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 `tests/acceptance/D-235.sh`：#22 PASS，其餘 PASS 不退步。

## 派工

- verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-235-verify-fail.md`（`**分類：** 實作缺陷`）。推進器依 verify-fail 規則開 dev-N，在 D-235 原分支修。
- swe 名額滿時由推進器排隊；本單為安全缺陷，優先於其他非出版阻斷的 swe 工作。
- PM：D-235 狀態改回 In Progress 或登錄新 defect，依據本單；#19e0 的字面不符另由 PM／sa 判定。

## Reply

- 決定：需修，實作缺陷；修正方向如上。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-235-verify-fail.md`。
- 未實跑：本次未執行 `cargo` 或 `tests/acceptance/D-235.sh`。相對路徑繞過為程式碼確認；絕對路徑 RC=0 的原因程式碼讀取無法解釋，交 swe 重現後判定。
