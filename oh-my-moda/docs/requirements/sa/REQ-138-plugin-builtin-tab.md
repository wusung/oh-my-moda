# 功能說明
Claude Code 2.1.333 起，`/plugin` 新增 `Built-in` 分頁：列出內建 plugins（依群組、以純名稱呈現），並標示其中被組織設定鎖定為開或關的項目。本 REQ 規範 ommd `/plugin` 對應的 Built-in 分頁。

# Claude Code 行為（來源）
Claude Code 2.1.333（2026-11-30）changelog，Added 節，逐字原文（行內 code 與換行已正規化）：

> Added a
> Built-in
> tab to
> /plugin
> that lists built-in plugins by group with plain names, and shows the ones your organization’s settings lock on or off

【來源: https://code.claude.com/docs/en/changelog（2.1.333, 2026-11-30）】

補充脈絡（不改寫來源語意）：
- 來源只明示：(1) `/plugin` 新增 `Built-in` 分頁；(2) 內容為內建 plugins，依群組列出、以純名稱（plain names）呈現；(3) 被組織（organization）settings 鎖定為 on 或 off 的項目，會在分頁中顯示。
- 來源未說明：內建 plugins 的清單來源、群組的分組方式與順序、「plain names」的精確呈現、鎖定狀態的呈現方式（標籤／圖示／分組）、鎖定項目的可操作性、分頁與既有分頁的排序。這些列為開放問題，不自行發明。
- 組織層級的 plugin 控制在 ommd 尚無對應概念：REQ-125 已明確將組織層級 plugin 封鎖排除在外（「ommd 無組織概念」）。本 REQ 沿用該前提：鎖定顯示部分的語義依賴 ommd 是否引入 managed-settings／組織設定，屬開放問題；Built-in 分頁本體（列出內建 plugins、分組、純名稱）不因此前提而改變。
- 本 REQ 不涵蓋：同版 2.1.333 的 `plugin validate` `Runs` 清單（REQ-136）、mods 相關條目（REQ-114 領域）、`claude plugin list --json` 的 `requiredByOrganization` 欄位（2.1.335；與本 REQ 相關但為獨立條目，且沿用 REQ-125 的組織層級範圍切割）。
- ommd 目前沒有內建 plugins（REQ-063 的 plugin 管理面仍為未實作狀態）；本 REQ 定義的是 ommd 未來具備內建 plugins 時的分頁行為，隨外掛管理面一併實作。

# 使用者故事
作為 ommd 使用者，我希望 `/plugin` 有一個 Built-in 分頁，能看到所有內建 plugins、依群組瀏覽、以一致的名稱辨識它們，並在組織設定鎖定某些開或關時清楚看到哪些被鎖、鎖在哪一邊，而不是靠試錯去發現哪些是被組織管理的。

# 功能需求 (FR)
- FR-138-01：`/plugin` 必須提供 `Built-in` 分頁，與其餘分頁並列（分頁順序依 REQ-063／落地順序，見開放問題）。
- FR-138-02：`Built-in` 分頁必須列出所有內建 plugins；每個項目以純名稱（plain name，不含 marketplace 來源前綴、不含裝飾字元）顯示。
- FR-138-03：內建 plugins 必須依群組（group）分組呈現；分組定義、順序與顯示名稱依開放問題裁決前，實作者不得自行發明具體分組語義寫死於文件外。
- FR-138-04：若當前環境下存在被組織設定鎖定的內建 plugin（鎖 on 或鎖 off），分頁必須明確標示該項目及其鎖定方向；未鎖定者不得標示。
- FR-138-05：`Built-in` 分頁為檢視性質：不得提供 install／uninstall／update 動作（內建 plugins 不經由此分頁安裝或移除）。
- FR-138-06：ommd 無任何內建 plugin 時，`Built-in` 分頁必須顯示明確的空狀態訊息，不得報錯、不得留白、不得隱藏該分頁。
- FR-138-07：分頁內容必須即時反映當前設定狀態（切換分頁或重新開啟時重算；不得顯示過期的鎖定狀態）。

# 非功能需求
- NFR-138-01：Built-in 分頁渲染不得阻塞輸入迴圈；分組與排序為純記憶體計算，不得觸發網路或磁碟重掃。
- NFR-138-02：鎖定狀態判定不得每次按鍵重算；以設定載入時或設定變更事件時更新。
- NFR-138-03：鎖定標示只能揭露「鎖定與方向」，不得顯示組織設定的機密內容（如政策原文、金鑰）。

# 驗收條件（可測試）
- AC-138-01：fixture 定義 3 個內建 plugins、隸屬兩個群組 → `/plugin` 的 Built-in 分頁顯示兩組，各自名稱與 fixture 一致。
- AC-138-02：分頁中每個項目只顯示純名稱；不存在 marketplace 前綴或裝飾字元。
- AC-138-03：模擬組織設定鎖定一個 plugin 為 on、一個為 off → 兩者分別標示為鎖定 on／鎖定 off（措辭由實作者決定，但方向必須可區分）；未鎖定者無標示。
- AC-138-04：無內建 plugins 的乾淨 fixture → 分頁顯示明確空狀態訊息，不報錯。
- AC-138-05：Built-in 分頁不出現 install／uninstall／update 等可變更內建 plugins 的動作。
- AC-138-06：鎖定狀態變更（fixture 重寫組織設定後重開分頁）→ 標示隨之更新。

# 開放問題（待確認，不自行決定）
- ommd 的「內建 plugin」從哪裡來？內嵌清單、編譯期常數，還是將核心功能標記為 built-in？ommd 目前無內建 plugin 概念，需 lead 裁決。
- 群組的定義、順序與顯示名稱；是否沿用 REQ-063 的分類，或另立分類。
- ommd 是否／何時引入組織（managed settings）鎖定機制；若否，FR-138-04 的鎖定標示是否保留為「預留但目前恆不觸發」？（REQ-125 已將組織層級 plugin 封鎖排除在 ommd 之外，本機制需一致裁決。）
- 鎖定項目的呈現方式（標籤／圖示／獨立分組）與可操作性：鎖 on 者是否禁止停用？鎖 off 者是否禁止啟用？
- 內建 plugins 是否可被使用者 disable？若可，停用狀態如何與鎖定標示並列呈現。
- 與 2.1.335 `claude plugin list --json` 的 `requiredByOrganization` 欄位是否共用同一套「組織要求／鎖定」狀態模型；該欄位因 REQ-125 前例暫不納入，列此供 lead 一併裁決。
- 分頁在 `/plugin` 中的排序位置與名稱（`Built-in` 原文或中文化）。

# 相依
- REQ-063-plugin-command.md（`/plugin` 主體與分頁容器；本 REQ 為其新增分頁）
- REQ-125-plugin-install-git-address.md（組織層級 plugin 控制的既有範圍切割，見相同問題）
- REQ-126-slash-command-arg-completion.md（plugin 選單的 Enter／Tab 行為）
- REQ-135-plugin-optional-dependencies.md、REQ-136-plugin-validate-runs-list.md（同屬 plugin 面，建議同批實作）
- REQ-114-code-mode.md（mods 不在本 REQ 範圍）

# 建議里程碑
M2 — 隨外掛管理面（REQ-063／REQ-131／REQ-132／REQ-133／REQ-135／REQ-136）同批實作；實際排程由 PM 依 backlog 決定。
