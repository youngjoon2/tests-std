// Job object for tools/lib/tokens.ps1. Loaded with Add-Type (C# 5, .NET Framework).
// The same file is also the token helper of tools\cargo.cmd: compiled with HBS_CARGO_EXE defined
// by the .NET Framework's csc.exe into target\hbs-tools\hbs-cargo.exe (class CargoCmd at the end).
// Add-Type does not define HBS_CARGO_EXE, so it compiles only the job object, as before.
// Keep this file ASCII only.
//
// A build slot is held by a PowerShell process, but the build runs in its children (cargo, rustc,
// the linker). If the holder is killed without its process tree, Windows deletes the slot file
// while the build goes on. So the process puts itself into a job object when it first takes a
// slot and stays in it until it ends; every process it starts from then on, in a build or not,
// is created in the job. While the process holds at least one slot the job has
// KILL_ON_JOB_CLOSE: the only handle to the job is this process's, so when the process ends for
// any reason Windows closes the handle and ends every process still in the job. That is the
// build, and also any process it started after its first slot that still runs (one started
// between two builds, or a server a build left running), unless that process broke away from
// the job. When the last slot is released the flag is cleared, and taking a slot sets it again:
// only when the process ends while it holds no slot does nothing end with it. An interactive
// shell that runs .\tools\cargo.ps1 in its own process becomes such a holder and stays in the
// job: a program started from it later ends with it if the shell is closed during a later build.
// The handle is never inheritable and never closed by hand.
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
#if HBS_CARGO_EXE
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Text;
using System.Threading;
using System.Web.Script.Serialization;
#endif

namespace HbsTokens
{
    public static class BuildJob
    {
        const int ExtendedLimitInformation = 9;
        const uint LimitBreakawayOk = 0x00000800;
        const uint LimitKillOnJobClose = 0x00002000;

        [StructLayout(LayoutKind.Sequential)]
        struct BasicLimitInformation
        {
            public long PerProcessUserTimeLimit;
            public long PerJobUserTimeLimit;
            public uint LimitFlags;
            public UIntPtr MinimumWorkingSetSize;
            public UIntPtr MaximumWorkingSetSize;
            public uint ActiveProcessLimit;
            public UIntPtr Affinity;
            public uint PriorityClass;
            public uint SchedulingClass;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct IoCounters
        {
            public ulong ReadOperationCount;
            public ulong WriteOperationCount;
            public ulong OtherOperationCount;
            public ulong ReadTransferCount;
            public ulong WriteTransferCount;
            public ulong OtherTransferCount;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct ExtendedLimit
        {
            public BasicLimitInformation Basic;
            public IoCounters Io;
            public UIntPtr ProcessMemoryLimit;
            public UIntPtr JobMemoryLimit;
            public UIntPtr PeakProcessMemoryUsed;
            public UIntPtr PeakJobMemoryUsed;
        }

        [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
        static extern IntPtr CreateJobObjectW(IntPtr attributes, string name);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool SetInformationJobObject(IntPtr job, int infoClass, ref ExtendedLimit info, uint length);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool QueryInformationJobObject(IntPtr job, int infoClass, out ExtendedLimit info, uint length, IntPtr returned);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool IsProcessInJob(IntPtr process, IntPtr job, out bool result);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool CloseHandle(IntPtr handle);

        [DllImport("kernel32.dll")]
        static extern IntPtr GetCurrentProcess();

        static readonly object Gate = new object();
        static IntPtr job = IntPtr.Zero;
        static int holds;

        static Exception Failure(string what)
        {
            int code = Marshal.GetLastWin32Error();
            return new InvalidOperationException(what + " failed: " + new Win32Exception(code).Message + " (Win32 error " + code + ")");
        }

        static void SetFlags(uint flags)
        {
            var info = new ExtendedLimit();
            info.Basic.LimitFlags = flags;
            if (!SetInformationJobObject(job, ExtendedLimitInformation, ref info, (uint)Marshal.SizeOf(typeof(ExtendedLimit))))
                throw Failure("SetInformationJobObject");
        }

        static void Create()
        {
            IntPtr created = CreateJobObjectW(IntPtr.Zero, null);
            if (created == IntPtr.Zero) throw Failure("CreateJobObject");
            job = created;
            try
            {
                // Breakaway stays possible for a process that asks for it explicitly (a server that
                // must outlive the build); cargo, rustc and the linker do not ask.
                SetFlags(LimitBreakawayOk);
                if (!AssignProcessToJobObject(job, GetCurrentProcess())) throw Failure("AssignProcessToJobObject");
            }
            catch
            {
                CloseHandle(job);
                job = IntPtr.Zero;
                throw;
            }
        }

        // Called after a slot is taken: while any slot is held, ending this process ends every
        // process in the job (all it started since its first slot).
        public static void Hold()
        {
            lock (Gate)
            {
                if (job == IntPtr.Zero) Create();
                if (holds == 0) SetFlags(LimitBreakawayOk | LimitKillOnJobClose);
                holds++;
            }
        }

        // Called after a slot is released. With no slot left, ending this process ends nothing;
        // it and the processes it starts stay in the job, and the next Hold arms it again.
        public static void Release()
        {
            lock (Gate)
            {
                if (holds == 0) throw new InvalidOperationException("BuildJob.Release without a matching Hold.");
                holds--;
                if (holds == 0) SetFlags(LimitBreakawayOk);
            }
        }

        // Read back from Windows, for the self-tests.
        public static bool KillsOnClose
        {
            get
            {
                lock (Gate)
                {
                    if (job == IntPtr.Zero) return false;
                    ExtendedLimit info;
                    if (!QueryInformationJobObject(job, ExtendedLimitInformation, out info, (uint)Marshal.SizeOf(typeof(ExtendedLimit)), IntPtr.Zero))
                        throw Failure("QueryInformationJobObject");
                    return (info.Basic.LimitFlags & LimitKillOnJobClose) != 0;
                }
            }
        }

        public static bool HoldsCurrentProcess
        {
            get
            {
                lock (Gate)
                {
                    if (job == IntPtr.Zero) return false;
                    bool inside;
                    if (!IsProcessInJob(GetCurrentProcess(), job, out inside)) throw Failure("IsProcessInJob");
                    return inside;
                }
            }
        }
    }
#if HBS_CARGO_EXE

    // The token helper of tools\cargo.cmd. It keeps the rules of tools\lib\tokens.ps1 for the cmd.exe
    // side: the same slot files in the same folder (<git common dir>\hbs-build-tokens), the same
    // owner record, the same stale rules, the same job object (BuildJob above), the same messages,
    // and the same cargo plan (-j 2, refusals, subcommands without a slot). The values below are
    // also in tools\lib\tokens.ps1; tools\test-gate.ps1 checks that both hold the same and that a
    // holder of either side sees the other's slots.
    //
    //   hbs-cargo.exe check <cargo arguments>
    //       exit 0: no slot needed, the plan leaves the arguments as they are (cargo.cmd runs cargo
    //       itself, so that a running helper never keeps target\ from cargo clean); exit 3: a slot
    //       is needed; exit 2: refused, after "[cargo.cmd] REFUSED: <reason>".
    //   hbs-cargo.exe run <repository> <cargo.exe> <cargo arguments>
    //       takes a slot when the plan needs one, runs cargo with the planned arguments in this
    //       console and returns cargo's exit code; exit 2 after "[cargo.cmd] REFUSED: <reason>".
    // Every program it starts is named by its full path: cargo by cargo.cmd, git found as git.exe in
    // a folder of PATH. The environment (CARGO_BUILD_JOBS, CARGO_INCREMENTAL) comes from cargo.cmd.
    public static class CargoCmd
    {
        public const int Slots = 2;
        public const int MinFreeGB = 30;
        public const int TimeoutMinutes = 60;
        public const int CargoJobs = 2;
        public const int PollSeconds = 2;
        public const int ExitNoToken = 0;
        public const int ExitRefused = 2;
        public const int ExitNeedsToken = 3;

        static readonly string[] noTokenSubcommands = { "fmt", "metadata", "tree", "deny", "locate-project", "pkgid",
            "version", "help", "verify-project", "read-manifest", "generate-lockfile", "update", "fetch",
            "clean", "search", "config" };
        static readonly string[] jobsSubcommands = { "build", "b", "check", "c", "test", "t", "clippy", "run", "r",
            "bench", "doc", "d", "rustc", "rustdoc", "fix" };
        // Flags after which the first word is no subcommand. Compared as written: cargo's -v is
        // --verbose, not -V.
        static readonly string[] stopFlags = { "-V", "--version", "-h", "--help", "--list" };

        public static string[] NoTokenSubcommands { get { return (string[])noTokenSubcommands.Clone(); } }
        public static string[] JobsSubcommands { get { return (string[])jobsSubcommands.Clone(); } }

        public sealed class Plan
        {
            public string[] Arguments { get; private set; }
            public bool NeedsToken { get; private set; }
            public string Subcommand { get; private set; }

            public Plan(string[] arguments, bool needsToken, string subcommand)
            {
                Arguments = arguments;
                NeedsToken = needsToken;
                Subcommand = subcommand;
            }
        }

        public sealed class Owner
        {
            public int Pid { get; private set; }
            public string Start { get; private set; }
            public string Worktree { get; private set; }
            public string Acquired { get; private set; }
            public string Command { get; private set; }

            public Owner(int pid, string start, string worktree, string acquired, string command)
            {
                Pid = pid;
                Start = start;
                Worktree = worktree;
                Acquired = acquired;
                Command = command;
            }
        }

        // State is "free", "busy" or "stale"; Owner may be null, and Note says why it is unknown.
        public sealed class SlotState
        {
            public string State { get; private set; }
            public Owner Owner { get; private set; }
            public string Note { get; private set; }

            public SlotState(string state, Owner owner, string note)
            {
                State = state;
                Owner = owner;
                Note = note;
            }
        }

        public sealed class Token
        {
            public FileStream Stream { get; internal set; }
            public string Path { get; private set; }
            public int Slot { get; private set; }

            public Token(FileStream stream, string path, int slot)
            {
                Stream = stream;
                Path = path;
                Slot = slot;
            }
        }

        // One look at a slot file. Kind: missing, releasing (delete pending), locked, read.
        sealed class SlotFile
        {
            public string Kind;
            public Owner Owner;
            public DateTime Written;
        }

        static bool ContainsIgnoreCase(string[] list, string value)
        {
            foreach (string item in list) if (string.Equals(item, value, StringComparison.OrdinalIgnoreCase)) return true;
            return false;
        }

        static string Text(object value)
        {
            return value == null ? "" : Convert.ToString(value, CultureInfo.InvariantCulture);
        }

        // The arguments to run, whether a slot is needed, and the subcommand (Get-HbsCargoPlan).
        public static Plan MakePlan(string[] arguments)
        {
            if (arguments == null || arguments.Length == 0) throw new InvalidOperationException("No cargo arguments given.");
            foreach (string argument in arguments)
            {
                if (argument.StartsWith("+", StringComparison.Ordinal))
                    throw new InvalidOperationException("Toolchain overrides (" + argument + ") are not allowed; the worktree's rustup override selects the toolchain.");
            }
            int index = -1;
            for (int k = 0; k < arguments.Length; k++)
            {
                if (!arguments[k].StartsWith("-", StringComparison.Ordinal)) { index = k; break; }
                if (Array.IndexOf(stopFlags, arguments[k]) >= 0) break;
            }
            string sub = index >= 0 ? arguments[index] : "";
            bool needsToken = !(index < 0 || ContainsIgnoreCase(noTokenSubcommands, sub));
            bool hasJobs = false;
            int stop = Array.IndexOf(arguments, "--");
            if (stop < 0) stop = arguments.Length;
            string jobs = CargoJobs.ToString(CultureInfo.InvariantCulture);
            for (int k = 0; k < stop; k++)
            {
                string a = arguments[k];
                string value = null;
                if (string.Equals(a, "-j", StringComparison.OrdinalIgnoreCase) || string.Equals(a, "--jobs", StringComparison.OrdinalIgnoreCase))
                {
                    if (k + 1 < stop) value = arguments[k + 1];
                }
                else if (a.Length > 7 && a.StartsWith("--jobs=", StringComparison.OrdinalIgnoreCase)) value = a.Substring(7);
                else if (a.Length > 2 && a.StartsWith("-j", StringComparison.OrdinalIgnoreCase)) value = a.Substring(2);
                else continue;
                if (!string.Equals(value, jobs, StringComparison.Ordinal))
                    throw new InvalidOperationException("Cargo jobs are fixed at " + jobs + " on this PC; got '" + a + " " + value + "'.");
                hasJobs = true;
            }
            string[] planned = arguments;
            if (!hasJobs && ContainsIgnoreCase(jobsSubcommands, sub))
            {
                var list = new List<string>();
                for (int k = 0; k <= index; k++) list.Add(arguments[k]);
                list.Add("-j");
                list.Add(jobs);
                for (int k = index + 1; k < arguments.Length; k++) list.Add(arguments[k]);
                planned = list.ToArray();
            }
            return new Plan(planned, needsToken, sub);
        }

        public static void CheckEnvironment()
        {
            string target = Environment.GetEnvironmentVariable("CARGO_TARGET_DIR");
            if (!string.IsNullOrEmpty(target)) throw new InvalidOperationException("CARGO_TARGET_DIR is set (" + target + "); every worktree builds into its own target folder.");
            string toolchain = Environment.GetEnvironmentVariable("RUSTUP_TOOLCHAIN");
            if (!string.IsNullOrEmpty(toolchain)) throw new InvalidOperationException("RUSTUP_TOOLCHAIN is set (" + toolchain + "); the rustup override selects the toolchain.");
        }

        // One argument for a Windows command line, read back the way the C runtime and Rust read it.
        public static string QuoteArgument(string argument)
        {
            if (argument.Length > 0 && argument.IndexOfAny(new[] { ' ', '\t', '\n', '\v', '"' }) < 0) return argument;
            var quoted = new StringBuilder("\"");
            for (int i = 0; ; i++)
            {
                int backslashes = 0;
                while (i < argument.Length && argument[i] == '\\') { backslashes++; i++; }
                if (i == argument.Length) { quoted.Append('\\', backslashes * 2); break; }
                if (argument[i] == '"') { quoted.Append('\\', backslashes * 2 + 1); quoted.Append('"'); }
                else { quoted.Append('\\', backslashes); quoted.Append(argument[i]); }
            }
            quoted.Append('"');
            return quoted.ToString();
        }

        public static string JoinCommandLine(string[] arguments)
        {
            var parts = new string[arguments.Length];
            for (int i = 0; i < arguments.Length; i++) parts[i] = QuoteArgument(arguments[i]);
            return string.Join(" ", parts);
        }

        static string FindOnPath(string file)
        {
            string path = Environment.GetEnvironmentVariable("PATH") ?? "";
            foreach (string entry in path.Split(';'))
            {
                string dir = entry.Trim().Trim('"');
                if (dir.Length == 0) continue;
                string candidate;
                try { candidate = System.IO.Path.Combine(dir, file); }
                catch (ArgumentException) { continue; }
                if (File.Exists(candidate)) return candidate;
            }
            throw new InvalidOperationException(file + " is not in any folder of PATH.");
        }

        // <git common dir>\hbs-build-tokens of the repository (Get-HbsTokenDir). git's answer is read
        // as UTF-8, whatever the console's code page.
        public static string GetTokenDir(string repo)
        {
            var info = new ProcessStartInfo(FindOnPath("git.exe"),
                JoinCommandLine(new[] { "-C", repo, "rev-parse", "--path-format=absolute", "--git-common-dir" }));
            info.UseShellExecute = false;
            info.RedirectStandardOutput = true;
            info.StandardOutputEncoding = new UTF8Encoding(false);
            using (Process git = Process.Start(info))
            {
                string output = git.StandardOutput.ReadToEnd();
                git.WaitForExit();
                var lines = new List<string>();
                foreach (string line in output.Split('\n')) { if (line.TrimEnd('\r').Length > 0) lines.Add(line.TrimEnd('\r')); }
                if (git.ExitCode != 0 || lines.Count != 1)
                    throw new InvalidOperationException("Cannot find the git common directory of " + repo + " (git rev-parse failed).");
                return System.IO.Path.Combine(System.IO.Path.GetFullPath(lines[0]), "hbs-build-tokens");
            }
        }

        public static long GetFreeBytes(string path)
        {
            string root = System.IO.Path.GetPathRoot(System.IO.Path.GetFullPath(path));
            return new DriveInfo(root).AvailableFreeSpace;
        }

        public static string FormatGB(long bytes)
        {
            return string.Format(CultureInfo.CurrentCulture, "{0:N1} GB", bytes / 1073741824.0);
        }

        public static long AssertFreeSpace(string path, long minFreeBytes)
        {
            long free = GetFreeBytes(path);
            string root = System.IO.Path.GetPathRoot(System.IO.Path.GetFullPath(path));
            if (free < minFreeBytes)
                throw new InvalidOperationException(string.Format(CultureInfo.CurrentCulture,
                    "Free space on {0} is {1}, below the {2} threshold. No build started. Free space first (for example cargo clean in an idle worktree).",
                    root, FormatGB(free), FormatGB(minFreeBytes)));
            return free;
        }

        // The owner record Enter writes (or tools\lib\tokens.ps1 writes), or null for anything else
        // (empty, partly written, not JSON, fields missing).
        public static Owner ParseOwner(string text)
        {
            if (string.IsNullOrWhiteSpace(text)) return null;
            object parsed;
            try { parsed = new JavaScriptSerializer().DeserializeObject(text); }
            catch (ArgumentException) { return null; }
            catch (InvalidOperationException) { return null; }
            var record = parsed as IDictionary<string, object>;
            if (record == null) return null;
            var fields = new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);
            foreach (KeyValuePair<string, object> pair in record) fields[pair.Key] = pair.Value;
            foreach (string name in new[] { "pid", "start", "worktree", "acquired", "command" })
            {
                if (!fields.ContainsKey(name)) return null;
            }
            int id;
            if (!int.TryParse(Text(fields["pid"]), NumberStyles.Integer, CultureInfo.InvariantCulture, out id)) return null;
            return new Owner(id, Text(fields["start"]), Text(fields["worktree"]), Text(fields["acquired"]), Text(fields["command"]));
        }

        // Opens the slot file once; every answer comes from that open (Read-HbsSlotFile). The holder
        // has write and delete access; a reader must share both.
        static SlotFile ReadSlotFile(string path)
        {
            FileStream stream;
            try { stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete); }
            catch (FileNotFoundException) { return new SlotFile { Kind = "missing" }; }
            catch (DirectoryNotFoundException) { return new SlotFile { Kind = "missing" }; }
            catch (UnauthorizedAccessException) { return new SlotFile { Kind = "releasing" }; }
            catch (IOException) { return new SlotFile { Kind = "locked" }; }
            string text;
            DateTime written;
            try
            {
                using (var reader = new StreamReader(stream, new UTF8Encoding(false), true, 4096, true)) text = reader.ReadToEnd();
                // By path, while this handle keeps the file: a delete that removes the name at once
                // (another process clearing a stale slot) yields the "no such file" time of 1601.
                written = File.GetLastWriteTimeUtc(path);
            }
            finally
            {
                stream.Dispose();
            }
            if (written == DateTime.FromFileTimeUtc(0)) return new SlotFile { Kind = "missing" };
            return new SlotFile { Kind = "read", Owner = ParseOwner(text), Written = written };
        }

        static bool OwnerAlive(Owner owner)
        {
            Process process;
            try { process = Process.GetProcessById(owner.Pid); }
            catch (ArgumentException) { return false; }
            catch (InvalidOperationException) { return false; }
            using (process)
            {
                // Start time not readable (access denied, or it exited a moment ago): the recorded
                // owner counts as alive for this round, as in tools\lib\tokens.ps1.
                string start;
                try { start = process.StartTime.ToUniversalTime().Ticks.ToString(CultureInfo.InvariantCulture); }
                catch (Win32Exception) { return true; }
                catch (InvalidOperationException) { return true; }
                catch (NotSupportedException) { return true; }
                return string.Equals(start, owner.Start, StringComparison.Ordinal);
            }
        }

        // Never throws because the file appears or vanishes meanwhile (Get-HbsSlotState).
        public static SlotState GetSlotState(string path)
        {
            SlotFile slot = ReadSlotFile(path);
            if (slot.Kind == "missing") return new SlotState("free", null, "");
            if (slot.Kind == "releasing") return new SlotState("busy", null, "being released");
            if (slot.Kind == "locked") return new SlotState("busy", null, "not readable right now");
            if (slot.Owner == null)
            {
                // Empty or not an owner record: a holder between creating and writing it, or a file
                // left by a crash. Old enough means no writer can still be in progress.
                if ((DateTime.UtcNow - slot.Written).TotalSeconds > 30) return new SlotState("stale", null, "no owner record");
                return new SlotState("busy", null, "owner record not written yet");
            }
            if (OwnerAlive(slot.Owner)) return new SlotState("busy", slot.Owner, "");
            return new SlotState("stale", slot.Owner, "");
        }

        public static string FormatOwner(SlotState state)
        {
            if (state.Owner == null) return "owner unknown, " + state.Note;
            Owner owner = state.Owner;
            return string.Format(CultureInfo.InvariantCulture, "pid {0}, worktree {1}, since {2}: {3}", owner.Pid, owner.Worktree, owner.Acquired, owner.Command);
        }

        // Takes a slot (Enter-HbsBuildToken): checks the free space each round, removes stale slots,
        // ties this process's children to it (BuildJob.Hold), waits with the holders printed.
        public static Token Enter(string lockDir, string worktree, string command, int slots, long minFreeBytes,
            int timeoutSeconds, int pollSeconds, TextWriter log)
        {
            Directory.CreateDirectory(lockDir);
            var owner = new Dictionary<string, object>();
            using (Process me = Process.GetCurrentProcess())
            {
                owner["pid"] = me.Id;
                owner["start"] = me.StartTime.ToUniversalTime().Ticks.ToString(CultureInfo.InvariantCulture);
            }
            owner["worktree"] = worktree;
            owner["acquired"] = DateTime.Now.ToString("yyyy-MM-ddTHH:mm:ss", CultureInfo.InvariantCulture);
            owner["command"] = command;
            byte[] payload = new UTF8Encoding(false).GetBytes(new JavaScriptSerializer().Serialize(owner));
            DateTime deadline = DateTime.Now.AddSeconds(timeoutSeconds);
            bool announced = false;
            DateTime lastNotice = DateTime.Now;
            while (true)
            {
                long free = AssertFreeSpace(worktree, minFreeBytes);
                var holders = new List<string>();
                for (int n = 1; n <= slots; n++)
                {
                    string path = System.IO.Path.Combine(lockDir, "slot-" + n.ToString(CultureInfo.InvariantCulture) + ".lock");
                    SlotState state = GetSlotState(path);
                    if (state.State == "stale")
                    {
                        log.WriteLine("[tokens] removing stale slot-{0} ({1})", n, FormatOwner(state));
                        // A live holder shares no delete access, so this cannot remove a live slot;
                        // if it fails, CreateNew below fails too and the slot counts as taken.
                        try { File.Delete(path); }
                        catch (IOException) { }
                        catch (UnauthorizedAccessException) { }
                    }
                    else if (state.State == "busy")
                    {
                        holders.Add(string.Format(CultureInfo.InvariantCulture, "slot-{0}: {1}", n, FormatOwner(state)));
                        continue;
                    }
                    FileStream stream;
                    try
                    {
                        // Share Read only: others can read the owner, nobody can delete a live slot.
                        stream = new FileStream(path, FileMode.CreateNew, FileAccess.Write, FileShare.Read, 4096, FileOptions.DeleteOnClose);
                    }
                    catch (IOException)
                    {
                        holders.Add(string.Format(CultureInfo.InvariantCulture, "slot-{0}: just taken", n));
                        continue;
                    }
                    catch (UnauthorizedAccessException)
                    {
                        // Delete pending: a previous holder is going away.
                        holders.Add(string.Format(CultureInfo.InvariantCulture, "slot-{0}: being released", n));
                        continue;
                    }
                    try
                    {
                        stream.Write(payload, 0, payload.Length);
                        stream.Flush();
                        BuildJob.Hold();
                    }
                    catch (Exception e)
                    {
                        stream.Dispose();
                        throw new InvalidOperationException(string.Format(CultureInfo.InvariantCulture,
                            "Slot-{0} was taken but this process could not tie its children to it, so it was released again: {1}", n, e.Message));
                    }
                    log.WriteLine("[tokens] slot-{0} of {1} taken; free space {2}", n, slots, FormatGB(free));
                    log.Flush();
                    return new Token(stream, path, n);
                }
                DateTime now = DateTime.Now;
                if (now >= deadline)
                    throw new TimeoutException(string.Format(CultureInfo.InvariantCulture,
                        "No build slot became free within {0} s. Holders: {1}", timeoutSeconds, string.Join("; ", holders.ToArray())));
                if (!announced || (now - lastNotice).TotalSeconds >= 60)
                {
                    log.WriteLine("[tokens] waiting for a build slot (up to {0} s). Holders: {1}", timeoutSeconds, string.Join("; ", holders.ToArray()));
                    log.Flush();
                    announced = true;
                    lastNotice = now;
                }
                Thread.Sleep(pollSeconds * 1000);
            }
        }

        public static void Exit(Token token)
        {
            if (token != null && token.Stream != null)
            {
                token.Stream.Dispose();
                token.Stream = null;
                BuildJob.Release();
            }
        }

        static int Run(string repo, string cargo, Plan plan)
        {
            string worktree = Environment.CurrentDirectory;
            string line = "cargo " + string.Join(" ", plan.Arguments);
            Token token = null;
            if (plan.NeedsToken)
            {
                token = Enter(GetTokenDir(repo), worktree, line, Slots, (long)MinFreeGB * 1073741824L,
                    TimeoutMinutes * 60, PollSeconds, Console.Out);
            }
            try
            {
                Console.WriteLine("> " + line);
                Console.Out.Flush();
                var info = new ProcessStartInfo(cargo, JoinCommandLine(plan.Arguments));
                info.UseShellExecute = false;
                using (Process child = Process.Start(info))
                {
                    child.WaitForExit();
                    return child.ExitCode;
                }
            }
            finally
            {
                Exit(token);
            }
        }

        static string[] Tail(string[] args, int skip)
        {
            var rest = new string[args.Length - skip];
            Array.Copy(args, skip, rest, 0, rest.Length);
            return rest;
        }

        static int Main(string[] args)
        {
            try
            {
                if (args.Length >= 1 && args[0] == "check")
                {
                    CheckEnvironment();
                    Plan plan = MakePlan(Tail(args, 1));
                    if (plan.NeedsToken) return ExitNeedsToken;
                    Console.WriteLine("> cargo " + string.Join(" ", plan.Arguments));
                    return ExitNoToken;
                }
                if (args.Length >= 3 && args[0] == "run")
                {
                    CheckEnvironment();
                    return Run(args[1], args[2], MakePlan(Tail(args, 3)));
                }
                throw new InvalidOperationException("hbs-cargo.exe takes: check <cargo arguments> | run <repository> <cargo.exe> <cargo arguments> (tools\\cargo.cmd calls it).");
            }
            catch (Exception e)
            {
                Console.WriteLine("[cargo.cmd] REFUSED: " + e.Message);
                return ExitRefused;
            }
        }
    }
#endif
}
