using System;
using System.Drawing;

namespace DesktopOrganizer.Core
{
    public enum ItemKind
    {
        /// <summary>Virtual shell items such as Recycle Bin or This PC.</summary>
        System,
        Folder,
        File,
    }

    /// <summary>One icon on the desktop, as seen by the shell view.</summary>
    public sealed class DesktopItem
    {
        /// <summary>Shell parsing name: a full path for files, a ::{CLSID} for virtual items. Unique per item.</summary>
        public string Key { get; set; }

        public string DisplayName { get; set; }

        /// <summary>File system path, or null for virtual items.</summary>
        public string Path { get; set; }

        /// <summary>Lower-case extension including the dot, or empty.</summary>
        public string Extension { get; set; } = "";

        public ItemKind Kind { get; set; }

        public long Size { get; set; }

        public DateTime Modified { get; set; }

        public DateTime Created { get; set; }

        /// <summary>Current position in desktop list-view client coordinates.</summary>
        public Point Position { get; set; }

        public override string ToString() => $"{Kind} {DisplayName} @{Position.X},{Position.Y}";
    }
}
