using System;
using System.IO;
using System.Linq;
using DesktopOrganizer.Core;
using Xunit;

namespace DesktopOrganizer.Tests
{
    public class SettingsTests : IDisposable
    {
        private readonly string _dir = Path.Combine(Path.GetTempPath(), "DesktopOrganizerTests-" + Guid.NewGuid().ToString("N"));

        public SettingsTests() => Directory.CreateDirectory(_dir);

        public void Dispose() => Directory.Delete(_dir, true);

        private string Write(string json)
        {
            string path = Path.Combine(_dir, "settings.json");
            File.WriteAllText(path, json);
            return path;
        }

        [Fact]
        public void MissingFile_GivesDefaults()
        {
            var s = Settings.Load(Path.Combine(_dir, "nope.json"));
            Assert.Equal(Side.Left, s.FoldersSide);
            Assert.Equal(Side.Right, s.FilesSide);
            Assert.Equal(SortKey.Name, s.SortBy);
            Assert.True(s.GroupFilesByCategory);
        }

        [Fact]
        public void RoundTrip_KeepsValues()
        {
            string path = Path.Combine(_dir, "s.json");
            var s = new Settings { FoldersSide = Side.Right, SortBy = SortKey.Modified, Descending = true, Margin = 10 };
            s.Save(path);

            var loaded = Settings.Load(path);
            Assert.Equal(Side.Right, loaded.FoldersSide);
            Assert.Equal(SortKey.Modified, loaded.SortBy);
            Assert.True(loaded.Descending);
            Assert.Equal(10, loaded.Margin);
            Assert.Equal(s.Categories.Count, loaded.Categories.Count);
            Assert.Contains("\"foldersSide\": \"Right\"", File.ReadAllText(path));
        }

        [Fact]
        public void PartialFile_KeepsDefaultsForMissingKeys()
        {
            var s = Settings.Load(Write("{ \"sortBy\": \"size\" }"));
            Assert.Equal(SortKey.Size, s.SortBy);
            Assert.True(s.NewColumnPerGroup);
            Assert.Equal(4, s.Margin);
            Assert.NotEmpty(s.Categories);
        }

        [Fact]
        public void UnknownEnumText_FallsBackToDefault()
        {
            var s = Settings.Load(Write("{ \"foldersSide\": \"middle\", \"sortBy\": \"42\" }"));
            Assert.Equal(Side.Left, s.FoldersSide);
            Assert.Equal(SortKey.Name, s.SortBy);
        }

        [Fact]
        public void CustomCategories_NormalizeExtensions()
        {
            var s = Settings.Load(Write("{ \"categories\": [ { \"name\": \"Design\", \"extensions\": [ \"FIG\", \".Sketch\" ] } ] }"));
            Assert.Single(s.Categories);
            Assert.Equal(new[] { ".fig", ".sketch" }, s.Categories[0].Extensions);
            Assert.Equal("Design", s.CategoryOf(".fig"));
            Assert.Equal(Settings.OtherCategory, s.CategoryOf(".png"));
        }

        [Fact]
        public void FileWithByteOrderMark_Loads()
        {
            string path = Path.Combine(_dir, "bom.json");
            File.WriteAllText(path, "{ \"sortBy\": \"Size\" }", new System.Text.UTF8Encoding(true));
            Assert.Equal(SortKey.Size, Settings.Load(path).SortBy);
        }

        [Fact]
        public void EmptyFile_GivesDefaults()
        {
            Assert.Equal(SortKey.Name, Settings.Load(Write("  ")).SortBy);
        }

        [Fact]
        public void MalformedFile_Throws()
        {
            Assert.Throws<InvalidDataException>(() => Settings.Load(Write("{ not json")));
        }

        [Fact]
        public void Snapshot_RoundTrips()
        {
            var snap = Snapshot.Of(new[]
            {
                new DesktopItem { Key = @"C:\a.txt", Position = new System.Drawing.Point(10, 20) },
                new DesktopItem { Key = null },
            }, 0x41);
            string path = Path.Combine(_dir, "snap.json");
            Json.Write(path, snap);

            var loaded = SnapshotStore.Load(path);
            Assert.Equal(0x41u, loaded.FolderFlags);
            var e = Assert.Single(loaded.Items);
            Assert.Equal(@"C:\a.txt", e.Key);
            Assert.Equal(10, e.X);
            Assert.Equal(20, e.Y);
        }
    }
}
