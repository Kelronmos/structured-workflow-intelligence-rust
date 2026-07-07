# SWI Rust Governance Engine (V1.01)

Research prototype implementing Structured Workflow Intelligence (SWI) governance capabilities in Rust.

## Features

- **Knowledge Objects**: Type-safe representation of governance artifacts
- **Drift Monitoring**: Real-time detection of policy drift and inconsistencies
- **Deterministic Policy Simulation**: Safe, reproducible policy execution simulation
- **High Performance**: Optimized Rust implementation with zero-cost abstractions

## Quick Start

### Prerequisites
- Rust 1.70+
- Cargo

### Build
```bash
cargo build --release
```

### Test
```bash
cargo test
```

### Documentation
```bash
cargo doc --open
```

## Project Structure

```
src/
├── lib.rs          # Library root and public API
├── knowledge.rs    # Knowledge object definitions
├── monitoring.rs   # Drift monitoring implementation
└── policy.rs       # Policy simulation engine
```

## Development

See [CONTRIBUTING.md](../CONTRIBUTING.md) for development guidelines.

## License

Apache License 2.0 - See LICENSE file

## Related Projects

- [Structured-Workflow-Intelligence](https://github.com/Kelronmos/Structured-Workflow-Intelligence) - Main SWI platform (Python)
- [SWI_V103_API_Foundation](https://github.com/Kelronmos/SWI_V103_API_Foundation) - API layer