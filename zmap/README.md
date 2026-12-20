![Z2](../art/z2.svg)

# zmap · String aggregation

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

Adapt between probing borrowed keys and the owned entry API. The crate supports owned strings, boxed strings and borrowed strings that cannot outlive the source.

The String variant measured 1.15× over direct entry on eleven prepared inputs. Borrowed aggregation was close to direct borrowed entry. Test key cardinality, first-insertion cost and memory retention. Run the integration tests from this crate with cargo test --release --locked.

