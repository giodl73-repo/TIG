# BICK crate-role audit

Input revision 42ba082. The core crate owns pure identity, tree,
capacity, and claim logic. It declares a kit role and has zero
internal production dependencies. Storage and typed asset models are
implementations. The git-asset package also exposes a library used by
downstream clients, so it retains its implementation role alongside
the colocated CLI entry points.

The workspace sidecar declares all four roles and preserves the pinned
Cargo files. Discovery identified three allowed edges to the core kit.
Enforcement reports two remaining blockers from git-asset to
git-asset-model and git-asset-store. Those edges require a separately
reviewed implementation boundary.

The local foundation validator and 117 locked offline core tests
passed. The audit used the CHARTER checker from its 7c86127f tree.

## Boundary plan at c0c874881caf00023667cc4b4228dd596e6adf51

CHARTER 08a658fb reports both implementation edges as blocking. The
model edge has 29 possible production matches, including five Cargo
binary entry points. The store edge has 61, including eight entry
points. These are source matches. For example, the store count includes
an out-of-line publication test module and modules reached from bins.
The counts alone cannot establish library reachability.

The locked, offline Cargo feature graph confirms the default SDK uses
core and store. Enabling schema adds model. In the SDK, the native
metadata reader uses model revision interfaces and the store byte reader.
The cache module publicly re-exports the store layout and uses its
concrete metadata reader. REEL's consumer uses the model AssetResolver
port from its existing pinned package. A separate CLI package alone
would leave the SDK edges in place.

### Sequence and exit criteria

1. Start at the existing-byte read seam under WP-005, REQ-006/008/009,
   SPEC-007, IF-009/012, and PKG-002/004. Isolate the caller-facing read
   records and byte-source interface from the concrete cache reader.
   Preserve both existing Layout imports and the profile encodings. Keep
   filesystem path resolution, verified handle custody, and SQLite
   readers at the store boundary. Reuse the existing byte-source seam
   before adding a second provider interface. An interface package should
   depend on the core kit. Existing source and store modules should
   depend on that interface in one direction.
2. Separate the optional typed resolver contract under WP-010,
   REQ-001/006/010, SPEC-010, IF-008/010, and PKG-004/006. First inventory
   exposed types across the SDK and REEL source pins. In particular,
   Resolved::from_bound accepts a concrete BoundInstance and its
   reference is also used by the graph model. Preserve that public
   construction path when designing the interface split. Keep bound
   record validation and revision interpretation with the typed
   implementation. Check the standalone byte profile before promoting
   model to a shared dependency of any default target.
3. After SDK consumers use contract imports, verify package and feature
   reachability for the existing CLI entry points. Move composition
   into binary packages where the graph supports it. Keep adapter and
   protection changes in the existing storage lanes. Close each BICK
   edge only when the manifest audit and applicable caller checks pass.

L0 is the foundation validator, format, strict Clippy, and dependency
direction check. For L1, use locked tests for default and applicable
assets/schema profiles and existing conflicting/missing-input cases.
For L2, use isolated Git and store fixtures to compare the existing
public reader and resolver paths plus the pinned consumer build. Keep
production acceptance and deployment outside this boundary work.

## Existing-byte read contract implementation

Input bc1fa4a82503edb4edb976531265e14940582544. WP-005,
REQ-006/008/009, SPEC-007, IF-009/012, PKG-002/004. The read contract
depends on core and defines the existing profile, verified byte-source
interface, protection records, and layout. The SDK and store consume it.
Legacy store and cache imports retain type identity and serialized layout
names. Verified reads, budgets, and handle lifetime remain store-owned.

L0 format and strict schema-profile Clippy passed. L1 passed 13 existing
store tests and four SDK cache tests. L2 passed five synthetic history CLI
tests, including existing CAS/LFS layouts and denied/missing reads.
BICK records the new contract and the SDK no longer re-exports a type from
the store implementation. Concrete SDK uses still keep both manifest edges
open. The next slice is concrete reader injection at the native boundary.

### Native revision metadata reader

Input 0c48ca3af62a74651d1ce79cc21e4d00f7f4417f. WP-005/010,
REQ-001/006/008/009/010, SPEC-007/010, IF-008/009/010/012, and
PKG-002/004/006. The native revision reader now accepts the ByteSource
contract. Its existing SDK constructor remains available through a
compatibility adapter. Request budgets, verified reads, and distinctions
between missing and denied metadata remain in force.

L0 formatting, schema-profile strict Clippy, and the foundation validator
passed. L1 added two synthetic provider tests. L2 passed five isolated
history CLI tests. BICK points the concrete store reference to the
compatibility adapter. The SDK manifest edge remains open.

### Protected reader for explicit verified restore

Input 96f0f587354822607f49e8555d0981d5bdcddffc. WP-005,
REQ-006/008/009, SPEC-007, IF-009/012, PKG-002/004.
Scope is the explicit restore adapter and the existing verified read
contract. The native cache remains responsible for admitting and
protecting the read handle. The copy keeps that handle through
publication and retains the original destination and no-overwrite checks.
The concrete public SDK function remains available.

Entry is a synthetic verified byte source and an isolated owned
destination. Exit is a preserved public API plus a fixture that checks
guard lifetime and denied reads, the existing restore CLI and project
fixtures, strict schema-profile Clippy, and the foundation validator.
The SDK manifest still includes the concrete store for other callers.

L0 passed format, strict Clippy, and foundation structure validation.
L1 passed three restore unit tests, including the protected provider
fixture. L2 passed eight explicit restore CLI tests and 42 project
restore tests on isolated fixtures.

### Project restore byte-source composition

Input dbd2656, WP-005, REQ-006/008/009, SPEC-007, IF-009/012, and
PKG-002/004/008. The project CLI supplies the existing verified reader
factory for planning, apply, and logged apply. The project consumes the
read contract and reports provider counters while keeping its exact-plan
validation, destination preflight, and interruption evidence. Existing SDK
entry points supply the same factory. Other SDK uses retain the store
manifest dependency.

Entry is the existing frozen project fixture and accepted read contract.
Exit requires unchanged restore and progress behavior on isolated
fixtures, exact source pins, the foundation validator, formatting, and
strict schema-profile Clippy.

L0 passed format, strict schema-profile Clippy, and foundation validation.
All 42 L2 project restore and progress fixtures passed. BICK now finds
the concrete store in the project CLI and compatibility adapter, with
the overall manifest blockers still present.

### Exact typed reference contract

Input 91b613a, WP-010, REQ-001/006/010, SPEC-010, IF-008/010, PKG-004/006.
The optional model contract owns the exact logical reference and its
existing record-size and ID validation. The original graph path and native
record limit re-export the same items. The model still binds definitions
and resolves authored revisions, including the existing Resolved::from_bound
constructor. Project progress and aged execution import the reference
directly. Default byte-only targets do not enable the typed model contract.

Entry is the reviewed resolver inventory and the existing graph fixtures.
Exit requires graph and model parity, isolated project restore tests,
formatting, the foundation validator, and strict schema Clippy.

The model schema suite and all 42 isolated project restore tests passed.
Formatting, strict schema-profile Clippy, and foundation validation passed.
Locked Cargo trees confirmed the contract is active with schema and absent
from the default byte-only target. The two SDK manifest blockers remain.

### Revision acquisition contract

Input 0cf5d96fa7385de44935a3871353f65867a1d3ba. WP-010,
REQ-001/006/010, SPEC-010 and ASSET-REVISION-HISTORY, IF-008/010,
PKG-004/006. Entry is the existing schema-enabled revision reader and
injected verified metadata source. Scope is the bounded reader interface,
its error, limits, coverage, and caller import paths. Model-owned revision
interpretation and provider-owned reads keep their existing behavior.

Exit requires compatible model imports, unchanged limits and coverage decoding,
and preservation of the byte-only dependency profile. L0 is format, strict
schema Clippy, and foundation validation. L1 is model revision coverage.
L2 is the synthetic metadata provider and history CLI fixtures.

Verification passed format, strict schema-profile Clippy, the model schema
suite, and the foundation validator. Validation passed both synthetic
metadata-source cases and six native history CLI cases. Locked dependency
trees confirmed that the byte-only profile excludes the model contract
and the schema profile includes it.

Trace and producer review checked the previous revisions imports, identical
error variants and coverage encoding, and the provider's unchanged
budget and failure mapping. BICK no longer locates the model dependency
in the metadata reader or placement modules. Both SDK manifest findings
remain open. Hosted checks and independent acceptance are separate.
