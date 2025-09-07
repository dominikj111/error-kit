<!-- markdownlint-disable MD036 MD033 -->

# error-kit 🦀⚡

[![Crates.io](https://img.shields.io/crates/v/error-kit)](https://crates.io/crates/error-kit)
[![Documentation](https://docs.rs/error-kit/badge.svg)](https://docs.rs/error-kit)
[![License: BSD-3-Clause](https://img.shields.io/badge/License-BSD%203--Clause-blue.svg)](https://opensource.org/licenses/BSD-3-Clause)
[![Made with Rust](https://img.shields.io/badge/Made%20with-Rust-1f425f.svg?logo=rust)](https://www.rust-lang.org/)

A comprehensive, developer-focused error handling infrastructure built on top of `thiserror`, providing standardized error messages, common error patterns, and ergonomic helper functions.

## Philosophy 🎯

This crate fills a gap in the error handling ecosystem by providing a "batteries-included" approach that prioritizes:

- **Developer Experience**: Clear, consistent error messages in English 📝
- **Type Safety**: Leveraging Rust's enum system instead of error codes 🛡️
- **Ergonomics**: Helper functions over complex macros 🔧
- **Maintainability**: Centralized message constants for easy updates 🔄
- **Composability**: Building blocks that work together seamlessly 🧩

## Design Principles 🏗️

### 1. Developer-Oriented Messages 👩‍💻

Error messages are written for developers, not end users. They provide technical context and actionable information without attempting to be user-friendly UI text.

### 2. Enum-Based Error Handling 🔢

Uses the type system with `thiserror::Error` derive macro instead of numeric error codes. This provides:

- Compile-time error checking ✅
- Pattern matching capabilities 🎯
- Clear error hierarchies 📊
- IDE support and tooling 🛠️

### 3. Helper Functions Over Macros 🚀

Provides explicit helper functions rather than complex macros:

```rust
// Clear and debuggable ✨
ResourceError::io_error("Failed to read config file")

// Instead of macro magic 🪄❌
error!("Failed to read config file")
```

### 4. Centralized Message Constants 📚

Error messages are defined as constants in a dedicated `messages` module, making them:

- Easy to update and maintain 🔧
- Consistent across the codebase 📏
- Searchable and auditable 🔍
- Reusable across error variants ♻️

## Usage Examples 💡

### Adding error-kit to Your Project 📦

```rust
// Add to Cargo.toml
[dependencies]
error-kit = "0.1.0"
```

### Using error-kit 🚀

```rust
use error_kit::{ResourceError, messages};

// Using helper functions 🔧
let io_err = ResourceError::io_error("Failed to read config file");
let filename_err = ResourceError::filename_error("Invalid path format");

// Using predefined message constants 📝
let timeout_err = ResourceError::Timeout; // Uses messages::TIMEOUT_EXCEEDED

// Simple error handling 🎯
let result: Result<Data, ResourceError> = some_operation();

match result {
    Err(e) => eprintln!("Error: {}", e),
    Ok(data) => process_data(data),
}

// Or pattern matching when you need specific handling
match result {
    Err(ResourceError::Io(_)) => handle_io_error(),
    Err(ResourceError::Timeout) => retry_operation(),
    Err(e) => eprintln!("Error: {}", e),
    Ok(data) => process_data(data),
}
```

## Module Structure 🏗️

The `error-kit` crate is organized into focused modules:

- **`messages`**: Centralized error message constants 📝
- **`constructors`**: Ergonomic constructor functions 🔧
- **`types`**: Main error enum with `thiserror` integration ⚡

```rust
use error_kit::{
    ResourceError,          // Main error type 🎯
    messages,               // Message constants 📚
    constructors,           // Helper constructor functions 🚀
};
```

## Comparison with Existing Solutions ⚖️

| Feature            | error-kit          | standard-error | common_failures        | error-chain     |
| ------------------ | ------------------ | -------------- | ---------------------- | --------------- |
| **Foundation**     | `thiserror`        | Custom         | `failure` (deprecated) | Legacy macros   |
| **API Style**      | Helper functions   | Complex API    | Macros                 | DSL macros      |
| **Type Safety**    | Compile-time enums | Error codes    | Mixed                  | Mixed           |
| **IDE Support**    | Full support       | Limited        | Macro issues           | Macro issues    |
| **Maintenance**    | Active             | Unknown        | Deprecated             | Legacy          |
| **Translation**    | Developer-focused  | Multilingual   | N/A                    | N/A             |
| **Debugging**      | Clear stack traces | Complex        | Macro expansion        | Macro expansion |
| **Learning Curve** | Minimal            | Steep          | Moderate               | Steep           |

## Use Cases 🎯

### Library Development 📚

Perfect for library crates that need:

- Structured error types for callers to handle 🏗️
- Consistent error messaging 📝
- Easy error construction and conversion 🔧
- Professional error handling patterns ✨

### Application Development 🚀

Ideal for applications that want:

- Standardized error handling across modules 📏
- Reduced boilerplate for common error patterns ♻️
- Clear error reporting and debugging 🔍
- Foundation for custom error types 🏗️

### Error Infrastructure 🏗️

Great as a foundation for:

- Domain-specific error crates 🎯
- Company-wide error handling standards 🏢
- Microservice error consistency 🔄
- API error response standardization 📡

## Key Features ✨

- **Standardized Messages**: Pre-defined constants for common error scenarios 📝
- **Helper Constructors**: Ergonomic functions for creating errors with context 🔧
- **Type Safety**: Full compile-time checking with enum variants 🛡️
- **Zero Magic**: No macros, no hidden behavior, just clear functions 🚀
- **Extensible**: Easy to add new error types and helper methods 🧩
- **Well-Documented**: Clear examples and comprehensive documentation 📚

## Future Vision 🔮

This crate aims to become the go-to foundation for error handling, providing:

- Domain-specific error modules (network, filesystem, parsing, etc.) 🌐
- Error reporting utilities and formatters 📊
- Integration helpers for popular crates 🔗
- Best practice examples and patterns 📖
- Community-driven error message standards 🤝

---

## Contributing 🤝

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License 📄

This project is licensed under the BSD 3-Clause License - see the [LICENSE](LICENSE) file for details.
