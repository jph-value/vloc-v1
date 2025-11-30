# Documentation Index

Complete documentation for vloc browser.

## 📖 Core Documentation (Root)

Essential reading for all users:

- **[README.md](../README.md)** - Project overview and quick start
- **[QUICKSTART.md](../QUICKSTART.md)** - Get started in 5 minutes
- **[ARCHITECTURE.md](../ARCHITECTURE.md)** - System design and structure
- **[BUILD.md](../BUILD.md)** - Build from source instructions
- **[USAGE.md](../USAGE.md)** - How to use the browser
- **[SECURITY.md](../SECURITY.md)** - Security features and guarantees
- **[TESTING_GUIDE.md](../TESTING_GUIDE.md)** - Testing procedures
- **[TROUBLESHOOTING.md](../TROUBLESHOOTING.md)** - Common issues and solutions

## 🔬 Advanced Documentation (docs/)

Deep dives and technical specifications:

### Companion Apps
- **[COMPANION_APP_ARCHITECTURE.md](COMPANION_APP_ARCHITECTURE.md)**
  - IPC protocol specification
  - Unix domain socket communication
  - Planned companion apps (4 types)
  - Example Python code
  - Development workflow

### Privacy & Security
- **[REALISTIC_PRIVACY_ASSESSMENT.md](REALISTIC_PRIVACY_ASSESSMENT.md)**
  - Honest capability assessment
  - What vloc DOES provide
  - What vloc DOESN'T provide
  - Browser comparisons (we're 3rd place)
  - "WE ARE NOT TOR" statement

- **[TAB_SANDBOXING_FEASIBILITY.md](TAB_SANDBOXING_FEASIBILITY.md)**
  - Per-tab sandboxing analysis
  - Technical requirements
  - Implementation roadmap
  - Feasibility: 6.5/10
  - Timeline: 10-18 months

## 📚 Reference Documentation (docs/reference/)

Technical deep dives:

- **[ANTI_TRACKING.md](reference/ANTI_TRACKING.md)**
  - Complete anti-tracking mechanisms
  - Fingerprinting resistance techniques
  - JavaScript injection methods
  - Effectiveness analysis

- **[BROWSER_VS_COMPANION.md](reference/BROWSER_VS_COMPANION.md)**
  - Why companion apps vs browser extensions
  - Process isolation benefits
  - Security comparisons
  - API surface analysis

- **[PRIVACY_MODES.md](reference/PRIVACY_MODES.md)**
  - Maximum mode (🟢 6.5/10) details
  - Medium mode (🟡 5.0/10) details
  - Minimal mode (🔴 3.5/10) details
  - Trade-offs and recommendations

- **[PROCESS_MANAGER.md](reference/PROCESS_MANAGER.md)**
  - Process monitoring architecture
  - /proc filesystem scanning
  - Real-time metrics collection
  - Component identification

- **[HARDENING_ROADMAP.md](reference/HARDENING_ROADMAP.md)**
  - Phase-by-phase hardening plan
  - Seccomp filtering
  - Namespace isolation
  - AppArmor/SELinux profiles
  - Resource limits (cgroups)

## 📦 Archive (docs/archive/)

Progress notes and session summaries (not maintained):

The `docs/archive/` folder contains 30+ markdown files documenting the development process. These are snapshots from various development sessions and are kept for historical reference but are not actively maintained.

---

## 🗺️ Documentation Map by Use Case

### "I want to use vloc"
1. Start: [README.md](../README.md)
2. Install: [QUICKSTART.md](../QUICKSTART.md)
3. Learn: [USAGE.md](../USAGE.md)
4. Problems?: [TROUBLESHOOTING.md](../TROUBLESHOOTING.md)

### "I want to understand vloc's privacy"
1. Overview: [SECURITY.md](../SECURITY.md)
2. Honest assessment: [REALISTIC_PRIVACY_ASSESSMENT.md](REALISTIC_PRIVACY_ASSESSMENT.md)
3. Specific features: [reference/PRIVACY_MODES.md](reference/PRIVACY_MODES.md)
4. Anti-tracking: [reference/ANTI_TRACKING.md](reference/ANTI_TRACKING.md)

### "I want to build companion apps"
1. Architecture: [COMPANION_APP_ARCHITECTURE.md](COMPANION_APP_ARCHITECTURE.md)
2. Why companion apps: [reference/BROWSER_VS_COMPANION.md](reference/BROWSER_VS_COMPANION.md)
3. Coming soon: IPC protocol implementation

### "I want to contribute to vloc"
1. Build: [BUILD.md](../BUILD.md)
2. Architecture: [ARCHITECTURE.md](../ARCHITECTURE.md)
3. Test: [TESTING_GUIDE.md](../TESTING_GUIDE.md)
4. Roadmap: [reference/HARDENING_ROADMAP.md](reference/HARDENING_ROADMAP.md)

### "I want to understand the security model"
1. Features: [SECURITY.md](../SECURITY.md)
2. Process isolation: [reference/PROCESS_MANAGER.md](reference/PROCESS_MANAGER.md)
3. Future sandboxing: [TAB_SANDBOXING_FEASIBILITY.md](TAB_SANDBOXING_FEASIBILITY.md)
4. Hardening plan: [reference/HARDENING_ROADMAP.md](reference/HARDENING_ROADMAP.md)

---

## 📝 Documentation Style Guide

All vloc documentation follows these principles:

1. **Honest**: No inflated claims, realistic assessments
2. **Clear**: Simple language, avoid jargon when possible
3. **Practical**: Include code examples and commands
4. **Structured**: Use headings, lists, and code blocks
5. **Up-to-date**: Reflect current implementation

---

Last updated: November 2025
