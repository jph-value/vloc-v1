// System Process Scanner
// Scans /proc to find ALL browser-related processes

use std::fs;
use std::path::Path;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SystemProcess {
    pub pid: u32,
    pub name: String,
    pub cmdline: String,
    pub ppid: u32,           // Parent PID
    pub state: String,
    pub cpu_percent: f32,
    pub memory_kb: u64,
    pub threads: u32,
    pub is_expected: bool,   // Is this a known/expected process?
    pub process_type: String, // "Main", "WebKit", "GPU", "Network", "Unknown"
}

pub struct ProcessScanner {
    main_pid: u32,
}

impl ProcessScanner {
    pub fn new() -> Self {
        Self {
            main_pid: std::process::id(),
        }
    }

    /// Scan /proc and find ALL processes related to this browser
    pub fn scan_browser_processes(&self) -> Vec<SystemProcess> {
        let mut processes = Vec::new();
        
        // Read /proc directory
        if let Ok(entries) = fs::read_dir("/proc") {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Only process numeric directories (PIDs)
                if let Some(file_name) = path.file_name() {
                    if let Some(name_str) = file_name.to_str() {
                        if let Ok(pid) = name_str.parse::<u32>() {
                            if let Some(proc) = self.read_process_info(pid) {
                                // Filter: only include browser-related processes
                                if self.is_browser_related(&proc) {
                                    processes.push(proc);
                                }
                            }
                        }
                    }
                }
            }
        }
        
        // Sort by PID
        processes.sort_by_key(|p| p.pid);
        processes
    }

    fn read_process_info(&self, pid: u32) -> Option<SystemProcess> {
        let proc_path = format!("/proc/{}", pid);
        
        // Read /proc/{pid}/stat
        let stat = self.read_stat(pid)?;
        
        // Read /proc/{pid}/cmdline
        let cmdline = self.read_cmdline(pid);
        
        // Read /proc/{pid}/status for memory info
        let (memory_kb, threads) = self.read_status(pid);
        
        // Determine process type and if it's expected
        let process_type = self.classify_process(&stat.name, &cmdline);
        let is_expected = self.is_expected_process(&process_type, &cmdline);
        
        Some(SystemProcess {
            pid,
            name: stat.name,
            cmdline,
            ppid: stat.ppid,
            state: stat.state,
            cpu_percent: 0.0, // Would need to calculate from /proc/stat over time
            memory_kb,
            threads,
            is_expected,
            process_type,
        })
    }

    fn read_stat(&self, pid: u32) -> Option<ProcStat> {
        let stat_path = format!("/proc/{}/stat", pid);
        let content = fs::read_to_string(stat_path).ok()?;
        
        // Parse /proc/pid/stat format
        // Format: pid (name) state ppid ...
        let parts: Vec<&str> = content.split_whitespace().collect();
        if parts.len() < 4 {
            return None;
        }
        
        // Extract name (between parentheses)
        let name_start = content.find('(')?;
        let name_end = content.rfind(')')?;
        let name = content[name_start + 1..name_end].to_string();
        
        // State is right after the closing paren
        let after_name = &content[name_end + 2..];
        let state_parts: Vec<&str> = after_name.split_whitespace().collect();
        let state = state_parts.get(0)?.to_string();
        let ppid = state_parts.get(1)?.parse::<u32>().ok()?;
        
        Some(ProcStat {
            name,
            state,
            ppid,
        })
    }

    fn read_cmdline(&self, pid: u32) -> String {
        let cmdline_path = format!("/proc/{}/cmdline", pid);
        if let Ok(content) = fs::read_to_string(cmdline_path) {
            // cmdline uses null bytes as separators
            content.replace('\0', " ").trim().to_string()
        } else {
            String::new()
        }
    }

    fn read_status(&self, pid: u32) -> (u64, u32) {
        let status_path = format!("/proc/{}/status", pid);
        if let Ok(content) = fs::read_to_string(status_path) {
            let mut memory_kb = 0;
            let mut threads = 1;
            
            for line in content.lines() {
                if line.starts_with("VmRSS:") {
                    // Resident Set Size (actual memory used)
                    if let Some(value) = line.split_whitespace().nth(1) {
                        memory_kb = value.parse().unwrap_or(0);
                    }
                } else if line.starts_with("Threads:") {
                    if let Some(value) = line.split_whitespace().nth(1) {
                        threads = value.parse().unwrap_or(1);
                    }
                }
            }
            
            (memory_kb, threads)
        } else {
            (0, 1)
        }
    }

    fn is_browser_related(&self, proc: &SystemProcess) -> bool {
        // Check if process is related to our browser
        let name_lower = proc.name.to_lowercase();
        let cmdline_lower = proc.cmdline.to_lowercase();
        
        // Include if:
        // 1. It's our main process
        if proc.pid == self.main_pid {
            return true;
        }
        
        // 2. It's a child of our process
        if proc.ppid == self.main_pid {
            return true;
        }
        
        // 3. It contains "secure-browser" in name or cmdline
        if name_lower.contains("secure-browser") || cmdline_lower.contains("secure-browser") {
            return true;
        }
        
        // 4. WebKit-related processes launched by us
        if (name_lower.contains("webkit") || cmdline_lower.contains("webkit")) {
            // Check if it's part of our process tree
            if self.is_descendant_of(proc.ppid, self.main_pid) {
                return true;
            }
        }
        
        false
    }

    fn is_descendant_of(&self, pid: u32, ancestor: u32) -> bool {
        let mut current_pid = pid;
        let mut visited = std::collections::HashSet::new();
        
        // Traverse up the process tree
        while current_pid != 1 && !visited.contains(&current_pid) {
            if current_pid == ancestor {
                return true;
            }
            
            visited.insert(current_pid);
            
            // Get parent PID
            if let Some(stat) = self.read_stat(current_pid) {
                current_pid = stat.ppid;
            } else {
                break;
            }
        }
        
        false
    }

    fn classify_process(&self, name: &str, cmdline: &str) -> String {
        let name_lower = name.to_lowercase();
        let cmdline_lower = cmdline.to_lowercase();
        
        if name_lower.contains("secure-browser") && cmdline.contains("target/release") {
            "Main".to_string()
        } else if name_lower.contains("webkit") || cmdline_lower.contains("webkit") {
            if cmdline_lower.contains("webprocess") {
                "WebKit-Web".to_string()
            } else if cmdline_lower.contains("network") {
                "WebKit-Network".to_string()
            } else {
                "WebKit".to_string()
            }
        } else if cmdline_lower.contains("gpu") || name_lower.contains("gpu") {
            "GPU".to_string()
        } else if cmdline_lower.contains("render") || name_lower.contains("render") {
            "Renderer".to_string()
        } else {
            "Unknown".to_string()
        }
    }

    fn is_expected_process(&self, process_type: &str, cmdline: &str) -> bool {
        match process_type {
            "Main" => true,
            "WebKit-Web" => true,
            "WebKit-Network" => true,
            "WebKit" => true,
            "GPU" => true,
            "Renderer" => true,
            _ => {
                // Unknown process - might be suspicious
                false
            }
        }
    }
}

struct ProcStat {
    name: String,
    state: String,
    ppid: u32,
}
