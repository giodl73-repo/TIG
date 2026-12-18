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
