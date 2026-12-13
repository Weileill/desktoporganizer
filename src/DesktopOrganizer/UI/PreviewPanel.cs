using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Linq;
using System.Windows.Forms;
using DesktopOrganizer.Core;

namespace DesktopOrganizer.UI
{
    /// <summary>Draws a miniature of the planned layout: the work area plus one coloured tile per icon, and a legend.</summary>
    internal sealed class PreviewPanel : Control
    {
        private static readonly Color[] Palette =
        {
            Color.FromArgb(100, 116, 139), // system
            Color.FromArgb(234, 179, 8),   // folders
            Color.FromArgb(59, 130, 246),
            Color.FromArgb(16, 185, 129),
            Color.FromArgb(239, 68, 68),
            Color.FromArgb(168, 85, 247),
            Color.FromArgb(236, 72, 153),
            Color.FromArgb(20, 184, 166),
            Color.FromArgb(249, 115, 22),
            Color.FromArgb(132, 204, 22),
            Color.FromArgb(14, 165, 233),
        };

        private LayoutPlan _plan;
        private string _message;

        public PreviewPanel()
        {
            DoubleBuffered = true;
            ResizeRedraw = true;
            BackColor = SystemColors.Window;
        }

        public void Show(LayoutPlan plan)
        {
            _plan = plan;
            _message = null;
            Invalidate();
        }

        public void ShowMessage(string message)
        {
            _plan = null;
            _message = message;
            Invalidate();
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            if (_plan == null)
            {
                TextRenderer.DrawText(g, _message ?? "", Font, ClientRectangle, ForeColor,
                    TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.WordBreak);
                return;
            }

            int pad = LogicalToDeviceUnits(8);
            int lineH = Font.Height + LogicalToDeviceUnits(4);
            int legendCols = Math.Max(1, (Width - 2 * pad) / LogicalToDeviceUnits(140));
            int legendRows = (_plan.Groups.Count + legendCols - 1) / legendCols;
            var box = new Rectangle(pad, pad, Width - 2 * pad, Height - 3 * pad - legendRows * lineH);
            if (box.Width <= 0 || box.Height <= 0) return;

            var area = _plan.Area;
            // Include off-screen overflow tiles in the scale so they stay visible.
            int right = Math.Max(area.Right, _plan.Placements.Select(p => p.Position.X + _plan.Spacing.Width).DefaultIfEmpty(area.Right).Max());
            float scale = Math.Min(box.Width / (float)(right - area.X), box.Height / (float)area.Height);
            var screen = new RectangleF(box.X, box.Y, area.Width * scale, area.Height * scale);

            using (var bg = new SolidBrush(Color.FromArgb(30, 41, 59)))
                g.FillRectangle(bg, screen);

            float tileW = Math.Max(2, _plan.Spacing.Width * scale * 0.6f);
            float tileH = Math.Max(2, _plan.Spacing.Height * scale * 0.5f);
            foreach (var p in _plan.Placements)
            {
                int gi = _plan.Groups.IndexOf(p.Group);
                float x = box.X + (p.Position.X - area.X) * scale + (_plan.Spacing.Width * scale - tileW) / 2;
                float y = box.Y + (p.Position.Y - area.Y) * scale + (_plan.Spacing.Height * scale - tileH) / 3;
                using (var b = new SolidBrush(ColorFor(p.Group, gi)))
                    g.FillRectangle(b, x, y, tileW, tileH);
            }

            int colW = (Width - 2 * pad) / legendCols;
            for (int i = 0; i < _plan.Groups.Count; i++)
            {
                var grp = _plan.Groups[i];
                int x = pad + (i % legendCols) * colW;
                int y = box.Bottom + pad + (i / legendCols) * lineH;
                int sw = Font.Height - LogicalToDeviceUnits(4);
                using (var b = new SolidBrush(ColorFor(grp, i)))
                    g.FillRectangle(b, x, y + 2, sw, sw);
                TextRenderer.DrawText(g, $"{L.Group(grp.Name)} ({grp.Items.Count})", Font,
                    new Point(x + sw + LogicalToDeviceUnits(4), y), ForeColor);
            }
        }

        private static Color ColorFor(LayoutGroup group, int index)
        {
            if (group.Name == Core.LayoutEngine.SystemGroup) return Palette[0];
            if (group.Name == Core.LayoutEngine.FoldersGroup) return Palette[1];
            return Palette[2 + (Math.Max(0, index) % (Palette.Length - 2))];
        }
    }
}
