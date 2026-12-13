using System;
using System.Collections.Generic;
using System.IO;
using System.Windows.Forms;

namespace DesktopOrganizer.UI
{
    /// <summary>
    /// Raises <see cref="Changed"/> on the UI thread once the user and public desktop folders have been quiet for
    /// the given delay after an item was added, removed or renamed.
    /// </summary>
    internal sealed class DesktopWatcher : IDisposable
    {
        private readonly List<FileSystemWatcher> _watchers = new List<FileSystemWatcher>();
        private readonly Timer _debounce;

        public event EventHandler Changed;

        public DesktopWatcher(Control sync, int delaySeconds)
        {
            _debounce = new Timer { Interval = Math.Max(1, delaySeconds) * 1000 };
            _debounce.Tick += (s, e) =>
            {
                _debounce.Stop();
                Changed?.Invoke(this, EventArgs.Empty);
            };

            foreach (var folder in new[] { Environment.SpecialFolder.DesktopDirectory, Environment.SpecialFolder.CommonDesktopDirectory })
            {
                string path = Environment.GetFolderPath(folder);
                if (string.IsNullOrEmpty(path) || !Directory.Exists(path)) continue;
                var w = new FileSystemWatcher(path)
                {
                    IncludeSubdirectories = false,
                    NotifyFilter = NotifyFilters.FileName | NotifyFilters.DirectoryName,
                    SynchronizingObject = sync,
                };
                w.Created += OnEvent;
                w.Deleted += OnEvent;
                w.Renamed += OnEvent;
                w.EnableRaisingEvents = true;
                _watchers.Add(w);
            }
        }

        /// <summary>Starts (or restarts) the quiet-period countdown.</summary>
        public void Poke()
        {
            _debounce.Stop();
            _debounce.Start();
        }

        private void OnEvent(object sender, FileSystemEventArgs e)
        {
            if (string.Equals(Path.GetFileName(e.FullPath), "desktop.ini", StringComparison.OrdinalIgnoreCase)) return;
            Poke();
        }

        public void Dispose()
        {
            foreach (var w in _watchers) w.Dispose();
            _debounce.Dispose();
        }
    }
}
