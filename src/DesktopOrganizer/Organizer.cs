using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using DesktopOrganizer.Core;
using DesktopOrganizer.Shell;

namespace DesktopOrganizer
{
    internal sealed class ArrangeResult
    {
        public LayoutPlan Plan { get; set; }

        public int Moved { get; set; }

        /// <summary>Icons whose position after moving differs from the plan (snap-to-grid, a race with Explorer...).</summary>
        public int Mismatched { get; set; }

        public bool AutoArrangeTurnedOff { get; set; }

        public string BackupPath { get; set; }
    }

    /// <summary>Glue between the shell desktop view and the pure layout engine. Call on an STA thread.</summary>
    internal static class Organizer
    {
        /// <summary>Computes the layout for the current desktop without changing anything.</summary>
        public static LayoutPlan Preview(Settings settings)
        {
            using (var view = DesktopView.Open())
                return BuildPlan(view, view.ReadItems(), settings);
        }

        public static ArrangeResult Arrange(Settings settings, bool saveBackup = true)
        {
            using (var view = DesktopView.Open())
            {
                var items = view.ReadItems();
                var result = new ArrangeResult { Plan = BuildPlan(view, items, settings) };

                if (saveBackup)
                    result.BackupPath = SnapshotStore.Save(Snapshot.Of(items, view.FolderFlags));

                // Auto-arrange makes Explorer ignore positions, so it has to go.
                if (view.AutoArrange)
                {
                    view.SetFolderFlag(ShellConsts.FWF_AUTOARRANGE, false);
                    result.AutoArrangeTurnedOff = true;
                }

                var wanted = result.Plan.ToPositionMap();
                result.Moved = view.SetPositions(wanted);
                result.Mismatched = CountMismatches(view.ReadItems(), wanted, result.Plan.Spacing);
                return result;
            }
        }

        /// <summary>Restores a saved layout, including the auto-arrange setting it had. Returns icons moved.</summary>
        public static int Restore(Snapshot snapshot)
        {
            using (var view = DesktopView.Open())
            {
                view.SetFolderFlag(ShellConsts.FWF_AUTOARRANGE, false);
                var map = new Dictionary<string, Point>(StringComparer.OrdinalIgnoreCase);
                foreach (var e in snapshot.Items) map[e.Key] = new Point(e.X, e.Y);
                int moved = view.SetPositions(map);

                foreach (uint flag in new[] { ShellConsts.FWF_AUTOARRANGE, ShellConsts.FWF_SNAPTOGRID })
                {
                    bool was = (snapshot.FolderFlags & flag) != 0;
                    if (((view.FolderFlags & flag) != 0) != was) view.SetFolderFlag(flag, was);
                }
                return moved;
            }
        }

        /// <summary>Restores the newest backup and removes it, so repeated undo walks further back. Null if none.</summary>
        public static int? Undo()
        {
            string latest = SnapshotStore.Latest();
            if (latest == null) return null;
            int moved = Restore(SnapshotStore.Load(latest));
            File.Delete(latest);
            return moved;
        }

        public static List<DesktopItem> ListItems()
        {
            using (var view = DesktopView.Open())
                return view.ReadItems();
        }

        /// <summary>True while the user is renaming an icon on the desktop; arranging then would cancel the edit.</summary>
        public static bool IsUserRenaming()
        {
            using (var view = DesktopView.Open())
                return view.IsRenaming;
        }

        private static LayoutPlan BuildPlan(DesktopView view, List<DesktopItem> items, Settings settings)
        {
            var areas = view.GetWorkAreas();
            var area = areas[settings.Monitor < areas.Count ? settings.Monitor : 0];
            return LayoutEngine.Plan(LayoutEngine.BuildGroups(items, settings), area, view.Spacing, settings, view.SnapToGrid);
        }

        /// <summary>
        /// With "Align icons to grid" on, Explorer nudges icons onto its own grid (sometimes a moment later), which is harmless.
        /// Only an icon more than half a cell away from its planned spot counts as misplaced.
        /// </summary>
        private static int CountMismatches(List<DesktopItem> after, Dictionary<string, Point> wanted, Size cell)
        {
            return after.Count(i => i.Key != null && wanted.TryGetValue(i.Key, out Point p)
                && (Math.Abs(p.X - i.Position.X) * 2 > cell.Width || Math.Abs(p.Y - i.Position.Y) * 2 > cell.Height));
        }
    }
}
