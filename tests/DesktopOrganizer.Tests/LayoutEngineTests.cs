using System;
using System.Collections.Generic;
using System.Drawing;
using System.Linq;
using DesktopOrganizer.Core;
using Xunit;

namespace DesktopOrganizer.Tests
{
    public class LayoutEngineTests
    {
        // 10 columns x 4 rows of 75x100 cells with a 4 px margin.
        private static readonly Rectangle Area = new Rectangle(0, 0, 75 * 10 + 8, 100 * 4 + 8);
        private static readonly Size Cell = new Size(75, 100);

        private static DesktopItem File(string name, long size = 0, int day = 1) => new DesktopItem
        {
            Key = @"C:\Desk\" + name,
            DisplayName = name,
            Path = @"C:\Desk\" + name,
            Extension = System.IO.Path.GetExtension(name).ToLowerInvariant(),
            Kind = ItemKind.File,
            Size = size,
            Modified = new DateTime(2026, 1, day),
            Created = new DateTime(2026, 1, day),
        };

        private static DesktopItem Folder(string name) => new DesktopItem { Key = @"C:\Desk\" + name, DisplayName = name, Path = @"C:\Desk\" + name, Kind = ItemKind.Folder };

        private static DesktopItem Virtual(string name) => new DesktopItem { Key = "::{" + name + "}", DisplayName = name, Kind = ItemKind.System };

        private static LayoutPlan Plan(IEnumerable<DesktopItem> items, Settings s) =>
            LayoutEngine.Plan(LayoutEngine.BuildGroups(items, s), Area, Cell, s);

        [Fact]
        public void Groups_SystemAndFoldersFirst_ThenFileCategoriesInConfiguredOrder()
        {
            var s = new Settings();
            var groups = LayoutEngine.BuildGroups(new[]
            {
                File("song.mp3"), File("a.lnk"), Folder("Work"), Virtual("Recycle Bin"), File("photo.png"), File("weird.xyz"),
            }, s);

            Assert.Equal(new[] { "System", "Folders", "Shortcuts", "Images", "Audio", "Other" }, groups.Select(g => g.Name));
            Assert.All(groups.Take(2), g => Assert.Equal(Side.Left, g.Side));
            Assert.All(groups.Skip(2), g => Assert.Equal(Side.Right, g.Side));
        }

        [Fact]
        public void Groups_WithoutCategories_PutsAllFilesInOneGroup()
        {
            var s = new Settings { GroupFilesByCategory = false };
            var groups = LayoutEngine.BuildGroups(new[] { File("b.txt"), File("a.png"), Folder("F") }, s);

            Assert.Equal(new[] { "Folders", "Files" }, groups.Select(g => g.Name));
            Assert.Equal(new[] { "a.png", "b.txt" }, groups[1].Items.Select(i => i.DisplayName));
        }

        [Fact]
        public void Sort_ByName_IsNatural()
        {
            var s = new Settings { GroupFilesByCategory = false };
            var files = LayoutEngine.BuildGroups(new[] { File("file10.txt"), File("file2.txt"), File("File1.txt") }, s)[0];
            Assert.Equal(new[] { "File1.txt", "file2.txt", "file10.txt" }, files.Items.Select(i => i.DisplayName));
        }

        [Fact]
        public void Sort_BySizeDescending()
        {
            var s = new Settings { GroupFilesByCategory = false, SortBy = SortKey.Size, Descending = true };
            var files = LayoutEngine.BuildGroups(new[] { File("s.txt", 1), File("l.txt", 300), File("m.txt", 20) }, s)[0];
            Assert.Equal(new[] { "l.txt", "m.txt", "s.txt" }, files.Items.Select(i => i.DisplayName));
        }

        [Fact]
        public void Sort_ByExtension_ThenName()
        {
            var s = new Settings { GroupFilesByCategory = false, SortBy = SortKey.Extension };
            var files = LayoutEngine.BuildGroups(new[] { File("b.txt"), File("z.doc"), File("a.txt") }, s)[0];
            Assert.Equal(new[] { "z.doc", "a.txt", "b.txt" }, files.Items.Select(i => i.DisplayName));
        }

        [Fact]
        public void Plan_FoldersFillFromLeftEdge_FilesFromRightEdge()
        {
            var s = new Settings { GroupFilesByCategory = false };
            var items = Enumerable.Range(1, 5).Select(i => Folder("F" + i))
                .Concat(Enumerable.Range(1, 3).Select(i => File("f" + i + ".txt"))).ToList();
            var plan = Plan(items, s);

            Assert.Equal(10, plan.Columns);
            Assert.Equal(4, plan.Rows);
            Assert.False(plan.Compacted);

            var folders = plan.Placements.Where(p => p.Item.Kind == ItemKind.Folder).ToList();
            Assert.Equal(new Point(4, 4), folders[0].Position);       // top-left
            Assert.Equal(new Point(4, 304), folders[3].Position);     // bottom of first column
            Assert.Equal(new Point(79, 4), folders[4].Position);      // wraps to second column

            var files = plan.Placements.Where(p => p.Item.Kind == ItemKind.File).ToList();
            int rightColumnX = Area.Right - 4 - 75;
            Assert.All(files, p => Assert.Equal(rightColumnX, p.Position.X));
            Assert.Equal(new[] { 4, 104, 204 }, files.Select(p => p.Position.Y));
        }

        [Fact]
        public void Plan_RightSideColumnsGrowInwards()
        {
            var s = new Settings { GroupFilesByCategory = false };
            var plan = Plan(Enumerable.Range(1, 6).Select(i => File("f" + i + ".txt")), s);
            var xs = plan.Placements.Select(p => p.Position.X).Distinct().ToList();
            Assert.Equal(new[] { Area.Right - 4 - 75, Area.Right - 4 - 150 }, xs);
        }

        [Fact]
        public void Plan_EachGroupStartsNewColumn()
        {
            var s = new Settings();
            var plan = Plan(new[] { File("a.png"), File("b.mp3"), File("c.lnk") }, s);
            Assert.Equal(3, plan.Placements.Select(p => p.Position.X).Distinct().Count());
            Assert.All(plan.Placements, p => Assert.Equal(4, p.Position.Y));
        }

        [Fact]
        public void Plan_WithoutNewColumns_GroupsShareColumns()
        {
            var s = new Settings { NewColumnPerGroup = false };
            var plan = Plan(new[] { File("a.png"), File("b.mp3"), File("c.lnk") }, s);
            Assert.Single(plan.Placements.Select(p => p.Position.X).Distinct());
        }

        [Fact]
        public void Plan_BothOnSameSide_FilesFollowFolders()
        {
            var s = new Settings { FilesSide = Side.Left, GroupFilesByCategory = false };
            var plan = Plan(new[] { Folder("A"), File("x.txt") }, s);
            Assert.Equal(new Point(4, 4), plan.Placements[0].Position);
            Assert.Equal(new Point(79, 4), plan.Placements[1].Position);
        }

        [Fact]
        public void Plan_DropsColumnBreaksWhenGroupsDoNotFitOtherwise()
        {
            // 11 single-item categories need 11 columns with breaks, but there are only 10.
            var s = new Settings();
            s.Categories = Enumerable.Range(0, 11).Select(i => new Category("C" + i, ".e" + i)).ToList();
            var plan = Plan(Enumerable.Range(0, 11).Select(i => File("f.e" + i)), s);

            Assert.True(plan.Compacted);
            Assert.False(plan.Overflow);
            Assert.Equal(3, plan.Placements.Select(p => p.Position.X).Distinct().Count());
        }

        [Fact]
        public void Plan_FlagsOverflowWhenScreenIsFull()
        {
            var s = new Settings { GroupFilesByCategory = false };
            var plan = Plan(Enumerable.Range(0, 41).Select(i => File("f" + i + ".txt")), s);
            Assert.True(plan.Overflow);
            Assert.Equal(41, plan.Placements.Count);
            Assert.Equal(41, plan.Placements.Select(p => p.Position).Distinct().Count());
        }

        [Fact]
        public void Plan_NeverOverlapsIcons()
        {
            var s = new Settings();
            var items = Enumerable.Range(0, 12).Select(i => Folder("F" + i))
                .Concat(Enumerable.Range(0, 20).Select(i => File("f" + i + (i % 3 == 0 ? ".png" : ".lnk"))))
                .Concat(new[] { Virtual("Bin") });
            var plan = Plan(items, s);
            Assert.Equal(plan.Placements.Count, plan.Placements.Select(p => p.Position).Distinct().Count());
            Assert.All(plan.Placements, p => Assert.InRange(p.Position.X, Area.Left, Area.Right - Cell.Width));
        }

        [Fact]
        public void Plan_WithSnapToGrid_KeepsHalfCellFreeAtRightAndBottom()
        {
            var s = new Settings { GroupFilesByCategory = false };
            var items = Enumerable.Range(0, 3).Select(i => File("f" + i + ".txt")).ToList();
            var plan = LayoutEngine.Plan(LayoutEngine.BuildGroups(items, s), Area, Cell, s, snapToGrid: true);

            Assert.Equal(9, plan.Columns);
            Assert.Equal(3, plan.Rows);
            // Even if Explorer moves an icon half a cell right/down, it stays inside the work area.
            Assert.All(plan.Placements, p => Assert.True(p.Position.X + Cell.Width / 2 + Cell.Width <= Area.Right));
            Assert.All(plan.Placements, p => Assert.True(p.Position.Y + Cell.Height / 2 + Cell.Height <= Area.Bottom));
        }

        [Fact]
        public void Plan_UsesAreaOffset()
        {
            var s = new Settings();
            var area = new Rectangle(1920, 40, 758, 408);
            var plan = LayoutEngine.Plan(LayoutEngine.BuildGroups(new[] { Folder("A") }, s), area, Cell, s);
            Assert.Equal(new Point(1924, 44), plan.Placements[0].Position);
        }
    }
}
