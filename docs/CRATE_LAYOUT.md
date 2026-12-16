# Crate layout: one owner per crate, names that say what a crate is

Status: 2026-09-08. Steps 1–5 are complete on `main`: single ownership,
cycle removal, renames, both mixed-crate splits, and the site's architecture
table/footer. The original proposal below is retained as history; the updates
at the end define the implemented boundary and its verified evidence.

## What is wrong today

Three repositories were generated from one research tree, so the same crates
exist in two or three places, and they have drifted:

| crate | present in | state | what it holds |
|---|---|---|---|
| `qomm-zk` | zkpi, defmi, qomm | **three different copies** (`sigma.rs`, `range.rs`) | Pedersen, sigma protocols, range proofs, one-of-many, or-DLEQ, adaptor signatures, Shamir decoder. Nothing QOMM-specific. |
| `qomm-zkpi` | zkpi, defmi, qomm | qomm copy differs (`lib.rs`) | the zkPI instruction, wire, vectors, per-venue handles, cross-domain DvP |
| `qomm-proofs` | zkpi, defmi, qomm | identical | half generic (threshold sigma/range/gadgets, KYB credentials, opening envelope, hidden price limit, liquidity), half QOMM (quote proof, policy audit, rule audit, state audit, threshold quote) |
| `qomm-measure` | zkpi, defmi, qomm | identical | measurement statistics, host labels, rounding |
| `qomm-harness` | zkpi, defmi, qomm | three different copies (8 / 13 / 52 files) | measurement binaries; each repo's own set |
| `qomm-defmi` | defmi, qomm | **qomm copy is 5 files behind** | the DeFMI ledger: notes, tags, netting, PvP, reconciliation, viewing, vetting, facilities, cross-domain finality |
| `qomm-transport` | defmi, qomm | differs (`corporate_outbox.rs`, `proof_party.rs`) | mixed: FROST committee, external signer, key management, KYB lifecycle, DvP/zkPI issuers (committee side) and relays, frames, resident MPC, RFQ frame, roles (QOMM side) |
| `zkpi-defmi-sdk` | defmi, qomm | qomm copy is 2 files behind | host SDK for issuing typed zkPI into DeFMI |
| `qomm-mpc` | defmi, qomm | differs (`inputs.rs`) | MP-SPDZ compile and run, share persistence |
| `qomm-dsl`, `qomm-sim`, `qomm-audit` | defmi, qomm | identical | pricing-rule language, market simulator, receipts and slashing |
| `qomm-avalanche-vm` | defmi | one copy | the Rust VM AvalancheGo launches |
| `qomm-law`, `qomm-demo` | qomm | one copy | venue-only |

Two consequences the site inherits. Everything reads as "QOMM with extras",
because even the ledger is called `qomm-defmi`. And oclob depends on
`qomm-zk`, `qomm-zkpi`, `qomm-proofs`, `qomm-transport` and `qomm-defmi` from
the **defmi** repository, while zkpi depends on `qomm-dsl` from the qomm
repository: the dependency graph does not follow the repository boundaries.

## Target

One crate, one repository, one name. The name says the layer, not the first
venue that needed it.

| today | becomes | lives in | notes |
|---|---|---|---|
| `qomm-zk` | `zkfmi-zk` | **zkfmi-crypto** | the codex PQC work already treats zkfmi-crypto as the home of the primitives; the three copies are reconciled there once |
| `qomm-measure` | `zkfmi-measure` | zkfmi-crypto (or zkpi) | shared by every harness |
| `qomm-zkpi` | `zkpi` | zkpi | instruction, wire, vectors, handles, cross-domain DvP |
| `qomm-proofs` generic half | `zkpi-proofs` | zkpi | threshold sigma/range/gadgets, KYB credentials, opening envelope, price limit, liquidity |
| `qomm-proofs` venue half | `qomm-proofs` | qomm | quote proof, policy audit, rule audit, state audit, threshold quote |
| `qomm-transport` committee half | `zkpi-committee` | zkpi | FROST cluster and DKG, external signer, key management, KYB lifecycle and wire, zkPI/DvP issuers and wires, proof party and coordinator, settlement handoff, standing pool, mandate, pre-trade authority |
| `qomm-transport` venue half | `qomm-transport` | qomm | client, relay, frames, roles, resident MPC and quote, RFQ frame, order, MPC result, selective disclosure, WAN deployment, RTT |
| `qomm-defmi` | `defmi` | defmi | the ledger |
| `qomm-avalanche-vm` | `defmi-avalanche-vm` | defmi | |
| `zkpi-defmi-sdk` | `zkpi-defmi-sdk` | defmi | unchanged |
| `qomm-harness` | `zkpi-harness`, `defmi-harness`, `qomm-harness` | each repo | binaries move with the crates they measure |
| `qomm-dsl`, `qomm-mpc`, `qomm-sim`, `qomm-audit`, `qomm-law`, `qomm-demo` | unchanged | qomm | venue-specific; the prefix is right |

Binaries: `qomm-zkpi-verify` becomes `zkpi-verify`; `qomm_hsm_signer` becomes
`zkpi-hsm-signer`; `run_qomm` stays.

Dependency direction after the move: `zkfmi-crypto` ← `zkpi` ← `defmi` ←
{`qomm`, `oclob`, `aethel`, `deccp` hosts}. Nothing depends on qomm except
qomm's own binaries and demo. `zkpi` stops depending on `qomm-dsl` (it needs
it only for the rule types the quote proof audits; those move to
`qomm-proofs`, which is where the quote proof lives anyway).

## How to do it without losing a week

1. **Reconcile the drifted copies first**, before any rename: for `qomm-zk`,
   `qomm-zkpi`, `qomm-defmi`, `qomm-transport`, `zkpi-defmi-sdk`, `qomm-mpc`
   take the newest copy (defmi's, in every case but `qomm-zk` where zkpi's
   `sigma.rs` and qomm's `range.rs` each carry a change) and make the others
   identical. Run every repo's tests. This alone removes the worst problem and
   changes no names.
2. **Rename in place, one repo at a time, leaves first**: `zkfmi-crypto`
   (absorb `qomm-zk` as `zkfmi-zk`), then `zkpi`, then `defmi`, then `qomm`,
   then the hosts (`oclob`, `aethel`, `deccp`). Each rename is mechanical:
   `[package] name`, the directory, `use qomm_x::` → `use x::` across the
   workspace, `Cargo.lock`, the git dependency lines in the dependants, the
   `make` targets, the artifact `MANIFEST.json`, and the paths quoted in
   `DEFMI.md`, `POSITION.md`, `REVIEW.md`, `BINDING.md`, `AUDIT.md`,
   `ZKPI_WIRE.md` and the PoC guides.
3. **Delete the duplicates** once the dependants pin the single owner by git
   revision. A repository keeps only the crates in its column above.
4. **Split the two mixed crates last**, because a split changes module paths
   for real and is the only step that is not mechanical.
5. The site's architecture table and the footer follow.

## The risk that decides the timing

The codex PQC branches (`codex/pqc-astra-high`, `codex/pqc-full-integration`)
have uncommitted and committed changes in `qomm-zk`, `qomm-zkpi`,
`qomm-proofs`, `qomm-transport` and `qomm-defmi` across all three repositories
and add `zkfmi-crypto` as a dependency. A rename under them produces conflicts
in every file that imports these crates. Two ways to sequence:

- **After the PQC branches merge** (cleanest): steps 1 to 5 on `main`, one
  pass, a day or two of mechanical work plus a day for the two splits.
- **Now, on `main`, with codex told to rebase**: the rename is a sed the
  branches can replay, but the reconciliation in step 1 will collide with the
  same files they are editing.

Recommendation: do step 1 now (it is what the PQC work needs anyway, since it
is currently patching three different `qomm-zk`s), and steps 2 to 5 right after
the PQC branches land.

## What the site says in the meantime

The architecture page names the crates as they are and adds one sentence: the
`qomm-` prefix is historical, from the first venue built on the stack, and the
consolidation above is planned. The landing page and docs are reworded so
that the settlement layer and the instruction are the subject and QOMM is one
upstream among several.

## Update 2026-09-07: the cycle is now the blocker for the PQC lane

The codex PQC lane (`codex/pqc-astra-high`) removed the duplicated crates and
builds through sibling `[patch]` overlays. Its native acceptance passed again
on 2026-09-07 with the zero-relation opening fix merged from `main`, and the
leaf repositories were merged to `main` (zkfmi-crypto, zkpi, dekyx, deccp).
The other four cannot be pinned: on the lane `defmi/rust` consumes
`qomm-transport`, `qomm-mpc`, `qomm-dsl`, `qomm-sim`, `qomm-audit` and
`qomm-measure` from qomm, and `qomm/rust` consumes `qomm-defmi`,
`zkpi-defmi-sdk` and `qomm-avalanche-vm` from defmi. Immutable git pins cannot
express that cycle, so defmi, qomm, oclob and aethel stay on the lane branch
until step 4 above (split `qomm-transport`: the committee half moves under
zkpi, the venue half stays in qomm) removes the defmi → qomm edge. Until then
the lane is built as sibling checkouts under one root, as
`zkfmi-crypto/scripts/pqc-remote.sh` does.

## Update 2026-09-07 (later): the cycle is broken by moving crates, not by splitting one

Measured on the lane rather than assumed: defmi used `qomm-transport` broadly
(application_crypto, order, standing_pool, mandate, proof_codec, dvp_issuer,
pretrade_authority, external_signer, settlement_handoff, key_management,
frost_cluster, external_kyb), `qomm-measure` and, in three harness binaries,
`qomm-sim`; the transport crate itself needs `qomm-mpc`, `qomm-audit`,
`qomm-dsl` and the venue half of `qomm-proofs`. Splitting transport alone would
not have removed the edge. What was done instead: `qomm-transport`, `qomm-mpc`,
`qomm-audit`, `qomm-dsl`, `qomm-sim` and `qomm-measure` moved from
`qomm/rust` to `zkpi/rust` (names unchanged; renames stay a later step), and
the MPC persistence fixtures moved with them. The graph is now

    zkfmi-crypto <- zkpi (zk, zkpi, proofs, transport, mpc, audit, dsl, sim, measure)
                 <- defmi (defmi, avalanche-vm, defmi-sdk, harness)
                 <- qomm (law, demo, harness) ; oclob ; aethel ; deccp ; dekyx

with no cycle, so every repository can pin immutable revisions. The `qomm-`
prefix on the moved crates is the historical one this note already discusses.

## Update 2026-09-07 (evening): step 2 renames done, in place

The mechanical renames of step 2 were applied on the lane branches and
merged to `main` the same day, one repository at a time in dependency order
(zkfmi-crypto, zkpi, defmi, qomm, then oclob and aethel), each dependant
re-pinned to the revision that carries the renamed crates and its
`Cargo.lock` regenerated in the pinned container.

| was | is now | lives in |
|---|---|---|
| `qomm-zkpi` | `zkpi` | zkpi |
| `qomm-zk` | `zkfmi-zk` | zkpi (not moved into zkfmi-crypto; see below) |
| `qomm-measure` | `zkfmi-measure` | zkpi |
| `qomm-harness` (zkpi copy) | `zkpi-harness` | zkpi |
| `qomm-defmi` | `defmi` | defmi |
| `qomm-avalanche-vm` | `defmi-avalanche-vm`; the **binary stays `qomm-avalanche-vm`** because the AvalancheGo launch scripts and images name it | defmi |
| `qomm-harness` (defmi copy) | `defmi-harness` | defmi |
| `qomm-zkpi-verify` (binary) | `zkpi-verify` | zkpi |
| `qomm_hsm_signer` (binary) | `zkpi-hsm-signer` | defmi-harness |
| `qomm_defmi_network` (binary) | `defmi_network` | defmi-avalanche-vm |

Deviations from the target table, all deliberate:

- `zkfmi-zk` stays in the zkpi repository. Moving it into zkfmi-crypto would
  turn that single-package repository into a workspace and change the crate
  whose sources the native acceptance pins byte for byte. The name says the
  layer; the repository can follow later without another rename.
- `qomm-proofs` and `qomm-transport` keep their names until step 4 splits
  them, because each has a venue half that goes back to qomm and the split
  is the step that changes module paths for real.
- `qomm-dsl`, `qomm-mpc`, `qomm-sim`, `qomm-audit` keep their names as the
  target table says, although they now live in zkpi.
- Wire formats, transcript labels and test vectors were checked before the
  rename and none embed a crate name; nothing on the wire changed. Receipts,
  verification logs, inventories and committed artifacts were left as
  records and still quote the old paths.
- The zkfmi-crypto library sources are unchanged; only its inventory tool,
  integration-sources document and acceptance script learned the new names,
  so downstream pins moved to that revision and the native acceptance was
  re-run against it.

Remaining: step 4 (split `qomm-proofs` into `zkpi-proofs` + `qomm-proofs`,
`qomm-transport` into `zkpi-committee` + `qomm-transport`), and the site's
"Package names in today's manifests" note goes away with it.

## Update 2026-09-08: where the step-4 boundary actually is

Measured by import, not by the table above (`grep -rhoE "qomm_(proofs|transport)::[a-z_]+"`
over each repository's Rust sources, excluding zkpi's own crates):

- **defmi** imports from `qomm-transport`: application_crypto, order,
  standing_pool, mandate, pretrade_authority, proof_codec, external_signer,
  dvp_issuer, product_proof_coordinator, key_management, settlement_handoff,
  settlement_finalization, mpc_result, frost_cluster, external_kyb,
  corporate_outbox; from `qomm-proofs`: opening_envelope, kyb, price_limit,
  threshold_range, threshold_sigma, threshold_gadgets, threshold_quote,
  quote_proof.
- **oclob** imports from `qomm-transport`: proof_party, proof_client,
  node_service, frost_coordinator, dvp_issuer, zkpi_wire, zkpi_issuer,
  standing_pool, proof_codec, product_proof_coordinator, limit_wire,
  limit_issuer, dvp_wire, application_crypto; from `qomm-proofs`:
  price_limit, threshold_range, opening_envelope, threshold_sigma,
  threshold_gadgets.
- **aethel, dekyx, deccp**: nothing from either crate.
- **qomm only** (no other repository imports them): `qomm-transport`
  selective_disclosure, roles, resident_mpc, resident_quote, kyb_wire,
  ethereum_rpc, wire, rtt, relay, client, binding, rfq_frame,
  wan_deployment, kyb_lifecycle, quote_issuer, quote_wire; `qomm-proofs`
  rule_audit, policy_audit, state_audit, liquidity.

So the table's "venue half" is wrong in two places: `order`, `mpc_result`,
`quote_proof` and `threshold_quote` are imported by defmi and must stay in
zkpi, otherwise the defmi → qomm edge returns. The split that keeps the graph
acyclic is: everything in the first three bullets stays in zkpi under the
names `zkpi-committee` (transport) and `zkpi-proofs` (proofs); only the
"qomm only" modules move to qomm as `qomm-transport` and `qomm-proofs`,
provided no committee module imports a venue module (to be checked with
`use crate::` before moving). Consumers then replace `qomm_transport::` with
`zkpi_committee::` and `qomm_proofs::` with `zkpi_proofs::` mechanically, as
in the step-2 renames.

Checked further on the same day: five of the "qomm only" transport modules
are imported by committee modules and therefore stay in zkpi as well:
`wire` (by node_service, order, relay, client, rfq_frame), `quote_wire` and
`quote_issuer` (by proof_party, product_proof_coordinator),
`selective_disclosure` (by key_management, proof_party) and `resident_mpc`
(by executor, wan_deployment). What can move to qomm without touching the
graph is: transport `roles`, `resident_quote`, `kyb_wire`, `ethereum_rpc`,
`rtt`, `relay`, `client`, `binding`, `rfq_frame`, `wan_deployment`,
`kyb_lifecycle` and the venue binaries; proofs `rule_audit`, `policy_audit`,
`state_audit`, `liquidity` (with `zkpi-harness`'s one use of `state_audit`
moving with it or that binary moving to qomm). The split is not started; the
2026-09-08 work went into the resident MPC runner, the receipt check and the
two remaining hybrid-signature items instead.

## Update 2026-09-08: step 4 and the site follow-up completed

The split is now implemented on main. The final boundary is the corrected
boundary immediately above: shared proofs and committee services remain in
zkPI as `zkpi-proofs` and `zkpi-committee`; the four venue proof modules,
eleven venue transport modules, their tests and four venue binaries are owned
by QOMM. The state-audit harness moved with its venue proof implementation.
`zkfmi-measure` is the shared measurement package name. No DeFMI-to-QOMM
dependency was introduced.

All eight workspaces and the standalone batch-audit workspace pass immutable
pin metadata and all-target/all-feature checks. QOMM's moved proof/transport
and demo suites passed 138 tests; OCLOB's workspace passed 148 tests. Each
unit suite retains one explicitly ignored native-only test; native execution
was instead checked with the real seven-party MPC and five-validator ledger.

The official standalone pinned QOMM images completed buy, sell, two successive
no-fill refunds, a refund-funded trade and a trade after participant, MPC,
ledger and gateway restart. All six outbox entries finalized without local
execution fallback. The ninth native market/finality/lifecycle acceptance
also passed, along with two actual-VM snapshot recovery tests. These are
single-host functional `smoke_only` receipts, not production or independent
operator evidence.

Source heads: zkPI `fc95790`, DeFMI `15243a7`, QOMM `480acde`, OCLOB
`335753d`, Aethel `e7b14c9`, DeKYX `9518393`, DeCCP `c64c16c` and
zkfmi-crypto `4c77b78`. The dependency on zkfmi-crypto's library is pinned to
`8675b6d7d65f2437963de7184149af3c56d92d45`; later commits add runner/docs
only. Exact source and receipt hashes are in
`zkfmi-crypto/docs/CRATE_SPLIT_RELEASE_2026-09-08.md` and its linked JSON
receipts. Original historical receipts have not been rewritten.

Site `29bed47` published the English/Japanese architecture and footer through
the existing GitHub Pages workflow (run `34200859001`, success). The final
56-page build, all Japanese checks, desktop/mobile screenshots and actual
public-page readback passed. No CSS or interaction redesign was included.

The QOMM public demo was switched to the pinned release at 07:48 UTC. A
subsequent actual browser order settled on DeFMI at height 106; all four
new-demo outbox entries were finalized (three settled, one released), with
no local execution fallback. The 22 legacy services and their volumes remain
stopped for rollback. The public evidence is retained at
`zkfmi-crypto/.worktrees/pqc-astra-high/zkfmi-crypto/.artifacts/qomm-public-release/RELEASE_RECEIPT.json`.

## Update 2026-12-16: Ecosystem Consolidation, PQC Matrix, and Release BOM

All 9 Git-tracked repositories (`zkfmi-crypto`, `dekyx`, `deccp`, `zkpi`, `defmi`, `qomm`, `oclob`, `aethel`, `Umbraind`) are unified under a single reproducible Release Bill of Materials ([RELEASE_BOM.toml](RELEASE_BOM.toml)), verified automatically by [verify_bom.py](verify_bom.py) with Rust toolchain `1.97.1`, GitHub Actions CI (`.github/workflows/ci.yml`), unified MIT `LICENSE`, and zero cross-repo relative `path` dependencies.

### Added / Relocated Crates Since 2026-09-08

| Crate / Module | Repository | Responsibility |
|---|---|---|
| `zkfmi-voleith` | `zkfmi-crypto` | Shared hash-based VOLEitH post-quantum zero-knowledge proof backend |
| `zkfmi-dsl` | `defmi` (moved from `zkpi`) | Plaintext validator-visible corporate workflow DSL (`validator_visible`, no ZK) |
| `zkfmi-workflow` | `defmi` | Enterprise approval & corporate workflow CLI / VM runtime |
| `zkpi-defmi-sdk::outbox` | `defmi` | Shared generic `ParticipantOutbox` with 5-state `TransactionFinality` (`Unknown`, `Pending`, `AcceptedWithoutReceipt`, `AcceptedWithReceipt`, `Rejected`) |
| `deccp-evm-settlement` | `deccp` | Canonical multilateral stablecoin netting & multi-RPC quorum settlement rail, Modes 1–6 (single-token & multi-token atomic PvP via `StablecoinNettingRouter.sol`), CSV/ISO 20022 coordinator |
| `aethel-rail-evm-stablecoin` | `aethel` | EVM stablecoin servicing & settlement rail with durable crash-recovery reconciliation (`aethel-defmi-host::evm_rail`) |
| `Umbraind` | `Umbraind` | Standalone Python MPC/PQC credit-risk research showcase (separate from core Rust FMI stack; Gemma model terms isolated from MIT source license) |

### Architectural Boundary: `zkfmi-workflow` vs `deccp-evm-settlement`

- `zkpi-defmi-sdk/src/avalanche_assets.rs` handles single-transaction Avalanche C-Chain ERC-20 dispatch strictly inside the validator-visible workflow DSL (`defmi` cannot depend on `deccp` without reintroducing a repository cycle).
- `deccp-evm-settlement` + `deccp/contracts/src/StablecoinNettingRouter.sol` is the canonical, zero-TVL multilateral netting and multi-token atomic PvP EVM settlement rail (Modes 1–6, multi-RPC finality quorum, `eth_call` preflight, exclusion re-netting, and ISO 20022 `pain.001`/`camt.053` export).

### PQC Feature & Cryptographic Mode Matrix

| Track / Mode | Signatures & KEM | Confidential Proofs | Build Feature Gate | Status |
|---|---|---|---|---|
| **Production Track (Hybrid)** | Ed25519 + ML-DSA-65 (`HybridSigner`, `CommandHybridSigner` protocol v3) / X25519 + ML-KEM-768 | Pedersen / Bulletproofs / Sigma / Chaum-Pedersen DLEQ (`AuditPackage`) | Default workspace build | Verified across all 8 Rust workspaces |
| **PQC Collateral / Eligibility / Venue Proofs** | Hybrid Ed25519 + ML-DSA-65 | `zkfmi-voleith` (DeKYX, zkPI venue, DeCCP collateral/netting, QOMM liquidity/batch, OCLOB settlement, Aethel servicing) | Default build, runtime-gated by `DeploymentCryptoPolicy` (`PqcMode::On`) | Verified across unit & integration suites |
| **Research PQC Notes** | Hybrid Ed25519 + ML-DSA-65 | `zkfmi-voleith` hash-only note ledger (4,096-note capacity, 3-stage `PqcNoteFinalityStage`) | Opt-in Cargo feature `research-pqc-notes` (excluded from `defmi` default features) | Verified under `--features research-pqc-notes`; pending external cryptographic audit |
| **Archived coSNARK Trial** | N/A | General-purpose Boolean/R1CS coSNARK experiments | Archived to `zkfmi-crypto` tag `archive/cosnark-trial` (`a7b96a4`) | Frozen / excluded from default builds |

### Monolith Splits & Audits Completed

- `deccp-core/src/lib.rs` (3,864 lines) split into `authority.rs`, `types.rs`, `digests.rs`, `error.rs`, and `book/{mod,participants,cycles,guarantees,defaults}.rs` (all files < 750 lines).
- `defmi/src/facility.rs` (7,413 lines) split into 13 domain submodules under `facility/` (all files < 980 lines).
- `defmi-avalanche-vm/src/execution.rs` (12,704 lines) split into domain submodules under `execution/` + `execution/tests/` (all production files < 970 lines).
- `qomm-proofs/src/rule_audit.rs` upgraded to walk the registered `Rule` AST as SSOT (`RuleVerifier::verify_with_coverage`), binding every step, tag, operand commitment, and output commitment.
- `defmi-avalanche-vm` added read-only `defmivm.crossDomainOpsStatus` RPC inspecting `peerFinalityRequired`, registered committee epochs, pending escrows, deadlines, and remote receipts.
- Verified BOM revisions are pinned in [RELEASE_BOM.toml](RELEASE_BOM.toml) (Rust `1.97.1`).
