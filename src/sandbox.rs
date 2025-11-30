use anyhow::{Context, Result};
use caps::CapSet;
use nix::mount::{mount, MsFlags};
use nix::sched::{unshare, CloneFlags};
use nix::sys::resource::{setrlimit, Resource};
use nix::unistd::chdir;
use seccompiler::{
    BpfProgram, SeccompAction, SeccompFilter, SeccompRule,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Sandbox configuration for tab processes
#[derive(Debug, Clone)]
pub struct SandboxConfig {
    /// Maximum memory usage (bytes)
    pub max_memory: u64,
    /// Maximum number of file descriptors
    pub max_fds: u64,
    /// Maximum CPU time (seconds)
    pub max_cpu_time: u64,
    /// Allow network access
    pub allow_network: bool,
    /// Working directory for the tab
    pub work_dir: String,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            max_memory: 2 * 1024 * 1024 * 1024, // 2GB
            max_fds: 1024,
            max_cpu_time: 3600, // 1 hour
            allow_network: true,
            work_dir: "/tmp".to_string(),
        }
    }
}

/// Apply comprehensive sandbox to the current process
pub fn apply_sandbox(config: &SandboxConfig) -> Result<()> {
    tracing::info!("Applying sandbox with config: {:?}", config);

    // Step 1: Create new namespaces (except network if needed)
    let mut flags = CloneFlags::CLONE_NEWNS    // Mount namespace
        | CloneFlags::CLONE_NEWPID   // PID namespace  
        | CloneFlags::CLONE_NEWUTS   // UTS namespace
        | CloneFlags::CLONE_NEWIPC;  // IPC namespace

    if !config.allow_network {
        flags |= CloneFlags::CLONE_NEWNET; // Network namespace
    }

    tracing::debug!("Unsharing namespaces: {:?}", flags);
    unshare(flags).context("Failed to unshare namespaces")?;

    // Step 2: Set up mount namespace
    setup_mount_namespace(&config.work_dir)?;

    // Step 3: Drop capabilities
    drop_capabilities()?;

    // Step 4: Set resource limits
    set_resource_limits(config)?;

    // Step 5: Apply seccomp filter
    apply_seccomp_filter()?;

    tracing::info!("Sandbox applied successfully");
    Ok(())
}

/// Setup minimal mount namespace
fn setup_mount_namespace(work_dir: &str) -> Result<()> {
    tracing::debug!("Setting up mount namespace");

    // Make all mounts private to prevent propagation
    mount(
        None::<&str>,
        "/",
        None::<&str>,
        MsFlags::MS_PRIVATE | MsFlags::MS_REC,
        None::<&str>,
    ).context("Failed to make mounts private")?;

    // Remount root as read-only
    mount(
        None::<&str>,
        "/",
        None::<&str>,
        MsFlags::MS_BIND | MsFlags::MS_REMOUNT | MsFlags::MS_RDONLY | MsFlags::MS_REC,
        None::<&str>,
    ).context("Failed to remount root as read-only")?;

    // Create and mount a writable tmpfs for work directory
    let work_path = Path::new(work_dir);
    if !work_path.exists() {
        fs::create_dir_all(work_path).context("Failed to create work directory")?;
    }

    mount(
        Some("tmpfs"),
        work_dir,
        Some("tmpfs"),
        MsFlags::MS_NOEXEC | MsFlags::MS_NOSUID | MsFlags::MS_NODEV,
        Some("size=100m"),
    ).context("Failed to mount tmpfs work directory")?;

    chdir(work_dir).context("Failed to chdir to work directory")?;

    tracing::debug!("Mount namespace configured");
    Ok(())
}

/// Drop all capabilities
fn drop_capabilities() -> Result<()> {
    tracing::debug!("Dropping capabilities");

    // Clear all capability sets
    caps::clear(None, CapSet::Permitted).context("Failed to clear permitted caps")?;
    caps::clear(None, CapSet::Effective).context("Failed to clear effective caps")?;
    caps::clear(None, CapSet::Inheritable).context("Failed to clear inheritable caps")?;
    caps::clear(None, CapSet::Ambient).context("Failed to clear ambient caps")?;

    tracing::debug!("All capabilities dropped");
    Ok(())
}

/// Set resource limits
fn set_resource_limits(config: &SandboxConfig) -> Result<()> {
    tracing::debug!("Setting resource limits");

    // Memory limit
    setrlimit(
        Resource::RLIMIT_AS,
        config.max_memory,
        config.max_memory,
    ).context("Failed to set memory limit")?;

    // File descriptor limit
    setrlimit(
        Resource::RLIMIT_NOFILE,
        config.max_fds,
        config.max_fds,
    ).context("Failed to set fd limit")?;

    // CPU time limit
    setrlimit(
        Resource::RLIMIT_CPU,
        config.max_cpu_time,
        config.max_cpu_time,
    ).context("Failed to set CPU time limit")?;

    // Core dump size = 0 (no core dumps)
    setrlimit(Resource::RLIMIT_CORE, 0, 0).context("Failed to disable core dumps")?;

    // Process limit
    setrlimit(Resource::RLIMIT_NPROC, 100, 100).context("Failed to set process limit")?;

    tracing::debug!("Resource limits set");
    Ok(())
}

/// Apply seccomp filter to restrict syscalls
fn apply_seccomp_filter() -> Result<()> {
    tracing::debug!("Applying seccomp filter");

    // Define allowed syscall numbers for x86_64
    // Using syscall numbers directly since seccompiler 0.4 requires i64 keys
    let allowed_syscalls: Vec<i64> = vec![
        0,   // read
        1,   // write
        2,   // open
        3,   // close
        4,   // stat
        5,   // fstat
        6,   // lstat
        8,   // lseek
        9,   // mmap
        10,  // mprotect
        11,  // munmap
        12,  // brk
        16,  // ioctl
        20,  // writev
        21,  // access
        22,  // pipe
        32,  // dup
        33,  // dup2
        41,  // socket
        42,  // connect
        43,  // accept
        44,  // sendto
        45,  // recvfrom
        46,  // sendmsg
        47,  // recvmsg
        48,  // shutdown
        49,  // bind
        50,  // listen
        51,  // getsockname
        52,  // getpeername
        53,  // socketpair
        54,  // setsockopt
        55,  // getsockopt
        56,  // clone
        57,  // fork
        58,  // vfork
        59,  // execve
        60,  // exit
        61,  // wait4
        62,  // kill
        63,  // uname
        72,  // fcntl
        73,  // flock
        79,  // getcwd
        89,  // readlink
        96,  // gettimeofday
        102, // getuid
        104, // getgid
        107, // geteuid
        108, // getegid
        110, // getppid
        111, // getpgrp
        115, // getgroups
        131, // sigaltstack
        158, // arch_prctl
        186, // gettid
        202, // futex
        217, // getdents64
        218, // set_tid_address
        228, // clock_gettime
        231, // exit_group
        233, // epoll_ctl
        234, // tgkill
        257, // openat
        262, // newfstatat
        288, // accept4
        292, // dup3
        293, // pipe2
        318, // getrandom
        425, // io_uring_setup
        426, // io_uring_enter
    ];

    let mut rules = BTreeMap::new();
    
    for syscall_num in allowed_syscalls {
        rules.insert(
            syscall_num,
            vec![SeccompRule::new(vec![]).context("Failed to create seccomp rule")?],
        );
    }

    let filter = SeccompFilter::new(
        rules,
        SeccompAction::Errno(libc::EPERM as u32),
        SeccompAction::Allow,
        std::env::consts::ARCH.try_into()?,
    )?;

    let bpf_program: BpfProgram = filter.try_into()?;
    
    // Apply the filter
    seccompiler::apply_filter(&bpf_program).context("Failed to apply seccomp filter")?;

    tracing::info!("Seccomp filter applied successfully");
    Ok(())
}

/// Check if we're running with sufficient privileges to sandbox
pub fn check_sandbox_support() -> Result<bool> {
    // Check if we can create user namespace
    let can_unshare = unshare(CloneFlags::CLONE_NEWUSER).is_ok();
    
    if !can_unshare {
        tracing::warn!("Cannot create user namespace - sandboxing may be limited");
        tracing::warn!("Run: sudo sysctl -w kernel.unprivileged_userns_clone=1");
    }
    
    Ok(can_unshare)
}
