# Contributing

Thank you for helping. Read [AGENTS.md](AGENTS.md) first: it holds the vision, the art direction and the code rules, and it applies to people as much as to agents. [TODO.md](TODO.md) says what comes next.

## Set up

Install [Rust](https://rustup.rs). The right version, tools and web target are installed the first time you run `cargo` here. Then:

```sh
cargo run --release -p game     # the game
cargo run --release -p loom     # the level editor
```

## Make a change

1. For anything larger than a fix, open an issue first, so that no work is wasted.
2. Branch from `main`. Keep one idea to a branch.
3. Check it, exactly as GitHub will:

   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets --locked -- -D warnings
   cargo test --workspace --locked
   ```

4. If anything looks different, look at it: `loom render` and `loom sprites` paint pictures without a window. Put one in the pull request.
5. Add a line to [CHANGELOG.md](CHANGELOG.md) under *Unreleased* if a player or level maker would notice.
6. Open a pull request.

Commit messages start with a verb: "Add dust when landing", not "dust" or "Added dust".

## Contribute a level

Make it in Loom, run `loom check` until it says `ok`, and play it from start to finish. [docs/LEVELS.md](docs/LEVELS.md) explains the file and the tools.

## Rights

The project is not open source; see [LICENSE](LICENSE). By opening a pull request you confirm that the work is yours to give, and you allow the project's authors to use, change and publish it as part of the game. Say so in the pull request if any part came from somewhere else.
