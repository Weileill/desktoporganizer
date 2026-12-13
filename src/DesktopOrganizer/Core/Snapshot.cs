using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.Serialization;

namespace DesktopOrganizer.Core
{
    [DataContract]
    public sealed class SnapshotEntry
    {
        [DataMember(Name = "key", Order = 1)]
        public string Key { get; set; }

        [DataMember(Name = "x", Order = 2)]
        public int X { get; set; }

        [DataMember(Name = "y", Order = 3)]
        public int Y { get; set; }
    }

    /// <summary>A saved desktop layout: every icon's position plus the view flags (auto-arrange etc.).</summary>
    [DataContract]
    public sealed class Snapshot
    {
        [DataMember(Name = "created", Order = 1)]
        public string Created { get; set; }

        [DataMember(Name = "folderFlags", Order = 2)]
        public uint FolderFlags { get; set; }

        [DataMember(Name = "items", Order = 3)]
        public List<SnapshotEntry> Items { get; set; } = new List<SnapshotEntry>();

        public static Snapshot Of(IEnumerable<DesktopItem> items, uint folderFlags) => new Snapshot
        {
            Created = DateTime.Now.ToString("s", CultureInfo.InvariantCulture),
            FolderFlags = folderFlags,
            Items = items.Where(i => i.Key != null)
                .Select(i => new SnapshotEntry { Key = i.Key, X = i.Position.X, Y = i.Position.Y })
                .ToList(),
        };
    }

    /// <summary>Keeps the most recent layouts in %APPDATA%\DesktopOrganizer\backups.</summary>
    public static class SnapshotStore
    {
        public const int MaxBackups = 20;

        public static string Directory => AppPaths.BackupDirectory;

        public static string Save(Snapshot snapshot)
        {
            System.IO.Directory.CreateDirectory(Directory);
            string name = "layout-" + DateTime.Now.ToString("yyyyMMdd-HHmmss-fff", CultureInfo.InvariantCulture) + ".json";
            string path = Path.Combine(Directory, name);
            Json.Write(path, snapshot);

            foreach (var old in List().Skip(MaxBackups))
            {
                try { File.Delete(old); } catch (IOException) { } catch (UnauthorizedAccessException) { }
            }
            return path;
        }

        /// <summary>Backup files, newest first.</summary>
        public static List<string> List()
        {
            if (!System.IO.Directory.Exists(Directory)) return new List<string>();
            return System.IO.Directory.GetFiles(Directory, "layout-*.json")
                .OrderByDescending(Path.GetFileName, StringComparer.Ordinal)
                .ToList();
        }

        public static string Latest() => List().FirstOrDefault();

        public static Snapshot Load(string path) => Json.Read<Snapshot>(path);
    }
}
