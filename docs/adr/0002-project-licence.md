# 0002. Offer MIT or Apache 2.0

Accepted on 19 December 2026.

The project started under MIT. We want the engine to be usable as a
Rust library, including in projects that prefer the explicit patent
terms in Apache 2.0.

Keep the original [MIT text](../../LICENSE) and offer the
[Apache License 2.0](../../LICENSE-APACHE) as a second option. Anyone
using the project may choose either. Use `MIT OR Apache-2.0` for the
Cargo licence field.

Staying with MIT alone would keep one fewer file in the repository.
Offering both follows the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/necessities.html)
and keeps the existing MIT option. Contributions must be available
under both licences so future users retain that choice.
