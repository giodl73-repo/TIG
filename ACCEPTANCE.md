# Tig catalogue acceptance

Tig's [catalogue review guide](docs/guides/CATALOGUE-REVIEW.md) defines
the synthetic review workspace and its read-only inspection surface.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Generate the review sample in a fresh absolute directory outside any checkout, then check its catalogue. | Two projects share one selected 25-byte object. The review receipt pins the combined catalogue and child receipts. | The generator reported two projects, one shared object and eleven visible recovery checkpoints. All three pinned lengths and SHA-256 digests matched. The catalogue check reported read-only mode and zero opened payloads. |
| One failure and recovery | Repeat sample generation at its existing destination, then check the original catalogue again. | The generator rejects the occupied destination and the existing review stays inspectable. | The generator reported that it needs a fresh absolute root. The receipt hash stayed identical and the catalogue check passed again. |

Use the external build and temporary directories in the
[development guide](docs/DEVELOPMENT.md). Substitute a disposable absolute
path for `NEW_SAMPLE`.

    cargo run -p git-asset --features schema --bin git-asset-sample --locked -- rehearse-review NEW_SAMPLE
    cargo run -p git-asset --features schema --bin git-asset-catalogue --locked -- check NEW_SAMPLE/catalogue.json
    node --test crates/git-asset/tests/compare-flows.cjs crates/git-asset/tests/lessons-flows.cjs crates/git-asset/tests/inspector-keyboard.cjs

Tested revision: `8ee7e60862976ebb969cae3f2c58894770e511bd`.
Reviewer and review date: Automated portfolio verification, December 2026.
Environment: Windows with locked Rust dependencies and Node.js.
Decision and open evidence: The synthetic catalogue and receipt checks
passed along with 36 focused controller tests. Browser review and
production git-annex custody remain separate checks.
