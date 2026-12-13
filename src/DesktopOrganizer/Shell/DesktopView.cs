using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows.Forms;
using DesktopOrganizer.Core;

namespace DesktopOrganizer.Shell
{
    /// <summary>
    /// Wraps the IFolderView of the Explorer desktop. Must be used on an STA thread.
    /// Items are re-read on every call so pidls never outlive a single operation.
    /// </summary>
    internal sealed class DesktopView : IDisposable
    {
        private readonly IFolderView2 _view;
        private readonly IShellFolder _folder;
        private readonly IntPtr _listView;

        private DesktopView(IFolderView2 view, IShellFolder folder, IntPtr listView)
        {
            _view = view;
            _folder = folder;
            _listView = listView;
        }

        public static DesktopView Open()
        {
            var shellWindows = (IShellWindows)Activator.CreateInstance(Type.GetTypeFromCLSID(ShellConsts.CLSID_ShellWindows));
            try
            {
                object loc = ShellConsts.CSIDL_DESKTOP;
                object root = null;
                object disp = shellWindows.FindWindowSW(ref loc, ref root, ShellConsts.SWC_DESKTOP, out _, ShellConsts.SWFO_NEEDDISPATCH);
                if (disp == null)
                    throw new InvalidOperationException("Explorer desktop window not found. Is explorer.exe running?");

                var provider = (IComServiceProvider)disp;
                Guid sid = ShellConsts.SID_STopLevelBrowser;
                Guid iid = ShellConsts.IID_IShellBrowser;
                Marshal.ThrowExceptionForHR(provider.QueryService(ref sid, ref iid, out IntPtr browserPtr));
                IShellBrowser browser;
                try
                {
                    browser = (IShellBrowser)Marshal.GetObjectForIUnknown(browserPtr);
                }
                finally
                {
                    Marshal.Release(browserPtr);
                }

                browser.QueryActiveShellView(out IShellView shellView);
                var folderView = (IFolderView2)shellView;

                Guid iidFolder = ShellConsts.IID_IShellFolder;
                folderView.GetFolder(ref iidFolder, out object folderObj);

                shellView.GetWindow(out IntPtr defView);
                IntPtr listView = NativeMethods.FindWindowEx(defView, IntPtr.Zero, "SysListView32", null);
                if (listView == IntPtr.Zero)
                    throw new InvalidOperationException("Desktop list view window not found.");

                return new DesktopView(folderView, (IShellFolder)folderObj, listView);
            }
            finally
            {
                Marshal.ReleaseComObject(shellWindows);
            }
        }

        /// <summary>Grid cell size used by the desktop for the current icon size.</summary>
        public Size Spacing
        {
            get
            {
                _view.GetSpacing(out POINT pt);
                return new Size(pt.X, pt.Y);
            }
        }

        public uint FolderFlags
        {
            get
            {
                _view.GetCurrentFolderFlags(out uint flags);
                return flags;
            }
        }

        public bool AutoArrange => (FolderFlags & ShellConsts.FWF_AUTOARRANGE) != 0;

        public bool SnapToGrid => (FolderFlags & ShellConsts.FWF_SNAPTOGRID) != 0;

        public void SetFolderFlag(uint flag, bool on) => _view.SetCurrentFolderFlags(flag, on ? flag : 0);

        /// <summary>True while an in-place rename edit box is open on the desktop.</summary>
        public bool IsRenaming => NativeMethods.SendMessage(_listView, NativeMethods.LVM_GETEDITCONTROL, IntPtr.Zero, IntPtr.Zero) != IntPtr.Zero;

        /// <summary>Work area of every monitor, in list-view client coordinates. Primary monitor first.</summary>
        public List<Rectangle> GetWorkAreas()
        {
            var result = new List<Rectangle>();
            foreach (var screen in Screen.AllScreens)
            {
                var area = ToClient(screen.WorkingArea);
                if (screen.Primary) result.Insert(0, area);
                else result.Add(area);
            }
            return result;
        }

        private Rectangle ToClient(Rectangle screenRect)
        {
            var tl = new POINT(screenRect.Left, screenRect.Top);
            NativeMethods.ScreenToClient(_listView, ref tl);
            return new Rectangle(tl.X, tl.Y, screenRect.Width, screenRect.Height);
        }

        public List<DesktopItem> ReadItems()
        {
            var items = new List<DesktopItem>();
            ForEachPidl((pidl, _) => items.Add(Describe(pidl)));
            return items;
        }

        /// <summary>Moves the given items (by Key). Unknown keys are ignored. Returns how many were moved.</summary>
        public int SetPositions(IDictionary<string, Point> positions)
        {
            var pidls = new List<IntPtr>();
            var points = new List<POINT>();
            ForEachPidl((pidl, keepAlive) =>
            {
                string key = GetName(pidl, ShellConsts.SHGDN_FORPARSING);
                if (key != null && positions.TryGetValue(key, out Point p))
                {
                    pidls.Add(pidl);
                    points.Add(new POINT(p.X, p.Y));
                    keepAlive();
                }
            }, () =>
            {
                if (pidls.Count > 0)
                    _view.SelectAndPositionItems((uint)pidls.Count, pidls.ToArray(), points.ToArray(), ShellConsts.SVSI_POSITIONITEM);
            });
            return pidls.Count;
        }

        /// <summary>
        /// Calls <paramref name="visit"/> for every item pidl. Pidls are freed afterwards; a visitor may call the
        /// supplied keepAlive action to defer freeing until <paramref name="beforeFree"/> has run.
        /// </summary>
        private void ForEachPidl(Action<IntPtr, Action> visit, Action beforeFree = null)
        {
            _view.ItemCount(ShellConsts.SVGIO_ALLVIEW, out int count);
            var deferred = new List<IntPtr>();
            try
            {
                for (int i = 0; i < count; i++)
                {
                    _view.Item(i, out IntPtr pidl);
                    bool keep = false;
                    try
                    {
                        visit(pidl, () => keep = true);
                    }
                    finally
                    {
                        if (keep) deferred.Add(pidl);
                        else Marshal.FreeCoTaskMem(pidl);
                    }
                }
                beforeFree?.Invoke();
            }
            finally
            {
                foreach (var p in deferred) Marshal.FreeCoTaskMem(p);
            }
        }

        private DesktopItem Describe(IntPtr pidl)
        {
            uint attrs = ShellConsts.SFGAO_FOLDER | ShellConsts.SFGAO_FILESYSTEM | ShellConsts.SFGAO_STREAM;
            _folder.GetAttributesOf(1, new[] { pidl }, ref attrs);
            _view.GetItemPosition(pidl, out POINT pos);

            var item = new DesktopItem
            {
                Key = GetName(pidl, ShellConsts.SHGDN_FORPARSING),
                DisplayName = GetName(pidl, ShellConsts.SHGDN_NORMAL | ShellConsts.SHGDN_INFOLDER),
                Position = new Point(pos.X, pos.Y),
            };

            bool fileSystem = (attrs & ShellConsts.SFGAO_FILESYSTEM) != 0 && item.Key != null && !item.Key.StartsWith("::", StringComparison.Ordinal);
            if (!fileSystem)
            {
                item.Kind = ItemKind.System;
                return item;
            }

            item.Path = item.Key;
            if (Directory.Exists(item.Path))
            {
                item.Kind = ItemKind.Folder;
                var info = new DirectoryInfo(item.Path);
                item.Modified = info.LastWriteTime;
                item.Created = info.CreationTime;
            }
            else
            {
                item.Kind = ItemKind.File;
                item.Extension = System.IO.Path.GetExtension(item.Path).ToLowerInvariant();
                var info = new FileInfo(item.Path);
                if (info.Exists)
                {
                    item.Size = info.Length;
                    item.Modified = info.LastWriteTime;
                    item.Created = info.CreationTime;
                }
            }
            return item;
        }

        private string GetName(IntPtr pidl, uint flags)
        {
            // STRRET is at most 4 + 4 (padding) + 260 bytes; 600 is comfortably larger on any architecture.
            IntPtr strret = Marshal.AllocCoTaskMem(600);
            try
            {
                _folder.GetDisplayNameOf(pidl, flags, strret);
                var sb = new StringBuilder(1024);
                return NativeMethods.StrRetToBufW(strret, pidl, sb, (uint)sb.Capacity) == 0 ? sb.ToString() : null;
            }
            catch (COMException)
            {
                return null;
            }
            finally
            {
                Marshal.FreeCoTaskMem(strret);
            }
        }

        public void Dispose()
        {
            Marshal.ReleaseComObject(_folder);
            Marshal.ReleaseComObject(_view);
        }
    }
}
