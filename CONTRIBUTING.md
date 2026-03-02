# Contributing to matrix-bridge-teams

First off, thank you for considering contributing to matrix-bridge-teams! It's people like you that make matrix-bridge-teams such a great tool.

## Code of Conduct

This project and everyone participating in it is governed by the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code.

## Development Process

We use GitHub to host code, to track issues and feature requests, as well as accept pull requests.

### Pull Requests

1. Fork the repo and create your branch from `main`.
2. If you've added code that should be tested, add tests.
3. If you've changed APIs, update the documentation.
4. Ensure the test suite passes.
5. Make sure your code lints.
6. Issue that pull request!

### Development Setup

#### Prerequisites

- Rust 1.93 or later
- A Matrix homeserver (for testing)
- Microsoft Teams tenant and app registration (for testing)
- Database: PostgreSQL, SQLite, or MySQL

#### Local Setup

```bash
# Clone the repository
git clone https://github.com/palpo-im/matrix-bridge-teams.git
cd matrix-bridge-teams

# Create your config file
cp config/config.sample.yaml config.yaml

# Build the project
cargo build

# Run tests
cargo test

# Run the bridge
cargo run
```

### Coding Standards

#### Rust Code Style

- Follow the standard Rust formatting guidelines
- Use `cargo fmt` to format your code
- Use `cargo clippy` to catch common mistakes

```bash
# Format code
cargo fmt

# Run clippy
cargo clippy -- -D warnings
```

#### Commit Messages

- Use the present tense ("Add feature" not "Added feature")
- Use the imperative mood ("Move cursor to..." not "Moves cursor to...")
- Limit the first line to 72 characters or less
- Reference issues and pull requests liberally after the first line

#### Documentation

- Update the README.md with details of changes to the interface
- Update the CHANGELOG.md with your changes
- Add inline documentation for new functions and modules

### Testing

#### Running Tests

```bash
# Run all tests
cargo test

# Run tests with a specific feature
cargo test --features postgres

# Run a specific test
cargo test test_name
```

#### Writing Tests

- Place unit tests in the same file as the code being tested
- Place integration tests in the `tests/` directory
- Use `#[test]` for unit tests and `#[tokio::test]` for async tests

```rust
#[test]
fn test_example() {
    assert_eq!(2 + 2, 4);
}

#[tokio::test]
async fn test_async_example() {
    let result = some_async_function().await;
    assert!(result.is_ok());
}
```

### Project Structure

```
matrix-bridge-teams/
├── Cargo.toml          # Project configuration
├── src/
│   ├── main.rs         # Application entry point
│   ├── config/         # Configuration management
│   ├── db/             # Database operations
│   ├── teams/          # Teams client and API
│   ├── matrix/         # Matrix integration
│   ├── bridge/         # Bridge core logic
│   ├── web/            # Web server and endpoints
│   └── utils/          # Utility functions
├── config/             # Configuration files
├── migrations/         # Database migrations
└── tests/              # Integration tests
```

### Feature Development

#### Adding a New Feature

1. **Create an Issue**: Discuss the feature first
2. **Design**: Plan the implementation
3. **Implement**: Write the code
4. **Test**: Add comprehensive tests
5. **Document**: Update documentation
6. **Submit PR**: Create a pull request

#### Database Migrations

When adding new database tables or modifying existing ones:

1. Create a new migration file in `migrations/`
2. Use sequential numbering (e.g., `002_add_table.sql`)
3. Test with all supported databases (PostgreSQL, SQLite, MySQL)

### Bug Reports

#### Before Submitting a Bug Report

- Check the existing issues
- Verify you're using the latest version
- Check the documentation

#### Submitting a Bug Report

- Use a clear and descriptive title
- Describe the exact steps to reproduce the problem
- Provide specific examples
- Describe the behavior you observed and expected
- Include logs if possible
- Include your environment details

### Feature Requests

- Use a clear and descriptive title
- Provide a detailed description of the proposed feature
- Explain why this feature would be useful
- List any alternatives you've considered

### Security Issues

**Do not open issues for security vulnerabilities**. Instead, email us at chris@acroidea.com with:
- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if any)

### License

By contributing, you agree that your contributions will be licensed under the Apache-2.0 License.

### Questions?

Feel free to email us at chris@acroidea.com or open an issue with your question.

### Recognition

Contributors will be recognized in our README.md file. Thank you for your contributions!

---

Thank you for contributing to matrix-bridge-teams! 🎉
