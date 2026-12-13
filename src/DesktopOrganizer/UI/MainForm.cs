using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Windows.Forms;
using DesktopOrganizer.Core;

namespace DesktopOrganizer.UI
{
    internal sealed class MainForm : Form
    {
        private sealed class Option<T>
        {
            public Option(T value, string text)
            {
                Value = value;
                Text = text;
            }

            public T Value { get; }

            public string Text { get; }

            public override string ToString() => Text;
        }

        private Settings _settings;
        private DateTime _settingsStamp;
        private bool _loading;
        private bool _allowShow;
        private bool _exiting;
        private bool _trayHintShown;
        private DesktopWatcher _watcher;

        private readonly ComboBox _foldersSide = NewCombo();
        private readonly ComboBox _filesSide = NewCombo();
        private readonly ComboBox _sortBy = NewCombo();
        private readonly ComboBox _monitor = NewCombo();
        private readonly ComboBox _language = NewCombo();
        private readonly CheckBox _descending = NewCheck(L.T("Descending order", "遞減排序"));
        private readonly CheckBox _groupByType = NewCheck(L.T("Group files by type", "檔案依類型分組"));
        private readonly CheckBox _newColumn = NewCheck(L.T("Start each group in a new column", "每個群組從新的一欄開始"));
        private readonly CheckBox _watch = NewCheck(L.T("Re-arrange automatically when desktop items change", "桌面項目變動時自動重新整理"));
        private readonly CheckBox _startup = NewCheck(L.T("Start with Windows (in the notification area)", "開機時自動啟動（常駐系統匣）"));
        private readonly PreviewPanel _preview = new PreviewPanel { Dock = DockStyle.Fill };
        private readonly ToolStripStatusLabel _status = new ToolStripStatusLabel { Spring = true, TextAlign = ContentAlignment.MiddleLeft };
        private readonly NotifyIcon _tray = new NotifyIcon();
        private readonly ToolStripMenuItem _trayWatch;

        public MainForm(Settings settings, bool startInTray)
        {
            _settings = settings;
            _settingsStamp = SettingsStamp();
            _allowShow = !startInTray;

            AutoScaleMode = AutoScaleMode.Dpi;
            AutoScaleDimensions = new SizeF(96F, 96F);
            Font = SystemFonts.MessageBoxFont;
            Text = "Desktop Organizer";
            Icon = App.LoadIcon();
            StartPosition = FormStartPosition.CenterScreen;
            ClientSize = new Size(900, 540);
            MinimumSize = new Size(760, 480);

            BuildLayout();

            _trayWatch = new ToolStripMenuItem(L.T("Re-arrange automatically", "自動重新整理"), null, (s, e) => _watch.Checked = !_watch.Checked);
            BuildTray();

            PopulateControls();
            ApplyWatcher();

            if (startInTray) CreateHandle(); // Needed for the watcher and the "show window" broadcast while hidden.
        }

        // ---------------------------------------------------------------- layout

        private void BuildLayout()
        {
            var layoutBox = NewGroup(L.T("Layout", "排列方式"));
            var layout = NewTable();
            AddRow(layout, L.T("Folders on", "資料夾放在"), _foldersSide);
            AddRow(layout, L.T("Files on", "檔案放在"), _filesSide);
            AddRow(layout, L.T("Sort by", "排序依據"), _sortBy);
            AddRow(layout, null, _descending);
            AddRow(layout, null, _groupByType);
            AddRow(layout, null, _newColumn);
            AddRow(layout, L.T("Monitor", "螢幕"), _monitor);
            layoutBox.Controls.Add(layout);

            var autoBox = NewGroup(L.T("Automation", "自動化"));
            var auto = NewTable();
            AddRow(auto, null, _watch);
            AddRow(auto, null, _startup);
            AddRow(auto, L.T("Language", "語言"), _language);
            autoBox.Controls.Add(auto);

            var arrange = NewButton(L.T("Arrange now", "立即整理"), (s, e) => ArrangeNow());
            arrange.Font = new Font(Font, FontStyle.Bold);
            AcceptButton = arrange;
            var buttons = new FlowLayoutPanel { AutoSize = true, FlowDirection = FlowDirection.LeftToRight, WrapContents = true, Dock = DockStyle.Top, Margin = new Padding(0, 6, 0, 0) };
            buttons.Controls.Add(arrange);
            buttons.Controls.Add(NewButton(L.T("Undo", "復原"), (s, e) => Undo()));
            buttons.Controls.Add(NewButton(L.T("Edit categories…", "編輯分類…"), (s, e) => EditSettingsFile()));
            buttons.Controls.Add(NewButton(L.T("Backups folder", "備份資料夾"), (s, e) => OpenBackups()));

            var left = new FlowLayoutPanel { FlowDirection = FlowDirection.TopDown, WrapContents = false, AutoSize = true, Dock = DockStyle.Fill, Padding = new Padding(8) };
            left.Controls.Add(layoutBox);
            left.Controls.Add(autoBox);
            left.Controls.Add(buttons);
            left.Resize += (s, e) => buttons.MaximumSize = new Size(layoutBox.Width, 0);

            var previewBox = NewGroup(L.T("Preview", "預覽"));
            previewBox.Dock = DockStyle.Fill;
            previewBox.AutoSize = false;
            previewBox.Controls.Add(_preview);

            var root = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 2, RowCount = 1, Padding = new Padding(0, 0, 8, 8) };
            root.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
            root.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100));
            root.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
            root.Controls.Add(left, 0, 0);
            var previewHost = new Panel { Dock = DockStyle.Fill, Padding = new Padding(0, 8, 0, 0) };
            previewHost.Controls.Add(previewBox);
            root.Controls.Add(previewHost, 1, 0);

            var statusStrip = new StatusStrip { SizingGrip = true };
            statusStrip.Items.Add(_status);

            Controls.Add(root);
            Controls.Add(statusStrip);

            foreach (var c in new Control[] { _foldersSide, _filesSide, _sortBy, _monitor, _descending, _groupByType, _newColumn })
            {
                if (c is ComboBox cb) cb.SelectedIndexChanged += (s, e) => OnLayoutChanged();
                if (c is CheckBox ch) ch.CheckedChanged += (s, e) => OnLayoutChanged();
            }
            _watch.CheckedChanged += (s, e) => OnWatchChanged();
            _startup.CheckedChanged += (s, e) => OnStartupChanged();
            _language.SelectedIndexChanged += (s, e) => OnLanguageChanged();
        }

        private void BuildTray()
        {
            var menu = new ContextMenuStrip();
            var open = new ToolStripMenuItem(L.T("Open", "開啟"), null, (s, e) => ShowFromTray());
            open.Font = new Font(menu.Font, FontStyle.Bold);
            menu.Items.Add(open);
            menu.Items.Add(L.T("Arrange now", "立即整理"), null, (s, e) => ArrangeNow());
            menu.Items.Add(L.T("Undo", "復原"), null, (s, e) => Undo());
            menu.Items.Add(new ToolStripSeparator());
            menu.Items.Add(_trayWatch);
            menu.Items.Add(new ToolStripSeparator());
            menu.Items.Add(L.T("Exit", "結束"), null, (s, e) => ExitApp());

            _tray.Icon = Icon;
            _tray.Text = "Desktop Organizer";
            _tray.ContextMenuStrip = menu;
            _tray.Visible = true;
            _tray.MouseDoubleClick += (s, e) => { if (e.Button == MouseButtons.Left) ShowFromTray(); };
        }

        private void PopulateControls()
        {
            _loading = true;
            try
            {
                var sides = new[] { new Option<Side>(Side.Left, L.T("Left", "左側")), new Option<Side>(Side.Right, L.T("Right", "右側")) };
                Fill(_foldersSide, sides, _settings.FoldersSide);
                Fill(_filesSide, sides, _settings.FilesSide);
                Fill(_sortBy, new[]
                {
                    new Option<SortKey>(SortKey.Name, L.T("Name", "名稱")),
                    new Option<SortKey>(SortKey.Extension, L.T("Extension", "副檔名")),
                    new Option<SortKey>(SortKey.Size, L.T("Size", "大小")),
                    new Option<SortKey>(SortKey.Modified, L.T("Date modified", "修改日期")),
                    new Option<SortKey>(SortKey.Created, L.T("Date created", "建立日期")),
                }, _settings.SortBy);

                var monitors = Screen.AllScreens.Select((s, i) => i).Select(i =>
                    new Option<int>(i, i == 0 ? L.T("Primary", "主螢幕") : L.T($"Monitor {i + 1}", $"螢幕 {i + 1}"))).ToArray();
                Fill(_monitor, monitors, Math.Min(_settings.Monitor, monitors.Length - 1));
                _monitor.Enabled = monitors.Length > 1;

                Fill(_language, new[]
                {
                    new Option<string>("auto", L.T("Automatic", "自動")),
                    new Option<string>("en", "English"),
                    new Option<string>("zh-TW", "繁體中文"),
                }, _settings.Language ?? "auto");

                _descending.Checked = _settings.Descending;
                _groupByType.Checked = _settings.GroupFilesByCategory;
                _newColumn.Checked = _settings.NewColumnPerGroup;
                _watch.Checked = _settings.WatchDesktop;
                _trayWatch.Checked = _settings.WatchDesktop;
                _startup.Checked = StartupRegistration.IsEnabled;
            }
            finally
            {
                _loading = false;
            }
        }

        // ---------------------------------------------------------------- behaviour

        private void OnLayoutChanged()
        {
            if (_loading) return;
            _settings.FoldersSide = Selected<Side>(_foldersSide);
            _settings.FilesSide = Selected<Side>(_filesSide);
            _settings.SortBy = Selected<SortKey>(_sortBy);
            _settings.Monitor = Selected<int>(_monitor);
            _settings.Descending = _descending.Checked;
            _settings.GroupFilesByCategory = _groupByType.Checked;
            _settings.NewColumnPerGroup = _newColumn.Checked;
            SaveSettings();
            RefreshPreview();
        }

        private void OnWatchChanged()
        {
            _trayWatch.Checked = _watch.Checked;
            if (_loading) return;
            _settings.WatchDesktop = _watch.Checked;
            SaveSettings();
            ApplyWatcher();
        }

        private void OnStartupChanged()
        {
            if (_loading) return;
            try
            {
                StartupRegistration.Set(_startup.Checked);
            }
            catch (Exception ex)
            {
                SetStatus(ex.Message);
            }
        }

        private void OnLanguageChanged()
        {
            if (_loading) return;
            _settings.Language = Selected<string>(_language);
            SaveSettings();
            SetStatus(L.T("Language takes effect the next time the app starts.", "語言將在下次啟動程式時生效。"));
        }

        private void ApplyWatcher()
        {
            _watcher?.Dispose();
            _watcher = null;
            if (!_settings.WatchDesktop) return;
            _watcher = new DesktopWatcher(this, _settings.WatchDelaySeconds);
            _watcher.Changed += (s, e) => OnDesktopChanged();
        }

        private void OnDesktopChanged()
        {
            try
            {
                // Arranging during an in-place rename would cancel the user's edit; wait for another quiet period.
                if (Organizer.IsUserRenaming())
                {
                    _watcher?.Poke();
                    return;
                }
                var result = Organizer.Arrange(_settings, saveBackup: false);
                SetStatus(L.T($"Desktop changed — re-arranged {result.Moved} icons.", $"桌面有變動，已重新整理 {result.Moved} 個圖示。"));
                if (Visible) _preview.Show(result.Plan);
            }
            catch (Exception ex)
            {
                SetStatus(L.T("Automatic arrange failed: ", "自動整理失敗：") + ex.Message);
            }
        }

        private void ArrangeNow()
        {
            try
            {
                Cursor = Cursors.WaitCursor;
                var result = Organizer.Arrange(_settings);
                _preview.Show(result.Plan);
                string msg = L.T($"Arranged {result.Moved} icons. Use Undo to go back.", $"已整理 {result.Moved} 個圖示，可按「復原」還原。");
                if (result.AutoArrangeTurnedOff)
                    msg += L.T(" Windows \"Auto arrange icons\" was turned off.", " 已關閉 Windows 的「自動排列圖示」。");
                if (result.Plan.Overflow)
                    msg += L.T(" Not every icon fits on screen.", " 圖示太多，部分超出螢幕。");
                if (result.Mismatched > 0)
                    msg += L.T($" {result.Mismatched} icons were nudged by Explorer.", $" 有 {result.Mismatched} 個圖示被檔案總管微調位置。");
                SetStatus(msg);
                if (!Visible) _tray.ShowBalloonTip(3000, "Desktop Organizer", msg, ToolTipIcon.Info);
            }
            catch (Exception ex)
            {
                ShowError(ex);
            }
            finally
            {
                Cursor = Cursors.Default;
            }
        }

        private void Undo()
        {
            try
            {
                int? moved = Organizer.Undo();
                string msg = moved == null
                    ? L.T("There is no saved layout to restore.", "沒有可還原的備份。")
                    : L.T($"Restored the previous layout ({moved} icons).", $"已還原上一次的排列（{moved} 個圖示）。");
                SetStatus(msg);
                if (!Visible) _tray.ShowBalloonTip(3000, "Desktop Organizer", msg, ToolTipIcon.Info);
                if (Visible) RefreshPreview(keepStatus: true);
            }
            catch (Exception ex)
            {
                ShowError(ex);
            }
        }

        private void RefreshPreview(bool keepStatus = false)
        {
            try
            {
                var plan = Organizer.Preview(_settings);
                _preview.Show(plan);
                if (keepStatus) return;
                string msg = L.T($"{plan.Placements.Count} icons · grid {plan.Columns} × {plan.Rows}. Press \"Arrange now\" to apply.",
                                 $"共 {plan.Placements.Count} 個圖示 · 網格 {plan.Columns} × {plan.Rows}。按「立即整理」套用。");
                if (plan.Overflow) msg += L.T(" Too many icons to fit on one screen.", " 圖示太多，無法全部放進一個螢幕。");
                else if (plan.Compacted) msg += L.T(" Groups were packed together to fit.", " 為了放得下，群組之間未換欄。");
                SetStatus(msg);
            }
            catch (Exception ex)
            {
                _preview.ShowMessage(L.T("Cannot read the desktop: ", "無法讀取桌面：") + ex.Message);
            }
        }

        private void EditSettingsFile()
        {
            try
            {
                SaveSettings();
                Process.Start("notepad.exe", "\"" + Settings.DefaultPath + "\"");
                SetStatus(L.T("Save the file, then come back to this window to apply it.", "存檔後回到此視窗即會套用。"));
            }
            catch (Exception ex)
            {
                ShowError(ex);
            }
        }

        private void OpenBackups()
        {
            Directory.CreateDirectory(SnapshotStore.Directory);
            Process.Start("explorer.exe", "\"" + SnapshotStore.Directory + "\"");
        }

        protected override void OnActivated(EventArgs e)
        {
            base.OnActivated(e);
            // Pick up edits made in Notepad.
            if (SettingsStamp() == _settingsStamp) return;
            try
            {
                _settings = Settings.Load();
                _settingsStamp = SettingsStamp();
                PopulateControls();
                ApplyWatcher();
                RefreshPreview();
            }
            catch (Exception ex)
            {
                _settingsStamp = SettingsStamp();
                SetStatus(ex.Message);
            }
        }

        private void SaveSettings()
        {
            try
            {
                _settings.Save();
                _settingsStamp = SettingsStamp();
            }
            catch (Exception ex)
            {
                SetStatus(L.T("Could not save settings: ", "無法儲存設定：") + ex.Message);
            }
        }

        private static DateTime SettingsStamp() => File.Exists(Settings.DefaultPath) ? File.GetLastWriteTimeUtc(Settings.DefaultPath) : DateTime.MinValue;

        // ---------------------------------------------------------------- window / tray

        protected override void SetVisibleCore(bool value)
        {
            base.SetVisibleCore(_allowShow && value);
        }

        protected override void OnShown(EventArgs e)
        {
            base.OnShown(e);
            RefreshPreview();
        }

        private void ShowFromTray()
        {
            _allowShow = true;
            Show();
            if (WindowState == FormWindowState.Minimized) WindowState = FormWindowState.Normal;
            Activate();
            RefreshPreview();
        }

        protected override void WndProc(ref Message m)
        {
            if (m.Msg == App.ShowMessage)
            {
                ShowFromTray();
                return;
            }
            base.WndProc(ref m);
        }

        protected override void OnFormClosing(FormClosingEventArgs e)
        {
            // While watching, closing the window keeps the app running in the notification area.
            if (!_exiting && e.CloseReason == CloseReason.UserClosing && _settings.WatchDesktop)
            {
                e.Cancel = true;
                Hide();
                if (!_trayHintShown)
                {
                    _trayHintShown = true;
                    _tray.ShowBalloonTip(3000, "Desktop Organizer",
                        L.T("Still running in the notification area to keep your desktop tidy.", "程式仍在系統匣執行，持續保持桌面整齊。"), ToolTipIcon.Info);
                }
                return;
            }
            base.OnFormClosing(e);
        }

        protected override void OnFormClosed(FormClosedEventArgs e)
        {
            _watcher?.Dispose();
            _tray.Visible = false;
            _tray.Dispose();
            base.OnFormClosed(e);
        }

        private void ExitApp()
        {
            _exiting = true;
            Close();
        }

        private void SetStatus(string text) => _status.Text = text;

        private void ShowError(Exception ex) =>
            MessageBox.Show(this, ex.Message, "Desktop Organizer", MessageBoxButtons.OK, MessageBoxIcon.Error);

        // ---------------------------------------------------------------- control helpers

        private static ComboBox NewCombo() => new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Width = 170, Anchor = AnchorStyles.Left };

        private static CheckBox NewCheck(string text) => new CheckBox { Text = text, AutoSize = true, Anchor = AnchorStyles.Left };

        private static GroupBox NewGroup(string text) =>
            new GroupBox { Text = text, AutoSize = true, AutoSizeMode = AutoSizeMode.GrowAndShrink, Padding = new Padding(10, 6, 10, 8), Margin = new Padding(0, 0, 0, 8), MinimumSize = new Size(360, 0) };

        private static TableLayoutPanel NewTable()
        {
            var t = new TableLayoutPanel { AutoSize = true, ColumnCount = 2, Dock = DockStyle.Fill };
            t.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
            t.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
            return t;
        }

        private static void AddRow(TableLayoutPanel table, string label, Control control)
        {
            int row = table.RowCount++;
            table.RowStyles.Add(new RowStyle(SizeType.AutoSize));
            control.Margin = new Padding(3, 4, 3, 4);
            if (label == null)
            {
                table.Controls.Add(control, 0, row);
                table.SetColumnSpan(control, 2);
            }
            else
            {
                table.Controls.Add(new Label { Text = label, AutoSize = true, Anchor = AnchorStyles.Left, Margin = new Padding(3, 4, 12, 4) }, 0, row);
                table.Controls.Add(control, 1, row);
            }
        }

        private static Button NewButton(string text, EventHandler onClick)
        {
            var b = new Button { Text = text, AutoSize = true, AutoSizeMode = AutoSizeMode.GrowAndShrink, Padding = new Padding(8, 3, 8, 3), Margin = new Padding(0, 0, 6, 6) };
            b.Click += onClick;
            return b;
        }

        private static void Fill<T>(ComboBox combo, Option<T>[] options, T selected)
        {
            combo.Items.Clear();
            combo.Items.AddRange(options);
            combo.SelectedItem = options.FirstOrDefault(o => Equals(o.Value, selected)) ?? options[0];
        }

        private static T Selected<T>(ComboBox combo) => combo.SelectedItem is Option<T> o ? o.Value : default;
    }
}
