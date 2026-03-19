# The Evolution of Trust

This project was built as a learning exercise in Rust.

An evolutionary simulation of the **Iterated Prisoner's Dilemma**.
Inspired by Nicky Case's [The Evolution of Trust](https://ncase.me/trust/).

Using my own DSL (Domain Specific Language) in order to run personalized simulations

## DSL syntax

Simulations are described in `.sim` files under `simulation-scripts/`.

## CLI Commands

```bash
cargo run -- first_simulation       # run with default seed
cargo run -- second_simulation 42   # run with custom seed
cargo test                          # run all tests (unit + integration)
```

Results are written to `simulation-results/<name>.csv`.