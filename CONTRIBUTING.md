# Contributing to Ætherial Storage

Thank you for your interest in contributing to **Ætherial Storage**! Whether you are fixing a bug, improving S3 API coverage, adding benchmarks, or refining documentation, your help is welcome.

## How to Contribute

1. **Fork & Branch:** Fork the repository and create a feature branch from `main` (`git checkout -b feat/my-improvement`).
2. **Code Quality Checks:** Before opening a Pull Request, ensure formatting, linting, and tests pass with zero warnings:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
3. **Developer Certificate of Origin (DCO):** All commits must include a `Signed-off-by` trailer (`git commit -s -m "feat: ..."`).
4. **Pull Request:** Open a PR against `main` describing the problem solved, the approach taken, and any relevant test cases.

## Reporting Bugs & Feature Requests
- Use **GitHub Issues** for reproducible bugs and feature proposals.
- Use **GitHub Discussions** for architecture questions, deployment tips, and community showcases.
