# AGENTS.md

## What this is

Generates Rust code from [Fluent](https://projectfluent.org/) localization files.

## Layout

```
crates/demo/        runnable example, generates from build.rs into OUT_DIR
crates/ftlx/        the runtime library
crates/ftlx-build/  the codegen library
```

## Commands

```shell
cargo build
cargo test
cargo run -p ftlx-demo
cargo fmt --all
cargo clippy --all-targets
```

`cargo run -p ftlx-demo` is the fastest end-to-end check: it parses the ftl files in
`crates/demo/locales` and compiles the generated code. The generated code needs the
`ftlx` runtime crate as a dependency, which `crates/demo` provides through its
`[dependencies]` rather than the build script.
