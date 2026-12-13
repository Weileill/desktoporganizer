using System;
using System.Globalization;
using DesktopOrganizer.Core;

namespace DesktopOrganizer.UI
{
    /// <summary>Tiny two-language string helper (English / Traditional Chinese).</summary>
    internal static class L
    {
        public static bool Zh { get; private set; }

        public static void Init(string language)
        {
            if (string.Equals(language, "en", StringComparison.OrdinalIgnoreCase)) Zh = false;
            else if (language != null && language.StartsWith("zh", StringComparison.OrdinalIgnoreCase)) Zh = true;
            else Zh = CultureInfo.CurrentUICulture.Name.StartsWith("zh", StringComparison.OrdinalIgnoreCase);
        }

        public static string T(string en, string zh) => Zh ? zh : en;

        /// <summary>Display name for a built-in group or default category; custom names pass through.</summary>
        public static string Group(string name)
        {
            switch (name)
            {
                case LayoutEngine.SystemGroup: return T("System", "系統");
                case LayoutEngine.FoldersGroup: return T("Folders", "資料夾");
                case LayoutEngine.FilesGroup: return T("Files", "檔案");
                case "Shortcuts": return T("Shortcuts", "捷徑");
                case "Documents": return T("Documents", "文件");
                case "Images": return T("Images", "圖片");
                case "Videos": return T("Videos", "影片");
                case "Audio": return T("Audio", "音訊");
                case "Archives": return T("Archives", "壓縮檔");
                case "Code": return T("Code", "程式碼");
                case "Programs": return T("Programs", "程式");
                case Settings.OtherCategory: return T("Other", "其他");
                default: return name;
            }
        }
    }
}
