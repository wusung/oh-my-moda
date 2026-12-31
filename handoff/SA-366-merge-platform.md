**Task ID:** SA-366
**PR:** #1097 https://github.com/wusung/oh-my-moda/pull/1097
**分支：** SA-366-swe-20262771
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771
**Head：** bc373ee530d48deb97e10a1667ec93bc0937e6ff
**標題：** 互動模式 /login、/logout 支援 ChatGPT
**開立：** task_pr.py 2026-12-31 19:00:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-366
分支：SA-366-swe-20262771
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-swe-20262771.md

git log --oneline main..HEAD：
bc373ee53 SA-366: 帳號選單不回顯，終端還原的測試改用未執行過的終端比較
bd4ee6e42 SA-366: 改寫會話登入測試，還原筆記並更正使用說明的位置
a12c21fde SA-366: 修正 sa366_session_login 回傳型別
82aaa945c SA-366: 修正 sa366_session_login 編譯錯誤
609f3b7cd SA-366: /login、/logout 的 ChatGPT 測試與文件
cb2ee205f SA-366: 修正 auth login 的 ChatGPT 入口與選單
28bf1b666 SA-366: 修正 auth login 的 ChatGPT 入口與選單
9c17773dd SA-366: 修正 auth login 的 ChatGPT 入口與選單
fc8410f07 SA-366: 互動模式 /login、/logout 支援 ChatGPT
477a5e6e7 Merge branch 'SA-366-swe-20262765' into SA-366-swe-20262771
81e54c54e Merge branch 'main' into SA-366-swe-20262765
df8eeb74a Merge branch 'SA-366-swe-20262757' into SA-366-swe-20262765
2d0d63a66 SA-366: 重寫 ChatGPT auth 子命令與測試，補文件筆記
b774e7f80 SA-366：Commit 2 加 ChatGPT auth 子命令（login/logout/status）
21cff803f Merge branch 'main' into SA-366-swe-20262757
0e6ec30a9 [SA-366] 修正登入程式庫與單元測試（Commit 1）
2a4eea10e SA-366：chatgpt 互動登入模組（login.rs）與帳號切換（activate）
5b809786b Merge branch 'SA-366-swe-20262757' into SA-366-swe-20262765
4ff149399 Merge branch 'main' into SA-366-swe-20262757
0104affb5 SA-366: 開發筆記
b8274c68e SA-366: 修正 token 更新、登出與回呼，並讓全部測試實際執行
715872d95 SA-366: ChatGPT 登入的換取、更新與撤銷 token 及本機回呼
c4c3f99cc SA-366: ChatGPT 登入的授權網址、ID token 驗證與帳號保存

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/auth/chatgpt/（accounts, authorize, callback, endpoints, id_token, login, mod, refresh, sign_in, sign_out, test_server + tests）：第 2 張（2a）ChatGPT 登入程式庫，PKCE S256、loopback 回呼、ID token 驗證、token 換取/更新/撤銷、帳號保存。
- crates/oh-my-moda-agent/src/slash_commands/login.rs：新增 CHATGPT、Outcome 列舉、PROVIDERS 清單，select_provider 顯示 Continue with ChatGPT，選 ChatGPT 時回 Outcome::ChatGpt 不詢問金鑰。
- crates/oh-my-moda-agent/src/slash_commands/logout.rs：抽出 pub fn remove(provider)。
- crates/oh-my-moda-agent/src/slash_commands.rs："/login" 分支處理 Outcome::ChatGpt，回 "請在終端機執行：ommd auth login --provider chatgpt"。
- crates/oh-my-moda-cli/src/commands/auth/chatgpt.rs：新增 Finished，login 回傳 Result<Finished>，sign_in 回傳 Result<Option<Account>>，choose 改用 SecretPrompt，無 process::exit。
- crates/oh-my-moda-cli/src/commands/auth/login.rs：新增 chatgpt_login(refused, email) 共用函式，secret_input::read 回 None 代表 ChatGPT。
- crates/oh-my-moda-cli/src/commands/auth/login/secret_input.rs：read 回傳 Option<(String, String, SecretPrompt)>，None 代表 ChatGPT。
- crates/oh-my-moda-cli/src/interactive/auth_command.rs：新檔，互動 /login、/logout。
- crates/oh-my-moda-cli/src/interactive.rs：登記 mod auth_command，handle_input_line 加 auth_command::command 分支。
- crates/oh-my-moda-cli/tests/it/sa366_session_login.rs：新端到端測試，6 個場景。
- crates/oh-my-moda-cli/tests/it/sa366_auth_chatgpt.rs：save/saved/TOKEN/EMAIL/DENIED/WRONG_STATE 改成 pub(crate) 供新檔沿用。
- crates/oh-my-moda-cli/tests/it/main.rs：登記 mod sa366_session_login。
- docs/usage.md：補 /login、/logout ChatGPT 與互動模式說明。
- docs/notes/swe/SA-366.md：追加第 2 張之二（2b）設計與檔案位置。

驗收條件：
- quick_test.py check oh-my-moda-agent：PASS
- quick_test.py check oh-my-moda-cli：PASS
- module_lint.py：MODULE-LINT OK
- quick_test.py test oh-my-moda-cli sa366_：PASS，18 項
