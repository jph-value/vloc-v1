// Process Manager Module
// Monitors critical browser components and system processes

use std::collections::HashMap;
use std::time::{Duration, SystemTime};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub status: ProcessStatus,
    pub cpu_usage: f32,
    pub memory_mb: u64,
    pub start_time: SystemTime,
    pub uptime_seconds: u64,
    pub component_type: ComponentType,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProcessStatus {
    Running,
    Idle,
    Warning,
    Critical,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ComponentType {
    MainProcess,
    WebView,
    NetworkManager,
    CookieManager,
    AntiTrackingEngine,
    CompanionApp,
    SandboxMonitor,
    Other,
}

#[derive(Debug, Clone)]
pub struct SystemMetrics {
    pub total_cpu_usage: f32,
    pub total_memory_mb: u64,
    pub active_tabs: usize,
    pub blocked_trackers: u64,
    pub cookies_blocked: u64,
    pub uptime_seconds: u64,
}

pub struct ProcessManager {
    processes: HashMap<u32, ProcessInfo>,
    metrics: SystemMetrics,
    start_time: SystemTime,
    tracker_count: u64,
    cookie_block_count: u64,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            processes: HashMap::new(),
            metrics: SystemMetrics {
                total_cpu_usage: 0.0,
                total_memory_mb: 0,
                active_tabs: 0,
                blocked_trackers: 0,
                cookies_blocked: 0,
                uptime_seconds: 0,
            },
            start_time: SystemTime::now(),
            tracker_count: 0,
            cookie_block_count: 0,
        }
    }

    pub fn register_process(&mut self, pid: u32, name: String, component_type: ComponentType) {
        let process = ProcessInfo {
            pid,
            name,
            status: ProcessStatus::Running,
            cpu_usage: 0.0,
            memory_mb: 0,
            start_time: SystemTime::now(),
            uptime_seconds: 0,
            component_type,
        };
        self.processes.insert(pid, process);
    }

    pub fn update_process_status(&mut self, pid: u32, status: ProcessStatus) {
        if let Some(process) = self.processes.get_mut(&pid) {
            process.status = status;
        }
    }

    pub fn update_process_metrics(&mut self, pid: u32, cpu: f32, memory_mb: u64) {
        if let Some(process) = self.processes.get_mut(&pid) {
            process.cpu_usage = cpu;
            process.memory_mb = memory_mb;
            if let Ok(elapsed) = process.start_time.elapsed() {
                process.uptime_seconds = elapsed.as_secs();
            }
        }
    }

    pub fn remove_process(&mut self, pid: u32) {
        self.processes.remove(&pid);
    }

    pub fn get_process(&self, pid: u32) -> Option<&ProcessInfo> {
        self.processes.get(&pid)
    }

    pub fn get_all_processes(&self) -> Vec<&ProcessInfo> {
        self.processes.values().collect()
    }

    pub fn get_processes_by_type(&self, component_type: ComponentType) -> Vec<&ProcessInfo> {
        self.processes
            .values()
            .filter(|p| p.component_type == component_type)
            .collect()
    }

    pub fn update_system_metrics(&mut self, active_tabs: usize) {
        // Calculate total CPU and memory
        let total_cpu: f32 = self.processes.values().map(|p| p.cpu_usage).sum();
        let total_mem: u64 = self.processes.values().map(|p| p.memory_mb).sum();

        // Calculate uptime
        let uptime = self.start_time.elapsed()
            .unwrap_or(Duration::from_secs(0))
            .as_secs();

        self.metrics = SystemMetrics {
            total_cpu_usage: total_cpu,
            total_memory_mb: total_mem,
            active_tabs,
            blocked_trackers: self.tracker_count,
            cookies_blocked: self.cookie_block_count,
            uptime_seconds: uptime,
        };
    }

    pub fn increment_tracker_count(&mut self) {
        self.tracker_count += 1;
    }

    pub fn increment_cookie_block_count(&mut self) {
        self.cookie_block_count += 1;
    }

    pub fn get_metrics(&self) -> &SystemMetrics {
        &self.metrics
    }
    
    /// Update system metrics based on current processes
    pub fn update_metrics(&mut self, active_tab_count: usize) {
        // Calculate total CPU and memory from all processes
        let mut total_cpu = 0.0;
        let mut total_mem = 0;
        
        for process in self.processes.values() {
            total_cpu += process.cpu_usage;
            total_mem += process.memory_mb;
        }
        
        // Calculate uptime
        let uptime_secs = self.start_time.elapsed()
            .unwrap_or(Duration::from_secs(0))
            .as_secs();
        
        self.metrics = SystemMetrics {
            total_cpu_usage: total_cpu,
            total_memory_mb: total_mem,
            active_tabs: active_tab_count,
            blocked_trackers: self.tracker_count,
            cookies_blocked: self.cookie_block_count,
            uptime_seconds: uptime_secs,
        };
    }

    pub fn get_critical_processes(&self) -> Vec<&ProcessInfo> {
        self.processes
            .values()
            .filter(|p| {
                matches!(p.component_type, ComponentType::MainProcess | ComponentType::AntiTrackingEngine)
            })
            .collect()
    }

    pub fn get_health_status(&self) -> HealthStatus {
        let critical_count = self.processes.values()
            .filter(|p| p.status == ProcessStatus::Critical)
            .count();
        
        let warning_count = self.processes.values()
            .filter(|p| p.status == ProcessStatus::Warning)
            .count();

        if critical_count > 0 {
            HealthStatus::Critical
        } else if warning_count > 0 {
            HealthStatus::Warning
        } else {
            HealthStatus::Healthy
        }
    }

    pub fn get_status_summary(&self) -> String {
        format!(
            "Processes: {} | CPU: {:.1}% | Memory: {} MB | Tabs: {} | Trackers Blocked: {} | Cookies Blocked: {}",
            self.processes.len(),
            self.metrics.total_cpu_usage,
            self.metrics.total_memory_mb,
            self.metrics.active_tabs,
            self.metrics.blocked_trackers,
            self.metrics.cookies_blocked
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Critical,
}

impl Default for ProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

// Mock implementation for getting system process info
// In production, this would use proper system APIs
pub fn get_current_process_stats() -> (f32, u64) {
    // Returns (CPU%, Memory MB)
    // This is a stub - would use procfs or similar in production
    (0.0, 0)
}

pub fn format_uptime(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    
    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, secs)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs)
    } else {
        format!("{}s", secs)
    }
}

pub fn format_memory(bytes: u64) -> String {
    if bytes >= 1024 {
        format!("{:.1} GB", bytes as f64 / 1024.0)
    } else {
        format!("{} MB", bytes)
    }
}
