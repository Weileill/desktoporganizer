using System;
using System.Runtime.InteropServices;
using System.Text;

namespace DesktopOrganizer.Shell
{
    [StructLayout(LayoutKind.Sequential)]
    internal struct POINT
    {
        public int X;
        public int Y;

        public POINT(int x, int y)
        {
            X = x;
            Y = y;
        }
    }

    // COM interface declarations from shobjidl_core.h / exdisp.h.
    // Methods are listed in vtable order; methods we never call keep loose signatures.

    [ComImport, Guid("85CB6900-4D95-11CF-960C-0080C7F4EE85"), InterfaceType(ComInterfaceType.InterfaceIsDual)]
    internal interface IShellWindows
    {
        int Count { get; }

        [return: MarshalAs(UnmanagedType.IDispatch)]
        object Item([In, MarshalAs(UnmanagedType.Struct)] object index);

        [return: MarshalAs(UnmanagedType.IUnknown)]
        object _NewEnum();

        int Register([MarshalAs(UnmanagedType.IDispatch)] object pid, int hwnd, int swClass);

        int RegisterPending(int lThreadId, [In, MarshalAs(UnmanagedType.Struct)] ref object pvarloc,
            [In, MarshalAs(UnmanagedType.Struct)] ref object pvarlocRoot, int swClass);

        void Revoke(int lCookie);

        void OnNavigate(int lCookie, [In, MarshalAs(UnmanagedType.Struct)] ref object pvarLoc);

        void OnActivated(int lCookie, [MarshalAs(UnmanagedType.VariantBool)] bool fActive);

        [return: MarshalAs(UnmanagedType.IDispatch)]
        object FindWindowSW([In, MarshalAs(UnmanagedType.Struct)] ref object pvarLoc,
            [In, MarshalAs(UnmanagedType.Struct)] ref object pvarLocRoot, int swClass, out int pHWND, int swfwOptions);

        void OnCreated(int lCookie, [MarshalAs(UnmanagedType.IUnknown)] object punk);

        void ProcessAttachDetach([MarshalAs(UnmanagedType.VariantBool)] bool fAttach);
    }

    [ComImport, Guid("6D5140C1-7436-11CE-8034-00AA006009FA"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    internal interface IComServiceProvider
    {
        [PreserveSig]
        int QueryService(ref Guid guidService, ref Guid riid, out IntPtr ppvObject);
    }

    [ComImport, Guid("000214E2-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    internal interface IShellBrowser
    {
        void GetWindow(out IntPtr phwnd);
        void ContextSensitiveHelp(bool fEnterMode);
        void InsertMenusSB(IntPtr hmenuShared, IntPtr lpMenuWidths);
        void SetMenuSB(IntPtr hmenuShared, IntPtr holemenuRes, IntPtr hwndActiveObject);
        void RemoveMenusSB(IntPtr hmenuShared);
        void SetStatusTextSB(IntPtr pszStatusText);
        void EnableModelessSB(bool fEnable);
        void TranslateAcceleratorSB(IntPtr pmsg, ushort wID);
        void BrowseObject(IntPtr pidl, uint wFlags);
        void GetViewStateStream(uint grfMode, out IntPtr ppStrm);
        void GetControlWindow(uint id, out IntPtr phwnd);
        void SendControlMsg(uint id, uint uMsg, IntPtr wParam, IntPtr lParam, out IntPtr pret);
        void QueryActiveShellView([MarshalAs(UnmanagedType.Interface)] out IShellView ppshv);
    }

    [ComImport, Guid("000214E3-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    internal interface IShellView
    {
        void GetWindow(out IntPtr phwnd);
    }

    [ComImport, Guid("1AF3A467-214F-4298-908E-06B03E0B39F9"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    internal interface IFolderView2
    {
        // IFolderView
        void GetCurrentViewMode(out uint pViewMode);
        void SetCurrentViewMode(uint viewMode);
        void GetFolder(ref Guid riid, [MarshalAs(UnmanagedType.Interface)] out object ppv);
        void Item(int iItemIndex, out IntPtr ppidl);
        void ItemCount(uint uFlags, out int pcItems);
        void Items(uint uFlags, ref Guid riid, [MarshalAs(UnmanagedType.Interface)] out object ppv);
        void GetSelectionMarkedItem(out int piItem);
        void GetFocusedItem(out int piItem);
        void GetItemPosition(IntPtr pidl, out POINT ppt);
        void GetSpacing(out POINT ppt);
        void GetDefaultSpacing(out POINT ppt);
        [PreserveSig] int GetAutoArrange();
        void SelectItem(int iItem, uint dwFlags);
        void SelectAndPositionItems(uint cidl, [MarshalAs(UnmanagedType.LPArray)] IntPtr[] apidl,
            [MarshalAs(UnmanagedType.LPArray)] POINT[] apt, uint dwFlags);

        // IFolderView2
        void SetGroupBy(IntPtr key, bool fAscending);
        void GetGroupBy(IntPtr pkey, out bool pfAscending);
        void SetViewProperty(IntPtr pidl, IntPtr propkey, IntPtr propvar);
        void GetViewProperty(IntPtr pidl, IntPtr propkey, IntPtr ppropvar);
        void SetTileViewProperties(IntPtr pidl, IntPtr pszPropList);
        void SetExtendedTileViewProperties(IntPtr pidl, IntPtr pszPropList);
        void SetText(int iType, IntPtr pwszText);
        void SetCurrentFolderFlags(uint dwMask, uint dwFlags);
        void GetCurrentFolderFlags(out uint pdwFlags);
    }

    [ComImport, Guid("000214E6-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    internal interface IShellFolder
    {
        void ParseDisplayName(IntPtr hwnd, IntPtr pbc, [MarshalAs(UnmanagedType.LPWStr)] string pszDisplayName,
            out uint pchEaten, out IntPtr ppidl, ref uint pdwAttributes);
        void EnumObjects(IntPtr hwnd, uint grfFlags, out IntPtr ppenumIDList);
        void BindToObject(IntPtr pidl, IntPtr pbc, ref Guid riid, out IntPtr ppv);
        void BindToStorage(IntPtr pidl, IntPtr pbc, ref Guid riid, out IntPtr ppv);
        [PreserveSig] int CompareIDs(IntPtr lParam, IntPtr pidl1, IntPtr pidl2);
        void CreateViewObject(IntPtr hwndOwner, ref Guid riid, out IntPtr ppv);
        void GetAttributesOf(uint cidl, [MarshalAs(UnmanagedType.LPArray)] IntPtr[] apidl, ref uint rgfInOut);
        void GetUIObjectOf(IntPtr hwndOwner, uint cidl, [MarshalAs(UnmanagedType.LPArray)] IntPtr[] apidl,
            ref Guid riid, IntPtr rgfReserved, out IntPtr ppv);
        // pName points to a caller-allocated STRRET buffer (layout differs between x86 and x64).
        void GetDisplayNameOf(IntPtr pidl, uint uFlags, IntPtr pName);
    }

    internal static class ShellConsts
    {
        public static readonly Guid CLSID_ShellWindows = new Guid("9BA05972-F6A8-11CF-A442-00A0C90A8F39");
        public static readonly Guid SID_STopLevelBrowser = new Guid("4C96BE40-915C-11CF-99D3-00AA004AE837");
        public static readonly Guid IID_IShellBrowser = new Guid("000214E2-0000-0000-C000-000000000046");
        public static readonly Guid IID_IShellFolder = new Guid("000214E6-0000-0000-C000-000000000046");

        public const int CSIDL_DESKTOP = 0;
        public const int SWC_DESKTOP = 8;
        public const int SWFO_NEEDDISPATCH = 1;

        public const uint SVGIO_ALLVIEW = 2;
        public const uint SVSI_POSITIONITEM = 0x80;

        public const uint FWF_AUTOARRANGE = 0x1;
        public const uint FWF_SNAPTOGRID = 0x4;

        public const uint SHGDN_NORMAL = 0x0;
        public const uint SHGDN_INFOLDER = 0x1;
        public const uint SHGDN_FORPARSING = 0x8000;

        public const uint SFGAO_STREAM = 0x00400000;
        public const uint SFGAO_FOLDER = 0x20000000;
        public const uint SFGAO_FILESYSTEM = 0x40000000;
        public const uint SFGAO_LINK = 0x00010000;
    }

    internal static class NativeMethods
    {
        [DllImport("shlwapi.dll", CharSet = CharSet.Unicode)]
        public static extern int StrRetToBufW(IntPtr pstr, IntPtr pidl, StringBuilder pszBuf, uint cchBuf);

        [DllImport("user32.dll")]
        public static extern IntPtr SendMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

        public const uint LVM_GETEDITCONTROL = 0x1018;

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        public static extern IntPtr FindWindowEx(IntPtr hwndParent, IntPtr hwndChildAfter, string lpszClass, string lpszWindow);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool ScreenToClient(IntPtr hWnd, ref POINT lpPoint);

        [DllImport("kernel32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool AttachConsole(int dwProcessId);

        [DllImport("kernel32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool FreeConsole();

        [DllImport("kernel32.dll")]
        public static extern uint GetConsoleOutputCP();

        public const int ATTACH_PARENT_PROCESS = -1;
    }
}
