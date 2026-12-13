using System;
using System.Linq;

namespace DesktopOrganizer
{
    internal static class Program
    {
        [STAThread]
        private static int Main(string[] args)
        {
            if (args.Length > 0 && Cli.Commands.Contains(args[0], StringComparer.OrdinalIgnoreCase))
                return Cli.Run(args);

            return UI.App.Run(startInTray: args.Contains("--tray", StringComparer.OrdinalIgnoreCase));
        }
    }
}
