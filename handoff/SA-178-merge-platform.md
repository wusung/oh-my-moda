**Task ID:** SA-178
**PR:** #1219 https://github.com/wusung/oh-my-moda/pull/1219
**分支：** SA-178-swe-20262993
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262993
**Head：** 7f97257d8cbc6389d3d66ed1411d9c902359c33a
**標題：** SA-178 seg2a：單一記憶目錄解析與 memory path/list/--bare（修正 merge-guard FAIL）
**開立：** task_pr.py 2027-01-02 00:24:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-178

## 分支
SA-178-swe-20262993

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262993

## 派件單
handoff/SA-178-seg2a-lead.md（絕對路徑：/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262993/handoff/SA-178-seg2a-lead.md）

## commits（main..HEAD，皆為 seg2a 修 + merge-guard 修正）
7f97257d8c SA-178: 修正 PR #1219 merge-guard FAIL，還原 handoff/ 目錄至 merge-base
1af41b2e37 Merge branch 'main' into SA-178-swe-20262993
edd2e5e61c SA-178 seg2a：與 main 合併解決衝突（handoff/SA-178-seg2a-lead.md、tests/it/main.rs）
f377d55985 SA-178 seg2a：修復 symlink 讀寫拒絕測試使用合法記憶名稱
fce6fb7919 SA-178 seg2a：修復 symlink read/write 預期失敗的斷言
1ff8baf9f9 SA-178 seg2a：修復 symlink_outside_memory_dir_rejected 測試逾時
781c1b682c SA-178 seg2a：修復 4 個整合測試的執行時期失敗
999ad7fe48 SA-178 seg2a：修復測試中臨時值被提前釋放的編譯錯誤（E0716）
93472e8703 SA-178 seg2a：修復 commands/memory.rs 移動語義與測試 Path.len 編譯錯誤
525c47d6f4 SA-178 seg2a：修復測試檔案中 &String 與 &str 陣列型別錯誤
c140e749c5 SA-178 seg2a：再修 block_gate as_deref 與 memory_dir DirBuilderExt 編譯錯誤
be053bc1e8 SA-178 seg2a：修復 block_gate 與 memory_dir 編譯錯誤
679e40d1c7 SA-178 seg2a：記錄 seg2a 實作完成與測試步驟
c56e7a5ccd SA-178 seg2a：單一記憶目錄解析與 memory path/list/--bare

## 本次修正與原因
- merge-guard FAIL：PR #1219 頭 commit 帶入 handoff/SA-178-seg2a-lead.md（Reply 區「seg2a 實作完成」段落，+9 行）。交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步。已以 `git checkout 454d0303d4 -- <檔案>` 將 handoff/ 所有異動還原至 merge-base 454d0303d4，使 PR 內 handoff/ 無差異；另補寫 swe-20263006 筆記（結果／根因／教訓），與修正同一個 commit 7f97257d8c。
- CI FAIL `sa376_mtls::endpoint_refuses_without_a_client_certificate` 屬 SA-377，非本任務範圍，不實作（範圍規則第 7 點：不修屬其他任務的問題）。
- 與 main 已合併解決衝突（merge commit 1af41b2e37，不 rebase；step 13）。

## 驗收條件（seg2a）
1. resolve_memory_dir 統一解析記憶目錄，優先序：`--project` > `OMMD_MEMORY_DIR`（含 `OMD_` 舊名）> `<HOME>/.claude/projects/<key>/memory`；新建目錄 0o700、既有目錄權限不變。
2. 符號連結連出記憶目錄外者：讀寫拒絕、帶入略過並寫 stderr 警告；目錄內連結可用。
3. 專案鍵：≤200 原樣；>200 取前 200 + `-` + base36 雜湊（i32 wrapping h*31+c，i32::MIN 尾碼 zik0zk）；`--project` 不截斷不雜湊。
4. 舊/新鍵回退：新目錄有 .md 用新的；否則舊目錄有 .md 用舊的並警告；兩者皆無用新的；兩邊都有用新的仍警告舊路徑；不搬移、不改名、不刪。
5. `--bare` 停止自動擷取（!self.bare && !self.settings.bare）。
6. `memory path` 印絕對路徑、不建目錄；`memory list` 不建目錄、stderr 印 `(auto memory: on|off)`。
7. purge 孤立目錄偵測同時檢查舊鍵與新鍵。
8. module_lint 通過（MODULE-LINT OK 1688）；main.rs/lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、src/ inline tests ≤30 行。

## 測試結果
- seg2a 整合測試 19 個：之前於 GitHub QUICK PASS（run 53156679255，19 passed, 0 failed）。本輪僅還原交接單目錄與補筆記，未動 Rust 程式碼，測試集不變。

本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
