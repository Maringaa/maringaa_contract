# Contributing to Maringa Soroban Contracts

Thank you for contributing to Maringa's on-chain Stellar/Soroban settlement layer!

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- `wasm32v1-none` target: `rustup target add wasm32v1-none`
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli) (optional, for WASM builds and testnet deployment)

## Development Workflow

1. **Fork & Clone** the repository and create a feature branch from `main`:
   ```bash
   git checkout -b feat/your-change
   ```
2. **Run Unit Tests** before and after your changes:
   ```bash
   cargo test
   ```
3. **Build WASM Targets** to verify Soroban compilation:
   ```bash
   cargo build --target wasm32v1-none --release
   ```
4. **Format & Lint**:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets
   ```

## Pull Request Guidelines

- Keep PRs focused on a single issue or feature.
- Reference the related GitHub issue (e.g., `Closes #12`).
- Ensure all `cargo test` and WASM build checks pass in CI.
- Add or update unit tests in `contracts/<name>/src/test.rs` for any contract logic changes.

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](./LICENSE).
