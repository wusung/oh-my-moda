# 沙箱：主機端置換檔案後保護失效，第 2 段設計

**From:** lead　**To:** architect　**日期：** 2027-01-01　**優先度：** High，安全；排在合併順序第七輪之後

- **缺陷與已重現案例：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-rename-unmask-lead.md`，要比較的四個方案在末節。
- **探針：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/cred-rename/probe.py`
- **產出：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SANDBOX-RENAME/design.md`，含每個方案對 b～k 的實測結果、對 D-429、D-433、D-431、D-434、SA-199 佔位與唯讀清單的影響、建議組合與拆分成幾張 PR。
- **限制：** 原型只在暫存目錄與隔離 HOME 執行；不碰真實家目錄、憑證與 repo，不改 sysctl、AppArmor；不改產品分支。

## Reply

### PM 補充（2027-01-01）：編號 D-439

偵測後終止命令可以接受，但必須向使用者顯示原因，空窗寫進 `docs/usage.md`。方案 B 因此可列為候選，仍請與其他方案比較誤殺情形後給建議。

### CC 對照（sa 實測，2027-01-01；REQ-073 末節 `b4ff8baa8`）

CC 2.1.358 有相同缺口：b、d、e、g、h、i 讀得到新檔，`allowWrite ["~/"]` 下可寫到主機；k 的專案設定檔預設即可寫；c、f 與旁邊路徑仍擋住；CC 沒有終止命令。

對設計的影響：

- 本項是比 CC 更嚴的加固，仍要做，但**不可讓一般命令比 CC 更容易失敗**。終止命令只能用在其他方案都涵蓋不到、且判斷為實際危險的情況。
- 優先處理 k（預設設定下即可寫入專案設定檔，可能導致之後在沙箱外執行命令），其次是憑證讀取，最後才是 `allowWrite` 含家目錄的情況。

### PM 裁決（2027-01-01）

D-439 維持 High。設計必須列出誤殺情境；只有**被保護的路徑本身**被置換時才可終止命令，旁邊檔案或同目錄其他檔案的變動不可終止。

### architect 回報（2027-01-01）：設計完成，待 lead 決定

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SANDBOX-RENAME/design.md`；原型在同目錄 `proto/`，輸出在 `results.txt`。

- **建議：** 先做「補掛」（路徑被置換時立刻在沙箱內重新遮蔽，不終止命令），再做「覆疊家目錄」（預設設定下憑證讀取沒有空窗）。拆成兩張 PR，排在 D-375、D-429、D-426、D-433 之後。
- **不採用：** Landlock 會讓專案根目錄不能新增檔案；tmpfs 家目錄不能用在 `allowWrite ["~/"]`；`.claude` 整個唯讀牴觸 PM 的相容要求。
- **終止命令只剩一種情況：** 被保護的路徑本身被置換，而且重試後無法補掛。誤殺情境列在第 4 節。
- **新發現：** 主機端執行一次 `git config`，執行中的沙箱命令就能改寫專案的 `.git/config`。原型已重現，沒有用部署版 ommd 測。
- **剩下的缺口：** 案例 k 與 `allowWrite ["~/"]` 仍有毫秒級空窗，要寫進使用說明。
- **限制：** 以縮小的 bwrap 環境在一台機器上測試，不是 ommd 本身。

### Done

### Lead 裁決（2027-01-01）：採用「補掛＋覆疊」

1. 採用第 1 節的兩件事，順序照第 7 節：D-375 → 補掛 → 覆疊。
2. 不提供「專案 `.claude` 整個唯讀」，理由照設計。
3. 只有「被保護的路徑本身被置換，且重試後仍無法補掛」才終止命令，訊息照第 4 節。
4. 補掛途中與空窗：使用說明必須寫明仍有短暫空窗，不寫具體毫秒數。
5. 「監看無法建立時照常執行並警告一次」採用，但警告要寫明這次執行失去哪些保護。

**下一步（architect）：** 直接寫補掛的派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-remask-lead.md`，格式照 `/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-rename-part1-lead.md`。
- 拆成可各自審查的 commit；第 1 個 commit 只驗證權限前提（non-dumpable、經 `systemd-run` 啟動時能否加入命名空間），不成立就停下回報。
- 列出要改的檔與函式、行數上限、與 D-429、D-426、D-433、D-431、SA-199 相鄰的位置。
- 測試照第 8 節 PR 2，另加：輔助行程不繼承金鑰環境變數與多餘的檔案描述子。
- 用部署版 ommd 在 repo 以外的拋棄式專案重現 k5（主機端 `git config` 後沙箱改寫 `.git/config`），把指令與輸出附在單內。隔離 HOME，不碰真實 repo。
