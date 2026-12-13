<p align="center">
  <img src="docs/icon.png" width="96" alt="Desktop Organizer icon">
</p>

<h1 align="center">Desktop Organizer 桌面自動整理器</h1>

<p align="center">
  一鍵把 Windows 桌面圖示排得整整齊齊：資料夾一邊、檔案一邊，依類型分組、依名稱／副檔名／大小／日期排序，還能在桌面有新檔案時自動重新整理。
</p>

<p align="center">
  <a href="https://github.com/Weileill/desktoporganizer/actions/workflows/ci.yml"><img src="https://github.com/Weileill/desktoporganizer/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Weileill/desktoporganizer/releases/latest"><img src="https://img.shields.io/github/v/release/Weileill/desktoporganizer" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Weileill/desktoporganizer" alt="MIT License"></a>
</p>

<p align="center"><b>繁體中文</b> · <a href="README.en.md">English</a></p>

<p align="center"><img src="docs/screenshot-zh.png" width="860" alt="Desktop Organizer 主視窗：左側導覽、中間設定、右側依副檔名上色的即時預覽"></p>

---

## 功能

- **分區排列**：資料夾（含「本機」、「資源回收筒」等系統圖示）靠一側，檔案靠另一側；也可以放同一側，或讓個別分類放到另一側。
- **依類型分組**：捷徑、文件、圖片、影片、音訊、壓縮檔、程式碼、程式……每組從新的一欄開始，組與組之間還能留空欄。分類、副檔名、顏色與順序都能在視窗裡直接編輯。
- **多種排序**：名稱（與檔案總管相同的自然排序，`file2` 排在 `file10` 前）、副檔名、大小、修改日期、建立日期，可遞增或遞減。
- **彩色即時預覽**：右側是目標螢幕的縮圖，每個圖示都畫在它會被放到的位置，並**依副檔名上色**（同一分類的副檔名是同色系的不同深淺，例如 `.pdf`、`.docx`、`.xlsx` 都是紫色系但看得出差別），也可以改成依分類上色。滑鼠移到圖示上可看檔名、分類與大小；點圖例的色塊就能改顏色。
- **一鍵復原**：每次整理前自動備份原本的圖示位置，可連續復原多次（保留最近 20 份），也能在「備份與還原」頁挑任一份還原。
- **自動整理**：在通知區域常駐，桌面新增或移除項目時自動重新排列；正在重新命名圖示時會等你打完字。常駐程式只佔用約 2 MB 私有記憶體。
- **外觀自訂**：淺色／深色／跟隨系統主題、強調色、介面大小（80%–160%）、繁中／英文介面。
- **開機自動啟動**、**多螢幕**選擇、**命令列模式**（可搭配工作排程器）。
- **只移動圖示，不碰檔案**：不會搬移、改名或刪除任何檔案。
- **單一執行檔、免安裝執行環境**：以 Rust 撰寫，約 5 MB，Windows 10／11 直接執行；不需要 GPU，遠端桌面與虛擬機也能正常顯示。

<p align="center"><img src="docs/screenshot-categories-zh.png" width="860" alt="檔案分類編輯頁：每個分類有顏色、名稱、放置位置與副檔名標籤"></p>

## 下載與安裝

**系統需求**：Windows 10 或 11（64 位元）。

### 方法一：PowerShell 安裝腳本（推薦，不會跳出 SmartScreen 警告）

在 PowerShell 執行：

```powershell
irm https://raw.githubusercontent.com/Weileill/desktoporganizer/main/install.ps1 | iex
```

腳本會下載最新版、**核對 SHA-256**、安裝到 `%LOCALAPPDATA%\Programs\DesktopOrganizer` 並建立開始功能表捷徑，不需要系統管理員權限。解除安裝：下載 [`install.ps1`](install.ps1) 後執行 `.\install.ps1 -Uninstall`。

### 方法二：Scoop

```powershell
scoop bucket add desktoporganizer https://github.com/Weileill/desktoporganizer
scoop install desktop-organizer
```

### 方法三：直接下載

到 [Releases](https://github.com/Weileill/desktoporganizer/releases/latest) 下載 `DesktopOrganizer.exe`，放到任何資料夾後雙擊執行。

> **「Windows 已保護您的電腦」**：這是 SmartScreen 對「尚未累積下載量、沒有付費程式碼簽章的新程式」的信譽提示，不代表偵測到病毒。可以點「其他資訊」→「仍要執行」，或改用上面的方法一／方法二（不會出現提示）。想確認檔案沒被竄改：比對 Release 中的 `SHA256SUMS.txt`，或用 `gh attestation verify DesktopOrganizer.exe --repo Weileill/desktoporganizer` 驗證它確實由本專案的 GitHub Actions 建置。原因與長期解法（程式碼簽章）見 [docs/code-signing.md](docs/code-signing.md)。

### 方法四：自行編譯

見下方〈[從原始碼建置](#從原始碼建置)〉。

## 使用方式

執行 `DesktopOrganizer.exe` 開啟設定視窗：

1. 左側切換頁面：**排列方式**、**檔案分類**、**外觀**、**自動化**、**備份與還原**、**關於**。
2. 右側預覽會隨設定即時更新。
3. 按 **立即整理** 套用；不滿意就按 **復原**。

設定會自動儲存，不需要按「儲存」。

| 頁面 | 可以做什麼 |
| --- | --- |
| 排列方式 | 資料夾／檔案放左或右、排序依據與方向、是否依分類分組、每組換欄、群組間距、螢幕、邊距 |
| 檔案分類 | 新增／刪除／排序分類，改名稱、顏色、放置位置，增刪副檔名（可一次輸入多個，以逗號或空白分隔）；重複的副檔名會以黃色標示 |
| 外觀 | 主題、強調色、介面大小、語言；預覽依副檔名或分類上色、是否顯示副檔名標籤、資料夾與系統圖示顏色 |
| 自動化 | 檔案變動時自動整理、等待秒數、開機時啟動、啟動／停止通知區域圖示 |
| 備份與還原 | 列出所有備份，任選一份還原或刪除 |

### 通知區域

開啟「自動整理」或「開機時啟動」後，程式會以獨立的小程序常駐在右下角通知區域。右鍵選單可以立即整理、復原、切換自動整理、開機啟動或結束；雙擊圖示開啟設定視窗。設定視窗關閉後就完全結束，不佔記憶體。

### 命令列

```text
DesktopOrganizer                      開啟設定視窗
DesktopOrganizer --tray               以通知區域模式啟動
DesktopOrganizer arrange              立即整理
    --dry-run                         只顯示計畫，不移動任何圖示
    --no-backup                       不備份目前排列
    --settings <file>                 使用指定的設定檔
DesktopOrganizer undo                 還原最近一次備份（可重複執行往前還原）
DesktopOrganizer restore [file]       還原指定的備份檔（預設最新一份）
DesktopOrganizer list                 列出桌面圖示與位置
```

在 PowerShell 中，程式是視窗程式，要擷取輸出請用管線，例如 `DesktopOrganizer list | Out-String`。

例如用「工作排程器」每天早上自動整理一次：動作設為啟動程式 `DesktopOrganizer.exe`，引數 `arrange`。

## 設定檔

位置：`%APPDATA%\DesktopOrganizer\settings.json`（完整預設內容見 [`docs/settings.example.json`](docs/settings.example.json)）。缺少的欄位使用預設值，1.x 版的設定檔可直接沿用。

| 欄位 | 預設 | 說明 |
| --- | --- | --- |
| `foldersSide` | `"Left"` | 資料夾與系統圖示的位置：`"Left"` 或 `"Right"` |
| `filesSide` | `"Right"` | 檔案的位置：`"Left"` 或 `"Right"` |
| `sortBy` | `"Name"` | `"Name"`、`"Extension"`、`"Size"`、`"Modified"`、`"Created"` |
| `descending` | `false` | 遞減排序 |
| `groupFilesByCategory` | `true` | 依 `categories` 分組 |
| `newColumnPerGroup` | `true` | 每組從新的一欄開始 |
| `groupGap` | `0` | 群組之間保留的空白欄數（0–3） |
| `margin` | `4` | 與螢幕邊緣的距離（像素） |
| `monitor` | `0` | `0` 為主螢幕，`1`、`2`… 為其他螢幕 |
| `watchDesktop` | `false` | 桌面變動時自動整理 |
| `watchDelaySeconds` | `5` | 變動後等待幾秒再整理 |
| `language` | `"auto"` | `"auto"`、`"en"`、`"zh-TW"` |
| `categories` | 見範例 | 分類清單，**順序就是排列順序**；每項有 `name`、`extensions`，可選 `color`（`"#RRGGBB"`）與 `side`（`"Left"`／`"Right"`，覆寫 `filesSide`）。不符合任何分類的檔案歸到「其他」 |
| `theme` | `"System"` | `"System"`、`"Light"`、`"Dark"` |
| `accentColor` | `"#2563EB"` | 強調色 |
| `uiScale` | `1.0` | 介面大小，0.8–1.6 |
| `previewColorBy` | `"Extension"` | 預覽上色方式：`"Extension"` 或 `"Category"` |
| `previewLabels` | `true` | 在預覽圖示上顯示副檔名 |
| `folderColor`、`systemColor`、`otherColor` | | 資料夾、系統圖示、「其他」檔案的顏色 |
| `extensionColors` | `{}` | 個別副檔名的自訂顏色，例如 `{ ".pdf": "#E11D48" }` |

自訂分類範例（把設計稿獨立成一組、放左邊、排在最前面）：

```json
{
  "categories": [
    { "name": "Design", "extensions": [".fig", ".psd", ".ai", ".sketch"], "color": "#D946EF", "side": "Left" },
    { "name": "Shortcuts", "extensions": [".lnk", ".url"] },
    { "name": "Documents", "extensions": [".pdf", ".docx", ".xlsx", ".pptx", ".txt"] }
  ]
}
```

設定檔若有語法錯誤，程式不會覆寫它，而是在視窗頂端提示你修正或保留副本重新開始。備份位置：`%APPDATA%\DesktopOrganizer\backups\`。

## 注意事項

- **「自動排列圖示」會被關閉**：Windows 開啟「自動排列圖示」時無法自訂位置，所以整理時會自動關掉它。復原時會連同這個設定一起還原。
- **「將圖示對齊網格」**：開啟時檔案總管會把圖示微調到它自己的網格上（幾個像素），這是正常的；程式會在右側與下方預留半格，避免圖示被推出螢幕。
- **圖示太多**：一個螢幕放不下時，程式會先取消群組間距與「每組新的一欄」來壓縮空間；還是放不下時預覽會以紅色標示。可以在桌面按住 Ctrl 滾動滑鼠滾輪縮小圖示。
- **多螢幕**：可選擇要排在哪個螢幕，但目前只在單一螢幕環境實測過，歡迎回報問題。
- 程式必須以**一般權限**執行（不要用「以系統管理員身分執行」），否則無法存取你的桌面。

## 運作原理

程式透過 Windows Shell 官方 COM 介面取得桌面的檢視（`IShellWindows::FindWindowSW` → `IShellBrowser` → `IFolderView2`），讀取每個圖示的名稱與位置，再用 `IFolderView::SelectAndPositionItems` 移動圖示。排列邏輯（分組、排序、分欄）是不依賴 Shell 的純函式，並有單元測試。

介面使用 [egui](https://github.com/emilk/egui)，由程式內建的多執行緒 CPU 繪製器輸出到視窗（不載入 GPU 驅動），字型直接記憶體對應系統內建的 Segoe UI 與微軟正黑體。通知區域模式則是純 Win32，不載入任何介面函式庫。

```
src/
  main.rs        依參數進入視窗、通知區域或命令列模式
  layout.rs      排列引擎（純邏輯，可測試）
  settings.rs    設定檔（與 1.x 相容）
  backup.rs      備份與還原
  shell.rs       Windows Shell COM 介面與桌面檢視
  organizer.rs   串接 Shell 與排列引擎
  tray.rs        通知區域與桌面監看（Win32）
  cli.rs         命令列模式
  gui/           設定視窗：頁面、預覽、主題、元件、CPU 繪製器
```

## 從原始碼建置

需要 Windows、[Rust](https://rustup.rs/)（stable）與 Visual Studio Build Tools 的「使用 C++ 的桌面開發」。

```powershell
git clone https://github.com/Weileill/desktoporganizer.git
cd desktoporganizer
cargo test
cargo build --release
```

產出檔案在 `target\release\DesktopOrganizer.exe`。

發佈新版本：更新 `Cargo.toml` 的版本與 [`CHANGELOG.md`](CHANGELOG.md)，推送對應的 `v*` 標籤（例如 `git tag v2.1.0 && git push origin v2.1.0`），GitHub Actions 會自動建置、測試、產生 SHA-256 與建置來源證明、建立 Release 並更新 Scoop 資訊清單；若已設定簽章憑證也會自動簽署（見 [docs/code-signing.md](docs/code-signing.md)）。

## 參與貢獻

歡迎提出 Issue 與 Pull Request，詳見 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 授權

[MIT](LICENSE)
