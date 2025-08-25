# ECHO Utility With Rust

## NOTES

1. The `Cargo.lock` file records the exact versions of the dependencies used to build your program. You should not edit this file
2. The `src` directory is for the Rust source code files to build the program
3. The `target` directory holds the build artifacts
4. The `tests` directory holds the Rust source code for testing the program.

## Using Clap Derive Feature

There are 2 ways to add `derive` feature

1. update `cargo.toml`
   ```toml
    [dependencies]
    clap = { version = "4.5.0", features = ["derive"] }
    ```
2. using `cargo`
   ```bash
   cargo add clap --features derive
   ```