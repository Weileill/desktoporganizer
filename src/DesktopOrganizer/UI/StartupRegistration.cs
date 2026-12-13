using System.Windows.Forms;
using Microsoft.Win32;

namespace DesktopOrganizer.UI
{
    /// <summary>Per-user "start with Windows" entry under HKCU\...\Run.</summary>
    internal static class StartupRegistration
    {
        private const string RunKey = @"Software\Microsoft\Windows\CurrentVersion\Run";
        private const string ValueName = "DesktopOrganizer";

        private static string Command => $"\"{Application.ExecutablePath}\" --tray";

        public static bool IsEnabled
        {
            get
            {
                using (var key = Registry.CurrentUser.OpenSubKey(RunKey))
                    return key?.GetValue(ValueName) is string s && s.Length > 0;
            }
        }

        public static void Set(bool enabled)
        {
            using (var key = Registry.CurrentUser.CreateSubKey(RunKey))
            {
                if (enabled) key.SetValue(ValueName, Command);
                else key.DeleteValue(ValueName, false);
            }
        }

        /// <summary>Keeps the entry pointing at this exe if the user moved it.</summary>
        public static void RefreshPath()
        {
            if (IsEnabled) Set(true);
        }
    }
}
