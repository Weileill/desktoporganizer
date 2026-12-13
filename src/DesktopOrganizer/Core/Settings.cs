using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.Serialization;

namespace DesktopOrganizer.Core
{
    public enum Side
    {
        Left,
        Right,
    }

    public enum SortKey
    {
        Name,
        Extension,
        Size,
        Modified,
        Created,
    }

    /// <summary>A named group of file extensions. Order in <see cref="Settings.Categories"/> is the group order.</summary>
    [DataContract]
    public sealed class Category
    {
        public Category()
        {
        }

        public Category(string name, params string[] extensions)
        {
            Name = name;
            Extensions = extensions.ToList();
        }

        [DataMember(Name = "name", Order = 1)]
        public string Name { get; set; }

        [DataMember(Name = "extensions", Order = 2)]
        public List<string> Extensions { get; set; } = new List<string>();
    }

    /// <summary>User settings, stored as JSON. Enum-like values are strings so the file stays hand-editable.</summary>
    [DataContract]
    public sealed class Settings
    {
        public const string OtherCategory = "Other";

        public Settings()
        {
            SetDefaults();
        }

        [DataMember(Name = "foldersSide", Order = 1)]
        public string FoldersSideText { get; set; }

        [DataMember(Name = "filesSide", Order = 2)]
        public string FilesSideText { get; set; }

        [DataMember(Name = "sortBy", Order = 3)]
        public string SortByText { get; set; }

        [DataMember(Name = "descending", Order = 4)]
        public bool Descending { get; set; }

        [DataMember(Name = "groupFilesByCategory", Order = 5)]
        public bool GroupFilesByCategory { get; set; }

        [DataMember(Name = "newColumnPerGroup", Order = 6)]
        public bool NewColumnPerGroup { get; set; }

        [DataMember(Name = "margin", Order = 7)]
        public int Margin { get; set; }

        /// <summary>0 = primary monitor, 1.. = other monitors.</summary>
        [DataMember(Name = "monitor", Order = 8)]
        public int Monitor { get; set; }

        [DataMember(Name = "watchDesktop", Order = 9)]
        public bool WatchDesktop { get; set; }

        [DataMember(Name = "watchDelaySeconds", Order = 10)]
        public int WatchDelaySeconds { get; set; }

        /// <summary>"auto", "en" or "zh-TW".</summary>
        [DataMember(Name = "language", Order = 11)]
        public string Language { get; set; }

        [DataMember(Name = "categories", Order = 12)]
        public List<Category> Categories { get; set; }

        public Side FoldersSide
        {
            get => ParseEnum(FoldersSideText, Side.Left);
            set => FoldersSideText = value.ToString();
        }

        public Side FilesSide
        {
            get => ParseEnum(FilesSideText, Side.Right);
            set => FilesSideText = value.ToString();
        }

        public SortKey SortBy
        {
            get => ParseEnum(SortByText, SortKey.Name);
            set => SortByText = value.ToString();
        }

        /// <summary>Category name for a file extension, or <see cref="OtherCategory"/>.</summary>
        public string CategoryOf(string extension)
        {
            foreach (var c in Categories)
            {
                if (c.Extensions.Any(e => string.Equals(NormalizeExtension(e), extension, StringComparison.OrdinalIgnoreCase)))
                    return c.Name;
            }
            return OtherCategory;
        }

        public static string NormalizeExtension(string ext)
        {
            ext = (ext ?? "").Trim().ToLowerInvariant();
            return ext.Length == 0 || ext[0] == '.' ? ext : "." + ext;
        }

        public static List<Category> DefaultCategories() => new List<Category>
        {
            new Category("Shortcuts", ".lnk", ".url", ".appref-ms", ".website"),
            new Category("Documents", ".pdf", ".doc", ".docx", ".odt", ".rtf", ".txt", ".md", ".epub",
                ".xls", ".xlsx", ".ods", ".csv", ".ppt", ".pptx", ".odp", ".pages", ".numbers", ".key"),
            new Category("Images", ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".webp", ".svg", ".ico", ".tif", ".tiff",
                ".heic", ".raw", ".psd", ".ai"),
            new Category("Videos", ".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm", ".m4v"),
            new Category("Audio", ".mp3", ".wav", ".flac", ".aac", ".ogg", ".m4a", ".wma"),
            new Category("Archives", ".zip", ".rar", ".7z", ".tar", ".gz", ".bz2", ".xz", ".iso"),
            new Category("Code", ".py", ".js", ".ts", ".cs", ".java", ".c", ".cpp", ".h", ".go", ".rs", ".html", ".css",
                ".json", ".xml", ".yml", ".yaml", ".ps1", ".bat", ".cmd", ".sh", ".sql", ".ipynb"),
            new Category("Programs", ".exe", ".msi", ".msix", ".appx"),
        };

        private void SetDefaults()
        {
            FoldersSideText = nameof(Side.Left);
            FilesSideText = nameof(Side.Right);
            SortByText = nameof(SortKey.Name);
            Descending = false;
            GroupFilesByCategory = true;
            NewColumnPerGroup = true;
            Margin = 4;
            Monitor = 0;
            WatchDesktop = false;
            WatchDelaySeconds = 5;
            Language = "auto";
            Categories = DefaultCategories();
        }

        // DataContract deserialization skips constructors: start from defaults so missing keys keep them.
        [OnDeserializing]
        private void OnDeserializing(StreamingContext context) => SetDefaults();

        [OnDeserialized]
        private void OnDeserialized(StreamingContext context)
        {
            if (Categories == null) Categories = DefaultCategories();
            Categories.RemoveAll(c => c == null || string.IsNullOrWhiteSpace(c.Name));
            foreach (var c in Categories) c.Extensions = (c.Extensions ?? new List<string>()).Select(NormalizeExtension).ToList();
            if (Margin < 0) Margin = 0;
            if (Monitor < 0) Monitor = 0;
            if (WatchDelaySeconds < 1) WatchDelaySeconds = 1;
        }

        private static T ParseEnum<T>(string text, T fallback) where T : struct
            => Enum.TryParse(text, true, out T value) && Enum.IsDefined(typeof(T), value) ? value : fallback;

        public static string DefaultPath => Path.Combine(AppPaths.DataDirectory, "settings.json");

        /// <summary>Loads settings; a missing file yields defaults. A malformed file throws so the user's edits are never silently replaced.</summary>
        public static Settings Load(string path = null)
        {
            path = path ?? DefaultPath;
            if (!File.Exists(path) || string.IsNullOrWhiteSpace(File.ReadAllText(path))) return new Settings();
            try
            {
                return Json.Read<Settings>(path) ?? new Settings();
            }
            catch (Exception ex) when (ex is SerializationException || ex is FormatException)
            {
                throw new InvalidDataException($"Settings file is not valid JSON: {path}\n{ex.Message}", ex);
            }
        }

        public void Save(string path = null) => Json.Write(path ?? DefaultPath, this);
    }
}
