**Task ID:** PR-716-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-093 的 PR #716（swe 分支 `SA-093-swe-20262300`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 50f0d9c76eedaf7e5cca753a31e0bc7ef275e9e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-093 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/PR.part-02.diff | 2366／495 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `50f0d9c76eedaf7e5cca753a31e0bc7ef275e9e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-716-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 50f0d9c76eedaf7e5cca753a31e0bc7ef275e9e6
**Review：** FAIL
- SA-093｜實作缺陷｜(1) `denyRead` 途中的符號連結可被命令換掉，下一個命令就讀得到；(2) `allowWrite` 路徑可被命令改成指向外部的連結，下一個命令就寫得到；(3) 管線接 `sh /dev/stdin` 會離開沙箱；(4) 測試的 `real_bwrap()` 沒有檢查 `socat`，本 head 的 CI 失敗。

以下 (1)～(3) 為讀碼結論，沒有實際執行；修正時請先寫出會失敗的測試。路徑在 `oh-my-moda/crates/`。

**(1) `denyRead` 可跨命令解除（違反 NFR-073-02）。** `oh-my-moda-agent/src/tool/sandbox/policy.rs:78` 只保留 `denyRead` 解析後的路徑；`read_only_raw`（:79、:96、:99）只含 `denyWrite` 與受保護的設定檔。`mounts.rs:46` 的 `links` 只取自 `read_only_raw`，所以 `denyRead` 途中的連結結束後不會檢查與還原。情境：`denyRead: ["secrets"]`，`<工作目錄>/secrets` 是指向 `/data/secrets` 的連結。命令一以腳本或變數組字避開文字檢查，刪除 `secrets` 並改連到別處；命令二重新解析後遮住的是新目標，`cat /data/secrets/key` 成功。建議：`denyRead` 解析前的路徑也納入 `links`。連結指向另一個可寫目錄內的連結時，中間那一層同樣沒有記錄（`denyWrite` 也是），請一併處理。現有測試的 `~/linked` 位於不可寫的家目錄，測不到這個情況。

**(2) `allowWrite` 可被用來擴大可寫範圍（違反 FR-073-02）。** `policy.rs:87-93` 每個命令都重新解析 `allowWrite`，並跟隨連結。情境：`allowWrite: ["build"]` 而 `build` 尚不存在，命令一執行 `ln -s "$HOME" build`，命令二的可寫範圍就包含整個家目錄，只剩個別受保護檔案仍唯讀。`build` 原本就是工作目錄內的連結時，換掉連結的效果相同；`a/b` 這類多層路徑可先搬走 `a` 再建連結。位於可寫目錄內的附加目錄也請檢查。建議：可寫範圍在工作階段開始時解析並固定，或拒絕經由可寫目錄內的連結指向範圍外的項目。

**(3) 管線接直譯器（FR-073-04，lead 18:05 指示第 3 項）。** `oh-my-moda-config/src/settings/sandbox/excluded/allow.rs` 的 `runs_a_file()` 只要第一個參數不是選項就放行，所以 `docker ps | sh /dev/stdin`、`| bash /dev/fd/0`、`| python3 /proc/self/fd/0` 在模式為 `*` 或另列該直譯器時會離開沙箱。條文要求管線接 shell 或直譯器一律留在沙箱。

**(4) 測試前提與產品不一致（lead 18:05 指示第 1、2 項）。** `oh-my-moda-cli/tests/sa093_sandbox_fs.rs` 的 `real_bwrap()` 只探測 `bwrap`，產品的 `availability.rs` 另要求 `socat`。依 lead 記錄，本 head 的 CI run 51302595624 有 16 項測試失敗；缺 `socat` 是推測的原因，須先重現確認。

不列為缺陷：引號外的反斜線、行末接續與 `nice -n 10` 等前綴選項留在沙箱，雖不符 AC-073-05 的補測條文，但已另立 SA-358。NFR-073-01、SA-353、SA-354、SA-336、SA-340 不在本輪範圍。checks.md 所列疑似憑證是測試用的假路徑或假值，不是真憑證。其餘改動與任務相關，沒有看到 scripts、hooks 或備份檔的改動。
