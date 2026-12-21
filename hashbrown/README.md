![Crates](../art/crates.svg)

# hashbrown · Repeated string keys

**Third-party** · [hashbrown 0.17.2](https://docs.rs/hashbrown/0.17.2/hashbrown/struct.HashMap.html#method.entry_ref)

**2.42–3.10×** vs Rust HashMap::entry with an owned string allocated on every update.

**When to use it**

Use entry_ref when counting recurring string keys in an owned map. Compare a borrowed Rust lookup before adding a dependency.

For a map with String keys, use `*counts.entry_ref(key).or_insert(0) += 1` where `key` is a borrowed str. The map copies the key only on insertion.

The [paired tests](../docs/samples/router/matched-f5a22f8/) used the same capacity and RandomState for each implementation. Standard Rust with get_mut and insertion on a miss was competitive on repeated keys. [zmap](../zmap/) remains available for standard maps.
