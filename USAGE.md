# How To Run The Browser

## ⚠️ IMPORTANT: Use Release Build

The browser **must** be run in release mode because the main process looks for the `tab-process` binary in the same directory.

## ✅ Correct Ways To Run

### Method 1: Use the start script (Recommended)
```bash
./start.sh
```

### Method 2: Run release binary directly  
```bash
cargo build --release
./target/release/secure-browser
```

### Method 3: Use cargo with --release flag
```bash
cargo run --release
```

### Method 4: Automated setup (Fedora)
```bash
./fedora-setup-and-run.sh
```

## ❌ WRONG Way

**Don't do this:**
```bash
cargo run   # WRONG - uses debug build, tab-process won't be found
```

## Why?

When you run `cargo run` (without `--release`):
- Main browser binary: `target/debug/secure-browser`
- Looks for tab-process at: `target/debug/tab-process`
- But tab-process is at: `target/release/tab-process` ❌

When you run `cargo run --release`:
- Main browser binary: `target/release/secure-browser`
- Looks for tab-process at: `target/release/tab-process`  
- Tab-process is at: `target/release/tab-process` ✅

## Quick Reference

| Command | Works? | Why |
|---------|--------|-----|
| `./start.sh` | ✅ Yes | Uses release binary directly |
| `cargo run --release` | ✅ Yes | Both binaries in target/release/ |
| `./target/release/secure-browser` | ✅ Yes | Direct execution |
| `cargo run` | ❌ No | Debug/release mismatch |

## Testing

After starting with any correct method:
1. Window should open
2. Click `+` button
3. Tab should appear (check: `ps aux | grep tab-process`)
4. Type `example.com` in URL bar
5. Page should load

If tabs don't appear, you're probably using the wrong method!

## Troubleshooting

### "Failed to spawn tab process"
**Cause**: Using `cargo run` instead of `cargo run --release`  
**Fix**: Use `./start.sh` or `cargo run --release`

### Window opens but tabs won't create
**Cause**: tab-process binary not found  
**Fix**: `cargo build --release` then use correct run method

### "Failed to connect to tab process socket"
**Cause**: Tab process is spawning but timing out  
**Fix**: Already fixed with retry logic, should work now

## Summary

**Just use `./start.sh` and everything works!**
