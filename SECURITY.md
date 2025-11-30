# Security Architecture

## Overview

Secure Browser implements defense-in-depth with multiple layers of isolation and restriction for each tab process.

## Security Layers

### 1. Process Isolation

Each tab runs in a completely separate OS process. This provides:
- Memory isolation via OS virtual memory
- Crash isolation (one tab crashing doesn't affect others)
- Resource isolation (CPU, memory limits per tab)

### 2. Linux Namespaces

Each tab process runs in isolated namespaces:

#### Mount Namespace
- Root filesystem is remounted read-only
- Only specific directories are writable (tmpfs mounts)
- Cannot access files from other tabs
- Prevents filesystem-based attacks

#### PID Namespace
- Tab cannot see processes from other tabs or main process
- Cannot ptrace or signal other processes
- Prevents cross-process attacks

#### IPC Namespace
- Isolated System V IPC objects
- Cannot access shared memory from other processes
- Prevents IPC-based attacks

#### UTS Namespace
- Isolated hostname/domainname
- Prevents information leakage

#### Network Namespace (Optional)
- Can be enabled for complete network isolation
- Useful for airgapped tabs
- Currently disabled to allow network access

### 3. Capability Dropping

All Linux capabilities are dropped from tab processes:
- `CAP_SYS_ADMIN` - Cannot perform administrative operations
- `CAP_SYS_PTRACE` - Cannot trace other processes
- `CAP_NET_ADMIN` - Cannot modify network configuration
- `CAP_SYS_MODULE` - Cannot load kernel modules
- All other capabilities dropped

After dropping capabilities, tab processes have minimal privileges.

### 4. Seccomp-BPF Filtering

System calls are filtered using seccomp-bpf:

#### Allowed Syscalls
- **File I/O**: read, write, open, close (for normal operation)
- **Memory**: mmap, munmap, brk (for memory management)
- **Process**: exit, getpid (for basic process operations)
- **Networking**: socket, connect, send, recv (for HTTP/S)
- **Time**: clock_gettime, nanosleep (for timers)
- **Signals**: sigaction, sigreturn (for signal handling)

#### Blocked Syscalls
- **Privilege escalation**: setuid, setgid, setresuid, capset
- **Process control**: ptrace, kill (to other processes), tkill
- **System modification**: mount, umount, pivot_root, chroot
- **Kernel interaction**: create_module, init_module, delete_module
- **Dangerous operations**: reboot, acct, swapon, swapoff

Blocked syscalls return `EPERM` (permission denied).

### 5. Resource Limits

Each tab process has strict resource limits:

```rust
RLIMIT_AS:      2GB    // Virtual memory
RLIMIT_NOFILE:  1024   // File descriptors
RLIMIT_CPU:     3600s  // CPU time (1 hour)
RLIMIT_CORE:    0      // No core dumps
RLIMIT_NPROC:   100    // Process count
```

These limits prevent:
- Memory exhaustion attacks
- Fork bombs
- CPU hogging
- Resource leaks

### 6. IPC Security

Tab processes communicate with the main process via Unix domain sockets:

#### Protocol Security
- JSON-based protocol (human-readable, no binary exploits)
- Well-defined message types (strongly typed)
- No raw pointer passing
- No shared memory

#### Communication Model
- One-way command/response pattern
- Main process controls tab lifecycle
- Tab cannot spawn other tabs
- Tab cannot access other tabs' sockets

### 7. WebKit Security

WebKit2GTK provides additional security:
- Separate web process architecture
- JavaScript sandboxing
- Content Security Policy (CSP) support
- Same-origin policy enforcement
- XSS protection

## Threat Model

### Threats Mitigated

1. **Malicious Web Content**
   - Cannot escape tab process sandbox
   - Cannot access filesystem outside allowed paths
   - Cannot signal or ptrace other processes
   - Cannot escalate privileges

2. **Browser Exploits**
   - Process isolation limits impact
   - One compromised tab doesn't affect others
   - Main UI process remains protected

3. **Resource Exhaustion**
   - Per-tab resource limits
   - Cannot exhaust system resources
   - Automatic cleanup on tab close

4. **Information Leakage**
   - Tabs cannot see each other's memory
   - Isolated filesystem views
   - No shared state between tabs

### Threats Not Mitigated

1. **Kernel Exploits**
   - If attacker escapes to kernel, all bets are off
   - Mitigation: Keep kernel updated

2. **Side Channels**
   - Spectre/Meltdown-type attacks may work
   - Mitigation: Use CPU microcode updates

3. **Network Attacks**
   - Tabs can make network connections
   - Mitigation: Use HTTPS, consider network namespace isolation

4. **Physical Access**
   - Local attacker with physical access
   - Mitigation: Disk encryption, screen lock

## Security Best Practices

### For Users

1. **Enable User Namespaces**
   ```bash
   sudo sysctl -w kernel.unprivileged_userns_clone=1
   ```

2. **Run as Non-Root**
   - Never run browser as root
   - Sandboxing works best as regular user

3. **Keep System Updated**
   - Update kernel for security patches
   - Update WebKit2GTK for browser security

4. **Monitor Resource Usage**
   - Check for suspicious tab behavior
   - Close unused tabs to free resources

### For Developers

1. **Audit Seccomp Filter**
   - Review allowed syscalls regularly
   - Minimize attack surface

2. **Test Sandbox Effectiveness**
   - Try to escape sandbox in testing
   - Use tools like `sysjail` to verify

3. **Handle Errors Gracefully**
   - Don't expose internal errors to web content
   - Log security events for analysis

4. **Regular Security Reviews**
   - Review IPC protocol for vulnerabilities
   - Check for race conditions

## Verification

### Check Namespace Isolation

```bash
# Find a tab process PID
ps aux | grep tab-process

# Check its namespaces
sudo ls -l /proc/PID/ns/

# Compare with main process - they should differ
```

### Check Capabilities

```bash
# Check tab process capabilities (should be all 0)
grep Cap /proc/PID/status
```

### Check Seccomp

```bash
# Check if seccomp is active (should show 2 = SECCOMP_MODE_FILTER)
grep Seccomp /proc/PID/status
```

### Check Resource Limits

```bash
# View resource limits
cat /proc/PID/limits
```

## Future Enhancements

1. **SELinux/AppArmor Integration**
   - Add MAC policy enforcement
   - Further restrict process capabilities

2. **Network Isolation**
   - Optional per-tab network namespaces
   - Proxy-based internet access

3. **Content Filtering**
   - Built-in ad/tracker blocking
   - Malicious site detection

4. **Hardware Isolation**
   - Use virtualization for stronger isolation
   - Intel SGX enclaves for sensitive data

5. **Audit Logging**
   - Log security events
   - Detect suspicious behavior patterns

## References

- [Linux Namespaces](https://man7.org/linux/man-pages/man7/namespaces.7.html)
- [Seccomp BPF](https://www.kernel.org/doc/html/latest/userspace-api/seccomp_filter.html)
- [Linux Capabilities](https://man7.org/linux/man-pages/man7/capabilities.7.html)
- [WebKit Security](https://webkit.org/security/)
