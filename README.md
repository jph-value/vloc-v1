# vloc Browser - Privacy-Focused Web Browser for Linux

**Local-first privacy with companion app ecosystem**

A security-hardened, privacy-focused web browser built for Linux with a local companion app ecosystem.

## 🎯 What Makes vloc Different?

- **🏠 Local-First**: All privacy tools run on your machine (no cloud services)
- **🔌 Companion Apps**: Extensible through local applications (Python, Rust, Node.js)
- **🛡️ Realistic Privacy**: Honest about capabilities (fingerprint resistance, not anonymity)
- **🔍 Live Monitoring**: Real-time process and privacy monitoring
- **🎨 Modern UI**: Beautiful cyber-metal themed interface with neon accents

## 🚀 Quick Start

### Installation

```bash
# Clone repository
git clone <repo-url>
cd pvloct2

# Fedora: One-line setup
./scripts/fedora-setup-and-run.sh

# Or manual build
cargo build --release
./target/release/secure-browser
```

See **[QUICKSTART.md](QUICKSTART.md)** for detailed instructions.

## 📚 Documentation

### Core Documentation
- **[QUICKSTART.md](QUICKSTART.md)** - Get up and running
- **[ARCHITECTURE.md](ARCHITECTURE.md)** - How vloc is built
- **[BUILD.md](BUILD.md)** - Build from source
- **[USAGE.md](USAGE.md)** - Using the browser
- **[SECURITY.md](SECURITY.md)** - Security features
- **[TESTING_GUIDE.md](TESTING_GUIDE.md)** - Testing procedures
- **[TROUBLESHOOTING.md](TROUBLESHOOTING.md)** - Fix common issues

### Advanced Documentation (docs/)
- **[COMPANION_APP_ARCHITECTURE.md](docs/COMPANION_APP_ARCHITECTURE.md)** - Build companion apps
- **[REALISTIC_PRIVACY_ASSESSMENT.md](docs/REALISTIC_PRIVACY_ASSESSMENT.md)** - Honest privacy analysis
- **[TAB_SANDBOXING_FEASIBILITY.md](docs/TAB_SANDBOXING_FEASIBILITY.md)** - Sandboxing roadmap

### Reference (docs/reference/)
- Anti-Tracking Mechanisms
- Browser vs Companion Apps
- Privacy Modes Deep Dive
- Process Manager Details
- Security Hardening Roadmap

## ⚡ Features

### Privacy & Security
- **3 Privacy Modes**: Maximum (🟢 6.5/10), Medium (🟡 5.0/10), Minimal (🔴 3.5/10)
- **Color-Coded Tabs**: Visual privacy level indicators
- **Anti-Fingerprinting**: Canvas, WebGL, font limiting, timezone spoofing
- **Process Monitoring**: Live CPU/memory tracking of all browser processes
- **Real /proc Scanning**: Actual Linux process inspection

### User Experience
- **Custom Homepage**: Quick access web apps with pixel art icons
- **Dark Theme**: Cyber-metal aesthetic with neon accents
- **Per-Tab Settings**: Individual privacy controls for each tab
- **Live Documentation**: Full docs accessible in-browser (Settings → Documentation)

### Upcoming (Companion App Ecosystem)
- 🚧 Privacy Monitor (tracking detection)
- 🚧 ML Threat Detector (local phishing detection)
- 🚧 Process Guardian (enhanced monitoring)
- 🚧 Data Feed Analyzer (exfiltration detection)

## 🔧 Requirements

### System
- **OS**: Linux (tested: Fedora 41, Ubuntu 24.04)
- **Arch**: x86_64 (AMD64)

### Dependencies
- **Rust**: 1.70+
- **GTK**: 3.24+
- **WebKit2GTK**: 4.0+
- **pkg-config**, **gcc**

### Optional
- **Python 3.8+**: For companion apps
- **AppArmor/SELinux**: For future sandboxing

## 📊 Project Status

### Phase 3: Core Browser ✅ COMPLETE
- ✅ Privacy modes and controls
- ✅ Process monitoring (real data!)
- ✅ Anti-tracking mechanisms
- ✅ Custom homepage
- ✅ Color-coded tabs
- ✅ Live documentation

### Phase 4: Companion Apps (Next!)
- 🎯 IPC communication layer (2 weeks)
- 🎯 Privacy Monitor app (1 month)
- 🎯 Python SDK for companion apps

### Phase 5: System Hardening (6-12 months)
- ⏳ Seccomp filtering
- ⏳ Per-tab sandboxing
- ⏳ AppArmor profiles

See **[docs/reference/HARDENING_ROADMAP.md](docs/reference/HARDENING_ROADMAP.md)** for details.

## 🤝 Contributing

Contributions welcome! Focus areas:
- Companion app development (Python, Rust, Node.js)
- Privacy feature testing
- Documentation improvements
- UI/UX enhancements

## 📄 License

MIT License - See LICENSE file for details.

## 🙏 Built With

- **Rust** - Systems programming language
- **GTK 3** - GUI toolkit
- **WebKit2GTK** - Web rendering engine
- **Linux** - Operating system

---

**Note**: vloc provides fingerprint resistance, not anonymity. For true anonymity, use Tor Browser. See [REALISTIC_PRIVACY_ASSESSMENT.md](docs/REALISTIC_PRIVACY_ASSESSMENT.md) for honest assessment.
