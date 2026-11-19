// Job object for tools/lib/tokens.ps1. Loaded with Add-Type (C# 5, .NET Framework).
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
}
