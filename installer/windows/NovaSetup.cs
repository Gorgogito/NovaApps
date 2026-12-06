// Instalador general de NovaApps: muestra la lista de productos, todos marcados, e instala con
// msiexec los MSI elegidos que están en su misma carpeta. Cada aplicación queda registrada por
// separado en Windows y se desinstala desde Configuración.
//
// Se compila con el csc.exe de .NET Framework (C# 5), presente en Windows; ver build.ps1.
// Opciones para pruebas: --simular (no ejecuta msiexec), --captura archivo.png, --lista archivo.txt, --desmarcar id,id.

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

[assembly: AssemblyTitle("Instalador de NovaApps")]
[assembly: AssemblyProduct("NovaApps")]
[assembly: AssemblyVersion("1.0.0.0")]

namespace NovaSetup
{
    sealed class Product
    {
        public readonly string Id, Name, About, UpgradeCode;
        public string Msi, Version, Installed;

        public Product(string id, string name, string about, string upgradeCode)
        {
            Id = id;
            Name = name;
            About = about;
            UpgradeCode = upgradeCode;
        }

        /// The newest <id>-<version>-windows-x64.msi in the folder, if any.
        public void FindPackage(string folder)
        {
            var pattern = new Regex("^" + Id + @"-(\d+(\.\d+){1,3})[^\\]*-windows-x64\.msi$", RegexOptions.IgnoreCase);
            var best = Directory.GetFiles(folder, Id + "-*.msi")
                .Select(path => new { path, match = pattern.Match(Path.GetFileName(path)) })
                .Where(f => f.match.Success)
                .OrderByDescending(f => new Version(f.match.Groups[1].Value))
                .FirstOrDefault();
            Msi = best == null ? null : best.path;
            Version = best == null ? null : best.match.Groups[1].Value;
        }

        [DllImport("msi.dll", CharSet = CharSet.Unicode)]
        static extern int MsiEnumRelatedProducts(string upgradeCode, int reserved, int index, StringBuilder productCode);

        [DllImport("msi.dll", CharSet = CharSet.Unicode)]
        static extern int MsiGetProductInfo(string productCode, string property, StringBuilder value, ref int length);

        public void FindInstalled()
        {
            Installed = null;
            var code = new StringBuilder(39);
            if (MsiEnumRelatedProducts("{" + UpgradeCode + "}", 0, 0, code) != 0) return;
            var value = new StringBuilder(64);
            int length = value.Capacity;
            Installed = MsiGetProductInfo(code.ToString(), "VersionString", value, ref length) == 0 ? value.ToString() : "?";
        }
    }

    sealed class Setup : Form
    {
        static readonly Product[] Products =
        {
            new Product("photonova", "PhotoNova", "Edición de imágenes (como Photoshop)", "D9660F32-2D0A-4ABE-B73D-17BE25F1542C"),
            new Product("lightnova", "LightNova", "Catálogo y revelado de fotos (como Lightroom)", "229BB552-5EFD-479A-BA86-8CB6D926390C"),
            new Product("vectornova", "VectorNova", "Ilustración vectorial (como Illustrator)", "601C6437-08AE-4645-ADCC-27F036C2EA2F"),
            new Product("designnova", "DesignNova", "Maquetación y publicaciones (como InDesign)", "49E87D30-BB68-4896-AA1D-F45C833CFC3C"),
            new Product("filmnova", "FilmNova", "Edición de video (como Premiere Pro)", "31E6FB14-9DBC-41DD-B24B-26B71FB31B62"),
            new Product("effectnova", "EffectNova", "Animación y efectos visuales (como After Effects)", "AACA8593-C6ED-40A8-BA6C-CB325D8529F9"),
            new Product("fignova", "FigNova", "Diseño de interfaces y prototipos (como Figma)", "7F8B9827-D065-41B7-A514-2A454B21F484"),
            new Product("soundnova", "SoundNova", "Edición de audio (como Audition)", "EE53D3E5-D0AE-40F9-808D-9417FDEBF61A"),
            new Product("cadnova", "CADNova", "Dibujo y diseño asistido (como AutoCAD)", "119D7D76-0167-4A9E-8F37-09DA0235F68E"),
            new Product("pdfnova", "PdfNova", "Lectura y edición de PDF (como Acrobat)", "EA00C367-7270-4C50-9D8B-A7A5C88AD27F"),
        };

        readonly bool simulate;
        readonly ListView list = new ListView();
        readonly Label status = new Label();
        readonly ProgressBar progress = new ProgressBar();
        readonly Button all = new Button(), none = new Button(), install = new Button(), close = new Button();
        readonly BackgroundWorker worker = new BackgroundWorker();
        bool finished;

        Setup(string folder, bool simulate)
        {
            this.simulate = simulate;
            SuspendLayout();
            Text = "Instalador de NovaApps";
            Font = new Font("Segoe UI", 9.5f);
            AutoScaleDimensions = new SizeF(96, 96);
            AutoScaleMode = AutoScaleMode.Dpi;
            ClientSize = new Size(760, 500);
            FormBorderStyle = FormBorderStyle.FixedSingle;
            MaximizeBox = false;
            StartPosition = FormStartPosition.CenterScreen;
            BackColor = Color.White;
            Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath);

            var logo = new PictureBox { Bounds = new Rectangle(20, 14, 56, 56), SizeMode = PictureBoxSizeMode.Zoom };
            var image = Assembly.GetExecutingAssembly().GetManifestResourceStream("logo.png");
            if (image != null) logo.Image = Image.FromStream(image);
            var title = new Label { Text = "NovaApps", Font = new Font("Segoe UI", 16, FontStyle.Bold), Bounds = new Rectangle(90, 14, 640, 32) };
            var hint = new Label { Text = "Marca las aplicaciones que quieres instalar en este equipo.", Bounds = new Rectangle(92, 48, 640, 22) };

            list.Bounds = new Rectangle(20, 84, 720, 280);
            list.View = View.Details;
            list.CheckBoxes = true;
            list.FullRowSelect = true;
            list.HeaderStyle = ColumnHeaderStyle.Nonclickable;
            list.Columns.Add("Aplicación", 125);
            list.Columns.Add("Para qué sirve", 335);
            list.Columns.Add("Tamaño", 80, HorizontalAlignment.Right);
            list.Columns.Add("En este equipo", 155);
            foreach (var product in Products)
            {
                product.FindPackage(folder);
                product.FindInstalled();
                var item = new ListViewItem(product.Name) { Tag = product, UseItemStyleForSubItems = true };
                item.SubItems.Add(product.About);
                item.SubItems.Add(product.Msi == null ? "—" : Megabytes(new FileInfo(product.Msi).Length));
                item.SubItems.Add(State(product));
                if (product.Msi == null) item.ForeColor = Color.Gray;
                list.Items.Add(item);
                item.Checked = product.Msi != null;
            }
            list.ItemCheck += (s, e) =>
            {
                // Nothing to install without the package, and the choice is fixed while installing.
                var product = (Product)list.Items[e.Index].Tag;
                if (product.Msi == null) e.NewValue = CheckState.Unchecked;
                else if (worker.IsBusy) e.NewValue = e.CurrentValue;
            };
            list.ItemChecked += (s, e) => Summarize();

            Place(all, "Marcar todas", 20, 376, 120);
            Place(none, "Desmarcar todas", 148, 376, 130);
            all.Click += (s, e) => CheckAll(true);
            none.Click += (s, e) => CheckAll(false);

            status.Bounds = new Rectangle(20, 414, 720, 22);
            progress.Bounds = new Rectangle(20, 440, 480, 10);
            progress.Visible = false;

            Place(install, "Instalar", 510, 450, 110);
            Place(close, "Cerrar", 630, 450, 110);
            install.Click += (s, e) => Start();
            close.Click += (s, e) => Close();
            AcceptButton = install;

            worker.WorkerReportsProgress = true;
            worker.DoWork += Install;
            worker.ProgressChanged += Progressed;
            worker.RunWorkerCompleted += Completed;
            FormClosing += (s, e) =>
            {
                if (!worker.IsBusy) return;
                e.Cancel = true;
                status.Text = "Espera a que termine la instalación en curso.";
            };

            Controls.AddRange(new Control[] { logo, title, hint, list, all, none, status, progress, install, close });
            // Windows scales the controls to the screen's DPI; the list's columns are ours to scale.
            using (var screen = CreateGraphics())
                foreach (ColumnHeader column in list.Columns) column.Width = (int)(column.Width * screen.DpiX / 96);
            ResumeLayout(false);
            PerformLayout();
            Summarize();
        }

        void Place(Button button, string text, int x, int y, int width)
        {
            button.Text = text;
            button.Bounds = new Rectangle(x, y, width, 30);
            button.FlatStyle = FlatStyle.System;
        }

        static string Megabytes(long bytes)
        {
            return (bytes / 1048576).ToString() + " MB";
        }

        static string State(Product product)
        {
            if (product.Msi == null) return "Falta el instalador";
            return product.Installed == null ? "No instalada" : "Instalada (" + product.Installed + ")";
        }

        List<ListViewItem> Chosen()
        {
            return list.Items.Cast<ListViewItem>().Where(i => i.Checked).ToList();
        }

        void CheckAll(bool value)
        {
            if (worker.IsBusy) return;
            foreach (ListViewItem item in list.Items) item.Checked = value;
        }

        void Summarize()
        {
            if (worker.IsBusy) return;
            var chosen = Chosen();
            install.Enabled = chosen.Count > 0;
            long bytes = chosen.Sum(i => new FileInfo(((Product)i.Tag).Msi).Length);
            status.Text = list.Items.Cast<ListViewItem>().All(i => ((Product)i.Tag).Msi == null)
                ? "No encontré los archivos .msi. Deja este instalador en la misma carpeta que ellos."
                : chosen.Count == 0 ? "No has marcado ninguna aplicación."
                : "Marcadas: " + chosen.Count + " (" + Megabytes(bytes) + " de instaladores).";
        }

        void Start()
        {
            var chosen = Chosen();
            if (chosen.Count == 0 || worker.IsBusy) return;
            all.Enabled = none.Enabled = install.Enabled = close.Enabled = false;
            progress.Maximum = chosen.Count;
            progress.Value = 0;
            progress.Visible = true;
            finished = false;
            foreach (var item in chosen) item.SubItems[3].Text = "En espera";
            worker.RunWorkerAsync(chosen.Select(i => Tuple.Create(i.Index, (Product)i.Tag)).ToList());
        }

        sealed class Step
        {
            public int Row, Done;
            public string Text;
        }

        /// Install one package after another; Windows Installer runs only one at a time.
        void Install(object sender, DoWorkEventArgs e)
        {
            var chosen = (List<Tuple<int, Product>>)e.Argument;
            var failed = new List<string>();
            bool restart = false;
            string logs = Path.Combine(Path.GetTempPath(), "NovaApps-instalacion");
            Directory.CreateDirectory(logs);
            for (int n = 0; n < chosen.Count; n++)
            {
                int row = chosen[n].Item1;
                var product = chosen[n].Item2;
                worker.ReportProgress(0, new Step { Row = row, Done = n, Text = "Instalando…" });
                int code;
                try
                {
                    code = Run(product, Path.Combine(logs, product.Id + ".log"));
                }
                catch (Exception error)
                {
                    code = -1;
                    File.WriteAllText(Path.Combine(logs, product.Id + ".log"), error.ToString());
                }
                string text;
                if (code == 0 || code == 3010)
                {
                    restart |= code == 3010;
                    text = simulate ? "Simulada" : "Instalada (" + product.Version + ")";
                }
                else
                {
                    text = code == 1602 ? "Cancelada" : "Error " + code;
                    failed.Add(product.Name);
                }
                worker.ReportProgress(0, new Step { Row = row, Done = n + 1, Text = text });
            }
            string result = failed.Count == 0
                ? "Listo. Las aplicaciones están en el menú Inicio."
                : "No se instaló: " + string.Join(", ", failed) + ". Registros en " + logs;
            if (restart) result += " Reinicia el equipo para completar.";
            e.Result = result;
        }

        int Run(Product product, string log)
        {
            string arguments = "/i \"" + product.Msi + "\" /passive /norestart /l*v \"" + log + "\"";
            if (simulate)
            {
                File.WriteAllText(log, "msiexec " + arguments);
                System.Threading.Thread.Sleep(150);
                return 0;
            }
            string msiexec = Path.Combine(Environment.SystemDirectory, "msiexec.exe");
            using (var process = Process.Start(new ProcessStartInfo(msiexec, arguments) { UseShellExecute = false }))
            {
                process.WaitForExit();
                return process.ExitCode;
            }
        }

        void Progressed(object sender, ProgressChangedEventArgs e)
        {
            var step = (Step)e.UserState;
            var item = list.Items[step.Row];
            item.SubItems[3].Text = step.Text;
            item.EnsureVisible();
            progress.Value = step.Done;
            status.Text = "Instalando " + Math.Min(step.Done + 1, progress.Maximum) + " de " + progress.Maximum + ": " + item.Text;
        }

        void Completed(object sender, RunWorkerCompletedEventArgs e)
        {
            all.Enabled = none.Enabled = install.Enabled = close.Enabled = true;
            progress.Visible = false;
            status.Text = e.Error == null ? (string)e.Result : "La instalación se detuvo: " + e.Error.Message;
            finished = true;
        }

        [STAThread]
        static int Main(string[] args)
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            string folder = Path.GetDirectoryName(Application.ExecutablePath);
            var form = new Setup(folder, args.Contains("--simular"));

            int capture = Array.IndexOf(args, "--captura");
            int dump = Array.IndexOf(args, "--lista");
            bool test = (capture >= 0 || dump >= 0) && args.Contains("--simular");
            if (!test)
            {
                Application.Run(form);
                return 0;
            }
            // Test run: install (simulated) what is checked, then write what the window shows.
            var timer = new Timer { Interval = 100 };
            bool started = false;
            timer.Tick += (s, e) =>
            {
                if (!started)
                {
                    started = true;
                    int skip = Array.IndexOf(args, "--desmarcar");
                    if (skip >= 0)
                    {
                        var ids = args[skip + 1].Split(',');
                        foreach (ListViewItem item in form.list.Items)
                            if (ids.Contains(((Product)item.Tag).Id)) item.Checked = false;
                    }
                    if (args.Contains("--instalar")) form.Start();
                    else form.finished = true;
                    return;
                }
                if (!form.finished) return;
                timer.Stop();
                if (dump >= 0)
                {
                    var lines = form.list.Items.Cast<ListViewItem>()
                        .Select(i => (i.Checked ? "[x] " : "[ ] ") + i.Text + " | " + i.SubItems[2].Text + " | " + i.SubItems[3].Text)
                        .Concat(new[] { form.status.Text });
                    File.WriteAllLines(args[dump + 1], lines, Encoding.UTF8);
                }
                if (capture >= 0)
                {
                    using (var bitmap = new Bitmap(form.Width, form.Height))
                    {
                        form.DrawToBitmap(bitmap, new Rectangle(0, 0, form.Width, form.Height));
                        bitmap.Save(args[capture + 1], ImageFormat.Png);
                    }
                }
                form.Close();
            };
            form.Shown += (s, e) => timer.Start();
            Application.Run(form);
            return 0;
        }
    }
}
