using System;
using System.IO;
using System.Linq;
using DesktopOrganizer.Core;
using DesktopOrganizer.Shell;

namespace DesktopOrganizer
{
    /// <summary>Command-line mode. Returns a process exit code.</summary>
    internal static class Cli
    {
        public static readonly string[] Commands = { "arrange", "restore", "undo", "list", "help", "--help", "-h", "/?" };

        public static int Run(string[] args)
        {
            AttachParentConsole();
            try
            {
                string settingsPath = OptionValue(args, "--settings");
                switch (args[0].ToLowerInvariant())
                {
                    case "arrange":
                        return Arrange(Settings.Load(settingsPath), args.Contains("--dry-run"), !args.Contains("--no-backup"));
                    case "restore":
                        return Restore(args.Skip(1).FirstOrDefault(a => !a.StartsWith("--", StringComparison.Ordinal)));
                    case "undo":
                        return Undo();
                    case "list":
                        return List();
                    default:
                        Console.WriteLine(Usage);
                        return 0;
                }
            }
            catch (Exception ex)
            {
                Console.Error.WriteLine("Error: " + ex.Message);
                return 1;
            }
        }

        private static int Arrange(Settings settings, bool dryRun, bool backup)
        {
            if (dryRun)
            {
                var plan = Organizer.Preview(settings);
                PrintPlan(plan);
                return 0;
            }

            var result = Organizer.Arrange(settings, backup);
            PrintPlan(result.Plan);
            if (result.AutoArrangeTurnedOff) Console.WriteLine("Note: Explorer's \"Auto arrange icons\" was turned off so icons can be positioned.");
            Console.WriteLine($"Moved {result.Moved} icons.");
            if (result.Mismatched > 0) Console.WriteLine($"Warning: {result.Mismatched} icons did not land exactly where planned (is \"Align icons to grid\" on?).");
            if (result.BackupPath != null) Console.WriteLine($"Previous layout saved to {result.BackupPath} (run 'DesktopOrganizer undo' to restore).");
            return 0;
        }

        private static int Restore(string path)
        {
            path = path ?? SnapshotStore.Latest();
            if (path == null || !File.Exists(path))
            {
                Console.Error.WriteLine("No backup found.");
                return 1;
            }
            int moved = Organizer.Restore(SnapshotStore.Load(path));
            Console.WriteLine($"Restored {moved} icons from {path}.");
            return 0;
        }

        private static int Undo()
        {
            int? moved = Organizer.Undo();
            if (moved == null)
            {
                Console.Error.WriteLine("No backup found.");
                return 1;
            }
            Console.WriteLine($"Restored {moved} icons from the latest backup.");
            return 0;
        }

        private static int List()
        {
            using (var view = DesktopView.Open())
                Console.WriteLine($"# cell {view.Spacing.Width}x{view.Spacing.Height}, auto-arrange {(view.AutoArrange ? "on" : "off")}, align-to-grid {(view.SnapToGrid ? "on" : "off")}");
            foreach (var item in Organizer.ListItems().OrderBy(i => i.Position.X).ThenBy(i => i.Position.Y))
                Console.WriteLine($"{item.Position.X,6} {item.Position.Y,6}  {item.Kind,-6}  {item.DisplayName}");
            return 0;
        }

        private static void PrintPlan(LayoutPlan plan)
        {
            Console.WriteLine($"Work area {plan.Area.Width}x{plan.Area.Height}, cell {plan.Spacing.Width}x{plan.Spacing.Height}, grid {plan.Columns}x{plan.Rows}");
            foreach (var g in plan.Groups)
                Console.WriteLine($"  {g.Side,-5}  {g.Name,-10} {g.Items.Count,4} items");
            if (plan.Compacted) Console.WriteLine("Note: groups were packed together to fit the screen.");
            if (plan.Overflow) Console.WriteLine("Warning: not all icons fit on the screen; some are placed off-screen. Try smaller icons.");
        }

        private static string OptionValue(string[] args, string name)
        {
            int i = Array.FindIndex(args, a => string.Equals(a, name, StringComparison.OrdinalIgnoreCase));
            return i >= 0 && i + 1 < args.Length ? args[i + 1] : null;
        }

        private static void AttachParentConsole()
        {
            // A WinExe has no console of its own. Borrow the caller's. If output goes to a pipe or file, keep writing
            // there, but in the caller console's code page, since that is what the shell will decode it with.
            if (!Console.IsOutputRedirected)
            {
                NativeMethods.AttachConsole(NativeMethods.ATTACH_PARENT_PROCESS);
                return;
            }

            var stdout = Console.OpenStandardOutput(); // grab the pipe handle before attaching can replace it
            var encoding = System.Text.Encoding.Default;
            if (NativeMethods.AttachConsole(NativeMethods.ATTACH_PARENT_PROCESS))
            {
                uint cp = NativeMethods.GetConsoleOutputCP();
                NativeMethods.FreeConsole();
                try { if (cp != 0) encoding = System.Text.Encoding.GetEncoding((int)cp); } catch (ArgumentException) { } catch (NotSupportedException) { }
            }
            if (encoding.CodePage == 65001) encoding = new System.Text.UTF8Encoding(false);
            Console.SetOut(new StreamWriter(stdout, encoding) { AutoFlush = true });
            if (Console.IsErrorRedirected)
                Console.SetError(new StreamWriter(Console.OpenStandardError(), encoding) { AutoFlush = true });
        }

        public const string Usage = @"Desktop Organizer - arranges Windows desktop icons.

Usage:
  DesktopOrganizer                      Open the settings window
  DesktopOrganizer --tray               Start minimized to the notification area
  DesktopOrganizer arrange [options]    Arrange icons now
      --dry-run                         Show the plan without moving anything
      --no-backup                       Do not save the current layout first
      --settings <file>                 Use this settings file instead of the default
  DesktopOrganizer undo                 Restore the most recent backup (repeat to go further back)
  DesktopOrganizer restore [file]       Restore a backup file (default: the most recent)
  DesktopOrganizer list                 List desktop icons and their positions

Settings: %APPDATA%\DesktopOrganizer\settings.json
Backups:  %APPDATA%\DesktopOrganizer\backups\";
    }
}
