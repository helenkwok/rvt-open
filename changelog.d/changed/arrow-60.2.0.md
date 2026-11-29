- **Arrow and Parquet 60.2.0.** The element table's Parquet writer moves
  from Arrow 60.1.0 to 60.2.0, still with the two wasm64 fixes the 64-bit
  browser build needs (buffer alignment, compile-time hash seeds), now on
  top of 60.2.0. Dependency update pull requests leave Arrow and Parquet
  alone, since a bump of a single Arrow crate from crates.io split them
  into two versions; they are raised by hand together with the fixes.
