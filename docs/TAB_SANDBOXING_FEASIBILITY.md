# Tab-by-Tab Sandboxing Feasibility Assessment

## Executive Summary

**TL;DR**: Per-tab process isolation and sandboxing is **feasible but complex**. It's a realistic goal for Phase 5, not immediate priority.

**Feasibility Rating**: 6.5/10 (doable with significant engineering effort)

---

## What is Per-Tab Sandboxing?

### The Goal
Each tab runs in its own isolated process with restricted access to:
- File system (only specific directories)
- Network (only allowed domains)
- System calls (syscall filtering)
- Memory (isolated address space)
- Other tabs (process isolation)

### Example Architecture
```
Main Browser Process (PID 1000)
├── Tab 1 Process (PID 1001) - sandboxed, limited syscalls
├── Tab 2 Process (PID 1002) - sandboxed, limited syscalls
├── Tab 3 Process (PID 1003) - sandboxed, limited syscalls
└── Network Process (PID 1004) - broker for network access
```

Each tab process has:
- **Own memory space** (no cross-tab memory access)
- **Restricted syscalls** (seccomp filters)
- **Limited file access** (namespaces, chroot)
- **Network mediation** (through broker process)

---

## Current State: WebKit2GTK Architecture

### How WebKit2GTK Already Works

**Good News**: WebKit2GTK already uses multi-process architecture!

```
vloc Browser (Main Process)
├── WebKitWebProcess (per-tab renderer)
├── WebKitWebProcess (per-tab renderer)
├── WebKitWebProcess (per-tab renderer)
├── WebKitNetworkProcess (shared)
└── WebKitGPUProcess (shared, if hardware accel)
```

**What We Get for Free**:
- ✅ Each tab already runs in separate WebKitWebProcess
- ✅ Process crashes don't kill entire browser
- ✅ Basic memory isolation between tabs
- ✅ GPU and network are separate processes

**What We Don't Have**:
- ❌ No syscall filtering (seccomp)
- ❌ No filesystem restrictions
- ❌ No AppArmor/SELinux profiles
- ❌ WebProcesses can still access full system
- ❌ No per-tab resource limits
- ❌ Shared network process (not per-tab)

---

## What We Need to Add

### 1. Seccomp Filters (Syscall Whitelisting)

**What It Does**: Restricts which system calls a process can make

**Complexity**: Medium (7/10)

**Implementation**:
```rust
use seccomp::*;

fn setup_tab_seccomp() -> Result<()> {
    let mut ctx = Context::new(Action::KillProcess)?;
    
    // Allow only essential syscalls
    ctx.add_rule(Rule::new(Syscall::read, Action::Allow))?;
    ctx.add_rule(Rule::new(Syscall::write, Action::Allow))?;
    ctx.add_rule(Rule::new(Syscall::mmap, Action::Allow))?;
    ctx.add_rule(Rule::new(Syscall::mprotect, Action::Allow))?;
    ctx.add_rule(Rule::new(Syscall::brk, Action::Allow))?;
    
    // Block dangerous syscalls
    // - No execve (can't launch new processes)
    // - No ptrace (can't debug other processes)
    // - No mount (can't modify filesystems)
    
    ctx.load()?;
    Ok(())
}
```

**Challenges**:
- WebKit might use unexpected syscalls
- Need to profile all required syscalls first
- Too restrictive = tab breaks; too loose = no security
- Different syscalls needed on different kernels

**Timeline**: 2-3 months of testing and refinement

---

### 2. Namespace Isolation

**What It Does**: Each tab sees its own view of filesystem, network, etc.

**Complexity**: High (8/10)

**Types of Namespaces**:

**PID Namespace**:
- Tab process sees itself as PID 1
- Can't see other processes
- Can't send signals to parent/siblings

**Mount Namespace**:
- Each tab has own filesystem view
- Can restrict to only specific directories
- Prevent access to /home, /etc, etc.

**Network Namespace**:
- Each tab has own network stack
- Can filter by domain/IP
- Implement per-tab firewall rules

**IPC Namespace**:
- Prevents inter-process communication
- Tabs can't communicate except through browser

**Implementation Sketch**:
```rust
use nix::sched::{unshare, CloneFlags};

fn isolate_tab_process() -> Result<()> {
    // Create new namespaces
    unshare(
        CloneFlags::CLONE_NEWPID |   // PID isolation
        CloneFlags::CLONE_NEWNS |    // Mount isolation
        CloneFlags::CLONE_NEWNET |   // Network isolation
        CloneFlags::CLONE_NEWIPC     // IPC isolation
    )?;
    
    // Set up minimal filesystem
    // Only allow access to /tmp, /usr/lib (for WebKit libs)
    setup_minimal_mount()?;
    
    Ok(())
}
```

**Challenges**:
- **Complex setup**: Requires root or CAP_SYS_ADMIN
- **WebKit dependencies**: Needs access to shared libraries
- **Font access**: Needs to read system fonts (conflicts with isolation)
- **GPU access**: Needs /dev/dri for hardware acceleration
- **Debugging nightmare**: Isolated processes are hard to debug

**Timeline**: 4-6 months for basic implementation

---

### 3. AppArmor/SELinux Profiles

**What It Does**: Mandatory access control enforced by kernel

**Complexity**: Medium-High (7.5/10)

**AppArmor Profile Example**:
```
#include <tunables/global>

/usr/bin/vloc-tab-process {
  #include <abstractions/base>
  #include <abstractions/fonts>
  #include <abstractions/X>
  
  # Allow WebKit libraries
  /usr/lib/webkit2gtk-4.0/** mr,
  
  # Allow temp files
  /tmp/** rw,
  
  # Deny everything else
  deny /home/** rw,
  deny /etc/passwd r,
  deny /etc/shadow r,
  deny /** w,
  
  # Allow network (controlled by network namespace)
  network inet stream,
  network inet6 stream,
}
```

**Challenges**:
- Requires AppArmor/SELinux enabled on user's system
- Different distros have different default policies
- Very easy to break functionality with overly strict rules
- Needs testing on Ubuntu, Fedora, Arch, etc.

**Timeline**: 2-3 months for comprehensive profiles

---

### 4. cgroups (Resource Limits)

**What It Does**: Limit CPU, memory, I/O per tab

**Complexity**: Low-Medium (5/10)

**Implementation**:
```rust
use cgroups_rs::*;

fn limit_tab_resources(tab_pid: u32) -> Result<()> {
    let cg = Cgroup::new("vloc_tab", tab_pid)?;
    
    // Limit to 25% of one CPU core
    cg.cpu().set_shares(256)?;  // 1024 = 100%
    
    // Limit to 512MB RAM
    cg.memory().set_limit(512 * 1024 * 1024)?;
    
    // Limit I/O
    cg.blkio().set_weight(100)?;  // Lower priority for disk
    
    Ok(())
}
```

**Challenges**:
- Requires cgroupfs mounted (usually is)
- Needs write permission to /sys/fs/cgroup
- Different cgroups v1 vs v2 on different systems
- Tab might legitimately need more resources (videos, games)

**Timeline**: 1-2 months

---

## Chromium's Approach (For Reference)

Chromium is the **gold standard** for browser sandboxing. Here's what they do:

### Chromium Architecture
```
Browser Process (privileged)
├── Zygote Process (template for renderers)
│   ├── Renderer Process (sandboxed, per-tab)
│   ├── Renderer Process (sandboxed, per-tab)
│   └── Renderer Process (sandboxed, per-tab)
├── GPU Process (sandboxed)
├── Network Process (sandboxed)
└── Utility Processes (various, sandboxed)
```

### Chromium's Sandboxing Stack
1. **Namespace isolation** (PID, mount, network, IPC)
2. **Seccomp-BPF** (syscall filtering)
3. **chroot** (filesystem restriction)
4. **setuid sandbox** (user separation)
5. **cgroups** (resource limits)
6. **SELinux/AppArmor** (mandatory access control)

### What They Spent
- **~50 engineer-years** of development
- **10+ years** of refinement
- **Hundreds** of security researchers testing
- **Continuous** updates for new threats

**We can't match this**, but we can learn from it.

---

## Firefox's Approach (More Realistic for Us)

Firefox has **lighter sandboxing** than Chromium:

### What Firefox Does
- ✅ Separate content processes (like we have with WebKit)
- ✅ Basic seccomp filtering
- ✅ Some namespace isolation
- ⚠️ Less strict than Chromium
- ⚠️ Relies more on Content Security Policy

### Why It's More Achievable
- Less complex implementation
- Fewer edge cases to handle
- Still provides good security
- Easier to maintain

**This is probably our target**.

---

## Realistic Implementation Plan

### Phase 1: Foundation (2-3 months)
**Goal**: Basic process isolation improvements

**Tasks**:
1. Audit current WebKitWebProcess behavior
2. Profile required syscalls for normal browsing
3. Create initial seccomp whitelist
4. Test on multiple distros
5. **No breaking existing functionality**

**Deliverable**: WebKit processes run with basic seccomp filter

---

### Phase 2: Filesystem Restrictions (2-3 months)
**Goal**: Limit what files tabs can access

**Tasks**:
1. Implement mount namespace per tab
2. Create minimal filesystem view
3. Whitelist necessary paths (/usr/lib/webkit, /tmp, fonts)
4. Test with various websites
5. Handle edge cases (file downloads, uploads)

**Deliverable**: Tabs can't read /home, /etc/shadow, etc.

**Challenge**: File picker needs to work (requires IPC with main process)

---

### Phase 3: AppArmor Profiles (1-2 months)
**Goal**: Add kernel-level enforcement

**Tasks**:
1. Write AppArmor profile for tab processes
2. Test on Ubuntu, Debian (AppArmor default)
3. Write SELinux profile for Fedora, RHEL
4. Graceful degradation if neither available
5. Documentation for users to enable

**Deliverable**: Installable profiles for major distros

---

### Phase 4: Resource Limits (1-2 months)
**Goal**: Prevent runaway tabs

**Tasks**:
1. Implement cgroup controls
2. Set sane defaults (25% CPU, 512MB RAM per tab)
3. UI for per-tab resource monitoring
4. Alerts when tab exceeds limits
5. Option to increase limits for trusted sites

**Deliverable**: Tabs can't DoS the system

---

### Phase 5: Network Isolation (3-4 months) - OPTIONAL
**Goal**: Per-tab network restrictions

**Tasks**:
1. Implement network namespace per tab
2. Create network broker process
3. Per-tab firewall rules
4. Domain whitelisting
5. This is **very complex** and maybe not worth it

**Deliverable**: Tabs can only access whitelisted domains

**Recommendation**: **Skip this**. Too complex, limited benefit.

---

## Total Estimated Timeline

**Realistic**: 8-12 months for Phases 1-4

**Optimistic**: 6-8 months (if everything goes smoothly - it won't)

**Pessimistic**: 12-18 months (more likely with testing, debugging, edge cases)

---

## Feasibility Assessment

### ✅ What's Feasible

**1. Basic Seccomp Filtering** (Feasibility: 8/10)
- Well-documented
- Plenty of examples (Chromium, Firefox, Flatpak)
- Rust libraries available (`seccomp` crate)
- Biggest impact for least effort

**2. cgroups Resource Limits** (Feasibility: 9/10)
- Very straightforward
- Rust libraries available (`cgroups-rs`)
- Low risk of breaking functionality
- Immediate user benefit

**3. AppArmor/SELinux Profiles** (Feasibility: 7/10)
- Well-documented
- Can start simple and refine
- Users can opt-in (graceful degradation)
- Distro-specific but manageable

**4. Basic Mount Namespace** (Feasibility: 6/10)
- Medium complexity
- Needs careful filesystem mapping
- WebKit dependencies complicate things
- Achievable with testing

### ❌ What's Not Feasible (For Us)

**1. Chromium-Level Sandboxing** (Feasibility: 1/10)
- Requires 50+ engineer-years
- We don't have the resources
- Continuous security research needed
- Not realistic for small project

**2. Per-Tab Network Namespaces** (Feasibility: 3/10)
- Extremely complex
- Requires network broker process
- DNS resolution issues
- Certificate validation complexity
- Not worth the effort

**3. User Separation (setuid)** (Feasibility: 4/10)
- Security nightmare to implement correctly
- Requires root installation
- Modern alternatives (namespaces) are better
- Skip this

---

## Recommended Approach

### Priority 1: Low-Hanging Fruit (Do First)

**A. Basic Seccomp Filter**
- **Timeline**: 2-3 months
- **Effort**: Medium
- **Impact**: High
- **Risk**: Medium

Block obviously dangerous syscalls:
- `execve`, `fork`, `clone` (can't spawn processes)
- `ptrace` (can't debug other processes)
- `mount`, `umount` (can't modify filesystems)
- `reboot`, `kexec` (can't reboot system)

**B. cgroups Resource Limits**
- **Timeline**: 1-2 months
- **Effort**: Low
- **Impact**: Medium-High
- **Risk**: Low

Prevent one tab from using 100% CPU or all RAM.

---

### Priority 2: Important But Complex (Do Second)

**C. Mount Namespace Restrictions**
- **Timeline**: 2-3 months
- **Effort**: High
- **Impact**: High
- **Risk**: High (can break things)

Prevent tabs from reading:
- `/home` (user files)
- `/etc/shadow` (passwords)
- `/root` (admin files)
- Most of `/etc` (config files)

Allow minimal access:
- `/usr/lib` (libraries)
- `/usr/share/fonts` (fonts)
- `/tmp` (temp files)
- Specific cache directories

---

### Priority 3: Nice to Have (Do Later)

**D. AppArmor/SELinux Profiles**
- **Timeline**: 2-3 months
- **Effort**: Medium
- **Impact**: Medium (depends on user system)
- **Risk**: Low (optional feature)

Provides kernel-level enforcement but:
- Only works if user has AppArmor/SELinux
- Different profiles for different distros
- User must enable manually

---

### Skip Entirely

**E. Network Namespace Isolation**
- **Too complex**: Network broker is major undertaking
- **Limited benefit**: Companion apps can monitor network instead
- **Better alternative**: Use companion app "Network Monitor" to detect suspicious connections

**F. User Separation (setuid sandbox)**
- **Deprecated approach**: Modern kernels use namespaces instead
- **Security risk**: Easy to get wrong
- **Not necessary**: Other methods are better

---

## Comparison to Alternatives

### vs. Chromium
- **Chromium**: 10/10 sandboxing, 50+ engineer-years
- **Us (potential)**: 6-7/10 sandboxing, 1-2 engineer-years
- **Conclusion**: We'll never match Chromium, but that's okay

### vs. Firefox
- **Firefox**: 7-8/10 sandboxing, lighter approach
- **Us (potential)**: 6-7/10 sandboxing, similar approach
- **Conclusion**: We can match Firefox with effort

### vs. Flatpak Browser Sandboxing
- **Flatpak**: 8/10 application-level sandboxing
- **Us**: 6-7/10 process-level sandboxing
- **Conclusion**: Users can run vloc in Flatpak for extra layer!

---

## Security Benefit vs. Effort

```
Benefit vs Effort Chart:

High Benefit │  Seccomp ✓
            │  cgroups ✓
            │  Mount NS ⚠️
            │  AppArmor ⚠️
            │
            │                      Network NS ✗
Low Benefit  │__________________________
             Low Effort            High Effort
```

**Legend**:
- ✓ = Do this (good ROI)
- ⚠️ = Consider (medium ROI)
- ✗ = Skip (poor ROI)

---

## Risks and Challenges

### Technical Risks

**1. Breaking Functionality**
- **Risk**: High
- **Impact**: Users can't browse
- **Mitigation**: Extensive testing, gradual rollout, kill switch

**2. Kernel Version Dependencies**
- **Risk**: Medium
- **Impact**: Doesn't work on older kernels
- **Mitigation**: Graceful degradation, feature detection

**3. WebKit Compatibility**
- **Risk**: Medium
- **Impact**: WebKit might need syscalls we block
- **Mitigation**: Profile WebKit thoroughly, whitelist as needed

**4. Debugging Difficulty**
- **Risk**: High
- **Impact**: Harder to fix bugs
- **Mitigation**: Good logging, debug mode without sandboxing

### User Experience Risks

**1. Performance Impact**
- **Risk**: Low-Medium
- **Impact**: Slight slowdown from namespace overhead
- **Mitigation**: Benchmark, optimize critical paths

**2. Compatibility Issues**
- **Risk**: Medium
- **Impact**: Some sites might break
- **Mitigation**: Per-site sandbox bypass (with warning)

**3. Setup Complexity**
- **Risk**: Low
- **Impact**: Users might need to enable features
- **Mitigation**: Work out-of-box with graceful degradation

---

## Recommendation

### Should We Do This?

**Yes, but not immediately.**

**Recommended Priority Order**:

**Phase 3 (current)**: Focus on companion apps
- IPC communication
- Privacy monitoring
- ML threat detection
- **These provide more security benefit faster**

**Phase 4**: Enhanced browser features
- DNS-over-HTTPS
- Tracking lists
- CSP injection

**Phase 5**: System hardening (includes sandboxing)
- Start with seccomp filters (2-3 months)
- Add cgroups limits (1-2 months)
- Mount namespace restrictions (2-3 months)
- AppArmor profiles (2-3 months)
- **Total: ~10 months**

**Why not now?**
- Companion apps give faster security wins
- Sandboxing requires sustained focus (can't be rushed)
- Need to build expertise gradually
- Risk of breaking browser is high

**Why eventually?**
- Significantly improves security posture
- Protects against 0-day exploits in WebKit
- Limits damage from compromised tabs
- Shows we take security seriously

---

## Comparison to "Just Use Flatpak"

**Alternative**: Run vloc browser in Flatpak

**Flatpak Provides**:
- Application-level sandbox (similar to what we're planning)
- Filesystem isolation
- Network filtering (optional)
- Already implemented and tested
- Works today

**Why Still Do Our Own?**
- Finer-grained control (per-tab vs per-app)
- Works without Flatpak
- Educational/transparency value
- More customization options
- Users can use **both** (defense in depth!)

**Recommendation**: Document how to run vloc in Flatpak as interim solution

---

## Conclusion

### Feasibility: 6.5/10

**It's achievable** with significant but reasonable effort.

### Recommended Approach

1. **Phase 3-4** (now - 6 months): Companion apps + browser features
2. **Phase 5** (6-12 months): Basic sandboxing (seccomp + cgroups)
3. **Phase 5 cont.** (12-18 months): Advanced sandboxing (namespaces + AppArmor)
4. **Ongoing**: Refine and harden

### What We'll Achieve

**By end of Phase 5** (~18 months):
- ✅ Seccomp syscall filtering
- ✅ cgroups resource limits
- ✅ Basic mount namespace restrictions
- ✅ AppArmor/SELinux profiles
- ✅ Better than Firefox, not as good as Chromium
- ✅ Realistic for a small project

**What We Won't Do**:
- ❌ Chromium-level sandboxing (impossible)
- ❌ Network namespace per tab (too complex)
- ❌ User separation (outdated approach)

### Final Verdict

**Per-tab sandboxing is feasible and worthwhile, but it's a Phase 5 goal, not immediate priority. Focus on companion apps first for faster security wins.**

---

**Status**: Documented and realistic plan established  
**Timeline**: 10-18 months for full implementation  
**Priority**: Phase 5 (after companion apps)  
**Feasibility**: 6.5/10 (doable with effort)
