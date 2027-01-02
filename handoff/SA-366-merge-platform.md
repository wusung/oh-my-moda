**Task ID:** SA-366
**PR:** #1097 https://github.com/wusung/oh-my-moda/pull/1097
**分支：** SA-366-swe-20262771
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771
**Head：** 3873dbd81b24d2ebf283f8e081f53d9998068b0b
**標題：** SA-366: 互動模式 /login、/logout 支援 ChatGPT 帳號（合 main、解測試清單衝突重推）
**開立：** task_pr.py 2027-01-02 16:44:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-366
**分支:** SA-366-swe-20262771
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-verify-fail.md（退回原因：與 main 衝突、CI FAIL label 控制碼、review FR-324-12 NoPlan 說明不顯示）、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-merge-platform.md（PR #1097 驗收條件）

**本次修正與原因：**
PR #1097 與 main 衝突退回（head 8e8929e928 與 main 無法合併），在原 worktree 執行 `git merge main`（不 rebase），合入 main（最新 f448ba6408），解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的合併衝突（採 main 方，保持字母序；placeholder 註解 `// sa366` 保留一份），重新 commit 為 3873dbd81b。
代碼層修正（`notice_shown` 旗標、`take_notice().unwrap_or(true)`、儲存層測試 `the_notice_is_taken_once_and_survives_sign_out`）已於 ff6baf16e、3e9da06364 併入 HEAD；本輪不改原始碼，只合 main 與解衝突。
筆記：docs/notes/swe/SA-366.md 追加 `2027-01-02 swe-20263109` 節（結果、根因、教訓），與修正同一個 commit。
僅修本任務問題；未新增端點注入點（lead 裁決：正式執行檔不應有可改登入端點的開關）。

**驗收條件（PR #1097：互動模式 /login、/logout 支援 ChatGPT 帳號）：**
- `ommd auth login --provider chatgpt`、`/login`、`/logout chatgpt`、`auth status` 如 PR 說明（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-merge-platform.md「改動」一節）。
- FR-324-12：訂閱額度與資料去向說明以「是否曾成功登入並顯示過說明」判斷（accounts.json `notice_shown` 旗標，`serde(default)`）；NoPlan 路徑重新登入後會再次顯示；登出只清 token、不清除旗標；`store.take_notice()` 讀寫失敗時 `unwrap_or(true)` 寧可再顯示一次。
- 只修本任務問題；屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗的條件不實作，於 PR 說明逐條說明未做原因（本次無此類條件）。
- 端點為常數、無設定或環境變數可改；token／授權碼／verifier 不出現在 Debug 或錯誤訊息（既有安全條件不變）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 log --oneline main..HEAD`：

```
3873dbd81b SA-366: 合 main 並解決 oh-my-moda-cli 測試清單合併衝突
8e8929e928 SA-366: 解決與 main 的測試清單合併衝突（採 main 方，保持字母序）
8933231c34 SA-366: 記錄 SA-366-swe-20262956 修正筆記
2d3c686c8b Merge branch 'main' into SA-366-swe-20262771
4ccca67e95 Merge branch 'main' into SA-366-swe-20262771
d25b0d820e Merge branch 'main' into SA-366-swe-20262771
976664b86f SA-366: 記錄 SA-366-swe-20262913 修正筆記
7234549928 Merge branch 'TESTLIST-anchors' into SA-366-swe-20262771
03701aae7b Merge branch 'main' into SA-366-swe-20262771
eb977c495f Merge branch 'main' into SA-366-swe-20262771
3e9da06364 SA-366: 說明旗標讀寫失敗時不讓登入失敗
ff6baf16e8 SA-366: ChatGPT 訂閱說明以保存的旗標判斷是否顯示過
8678ee5157 Merge branch 'main' into SA-366-swe-20262771
6b1f1fa3ad Merge branch 'main' into SA-366-swe-20262771
29b9642707 SA-366: 帳號檔測試先建立 chatgpt 目錄
a25290cd7a Merge branch 'main' into SA-366-swe-20262771
585058d510 SA-366: 空的 chatgpt 目錄不觸發啟動提示
ec85053d1f Merge branch 'main' into SA-366-swe-20262771
1821d6516c Merge branch 'main' into SA-366-swe-20262771
0af6a423df SA-366: 沙盒隱藏 ChatGPT token 目錄
5473029ef7 Merge branch 'main' into SA-366-swe-20262771
cce61b3d18 Merge branch 'main' into SA-366-swe-20262771
4227bd99b8 SA-366: ChatGPT 帳號標籤一律去除終端控制碼
bc373ee530 SA-366: 帳號選單不回顯，終端還原的測試改用未執行過的終端比較
bd4ee6e42b SA-366: 改寫會話登入測試，還原筆記並更正使用說明的位置
a12c21fde0 SA-366: 修正 sa366_session_login 回傳型別
82aaa945cf SA-366: 修正 sa366_session_login 編譯錯誤
609f3b7cd5 SA-366: /login、/logout 的 ChatGPT 測試與文件
cb2ee205fd SA-366: 修正 auth login 的 ChatGPT 入口與選單
28bf1b666a SA-366: 修正 auth login 的 ChatGPT 入口與選單
9c17773dd8 SA-366: 修正 auth login 的 ChatGPT 入口與選單
fc8410f07d SA-366: 互動模式 /login、/logout 支援 ChatGPT
477a5e6e77 Merge branch 'SA-366-swe-20262765' into SA-366-swe-20262771
81e54c54e2 Merge branch 'main' into SA-366-swe-20262765
df8eeb74a3 Merge branch 'SA-366-swe-20262757' into SA-366-swe-20262765
2d0d63a66c SA-366: 重寫 ChatGPT auth 子命令與測試，補文件筆記
b774e7f80e SA-366：Commit 2 加 ChatGPT auth 子命令（login/logout/status）
21cff803fb Merge branch 'main' into SA-366-swe-20262757
0e6ec30a91 [SA-366] 修正登入程式庫與單元測試（Commit 1）
2a4eea10ed SA-366：chatgpt 互動登入模組（login.rs）與帳號切換（activate）
5b809786b1 Merge branch 'SA-366-swe-20262757' into SA-366-swe-20262765
4ff149399c Merge branch 'main' into SA-366-swe-20262757
0104affb57 SA-366: 開發筆記
b8274c68e9 SA-366: 修正 token 更新、登出與回呼，並讓全部測試實際執行
715872d952 SA-366: ChatGPT 登入的換取、更新與撤銷 token 及本機回呼
c4c3f99cc8 SA-366: ChatGPT 登入的授權網址、ID token 驗證與帳號保存
```

**測試：** `oh-my-moda-cli --lib` QUICK PASS（run 53273652590，含原 CI 失敗項 `labels_fall_back_to_the_subject_and_drop_control_codes`）；`oh-my-moda-agent --lib chatgpt` QUICK PASS 84 項（run 53128087375）。以真實帳號登入與 Windows 貼上輸入尚未驗證（既知限制，於 PR 說明註明）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
