**Task ID:** SA-322
**PR:** #1023 https://github.com/wusung/oh-my-moda/pull/1023
**分支：** SA-322-swe-20262677
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-20262677
**Head：** b4ed2cd2902b6eefcd92d9ead7bcc20fd537b9ed
**標題：** 單一斜線規則的起點依設定來源決定，並支援 ! 例外
**開立：** task_pr.py 2026-12-30 08:10:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-322，REQ-298 FR-298-08、09、12，AC-298-40～44）

單一斜線與 `!` 開頭的檔案路徑規則，現在與 Claude Code 相同。

- `Read(/src/**)` 的起點由規則所在的設定檔決定：專案、local、managed 與命令列為啟動目錄；使用者層與 `--settings` 為該設定檔所在目錄。
- `Read(!ok.txt)` 排除同一個設定檔、同一個清單中排在前面的相對規則。
- 疑似絕對路徑的規則會在啟動時警告，內容含實際起點與 `//` 寫法。deny、ask 仍擋該絕對路徑。

## 不相容變更（需列入 v0.12.0 changelog）

- allow `Edit(/home/u/p/**)` 不再放行該絕對路徑，請改用 `Edit(//home/u/p/**)`。
- 專案內有同名目錄時（例 `etc/`），專案層與 local 層的 deny `Read(/etc/**)` 只擋專案內的目錄，也不警告。要擋系統目錄請用 `Read(//etc/**)`。managed 與命令列的 deny、ask 兩邊都擋，並警告。
- `Read(!x)` 以前不生效並警告，現在會重新開放檔案。

## 做法

- `path_rules/sources.rs`：載入設定時記下每個設定檔的規則與順序，並判定一次是否疑似絕對路徑。合併後的清單不變，是否生效仍以它為準，因此未受信任專案的 allow 不會經由來源記錄生效。
- `path_rules/uses.rs`：依來源決定起點與例外。檔案工具、搜尋、Bash 與 `@` 提及共用。
- `path_rules/matcher/exceptions.rs`：照 gitignore 逐層判定例外。
- 沒有來源記錄的規則（例如會話中同意的規則）以啟動目錄為起點；deny、ask 同時擋絕對路徑。

## 規格未寫明、由實作決定的部分

- `--settings '<JSON>'` 沒有自己的目錄，起點為啟動目錄，並採用命令列的判準。
- `Read` 的例外不影響 `Edit` 規則，反之亦然。
- 疑似的 deny、ask 除了比對文字，也比對絕對路徑實際指向的位置，維持 AC-298-32 的結果。
- allow 的例外取較窄的一邊：被排除目錄內的檔案都不放行。

## 限制

- Grep、Glob 遇到 `Read(secrets/**)` 加 `Read(!secrets/ok.txt)` 時會略過整個 `secrets`，直接讀取 `secrets/ok.txt` 則可以。
- 會話中新增 deny、ask 的案例不適用：`/permissions` 只寫設定檔，下次啟動才生效。

## 測試（GitHub Actions）

- 單元測試：`sources`（起點、判準、只判定一次）、`uses`（例外，並核對單檔判定、Bash 與搜尋的結果一致）。
- 端到端 `sa322_`：AC-298-40～43。
- 既有測試依新規格更新：單一斜線的 allow 不再是絕對路徑；代表「看不懂的規則」的 `Read(!x)` 改為 `Read(!../x)`。
- 全部在最終 commit `b4ed2cd29` 上通過：`sa322_` 兩次（10 項）、config 單元 1163 項與整合 127 項、agent 單元 1311 項與整合 290 項、cli 整套 2858 項。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1023 21987577bb7ce0252b294cd040d72839a275d5dd（pr_merge.py）
