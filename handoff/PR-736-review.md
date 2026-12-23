**Task ID:** PR-736-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-225 的 PR #736（swe 分支 `D-225-swe-20262343`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1677aa83095bb6b623b4852c81dfa27497113edf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-225 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-225-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-03.diff | 3721／229 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1677aa83095bb6b623b4852c81dfa27497113edf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-736-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1677aa83095bb6b623b4852c81dfa27497113edf
**Review：** FAIL

- D-225｜實作缺陷｜`$(…)` 或 `${ …; }` 裡的引號 here-doc 內文若以反引號寫命令，之後再送到計算點，deny、ask 會漏擋。例（`⏎` 為換行）：deny `Bash(touch *)`、bypassPermissions 下的 ``x=$(cat <<'E'⏎a[`touch PWN`]⏎E⏎); ((x))``。bash 取出 `x` 的內容當算式計算，執行索引中的反引號命令；同一命令改寫成 `a[$(touch PWN)]` 則擋得到。原因：`bash_script/word.rs` 的 `every_start` 只從 `$(`、`${ ` 開始各解析一次，沒有反引號；`substitutions` 走 `expansions`，遇到外層 `$(` 就整段交給 `script`，引號 here-doc 的內文在 `heredoc_bodies` 直接略過；`restrict.rs` 的 `remember` 也只記字詞與重新導向目標，不含 here-doc 內文。三條路都看不到 `touch`，解析又回傳 `Ok`，所以 `unclear` 為 false，結果是 `Unmatched`。`restrict.rs` 的 `literal` 註解寫明「另一個命令替換內的引號與 here-doc 也是字面文字，因此每個開頭都要解析」，`D-225-swe-20262352.md` 的做法也列出反引號與 here-doc 內都要比對，實作沒有涵蓋。dash 的 `((x))` 不是算式，所以這是改用 bash 後在 dash 系統上新出現的漏擋，不符 FR-320-08 與 FR-153-29。建議：`every_start` 也從每個反引號開始解析（配對不明時多算），並在 `tests/reevaluated.rs` 的 `STORED` 加入 `$(…)`、`${ …; }` 內 here-doc 含反引號的案例，差異測試的 `stored` 也加入 `x=$(cat <<'E' …)` 這種存法。

以上由讀程式碼逐步追蹤得出，本 tab 不能執行命令，未以 bash 實測；請修正前先用真正的 bash 與 `judge` 各跑一次確認。

已核對且沒有發現問題的部分：前兩輪退回的項目（單引號索引、非命令開頭的 `名稱[…]`）已修正，三種讀法用於 deny、ask、allow、受保護路徑、檔案規則與 `excludedCommands`；shell 選用順序、1 秒逾時、環境清理、專案層變數、沙箱掛載、工具說明與 hook／`statusLine`／外掛安裝維持 `sh`，都符合 FR-320-01～07、10。沒有發現無關改動、備份檔或憑證。

不列入退回理由，可一併處理：`{touch,{1..2}}` 在 bash 會執行 `touch 1 2`，但 `protected/expand.rs` 的 `braces` 遇到 `..` 或超過 256 個字詞時整個字詞變成未知，`restrict.rs` 的 `brace_expanded` 只得到 `$`，也沒有設定 `unclear`，因此 deny 擋不到。REQ-153 對 `{a,b}` 的規定是「以原文比對」，所以不算違反條文；但本 PR 已宣稱處理 `{touch,x}`，建議展開結果未知時視為看不懂。
