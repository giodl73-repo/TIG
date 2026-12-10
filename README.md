# Tig

An editor replaces one image in an episode. Which render used the old image?
Which version should the next job use? Where is there a verified copy if the
working disk fails? Tig keeps those answers together. Git records the selection
and its history, git-annex manages the file bytes, and Tig records how assets,
jobs, and storage decisions relate to each other.

## Start with a shared asset

The [public sample](#try-the-public-sample) creates a small review workspace
with two synthetic projects and tiny files. In the catalogue, compare
**intro-v2** with **recovery-v1** and find the exact 25-byte asset they share.
Then follow a recovery lesson to see how the catalogue distinguishes an asset
version, its selected reference, and evidence that a copy is available.

| What you want to find out | Start here |
| --- | --- |
| Which projects selected the same bytes? | [Catalogue walkthrough](docs/guides/CATALOGUE-REVIEW.md) |
| What needs review if an image changes? | [Follow an asset revision](#fix-an-asset-rebuild-the-affected-work) |
| Which operations are implemented in the experimental build? | [What works today](#what-works-today) |

The sample uses synthetic Git repositories and local fixture providers. Work
through it before using a real project catalogue. The lifecycle diagrams below
describe the wider product design.

## The story in one minute

A studio produces **episodes** and **music videos**. Its library contains images,
audio, camera originals, 3D sources and rendered outputs. Current work needs fast
access; historical versions and large originals need affordable bulk storage;
retained work needs an independently verified backup.

The team chooses a policy: episode working sets live on **F:**, music-video
working sets on **E:**, bulk originals and retained older versions on **J:**,
and backups on the external **M:** drive. One project can use several locations;
one exact asset version can have copies in several places.

Git records small authored definitions, references and selection history.
git-annex manages the actual file contents, copies and native transfers.
Tig connects identity, dependencies, active jobs and retention obligations
to the team's placement policy. The team can explain both **what should be where**
and **which copies have actually been verified**.

## Four disks, different jobs

This is an example policy. Drive names, project categories and asset-type rules
are configurable; observed copy availability and custody are recorded separately.

```mermaid
flowchart TB
    G["Git: choices and history"]
    A["Tig: assets, versions and policy"]
    G --> A
    A -->|Episodes| F["F: Episode cache<br/>Image v4 / render v13"]
    A -->|Music videos| E["E: Music-video cache<br/>Clip v9 / mix v6"]
    A -->|Originals and history| J["J: Bulk storage<br/>Original masters / retained v1-v3"]
    F -.->|Verified backup| M["M: External backup<br/>Verified retained copies"]
    E -.->|Verified backup| M
    J -.->|Verified backup| M
```

| Example asset or use | Working location | Bulk/history location | Backup |
| --- | --- | --- | --- |
| Episode images, narration and current render | F: | J: for retained older versions | M: |
| Music-video clips, music mix and current master | E: | J: for retained older versions | M: |
| Large camera originals, layered images and 3D source masters | J:; named inputs can be prepared on F: or E: for a job | J: | M: |
| A music cue used by both an episode and a music video | F: and E: when both working sets require it | J: for retained older versions | M: |

The same cue can have one identity and exact content hash while serving both
projects. Asset type, project category, selected version and active job needs
combine to determine placement. A folder or drive letter alone does not establish
independent custody. A configured M: backup is desired placement; verification
and retention evidence establish what is actually protected there.

## Fix an asset, rebuild the affected work

An artist fixes **E01's hero image v3**, producing **v4**. The episode currently
selects image v3 and render v12. The music video is unrelated and keeps its
existing selections.

```mermaid
sequenceDiagram
    participant Artist
    participant A as Tig
    participant W as Build / render workflow
    participant G as Git review
    Artist->>A: Register corrected image v4 as a candidate
    A-->>W: Declared impact and exact input pins
    W->>W: Rebuild / rerender affected outputs
    W->>A: Register render v13 as a candidate
    A-->>W: Retained output bytes verified
    W-->>Artist: Results ready for review
    Artist->>G: Propose image v4 + render v13 against baseline
    G->>A: Merge accepted selections
    Note over A,W: Plan F working / J history / M backup
```

1. **Register the fix.** Keep the original returned bytes, content hash, byte
   length and provenance. The asset keeps its logical identity; v4 is a new
   immutable version. Registration alone does not select or approve it.
2. **Find the affected work.** Preview the declared dependency closure. A
   consuming workflow such as REEL decides which tasks are invalid and invokes
   the editor, builder or renderer. Missing relationship coverage stays explicit.
3. **Build from exact inputs.** Pin image v4 and the other required input versions
   into the job. Prepare named inputs in an owned workspace and preserve their
   protection through long-running or interrupted work. Advancing another branch
   does not silently change those inputs.
4. **Keep results before finishing.** Record returned output bytes as immutable
   candidates with provenance. Retain and reopen/verify them before declaring
   completion or retiring owned scratch. Creative review stays with the workflow.
5. **Select explicitly.** Review image v4 and render v13, then propose their
   selection against the expected Git baseline. Another writer advancing that
   baseline causes a conflict. Until acceptance, v3 and render v12 remain selected.
6. **Reconcile storage after the merge.** An explicitly enrolled worker can use
   the new commit to request a placement plan. Current episode work belongs on F:;
   eligible older versions belong on J:; backup policy still requires M: evidence.

Old versions stay accessible through exact historical references without changing
current selections. A job, branch or another project can keep an old version in a
working cache. Eviction requires current protection checks and verified retained
custody. Final deletion is a separate explicit retirement decision; losing the
selected label is insufficient.

These diagrams describe the lifecycle contract and product direction. The current
native-annex adapter supplies explicit guarded local reads and an optional Rust
candidate-publication slice on Windows. It retains unselected outputs with exact
retry/readback; participating native pruner execution remains integration work.
Existing local-provider teaching fixtures demonstrate bounded
lifecycle slices; consuming workflows own build execution, rerender decisions and
creative approval. The capability table below defines today's implemented scope.

## Move old versions off the working disk

After image v4 and render v13 are selected, the policy can stop requiring v3 and
render v12 on F:. Their exact historical references remain. First establish and
verify the required retained copies on J: and M:, then recheck all projects, jobs
and retention obligations before evicting the eligible **F: copies**. A job still
using v3 keeps it protected. An unavailable backup holds eviction; it does not
turn an unknown copy into a verified survivor. Removing the last retained copy
is a separate final-retirement operation, never ordinary cache eviction.

Start with the cache, separate archive, and projects that use them. In the
catalogue, **Storage** shows registered copies and **Impact** shows known uses.
Check coverage. Unknown uses, an unverified archive, and hard links can change
whether eviction is safe or frees space.

Planning currently requires a known object and enrolled profile. Candidate
discovery is tracked in [#78](https://github.com/giodl73-repo/tig/issues/78).
Mixed legacy caches need the handoff in [#77](https://github.com/giodl73-repo/tig/issues/77).
Below are experimental local-provider commands. Use admitted absolute profile,
request and plan paths outside Git. Native publication has a separate Rust SDK.

```text
tig-asset lifecycle describe
tig-asset storage retire describe
```

For one exact local copy, prepare a plan and inspect it before execution:

```text
tig-asset storage retire plan PROFILE REQUEST > PLAN
tig-asset storage retire status PROFILE PLAN
```

The [retirement profile](specs/RETIREMENT-AGENT-CLI.md) admits the exact source,
current protection scopes, independently retained survivors, capacity and private
policy. Eviction defaults disabled. After that policy explicitly enables the
planned operation, `tig-asset storage retire apply PROFILE PLAN` executes it;
`tig-asset storage retire resume PROFILE PLAN` reconciles the **same plan** after
interruption. Preserve the plan and returned recovery handles. A failed or lost
response is not permission to delete files or invent a replacement operation.

For an enrolled project's committed selection,
`tig-asset lifecycle reconcile PROFILE REQUEST PLACEMENT_PROFILE [CURSOR]`
composes copy, retained backup, handoff and eligible working-cache eviction.
This is an **execution** command when private permissions enable those actions.
Copy, eviction and reacquisition have separate default-false flags. Each call
handles a bounded page, not an entire disk; save the exact returned cursor and
distinguish page completion from a complete same-basis pass. See
[placement reconciliation](specs/PLACEMENT-RECONCILIATION.md). A Git merge can
request this work from a trusted enrolled executor; it does not prove backup
custody or install a worker automatically.

## Estimate how much storage each area needs

Start with workload counts and explicit assumptions, then refine them with
admitted measurements. There is no automatic disk-sizing command today. An agent
can help build a worksheet without scanning caches or changing placement:

> Estimate F:/E:/J:/M: capacity for 24 episodes and 8 music videos, with 12 episodes
> and 4 videos active at once. Use 120 GiB per episode and 180 GiB per video,
> 1,200 GiB of additional unique historical versions, 400/240 GiB of peak scratch
> on F:/E:, and a 20% free-space target. Show assumptions, uncertainty and growth.
> Separate unique bytes, retained copies, peak scratch and backup capacity.

For that **illustrative workload**, assume the per-title sizes are distinct
retained bytes, J: includes every retained current version, F:/E: are working
subsets of J:, and M: holds a complete retained backup of that same set:

| Area | Example demand before headroom | Capacity with 20% left free |
| --- | --- | ---: |
| F: active episodes | `12 × 120 + 400` = 1,840 GiB | 2.25 TiB |
| E: active music videos | `4 × 180 + 240` = 960 GiB | 1.17 TiB |
| J: retained catalogue | `24 × 120 + 8 × 180 + 1,200` = 5,520 GiB | 6.74 TiB |
| M: retained backup | Same 5,520 GiB union; working duplicates counted once | 6.74 TiB |

Use `required TiB = (unique assigned GiB + peak additional GiB) / 1024 / (1 - free fraction)`.
One TiB is 1,024 GiB; a drive sold as 8 TB provides about 7.28 TiB before filesystem
overhead. The example excludes metadata, filesystem overhead and provider-specific
admission guards; add those explicitly. It is not a reading of your disks or a
capacity reservation. An offline M: offers no currently verified headroom.

Count shared cues once per area using their content identity. Estimate retained
versions from additional **unique bytes**, rather than multiplying every asset
by a version count. Include unfinished candidates, protected outputs, concurrent
jobs, ingest bursts and the temporary overlap while both old and new copies are
retained. Do not spend expected eviction savings before reclaim is observed.
Show low/expected/high asset sizes and a delivery horizon: episodes per month,
videos per month, retention age and review delay determine how quickly J:/M: grow.
Final deletion of aged material requires its own explicit policy and protection
checks; a sizing worksheet grants no deletion authority.

## Try the public sample

Create a two-project review workspace, then check and serve its catalogue:

```text
cargo run -p git-asset --features schema --bin git-asset-sample --locked -- rehearse-review NEW_SAMPLE
cargo run -p git-asset --features schema --bin git-asset-catalogue --locked -- check NEW_SAMPLE/catalogue.json
cargo run -p git-asset --features schema --bin git-asset-catalogue --locked -- serve NEW_SAMPLE/catalogue.json 8801
```

Use the [development setup](docs/DEVELOPMENT.md) for external build/temp roots.
Replace `NEW_SAMPLE` with a new absolute path outside Git checkouts; its parent
must exist. With service binaries on PATH, generation is also
`tig-asset sample rehearse-review NEW_SAMPLE`.

Open `http://127.0.0.1:8801`. Compare intro-v2 and recovery-v1 projects, find their
shared 25-byte asset, and step through eleven recovery lessons. These use tiny
synthetic bytes, real Git commits and local fixture providers. Cache labels are
symbolic; the viewer does not move or delete assets. Generation starts no viewer.

The [five-minute walkthrough](docs/guides/CATALOGUE-REVIEW.md) explains what to
inspect, receipts and interrupted retries. The [sample course](examples/catalogue/README.md)
adds individual scenarios; the complete Git-style course remains in development.

Run Tig with `tig-asset`. Existing installations and scripts can continue using
`git asset` (or `git-asset`). These commands work after building the workspace
binaries together:

```text
tig-asset describe
tig-asset query describe
tig-asset sample describe
```

See the [team overview](docs/TEAM-OVERVIEW.md),
[current architecture](docs/ARCHITECTURE.md), [roadmap](PRODUCT_PLAN.md) and
[existing-data compatibility](docs/COMPATIBILITY.md). Opening a repository or
requesting help performs no cache initialization, hydration, transfer or deletion.

## What works today

| Capability | Implemented experimental scope |
| --- | --- |
| Identity and metadata | Immutable objects/trees, bounded persistent metadata and exact Git snapshots |
| Existing stores | Guarded verified reads from configured flat, CAS and Git LFS layouts |
| Git annex | Optional Rust `annex-read` adapter for exact guarded local reads from explicitly enrolled format-10 ordinary/bare repositories on Windows; see [contract](specs/ANNEX-READ-ADAPTER.md) |
| Managed annex reads | [Pool-pinned namespace roster](specs/ANNEX-MANAGED-READ.md) and shared use guards allow owner adoption while blocking participating exclusive pruners |
| Native candidates | Optional Rust `annex-publish`: immutable unselected ingress, durable retention, exact-operation crash recovery and guarded output handoff; [consumer contract](specs/ANNEX-CANDIDATE-PUBLICATION.md) |
| Git LFS | Explicit existing-cache download adapter; optional bounded standalone Basic upload with full readback |
| Local storage | Bounded publication, capacity admission, source journals, retention and recovery primitives |
| Optional typed assets | Schema admission, declared graphs, sparse variants, production contexts and revision/delivery history |
| Job resources | [Exact flat job bindings](specs/NATIVE-JOB-PROTECTION.md) for explicit adoption into durable guarded namespaces; metadata obligations remain separate from byte custody |
| Local catalogue | Multi-project works, child navigation, search, versions, metadata coverage and storage comparison |
| Agent queries | Discoverable JSON interface for inspect/admission and profile previews, find, compare, shared bytes, direct bindings and explained transitive impact |
| Storage review | Named copy observations, placement preferences, explicit verification and held dry runs |

These components are not a complete autonomous storage service. Full dependency/job
coverage, end-to-end custody, automatic lifecycle reconciliation, remote transfer
providers and production eviction qualification remain open. The catalogue cannot move or
delete assets. Registration does not prove a remote copy exists.
Read the [safety promise](docs/SAFETY-PROMISE.md).

The [Git lifecycle selection interface](specs/GIT-LIFECYCLE-RECONCILIATION.md)
adds `git-asset-lifecycle describe`, then explicit plan/status/apply/resume for an
enrolled committed ref. It verifies persisted immutable metadata before atomic
desired-claim adoption, preserves predecessors, and separates historical receipts
from current ref observations. Those commands keep storage convergence unknown.
The subsequent [local placement command](specs/PLACEMENT-RECONCILIATION.md),
`git-asset-lifecycle reconcile PROFILE REQUEST PLACEMENT_PROFILE [CURSOR]`, composes
copy, retained backup, handoff, ordinary cache eviction and exact-byte
reacquisition in explicitly enrolled local stores. It processes one bounded page
with private permissions and separate physical observations. A trusted GitHub
trigger, production provider/large-file qualification and full lifecycle coverage
remain required; no runner, hook or live cache is installed automatically.

The optional `git-asset/upload` feature adds [Git LFS upload](specs/LFS-UPLOAD.md)
through `git-asset-lfs upload describe` and an explicitly configured standalone agent.
It authorizes exact OIDs, preserves verified local source bytes and uses bounded
Batch/PUT/verify/full-download readback with existing accounted witnesses.
Private scopes admit credentials; plans contain none. Uploaded availability is
separate from retained backup custody. No live configuration or hooks are installed.

The opt-in [managed local library](specs/MANAGED-REPLICA-RETIREMENT.md) now
supports bounded ordinary replica retirement, cancellation and explicit
reacquisition with retained-survivor and incarnation fences in synthetic stores.
It does not enable live caches, automatic merge actions or final-copy deletion.

The explicit [retirement CLI/agent interface](specs/RETIREMENT-AGENT-CLI.md)
exposes the same mechanism through `git-asset-storage retire describe`, then
plan/status/apply/resume/cancel and explicit reacquisition. Existing managed
roots, reserved capacity and independently admitted private profiles are required;
eviction, cancellation and reacquisition are separately disabled by default.
Historical retirement and current byte availability are reported separately.

The optional [native historical selector](docs/guides/NATIVE-RETIREMENT.md)
uses `git-asset-retirement bind/select` to map exact native blocks and admitted
definition categories to existing bulk selections. Shared objects retain separate
asset bindings. Binding writes metadata only; source adoption and final deletion
need their separate authority. Age filtering is not inferred or enabled.

An optional [S3 upload interface](specs/S3-PUBLICATION.md) uses private presigned
access, conditional PUT and full hash/length readback while preserving the local
source. Build with the git-asset-store `s3` feature and start with `git-asset-storage s3 describe`.
Local intent/completion reuse existing accounted publication. Verified remote
availability does not establish retained backup custody or source-eviction authority.

## Build and try it

Contributors and coding agents: follow [development startup](docs/DEVELOPMENT.md)
and [resume state](context/RESUME.md) to continue from this repo without prior
project-session history. The [roadmap](PRODUCT_PLAN.md) orders the next slices.

Use current stable Rust, Git and Git LFS. Rust 1.98.0 is the recorded local
qualification toolchain; no minimum supported Rust version is fixed yet.
Windows and Linux run in CI. Install Git LFS before integration tests.
No crates.io package or prebuilt installer is published by this repository.

    git clone https://github.com/giodl73-repo/tig.git
    cd tig
    cargo build --workspace --all-features --bins --locked
    cargo test -p git-asset --features schema --test catalogue --locked

The catalogue tests create synthetic Git repositories and temporary stores.
They need no personal project, credentials or existing cache. Building/testing
installs no daemon or Git hooks.

For your project, create a machine-local resolver profile and catalogue enrollment
using [the catalogue contract](specs/CATALOGUE.md) and
[resolver profile](specs/NATIVE-GIT-RESOLUTION.md). Keep local paths and credentials
outside the source repository. Then run:

    target/debug/git-asset-catalogue check /absolute/path/to/enrollment.json
    target/debug/git-asset-catalogue serve /absolute/path/to/enrollment.json 8799

Compare recorded selected objects across two enrolled projects without rehashing
media or running the server:

    target/debug/git-asset-catalogue shared /absolute/path/to/enrollment.json project-a project-b /absolute/path/to/new-report.json

The private report groups shared SHA-256/length identities with their asset IDs
and pinned commits. An optional final category argument narrows the query.
It covers enrolled native selections; unregistered files, nested inventories and
other streams remain outside this comparison. Zero matches is scoped evidence,
not proof that two entire projects share no media. Output never overwrites a file.
For direct selected/named-stream reference lookup and the distinction between
byte equality and dependency changes, see [meta operations](docs/META-OPERATIONS.md).

Agents can use one versioned interface for these operations:

    target/debug/git-asset-query describe
    target/debug/git-asset-query run /absolute/path/to/request.json

See [agent queries](docs/AGENT-QUERIES.md) for request shapes, coverage, exit codes,
snapshot/interpretation fencing and the Rust library interface.
Use works to discover admitted scopes, then manifest_references for explicit
inventory byte references with document/field provenance. This reads bounded
named JSON metadata through enrolled readers, never referenced media leaves.
manifest_impact traces potential native consumers if matching owner records
change, keeping inventory evidence separate from semantic dependency paths.
In the catalogue, open a record's Impact tab, choose relationships and Trace
consumers to explore exact paths and coverage gaps. Work Overview links to its
source record's impact view.
The Compare tab lets you choose a baseline and compare another registered record
across projects: selected bytes, record/definition identity and field/stream
changes stay separate. Missing selections remain explicitly unavailable.

On Windows append .exe to the binary and supply an absolute Windows path.
Open http://127.0.0.1:8799/; stop the foreground process to stop the viewer.
Startup loads configured Git metadata. Nested document expansion, copy observation
and byte verification are separate explicit actions. There is no automatic
project discovery, cache scan, hydration or eviction.

The runtime and CLIs are Rust. Python is used by development checkers and an older
explicit restore helper, not by the Rust viewer. New restore integrations should
use [the Rust project interface](specs/PROJECT-RESTORE.md).

## The model

| Concept | Meaning |
| --- | --- |
| Object | Immutable bytes identified by hash and length |
| Tree | Immutable logical paths mapped to objects or child trees |
| Bundle | Named collection with exact immutable snapshots, not necessarily an archive |
| Place | Configured location with capabilities and a failure domain |
| Claim | Admitted obligation to retain content at suitable places |
| Plan | Proposed operations to satisfy those obligations |
| Observation | Scoped availability evidence, not automatically verified custody |

    main: 1,000 objects       branch replaces 5       merge selects new version
                             reuses 995              history retains old demand
                             draft protects bytes    shared objects stay shared

    Git merge -> desired state -> scoped plan -> verified provider work
                                              -> authorized retirement

The automatic lifecycle arrows describe intended integration. Current components
do not make every Git operation trigger transfers or eviction.
The optional [GitHub trigger](specs/GITHUB-TRIGGER.md) adds explicit foreground
OIDC intake and bounded placement coordination under private enrollment. Its
Action example is opt-in; external ingress, executor isolation and live provider
adoption require separate qualification.
Explicit [staged-index protection](specs/INDEX-LIFECYCLE.md) adds
`git-asset-lifecycle index` plan/status/apply/resume/reconcile. Conflict alternatives
remain draft byte obligations, with no merged-version or storage-convergence claim.
Explicit [source settlement](specs/SOURCE-SETTLEMENT.md) adds `git-asset-lifecycle settle`
for owned branch-end and staged-to-committed handoff, preserving retained history.

## Learn and contribute

- [Architecture](docs/ARCHITECTURE.md): crates, feature gates, data flow and boundaries.
- [Roadmap](PRODUCT_PLAN.md): implemented slices and remaining milestones.
- [Git-to-Tig guide](docs/guides/GIT-TO-GIT-ASSET.md), [theory](docs/THEORY.md) and
  [capacity](docs/guides/STORAGE-AND-CAPACITY.md): ASCII walkthroughs.
- [Catalogue](specs/CATALOGUE.md), [Git LFS](specs/LFS-CACHE-INTEROP.md) and
  [existing-byte reads](specs/EXISTING-BYTE-READ.md): implemented contracts.
- [Engineering evidence](docs/vtrace/README.md): scope and limits of verification.
- [Public source review](docs/PUBLIC-RELEASE.md): six-role findings and ongoing release checks.
- [Contributing](CONTRIBUTING.md) and [security](SECURITY.md).

Original Tig code and ordinary technical documentation are MIT licensed.
See [LICENSE](LICENSE) and [third-party provenance](NOTICE.md).
