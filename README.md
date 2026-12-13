<p align="center">
  <img src="docs/icon.png" width="96" alt="Desktop Organizer icon">
</p>

<h1 align="center">Desktop Organizer 桌面自動整理器</h1>

<p align="center">
  一鍵把 Windows 桌面圖示排得整整齊齊：資料夾一邊、檔案一邊，依名稱、副檔名、大小或日期排序，還能在桌面有新檔案時自動重新整理。
</p>

<p align="center">
  <a href="https://github.com/Weileill/desktoporganizer/actions/workflows/ci.yml"><img src="https://github.com/Weileill/desktoporganizer/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Weileill/desktoporganizer/releases/latest"><img src="https://img.shields.io/github/v/release/Weileill/desktoporganizer" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Weileill/desktoporganizer" alt="MIT License"></a>
</p>

<p align="center"><b>繁體中文</b> · <a href="README.en.md">English</a></p>

---

## 功能

- **分區排列**：資料夾（含「本機」、「資源回收筒」等系統圖示）靠一側，檔案靠另一側；兩者也可放在同一側。
- **依類型分組**：捷徑、文件、圖片、影片、音訊、壓縮檔、程式碼、程式……每組從新的一欄開始，一眼找到東西。分類與副檔名可自訂。
- **多種排序**：名稱（與檔案總管相同的自然排序，`file2` 排在 `file10` 前）、副檔名、大小、修改日期、建立日期，可遞增或遞減。
- **即時預覽**：套用前先看縮圖預覽，知道每一組會放在哪裡。
- **一鍵復原**：每次整理前自動備份原本的圖示位置，按「復原」即可還原，可連續復原多次（保留最近 20 份）。
- **自動整理**：開啟後常駐系統匣，桌面新增、刪除或重新命名項目時自動重新排列（正在重新命名時會等你打完字）。
- **開機自動啟動**、**多螢幕**選擇、**繁中／英文介面**。
- **命令列模式**：可搭配工作排程器或腳本使用。
- **只移動圖示，不碰檔案**：不會搬移、改名或刪除任何檔案。
- 單一小型執行檔，Windows 10／11 內建 .NET Framework 4.8，**免安裝任何執行環境**。

排列後的樣子（示意）：

<p align="center"><img src="docs/example-layout.png" width="720" alt="排列範例：左側為系統圖示與資料夾，右側為依類型分組的檔案"></p>

## 下載與安裝

**系統需求**：Windows 10 或 11（已內建 .NET Framework 4.8）。

### 方法一：直接下載（最簡單）

1. 到 [Releases](https://github.com/Weileill/desktoporganizer/releases/latest) 下載 `DesktopOrganizer.exe`。
2. 放到任何資料夾（例如 `文件\Tools`），雙擊執行即可。

### 方法二：安裝腳本（建立開始功能表捷徑）

在 PowerShell 執行：

```powershell
irm https://raw.githubusercontent.com/Weileill/desktoporganizer/main/install.ps1 | iex
```

會安裝到 `%LOCALAPPDATA%\Programs\DesktopOrganizer`，不需要系統管理員權限。解除安裝：下載 [`install.ps1`](install.ps1) 後執行 `.\install.ps1 -Uninstall`。

### 方法三：自行編譯

見下方〈[從原始碼建置](#從原始碼建置)〉。

> **Windows SmartScreen 提示**：本程式沒有付費的程式碼簽章，第一次執行可能出現「Windows 已保護您的電腦」。點「其他資訊」→「仍要執行」即可。若不放心，可以對照 Release 中的 `SHA256SUMS.txt`，或自行從原始碼編譯。

## 使用方式

### 圖形介面

執行 `DesktopOrganizer.exe`：

1. 在左側選擇資料夾與檔案要放在哪一側、排序依據、是否依類型分組。
2. 右側預覽會即時顯示排列結果。
3. 按 **立即整理** 套用。不滿意就按 **復原**。

| 選項 | 說明 |
| --- | --- |
| 資料夾放在 / 檔案放在 | 左側或右側。系統圖示（本機、資源回收筒）跟著資料夾。 |
| 排序依據 | 名稱、副檔名、大小、修改日期、建立日期 |
| 遞減排序 | 反轉排序方向 |
| 檔案依類型分組 | 依「分類」把檔案分組（可在設定檔自訂） |
| 每個群組從新的一欄開始 | 關閉則各組緊接著排，較省空間 |
| 螢幕 | 多螢幕時選擇要排在哪一個螢幕 |
| 桌面項目變動時自動重新整理 | 關閉視窗後會縮到系統匣繼續運作 |
| 開機時自動啟動 | 開機後以系統匣模式啟動 |

**編輯分類…** 會用記事本開啟設定檔，存檔後回到程式視窗就會自動套用。

### 系統匣

開啟「自動重新整理」後，關閉視窗程式仍會留在右下角系統匣。右鍵選單可以立即整理、復原、切換自動整理或結束程式；雙擊圖示開啟主視窗。

### 命令列

```text
DesktopOrganizer                      開啟設定視窗
DesktopOrganizer --tray               直接以系統匣模式啟動
DesktopOrganizer arrange              立即整理
    --dry-run                         只顯示計畫，不移動任何圖示
    --no-backup                       不備份目前排列
    --settings <file>                 使用指定的設定檔
DesktopOrganizer undo                 還原最近一次備份（可重複執行往前還原）
DesktopOrganizer restore [file]       還原指定的備份檔（預設最新一份）
DesktopOrganizer list                 列出桌面圖示與位置
```

在 PowerShell 中，程式是視窗程式，要讀取輸出請用管線，例如 `DesktopOrganizer list | Out-String`（或 `Start-Process -Wait`）。

例如用「工作排程器」每天早上自動整理一次：動作設為啟動程式 `DesktopOrganizer.exe`，引數 `arrange`。

## 設定檔

位置：`%APPDATA%\DesktopOrganizer\settings.json`（完整預設內容見 [`docs/settings.example.json`](docs/settings.example.json)）。缺少的欄位會使用預設值。

| 欄位 | 預設 | 說明 |
| --- | --- | --- |
| `foldersSide` | `"Left"` | 資料夾與系統圖示的位置：`"Left"` 或 `"Right"` |
| `filesSide` | `"Right"` | 檔案的位置：`"Left"` 或 `"Right"` |
| `sortBy` | `"Name"` | `"Name"`、`"Extension"`、`"Size"`、`"Modified"`、`"Created"` |
| `descending` | `false` | 遞減排序 |
| `groupFilesByCategory` | `true` | 依 `categories` 分組 |
| `newColumnPerGroup` | `true` | 每組從新的一欄開始 |
| `margin` | `4` | 與螢幕邊緣的距離（像素） |
| `monitor` | `0` | `0` 為主螢幕，`1`、`2`… 為其他螢幕 |
| `watchDesktop` | `false` | 桌面變動時自動整理 |
| `watchDelaySeconds` | `5` | 變動後等待幾秒再整理 |
| `language` | `"auto"` | `"auto"`、`"en"`、`"zh-TW"` |
| `categories` | 見範例 | 分類清單，**順序就是排列順序**；不符合任何分類的檔案歸到「其他」 |

自訂分類範例（把設計稿獨立成一組並排在最前面）：

```json
{
  "categories": [
    { "name": "Design", "extensions": [".fig", ".psd", ".ai", ".sketch"] },
    { "name": "Shortcuts", "extensions": [".lnk", ".url"] },
    { "name": "Documents", "extensions": [".pdf", ".docx", ".xlsx", ".pptx", ".txt"] }
  ]
}
```

備份位置：`%APPDATA%\DesktopOrganizer\backups\`。

## 注意事項

- **「自動排列圖示」會被關閉**：Windows 開啟「自動排列圖示」時無法自訂位置，所以整理時會自動關掉它。按「復原」會連同這個設定一起還原。
- **「將圖示對齊網格」**：開啟時檔案總管會把圖示微調到它自己的網格上（幾個像素），這是正常的；程式會在右側與下方預留半格，避免圖示被推出螢幕。
- **圖示太多**：如果一個螢幕放不下，程式會先取消「每組新的一欄」來壓縮空間；還是放不下時會提示你。可以在桌面按右鍵 →「檢視」改用小圖示。
- **重新啟動檔案總管**後桌面圖示位置由 Windows 自己記憶，一般不受影響。
- **多螢幕**：可選擇要排在哪個螢幕，但目前只在單一螢幕環境實測過，歡迎回報問題。
- 程式必須以**一般權限**執行（不要用「以系統管理員身分執行」），否則無法存取你的桌面。

## 運作原理

程式透過 Windows Shell 官方 COM 介面取得桌面的檢視（`IShellWindows.FindWindowSW` → `IShellBrowser` → `IFolderView2`），讀取每個圖示的名稱與位置，再用 `IFolderView::SelectAndPositionItems` 移動圖示。排列邏輯（分組、排序、分欄）是獨立、不依賴 Shell 的純函式，並有單元測試。

```
src/DesktopOrganizer/
  Core/          排列引擎、設定、備份（純邏輯，可測試）
  Shell/         Windows Shell COM 介面與桌面檢視包裝
  UI/            WinForms 視窗、預覽、系統匣、資料夾監看
  Organizer.cs   串接 Shell 與排列引擎
  Cli.cs         命令列模式
tests/           xUnit 單元測試
```

## 從原始碼建置

需要 [.NET SDK](https://dotnet.microsoft.com/download)（8 以上皆可）與 Windows。

```powershell
git clone https://github.com/Weileill/desktoporganizer.git
cd desktoporganizer
dotnet build -c Release
dotnet test
```

產出檔案在 `src\DesktopOrganizer\bin\Release\net48\DesktopOrganizer.exe`。

發佈新版本：更新 [`CHANGELOG.md`](CHANGELOG.md) 後推送 `v*` 標籤（例如 `git tag v1.1.0 && git push origin v1.1.0`），GitHub Actions 會自動建置、測試並建立 Release。

## 參與貢獻

歡迎提出 Issue 與 Pull Request，詳見 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 授權

[MIT](LICENSE)
