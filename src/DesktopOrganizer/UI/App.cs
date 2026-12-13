using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;
using DesktopOrganizer.Core;

namespace DesktopOrganizer.UI
{
    internal static class App
    {
        /// <summary>Broadcast by a second instance to make the running one show its window.</summary>
        public static readonly int ShowMessage = RegisterWindowMessage("DesktopOrganizer.ShowWindow");

        public static int Run(bool startInTray)
        {
            using (var mutex = new Mutex(true, @"Local\DesktopOrganizer.SingleInstance", out bool first))
            {
                if (!first)
                {
                    if (!startInTray) PostMessage((IntPtr)0xFFFF, ShowMessage, IntPtr.Zero, IntPtr.Zero);
                    return 0;
                }

                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);

                Settings settings;
                try
                {
                    settings = Settings.Load();
                }
                catch (InvalidDataException ex)
                {
                    L.Init("auto");
                    MessageBox.Show(ex.Message, "Desktop Organizer", MessageBoxButtons.OK, MessageBoxIcon.Error);
                    return 1;
                }

                L.Init(settings.Language);
                StartupRegistration.RefreshPath();
                Application.Run(new MainForm(settings, startInTray));
                GC.KeepAlive(mutex);
                return 0;
            }
        }

        public static System.Drawing.Icon LoadIcon()
        {
            using (var s = typeof(App).Assembly.GetManifestResourceStream("DesktopOrganizer.app.ico"))
                return s != null ? new System.Drawing.Icon(s) : System.Drawing.SystemIcons.Application;
        }

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        private static extern int RegisterWindowMessage(string message);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool PostMessage(IntPtr hWnd, int msg, IntPtr wParam, IntPtr lParam);
    }
}
