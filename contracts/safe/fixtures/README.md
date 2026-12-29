# `safe.wasm`

The contract `safe`, built to WASM. The host needs WASM to create a contract, and tests must not depend on
`scripts/build-wasm.sh` having run. So this one file is committed.

- 1671 bytes, SHA-256 `58ec6c3cb6bcfb81e5ab4f1747e10bdd5b90ceb2ee5262de234743f1dacde632`
- Built with Rust 1.95.0 and stellar-cli 30.1.0

Rebuild it after a change to `contracts/safe` or to the SDK version:

```sh
scripts/build-wasm.sh
cp target/contracts/safe.wasm contracts/safe/fixtures/safe.wasm
```

Then write the new size and hash here. The hash depends on the versions above, and may differ from one
machine to another.
