using System;
using System.Collections.Generic;
using System.Drawing;
using System.Linq;
using System.Runtime.InteropServices;

namespace DesktopOrganizer.Core
{
    public sealed class LayoutGroup
    {
        public LayoutGroup(string name, Side side, List<DesktopItem> items)
        {
            Name = name;
            Side = side;
            Items = items;
        }

        /// <summary>"System", "Folders", "Files" or a category name.</summary>
        public string Name { get; }

        public Side Side { get; }

        public List<DesktopItem> Items { get; }
    }

    public sealed class Placement
    {
        public DesktopItem Item { get; set; }

        public LayoutGroup Group { get; set; }

        public int Column { get; set; }

        public int Row { get; set; }

        public Point Position { get; set; }
    }

    public sealed class LayoutPlan
    {
        public List<LayoutGroup> Groups { get; set; } = new List<LayoutGroup>();

        public List<Placement> Placements { get; set; } = new List<Placement>();

        public Rectangle Area { get; set; }

        public Size Spacing { get; set; }

        public int Columns { get; set; }

        public int Rows { get; set; }

        /// <summary>Groups were packed tighter than the settings asked for, or moved off their side, to fit.</summary>
        public bool Compacted { get; set; }

        /// <summary>Some icons fall outside the work area even after compacting.</summary>
        public bool Overflow { get; set; }

        public Dictionary<string, Point> ToPositionMap()
        {
            var map = new Dictionary<string, Point>(StringComparer.OrdinalIgnoreCase);
            foreach (var p in Placements) map[p.Item.Key] = p.Position;
            return map;
        }
    }

    /// <summary>Pure layout logic: items + settings + screen geometry in, positions out. No shell access.</summary>
    public static class LayoutEngine
    {
        public const string SystemGroup = "System";
        public const string FoldersGroup = "Folders";
        public const string FilesGroup = "Files";

        /// <summary>
        /// Splits items into ordered groups: system items and folders on the folders side, then files
        /// (one group per category when enabled) on the files side. Empty groups are dropped.
        /// </summary>
        public static List<LayoutGroup> BuildGroups(IEnumerable<DesktopItem> items, Settings settings)
        {
            var all = items.ToList();
            var comparer = new ItemComparer(settings.SortBy, settings.Descending);
            var groups = new List<LayoutGroup>
            {
                new LayoutGroup(SystemGroup, settings.FoldersSide, Sorted(all.Where(i => i.Kind == ItemKind.System), comparer)),
                new LayoutGroup(FoldersGroup, settings.FoldersSide, Sorted(all.Where(i => i.Kind == ItemKind.Folder), comparer)),
            };

            var files = all.Where(i => i.Kind == ItemKind.File).ToList();
            if (settings.GroupFilesByCategory)
            {
                var names = settings.Categories.Select(c => c.Name).Concat(new[] { Settings.OtherCategory }).Distinct();
                var byCategory = files.ToLookup(f => settings.CategoryOf(f.Extension));
                groups.AddRange(names.Select(n => new LayoutGroup(n, settings.FilesSide, Sorted(byCategory[n], comparer))));
            }
            else
            {
                groups.Add(new LayoutGroup(FilesGroup, settings.FilesSide, Sorted(files, comparer)));
            }

            groups.RemoveAll(g => g.Items.Count == 0);
            return groups;
        }

        private static List<DesktopItem> Sorted(IEnumerable<DesktopItem> items, IComparer<DesktopItem> comparer)
        {
            var list = items.ToList();
            list.Sort(comparer);
            return list;
        }

        /// <summary>
        /// Places groups column by column (top to bottom), left-side groups growing rightwards from the left edge and
        /// right-side groups growing leftwards from the right edge. If that does not fit, it retries without the
        /// per-group column breaks, then as one sequence from the left; whatever still does not fit overflows.
        /// </summary>
        /// <param name="snapToGrid">
        /// Explorer's "Align icons to grid" is on: it will move each icon up to half a cell onto its own grid, so half a
        /// cell is kept free at the right and bottom edges to stop icons being pushed off the screen. Positions that are
        /// at least one cell apart never snap onto the same grid point, so icons still cannot overlap.
        /// </param>
        public static LayoutPlan Plan(List<LayoutGroup> groups, Rectangle area, Size spacing, Settings settings, bool snapToGrid = false)
        {
            if (spacing.Width <= 0 || spacing.Height <= 0) throw new ArgumentException("Spacing must be positive.", nameof(spacing));

            int margin = settings.Margin;
            var usable = snapToGrid
                ? new Rectangle(area.X, area.Y, area.Width - spacing.Width / 2, area.Height - spacing.Height / 2)
                : area;
            int columns = Math.Max(1, (usable.Width - 2 * margin) / spacing.Width);
            int rows = Math.Max(1, (usable.Height - 2 * margin) / spacing.Height);
            var plan = new LayoutPlan { Groups = groups, Area = area, Spacing = spacing, Columns = columns, Rows = rows };

            var left = groups.Where(g => g.Side == Side.Left).ToList();
            var right = groups.Where(g => g.Side == Side.Right).ToList();

            foreach (bool breaks in settings.NewColumnPerGroup ? new[] { true, false } : new[] { false })
            {
                var l = Flow(left, rows, breaks, out int leftCols);
                var r = Flow(right, rows, breaks, out int rightCols);
                if (leftCols + rightCols <= columns)
                {
                    plan.Compacted = breaks != settings.NewColumnPerGroup;
                    Emit(plan, l, c => area.X + margin + c * spacing.Width, margin);
                    Emit(plan, r, c => usable.Right - margin - (c + 1) * spacing.Width, margin);
                    return plan;
                }
            }

            var single = Flow(left.Concat(right).ToList(), rows, false, out int usedCols);
            plan.Compacted = true;
            plan.Overflow = usedCols > columns;
            Emit(plan, single, c => area.X + margin + c * spacing.Width, margin);
            return plan;
        }

        private static List<Placement> Flow(List<LayoutGroup> groups, int rows, bool breakPerGroup, out int usedColumns)
        {
            var result = new List<Placement>();
            int col = 0, row = 0;
            foreach (var group in groups)
            {
                if (breakPerGroup && row > 0)
                {
                    col++;
                    row = 0;
                }
                foreach (var item in group.Items)
                {
                    if (row == rows)
                    {
                        col++;
                        row = 0;
                    }
                    result.Add(new Placement { Item = item, Group = group, Column = col, Row = row });
                    row++;
                }
            }
            usedColumns = result.Count == 0 ? 0 : (row == 0 ? col : col + 1);
            return result;
        }

        private static void Emit(LayoutPlan plan, List<Placement> placements, Func<int, int> columnX, int margin)
        {
            foreach (var p in placements)
            {
                p.Position = new Point(columnX(p.Column), plan.Area.Y + margin + p.Row * plan.Spacing.Height);
                plan.Placements.Add(p);
            }
        }
    }

    /// <summary>Orders items by the chosen key, falling back to Explorer-style natural name order.</summary>
    public sealed class ItemComparer : IComparer<DesktopItem>
    {
        private readonly SortKey _key;
        private readonly bool _descending;

        public ItemComparer(SortKey key, bool descending)
        {
            _key = key;
            _descending = descending;
        }

        public int Compare(DesktopItem a, DesktopItem b)
        {
            int result;
            switch (_key)
            {
                case SortKey.Extension:
                    result = string.Compare(a.Extension, b.Extension, StringComparison.OrdinalIgnoreCase);
                    break;
                case SortKey.Size:
                    result = a.Size.CompareTo(b.Size);
                    break;
                case SortKey.Modified:
                    result = a.Modified.CompareTo(b.Modified);
                    break;
                case SortKey.Created:
                    result = a.Created.CompareTo(b.Created);
                    break;
                default:
                    result = 0;
                    break;
            }
            if (result == 0) result = NaturalCompare(a.DisplayName, b.DisplayName);
            if (result == 0) result = string.Compare(a.Key, b.Key, StringComparison.OrdinalIgnoreCase);
            return _descending ? -result : result;
        }

        /// <summary>Same ordering as Explorer ("file2" before "file10").</summary>
        public static int NaturalCompare(string a, string b) => StrCmpLogicalW(a ?? "", b ?? "");

        [DllImport("shlwapi.dll", CharSet = CharSet.Unicode)]
        private static extern int StrCmpLogicalW(string psz1, string psz2);
    }
}
