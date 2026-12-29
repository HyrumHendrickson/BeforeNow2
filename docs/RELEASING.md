# Releasing

GitHub builds the downloads. A person decides when they go out.

1. Play every level from start to finish.
2. In `Cargo.toml`, raise `version` under `[workspace.package]`. Run `cargo check` so `Cargo.lock` follows.
3. In `CHANGELOG.md`, rename *Unreleased* to the version and date, and start a new empty *Unreleased* above it.
4. Merge that to `main`, then tag it:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

5. The **Release** workflow checks that the tag matches the version, builds for Windows, macOS, Linux and the web, and prepares a **draft** release.
6. Download one build and try it. Then edit the notes and press *Publish*.

The builds are not signed, so Windows and macOS warn the first time they are opened.

## The web page

To host the playable page, open **Settings > Pages** once and set the source to *GitHub Actions*. After that, run the **Web page** workflow from the *Actions* tab whenever the page should be renewed.
