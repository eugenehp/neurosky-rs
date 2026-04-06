# Changelog

## [0.0.1] - 2026-04-06

### Added
- ThinkGear binary protocol parser (`parser.rs`) — sync detection, length, payload, checksum;
  handles all packet codes: PoorSignal, Attention, Meditation, Blink, RawValue, AsicEeg,
  HeadsetConnected/Disconnected, Standby, RequestDenied
- `MindWaveDevice` high-level API (`device.rs`) — `find()`, `open()`, `open_bluetooth()`,
  `auto_connect()`, `read()`, `read_blocking()`, baud-rate variants for USB dongle and BT SPP
- DSP pipeline (`dsp.rs`) — `BiquadFilter` (2nd-order IIR notch + bandpass),
  `EpochBuffer` (circular window), `BandPowers`, `BandPowerExtractor`
  (real-time δ/θ/α/β/γ from raw 512 Hz ADC samples);
  inspired by [neuromore/studio](https://github.com/neuromore/studio)
- SHA-256 integrity verification (`verify.rs`) — pure-Rust SHA-256,
  `verify_packet()` and `make_packet()` for ThinkGear checksum validation
- OS-level network sandboxing (`sandbox.rs`) — seccomp (Linux),
  `sandbox_init` (macOS), `netsh` firewall rule (Windows)
- CLI binary (`main.rs`) — scan, connect, stream packets
- ratatui TUI (`bin/tui.rs`) — 512 Hz raw EEG waveform (Braille),
  computed band power bars, ASIC hardware band values, q to quit
- Examples: `scan.rs`, `stream.rs`, `read_eeg.rs`
- 44 unit tests — protocol constants, all packet types, DSP filter behaviour,
  band power extraction, SHA-256 NIST vectors, checksum validation
