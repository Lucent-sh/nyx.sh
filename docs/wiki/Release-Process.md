# Release Process

1. Update `CHANGELOG.md`.
2. Verify locally:

   ```sh
   cargo test
   cargo clippy -- -D warnings
   cargo build --release
   ```

3. Tag the release:

   ```sh
   git tag v0.1.0
   git push origin v0.1.0
   ```

4. GitHub Actions builds release binaries for Linux, macOS, and Windows.
5. The release workflow attaches binaries and `checksums.txt`.
6. Test the installer from a clean machine.

Before the first public release, replace all `your-org/nyx` placeholders with the real GitHub slug.
