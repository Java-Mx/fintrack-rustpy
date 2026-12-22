## Summary

<!-- Briefly describe what this pull request changes and why. -->

## Related Issues

<!-- Link related issues, e.g., Fixes #12 -->

## Type of Change

- [ ] Bug fix (non-breaking change fixing an issue)
- [ ] New feature (non-breaking change adding functionality)
- [ ] Refactoring or performance improvement
- [ ] Documentation update
- [ ] Security hardening
- [ ] CI / repository maintenance

## Testing & Verification

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo check --all-targets` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes with zero warnings
- [ ] `cargo test --all-targets` passes (including new/updated tests)
- [ ] Verified responsive terminal behavior (if UI changed)

## Checklist

- [ ] No floating-point arithmetic introduced for financial amounts
- [ ] All SQLite queries remain parameterized and migrations remain append-only
- [ ] No secrets, personal `.sqlite3` databases, or temporary build artifacts included
- [ ] Relevant documentation (`README.md`, `CHANGELOG.md`, `docs/`) updated where applicable
