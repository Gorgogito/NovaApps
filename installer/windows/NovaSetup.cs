// Instalador general de NovaApps: muestra la lista de productos e instala o desinstala con msiexec
// los elegidos. Los MSI van dentro del propio .exe (ver build.ps1) o, si no, en su misma carpeta.
// Cada aplicación queda registrada por separado en Windows.
//
// Se compila con el csc.exe de .NET Framework (C# 5), presente en Windows; ver build.ps1.
// Opciones para pruebas: --simular (no ejecuta msiexec), --captura archivo.png, --lista archivo.txt,
// --desmarcar id,id, --marcar id,id, --desinstalar, --como-instaladas id,id, --ejecutar.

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
using System.Security.AccessControl;
using System.Security.Principal;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

[assembly: AssemblyTitle("Instalador de NovaApps")]
[assembly: AssemblyProduct("NovaApps")]
[assembly: AssemblyVersion("1.0.0.0")]

namespace NovaSetup
{
    /// An MSI: a file next to the installer, or a stretch of the installer itself.
    sealed class Package
    {
        const string Magic = "NOVAAPPS-PAQUETE";

        public string Name, Source;
        public long Offset, Length;
        public bool Embedded;

        /// The packages inside the .exe (build.ps1 appends them, then their index, the index's
        /// length and the mark), or those in its folder when it carries none.
        public static List<Package> Find(string exe)
        {
            var embedded = Inside(exe);
            if (embedded.Count > 0) return embedded;
            return Directory.GetFiles(Path.GetDirectoryName(exe), "*.msi")
                .Select(path => new Package { Name = Path.GetFileName(path), Source = path, Length = new FileInfo(path).Length })
                .ToList();
        }

        static List<Package> Inside(string exe)
        {
            var found = new List<Package>();
            using (var file = new FileStream(exe, FileMode.Open, FileAccess.Read, FileShare.Read))
            {
                int tail = 8 + Magic.Length;
                if (file.Length < tail) return found;
                file.Seek(-tail, SeekOrigin.End);
                var reader = new BinaryReader(file);
                long indexLength = reader.ReadInt64();
                if (Encoding.ASCII.GetString(reader.ReadBytes(Magic.Length)) != Magic) return found;
                if (indexLength <= 0 || indexLength > 65536 || indexLength > file.Length - tail) return found;
                file.Seek(-tail - indexLength, SeekOrigin.End);
                string index = Encoding.UTF8.GetString(reader.ReadBytes((int)indexLength));
                foreach (var line in index.Split(new[] { '\n' }, StringSplitOptions.RemoveEmptyEntries))
                {
                    var part = line.Split('|');
                    found.Add(new Package
                    {
                        Name = Path.GetFileName(part[0]),
                        Source = exe,
                        Offset = long.Parse(part[1]),
                        Length = long.Parse(part[2]),
                        Embedded = true,
                    });
                }
            }
            return found;
        }

        /// The path msiexec can open: the file itself, or a copy taken out into `folder`.
        public string Extract(string folder)
        {
            if (!Embedded) return Source;
            string path = Path.Combine(folder, Name);
            using (var from = new FileStream(Source, FileMode.Open, FileAccess.Read, FileShare.Read))
            using (var to = new FileStream(path, FileMode.Create, FileAccess.Write, FileShare.None))
            {
                from.Seek(Offset, SeekOrigin.Begin);
                var buffer = new byte[1 << 20];
                long left = Length;
                while (left > 0)
                {
                    int read = from.Read(buffer, 0, (int)Math.Min(buffer.Length, left));
                    if (read == 0) throw new IOException("El instalador está incompleto o dañado.");
                    to.Write(buffer, 0, read);
                    left -= read;
                }
            }
            return path;
        }
    }

    sealed class Product
    {
        public readonly string Id, Name, About, UpgradeCode;
        public Package Msi;
        public string Version, Installed;
        public readonly List<string> Codes = new List<string>();

        public Product(string id, string name, string about, string upgradeCode)
        {
            Id = id;
            Name = name;
            About = about;
            UpgradeCode = upgradeCode;
        }

        /// The newest <id>-<version>-windows-x64.msi there is, if any.
        public void FindPackage(List<Package> packages)
        {
            var pattern = new Regex("^" + Id + @"-(\d+(\.\d+){1,3})[^\\]*-windows-x64\.msi$", RegexOptions.IgnoreCase);
            var best = packages
                .Select(package => new { package, match = pattern.Match(package.Name) })
                .Where(f => f.match.Success)
                .OrderByDescending(f => new Version(f.match.Groups[1].Value))
                .FirstOrDefault();
            Msi = best == null ? null : best.package;
            Version = best == null ? null : best.match.Groups[1].Value;
        }

        [DllImport("msi.dll", CharSet = CharSet.Unicode)]
        static extern int MsiEnumRelatedProducts(string upgradeCode, int reserved, int index, StringBuilder productCode);

        [DllImport("msi.dll", CharSet = CharSet.Unicode)]
        static extern int MsiGetProductInfo(string productCode, string property, StringBuilder value, ref int length);

        public void FindInstalled()
        {
            Installed = null;
            Codes.Clear();
            var code = new StringBuilder(39);
            for (int index = 0; MsiEnumRelatedProducts("{" + UpgradeCode + "}", 0, index, code) == 0; index++)
            {
                Codes.Add(code.ToString());
                var value = new StringBuilder(64);
                int length = value.Capacity;
                Installed = MsiGetProductInfo(code.ToString(), "VersionString", value, ref length) == 0 ? value.ToString() : "?";
            }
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
        readonly Button all = new Button(), none = new Button(), action = new Button(), close = new Button();
        readonly RadioButton installing = new RadioButton(), removing = new RadioButton();
        readonly Label hint = new Label();
        readonly BackgroundWorker worker = new BackgroundWorker();
        bool finished, filling, unattended;

        bool Removing { get { return removing.Checked; } }

        Setup(string exe, bool simulate, string[] pretend)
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
            hint.Bounds = new Rectangle(92, 48, 640, 22);

            installing.Text = "Instalar";
            installing.Bounds = new Rectangle(22, 80, 110, 24);
            installing.Checked = true;
            removing.Text = "Desinstalar";
            removing.Bounds = new Rectangle(140, 80, 130, 24);
            removing.CheckedChanged += (s, e) => Fill();

            list.Bounds = new Rectangle(20, 110, 720, 254);
            list.View = View.Details;
            list.CheckBoxes = true;
            list.FullRowSelect = true;
            list.HeaderStyle = ColumnHeaderStyle.Nonclickable;
            list.Columns.Add("Aplicación", 125);
            list.Columns.Add("Para qué sirve", 335);
            list.Columns.Add("Tamaño", 80, HorizontalAlignment.Right);
            list.Columns.Add("En este equipo", 155);
            var packages = Package.Find(exe);
            foreach (var product in Products)
            {
                product.FindPackage(packages);
                product.FindInstalled();
                // Tests only: pretend some are installed, to see the uninstall list.
                if (simulate && pretend.Contains(product.Id))
                {
                    product.Installed = product.Version ?? "1.0";
                    product.Codes.Add("{00000000-0000-0000-0000-000000000000}");
                }
                var item = new ListViewItem(product.Name) { Tag = product, UseItemStyleForSubItems = true };
                item.SubItems.Add(product.About);
                item.SubItems.Add(product.Msi == null ? "—" : Megabytes(product.Msi.Length));
                item.SubItems.Add("");
                list.Items.Add(item);
            }
            list.ItemCheck += (s, e) =>
            {
                // Only what can be acted on; the choice is fixed while working.
                var product = (Product)list.Items[e.Index].Tag;
                if (worker.IsBusy && !filling) e.NewValue = e.CurrentValue;
                else if (!Possible(product)) e.NewValue = CheckState.Unchecked;
            };
            list.ItemChecked += (s, e) => Summarize();

            Place(all, "Marcar todas", 20, 376, 120);
            Place(none, "Desmarcar todas", 148, 376, 130);
            all.Click += (s, e) => CheckAll(true);
            none.Click += (s, e) => CheckAll(false);

            status.Bounds = new Rectangle(20, 414, 720, 22);
            progress.Bounds = new Rectangle(20, 440, 480, 10);
            progress.Visible = false;

            Place(action, "Instalar", 500, 450, 120);
            Place(close, "Cerrar", 630, 450, 110);
            action.Click += (s, e) => Start();
            close.Click += (s, e) => Close();

            worker.WorkerReportsProgress = true;
            worker.DoWork += Work;
            worker.ProgressChanged += Progressed;
            worker.RunWorkerCompleted += Completed;
            FormClosing += (s, e) =>
            {
                if (!worker.IsBusy) return;
                e.Cancel = true;
                status.Text = "Espera a que termine la operación en curso.";
            };

            Controls.AddRange(new Control[] { logo, title, hint, installing, removing, list, all, none, status, progress, action, close });
            // Windows scales the controls to the screen's DPI; the list's columns are ours to scale.
            using (var screen = CreateGraphics())
                foreach (ColumnHeader column in list.Columns) column.Width = (int)(column.Width * screen.DpiX / 96);
            ResumeLayout(false);
            PerformLayout();
            // The list only keeps check marks once its window exists.
            Load += (s, e) => Fill();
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

        bool Possible(Product product)
        {
            return Removing ? product.Installed != null : product.Msi != null;
        }

        string State(Product product)
        {
            if (product.Installed != null) return "Instalada (" + product.Installed + ")";
            return !Removing && product.Msi == null ? "Falta el instalador" : "No instalada";
        }

        /// Show the list for the chosen mode: installing starts with all checked, removing with none.
        void Fill()
        {
            filling = true;
            hint.Text = Removing ? "Marca las aplicaciones que quieres quitar de este equipo."
                : "Marca las aplicaciones que quieres instalar en este equipo.";
            action.Text = Removing ? "Desinstalar" : "Instalar";
            foreach (ListViewItem item in list.Items)
            {
                var product = (Product)item.Tag;
                item.SubItems[3].Text = State(product);
                item.ForeColor = Possible(product) ? SystemColors.WindowText : Color.Gray;
                item.Checked = false;
                item.Checked = !Removing && Possible(product);
            }
            filling = false;
            Summarize();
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
            if (worker.IsBusy || filling) return;
            var chosen = Chosen();
            action.Enabled = chosen.Count > 0;
            var products = list.Items.Cast<ListViewItem>().Select(i => (Product)i.Tag).ToList();
            if (!products.Any(Possible))
                status.Text = Removing ? "No hay aplicaciones de NovaApps instaladas."
                    : "No encontré los instaladores. Deja los archivos .msi en la misma carpeta que este programa.";
            else if (chosen.Count == 0)
                status.Text = "No has marcado ninguna aplicación.";
            else
                status.Text = "Marcadas: " + chosen.Count +
                    (Removing ? "." : " (" + Megabytes(chosen.Sum(i => ((Product)i.Tag).Msi.Length)) + " de instaladores).");
        }

        sealed class Job
        {
            public bool Remove;
            public List<Tuple<int, Product>> Rows;
        }

        void Start()
        {
            var chosen = Chosen();
            if (chosen.Count == 0 || worker.IsBusy) return;
            if (Removing && !unattended)
            {
                var answer = MessageBox.Show(this,
                    "Se desinstalará: " + string.Join(", ", chosen.Select(i => i.Text)) + ".\n\nTus archivos y ajustes no se borran. ¿Continuar?",
                    "Desinstalar", MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2);
                if (answer != DialogResult.Yes) return;
            }
            all.Enabled = none.Enabled = action.Enabled = close.Enabled = installing.Enabled = removing.Enabled = false;
            progress.Maximum = chosen.Count;
            progress.Value = 0;
            progress.Visible = true;
            finished = false;
            foreach (var item in chosen) item.SubItems[3].Text = "En espera";
            worker.RunWorkerAsync(new Job { Remove = Removing, Rows = chosen.Select(i => Tuple.Create(i.Index, (Product)i.Tag)).ToList() });
        }

        sealed class Step
        {
            public int Row, Done;
            public string Text;
        }

        /// One product after another; Windows Installer runs only one at a time.
        void Work(object sender, DoWorkEventArgs e)
        {
            var job = (Job)e.Argument;
            var failed = new List<string>();
            bool restart = false;
            string logs = Path.Combine(Path.GetTempPath(), "NovaApps-instalacion");
            Directory.CreateDirectory(logs);
            string staging = null;
            try
            {
                for (int n = 0; n < job.Rows.Count; n++)
                {
                    int row = job.Rows[n].Item1;
                    var product = job.Rows[n].Item2;
                    worker.ReportProgress(0, new Step { Row = row, Done = n, Text = job.Remove ? "Desinstalando…" : "Instalando…" });
                    string log = Path.Combine(logs, product.Id + (job.Remove ? "-desinstalar" : "") + ".log");
                    int code;
                    try
                    {
                        if (job.Remove)
                        {
                            code = Remove(product, log);
                        }
                        else
                        {
                            if (product.Msi.Embedded && staging == null) staging = Staging();
                            code = Install(product, staging, log);
                        }
                    }
                    catch (Exception error)
                    {
                        code = -1;
                        File.WriteAllText(log, error.ToString());
                    }
                    string text;
                    if (code == 0 || code == 3010)
                    {
                        restart |= code == 3010;
                        text = simulate ? "Simulada" : job.Remove ? "Desinstalada" : "Instalada (" + product.Version + ")";
                    }
                    else
                    {
                        text = code == 1602 ? "Cancelada" : "Error " + code;
                        failed.Add(product.Name);
                    }
                    worker.ReportProgress(0, new Step { Row = row, Done = n + 1, Text = text });
                }
            }
            finally
            {
                if (staging != null)
                {
                    try { Directory.Delete(staging, true); }
                    catch (IOException) { }
                    catch (UnauthorizedAccessException) { }
                }
            }
            string result = failed.Count > 0
                ? (job.Remove ? "No se desinstaló: " : "No se instaló: ") + string.Join(", ", failed) + ". Registros en " + logs
                : job.Remove ? "Listo. Se desinstalaron las aplicaciones marcadas."
                : "Listo. Las aplicaciones están en el menú Inicio, carpeta NovaApps.";
            if (restart) result += " Reinicia el equipo para completar.";
            e.Result = result;
        }

        /// Where packages are taken out to. msiexec runs with administrator rights, so nobody without
        /// them may swap a package in between: only administrators and the system can write there.
        string Staging()
        {
            string name = "NovaApps-instalacion-" + Guid.NewGuid().ToString("N");
            if (simulate) return Directory.CreateDirectory(Path.Combine(Path.GetTempPath(), name)).FullName;
            var security = new DirectorySecurity();
            security.SetAccessRuleProtection(true, false);
            foreach (var who in new[] { WellKnownSidType.BuiltinAdministratorsSid, WellKnownSidType.LocalSystemSid })
                security.AddAccessRule(new FileSystemAccessRule(new SecurityIdentifier(who, null), FileSystemRights.FullControl,
                    InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit, PropagationFlags.None, AccessControlType.Allow));
            string path = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData), name);
            return Directory.CreateDirectory(path, security).FullName;
        }

        int Install(Product product, string staging, string log)
        {
            string msi = product.Msi.Extract(staging);
            try
            {
                int code = Msiexec("/i \"" + msi + "\"", log);
                // Tests only: show that what came out is what went in.
                if (simulate)
                    using (var hash = System.Security.Cryptography.SHA256.Create())
                    using (var file = File.OpenRead(msi))
                        File.AppendAllText(log, "\r\nsha256 " + BitConverter.ToString(hash.ComputeHash(file)).Replace("-", ""));
                return code;
            }
            finally
            {
                // Windows keeps its own copy of what it installs.
                if (product.Msi.Embedded) File.Delete(msi);
            }
        }

        int Remove(Product product, string log)
        {
            int result = 0;
            foreach (var code in product.Codes)
            {
                int one = Msiexec("/x " + code, log);
                if (one == 1605) one = 0; // already gone
                if (one != 0) result = one;
                if (one != 0 && one != 3010) break;
            }
            return result;
        }

        int Msiexec(string what, string log)
        {
            string arguments = what + " /passive /norestart /l*v \"" + log + "\"";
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
            status.Text = (Removing ? "Desinstalando " : "Instalando ") + Math.Min(step.Done + 1, progress.Maximum) + " de " + progress.Maximum + ": " + item.Text;
        }

        void Completed(object sender, RunWorkerCompletedEventArgs e)
        {
            all.Enabled = none.Enabled = action.Enabled = close.Enabled = installing.Enabled = removing.Enabled = true;
            progress.Visible = false;
            // What is installed now decides what the other mode offers.
            if (!simulate)
                foreach (ListViewItem item in list.Items) ((Product)item.Tag).FindInstalled();
            status.Text = e.Error == null ? (string)e.Result : "La operación se detuvo: " + e.Error.Message;
            finished = true;
        }

        static string[] Ids(string[] args, string option)
        {
            int at = Array.IndexOf(args, option);
            return at >= 0 && at + 1 < args.Length ? args[at + 1].Split(',') : new string[0];
        }

        void CheckFor(string[] ids, bool value)
        {
            foreach (ListViewItem item in list.Items)
                if (ids.Contains(((Product)item.Tag).Id)) item.Checked = value;
        }

        [STAThread]
        static int Main(string[] args)
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            var form = new Setup(Application.ExecutablePath, args.Contains("--simular"), Ids(args, "--como-instaladas"));

            int capture = Array.IndexOf(args, "--captura");
            int dump = Array.IndexOf(args, "--lista");
            bool test = (capture >= 0 || dump >= 0) && args.Contains("--simular");
            if (!test)
            {
                Application.Run(form);
                return 0;
            }
            // Test run: choose, run (simulated) if asked, then write what the window shows.
            form.unattended = true;
            var timer = new Timer { Interval = 100 };
            bool started = false;
            timer.Tick += (s, e) =>
            {
                if (!started)
                {
                    started = true;
                    if (args.Contains("--desinstalar")) form.removing.Checked = true;
                    form.CheckFor(Ids(args, "--marcar"), true);
                    form.CheckFor(Ids(args, "--desmarcar"), false);
                    if (args.Contains("--ejecutar")) form.Start();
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
