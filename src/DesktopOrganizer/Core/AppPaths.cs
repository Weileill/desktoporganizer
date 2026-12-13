using System;
using System.IO;

namespace DesktopOrganizer.Core
{
    internal static class AppPaths
    {
        public static string DataDirectory =>
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "DesktopOrganizer");

        public static string BackupDirectory => Path.Combine(DataDirectory, "backups");
    }
}
