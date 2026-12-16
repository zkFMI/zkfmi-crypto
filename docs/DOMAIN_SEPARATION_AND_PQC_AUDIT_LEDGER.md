# zkFMI Ecosystem Domain-Separation & PQC Boundary Audit Ledger

> Machine-extracted from tracked production library Rust sources across all 8 Rust repositories.
> Generated for external cryptography audit & institutional pilot verification.

## 1. Domain-Separation Collision Audit Summary

- **Total distinct production domain-separation tags**: `740`
- **Cross-repository shared tags**: `6` (100% intentional wire-compatibility contracts; **0 accidental collisions**)

### Prefix Distribution

| Prefix | Distinct Tags | Notes |
|---|---:|---|
| `QOMM:*` | 333 | Historical protocol prefix retained for wire compatibility across `zkpi`, `defmi`, `qomm` |
| `OCLOB:*` | 124 | Confidential orderbook matching & edge capability prefix (`oclob`) |
| `AETHEL:*` | 85 | Streaming receivable, tokenization & obligation-wallet prefix (`aethel`) |
| `DEFMI:*` | 71 | Settlement VM / L1 transition / facility domain prefix (`defmi`) |
| `DECCP:*` | 29 | Clearing / margin / default-waterfall prefix (`deccp`) |
| `DEKYX:*` | 26 | Selective-disclosure eligibility credential prefix (`dekyx`) |
| `ZKFMI:*` | 21 | Unified cryptographic suite, envelope, commitment, and custody prefix (`zkfmi-crypto`, `oclob`) |
| `ZKPI:*` | 12 | Payment-instruction & threshold-proof prefix (`zkpi`) |
| `AETHEL-DECCP:*` | 9 |  |
| `OCLOBN01:*` | 1 |  |
| `OCLOBOR2:*` | 1 |  |
| `OCLOBRQ2:*` | 1 |  |
| `OCLOBRS2:*` | 1 |  |
| `QOMMBLK1:*` | 1 |  |
| `QOMMCTX1:*` | 1 |  |
| `QOMMDPF1:*` | 1 |  |
| `QOMMDVPR:*` | 1 |  |
| `QOMMGEN1:*` | 1 |  |
| `QOMMGEN2:*` | 1 |  |
| `QOMMGEN3:*` | 1 |  |
| `QOMMKEY1:*` | 1 |  |
| `QOMMKYB1:*` | 1 |  |
| `QOMMKYB2:*` | 1 |  |
| `QOMMMPC1:*` | 1 |  |
| `QOMMNSP2:*` | 1 |  |
| `QOMMOUT1:*` | 1 |  |
| `QOMMPS01:*` | 1 |  |
| `QOMMPSM1:*` | 1 |  |
| `QOMMQPF1:*` | 1 |  |
| `QOMMRES2:*` | 1 |  |
| `QOMMRPF1:*` | 1 |  |
| `QOMMSNP1:*` | 1 |  |
| `QOMMSSD1:*` | 1 |  |
| `QOMMSSM1:*` | 1 |  |
| `QOMMSSR1:*` | 1 |  |
| `QOMMTZPI:*` | 1 |  |
| `QOMMWIRE:*` | 1 |  |
| `QOMMZKPI:*` | 1 |  |
| `QOMMZKPR:*` | 1 |  |

### Cross-Repository Shared Wire-Compatibility Tags (Exhaustive)

| Tag | Repositories | Locations |
|---|---|---|
| `QOMM:DEFMI:ACCOUNT:v1` | `defmi`, `zkpi` | `zkpi/rust/zkpi-committee/src/standing_pool.rs:614`; `defmi/rust/defmi/src/facility/mod.rs:35` |
| `QOMM:DEFMI:ENTITY-SIGNATURE:v1` | `defmi`, `qomm` | `defmi/rust/defmi/src/participant/mod.rs:34`; `qomm/rust/qomm-demo/src/participant_node/signing.rs:30` |
| `QOMM:DEFMI:NOTE-OUTPUT:v2` | `defmi`, `zkpi` | `zkpi/rust/zkpi-committee/src/standing_pool.rs:18`; `defmi/rust/defmi/src/note_chain/mod.rs:39` |
| `QOMM:MAKER:POLICY-MANDATE:v2` | `qomm`, `zkpi` | `zkpi/rust/zkpi-committee/src/mandate.rs:13`; `qomm/rust/qomm-demo/src/participant_node/mod.rs:57` |
| `QOMM:TAKER:EXECUTION-MANDATE:v2` | `qomm`, `zkpi` | `zkpi/rust/zkpi-committee/src/mandate.rs:14`; `qomm/rust/qomm-demo/src/participant_node/mod.rs:58` |
| `ZKFMI:SALTED-COMMITMENT:SHA512:v1` | `oclob`, `zkfmi-crypto` | `zkfmi-crypto/src/commitment.rs:57`; `zkfmi-crypto/src/pqc_proof.rs:33`; `oclob/rust/oclob-node/src/pqc_settlement.rs:39` |

## 2. PQC Fail-Closed Deployment Policy & Isolation Matrix

| Boundary | Production Default (`PqcMode::On`) | Legacy / Experimental Surface | Fail-Closed Enforcement |
|---|---|---|---|
| **Signatures** | Hybrid `Ed25519 + ML-DSA-65` (`zkfmi-crypto::hybrid::signature`, FIPS 204) | Classical Ed25519 only when `DeploymentCryptoPolicy` explicitly permits | Both classical and PQ components verified; missing/corrupt half rejects |
| **Key Encapsulation (KEM)** | Hybrid `X25519 + ML-KEM-768` (`zkfmi-crypto::hybrid::kem`, FIPS 203) | None on PQC-enabled rails | HKDF-SHA512 combiner over both shared secrets + transcript context |
| **Commitments & Transcripts** | Pedersen (Ristretto255) + Bulletproofs / Sigma + Merlin; SHA-512 salted commitments (`ZKFMI:SALTED-COMMITMENT:SHA512:v1`) | `research-pqc-notes` (VOLEitH/lattice note proofs), `research-cocode` (archived `zkfmi-cosnark-trial`) | Experimental features are **default-OFF** in `defmi-avalanche-vm`; `State::validate` & genesis reject mismatched crypto policy |
| **External HSM / Custody** | `CommandHybridSigner` v3 (process-isolated hybrid signer) | File-backed dev fixtures (test/local only) | Strict owner-only permissions (`0600`), `O_NOFOLLOW`, atomic writes, zeroized key buffers |
| **Cross-Repo Release Pinning** | Immutable 40-hex commit SHAs in `RELEASE_BOM.toml` verified by `scripts/verify_bom.py` | `zkfmi-cosnark-trial` isolated under `[archives]` (optional feature only) | `verify_bom.py` enforces `git ls-files`, exact `Cargo.lock` `#SHA`, 0 cross-repo paths, `[external]` whitelist (`triptych`) |

## 3. Per-Repository Tag Counts & Historical Naming Note

Several crates inside `zkpi` (`qomm-dsl`, `qomm-mpc`, `qomm-audit`, `qomm-sim`) and wire domain tags (`QOMM:FROST:*`, `QOMM:DEFMI:*`, `QOMM:ORDER:*`) retain the historical `QOMM:` prefix for byte-level wire compatibility with existing transcripts, persisted keystores, and state roots. Renaming these tags requires a coordinated protocol version bump (`vN -> v(N+1)`) across all verifier nodes and is intentionally deferred until a breaking wire upgrade.

| Repository | Distinct Tags |
|---|---:|
| `zkfmi-crypto` | 21 |
| `dekyx` | 26 |
| `deccp` | 34 |
| `zkpi` | 128 |
| `defmi` | 196 |
| `qomm` | 118 |
| `oclob` | 129 |
| `aethel` | 94 |

## 4. Complete Tag Inventory by Repository

### `zkfmi-crypto` (21 tags)

- `ZKFMI:CANONICAL:v1` — `src/canonical.rs:9`
- `ZKFMI:DEPLOYMENT-CRYPTO:v1` — `src/mode.rs:56`
- `ZKFMI:ED25519-CONTEXT:v1` — `src/backend.rs:31`
- `ZKFMI:HYBRID-KEM:SESSION:v1` — `src/hybrid/kem.rs:16`
- `ZKFMI:HYBRID-KEM:v1` — `src/hybrid/kem.rs:15`
- `ZKFMI:KEY-ROTATION:ACKNOWLEDGE:v1` — `src/key.rs:155`
- `ZKFMI:KEY-ROTATION:AUTHORIZE:v1` — `src/key.rs:154`
- `ZKFMI:PQ-CHANNEL-KEY:v1` — `src/sealed.rs:263`
- `ZKFMI:PQ-QUORUM-APPROVAL:v1` — `src/quorum.rs:274`
- `ZKFMI:PQ-QUORUM-POLICY:v1` — `src/quorum.rs:226`
- `ZKFMI:PUBLIC-TEST-ISSUER-KEY:v1` — `src/test_support.rs:57`
- `ZKFMI:RECIPIENT-ENVELOPE:v1` — `src/sealed.rs:22`
- `ZKFMI:SALTED-COMMITMENT:SHA512:v1` — `src/commitment.rs:57`, `src/pqc_proof.rs:33`
- `ZKFMI:SIGNATURE:v1` — `src/backend.rs:24`
- `ZKFMI:TEST:RECIPIENT:PQ:v1` — `src/test_support.rs:121`
- `ZKFMI:TEST:RECIPIENT:X:v1` — `src/test_support.rs:115`
- `ZKFMI:VOLEITH:BALANCE:v1` — `src/pqc_proof.rs:438`
- `ZKFMI:VOLEITH:BOOLEAN:v1` — `crates/zkfmi-voleith/src/xof.rs:7`
- `ZKFMI:VOLEITH:DIFFERENCE:v1` — `src/pqc_proof.rs:305`
- `ZKFMI:VOLEITH:EQUALITY:v1` — `src/pqc_proof.rs:552`
- `ZKFMI:VOLEITH:RANGE:v1` — `src/pqc_proof.rs:211`

### `dekyx` (26 tags)

- `DEKYX:ANONYMOUS-PRESENTATION:v1` — `crates/dekyx-core/src/lib.rs:40`
- `DEKYX:CONTEXT-USE:v1` — `crates/dekyx-core/src/verifier.rs:292`
- `DEKYX:CREDENTIAL:v3` — `crates/dekyx-core/src/lib.rs:35`
- `DEKYX:HOLDER-CUSTODY:v1` — `crates/dekyx-core/src/custody.rs:26`
- `DEKYX:HOLDER-ISSUANCE:v2` — `crates/dekyx-core/src/credential.rs:411`
- `DEKYX:HOLDER-PRESENTATION:v2` — `crates/dekyx-core/src/presentation.rs:122`
- `DEKYX:ISSUANCE-PROOF:v2` — `crates/dekyx-core/src/lib.rs:37`
- `DEKYX:ISSUANCE-REQUEST:v2` — `crates/dekyx-core/src/lib.rs:36`
- `DEKYX:PQC-CLAIMS-DIGEST:v1` — `crates/dekyx-core/src/pqc.rs:195`
- `DEKYX:PQC-COHORT-LEAF:v1` — `crates/dekyx-core/src/pqc.rs:31`
- `DEKYX:PQC-COHORT-NODE:v1` — `crates/dekyx-core/src/pqc.rs:32`
- `DEKYX:PQC-COHORT:v1` — `crates/dekyx-core/src/pqc.rs:34`
- `DEKYX:PQC-NULLIFIER:v1` — `crates/dekyx-core/src/pqc.rs:33`
- `DEKYX:PQC-PRESENTATION-DIGEST:v1` — `crates/dekyx-core/src/verifier.rs:165`
- `DEKYX:PQC-SUBJECT-LINE:v1` — `crates/dekyx-core/src/verifier.rs:158`
- `DEKYX:PQC-SUBJECT:v1` — `crates/dekyx-core/src/pqc.rs:30`
- `DEKYX:PQC-UNLINKABLE-PRESENTATION:v1` — `crates/dekyx-core/src/pqc.rs:35`
- `DEKYX:PQC-VERIFIED-NULLIFIER:v1` — `crates/dekyx-core/src/verifier.rs:153`
- `DEKYX:PRESENTATION-CONTEXT:v1` — `crates/dekyx-core/src/lib.rs:39`
- `DEKYX:PRESENTATION-DIGEST:v2` — `crates/dekyx-core/src/lib.rs:41`
- `DEKYX:QUALIFICATION-LEAF:v1` — `crates/dekyx-core/src/lib.rs:42`
- `DEKYX:QUALIFICATION-NODE:v1` — `crates/dekyx-core/src/lib.rs:43`
- `DEKYX:SCOPE-NULLIFIER-GENERATOR:v1` — `crates/dekyx-core/src/lib.rs:45`
- `DEKYX:STATUS-LIST:v2` — `crates/dekyx-core/src/lib.rs:38`
- `DEKYX:SUBJECT-BLINDING-GENERATOR:v1` — `crates/dekyx-core/src/lib.rs:44`
- `DEKYX:SUBJECT-LINE:v2` — `crates/dekyx-core/src/lib.rs:50`

### `deccp` (34 tags)

- `AETHEL:RAIL:STABLECOIN-EVM:v1` — `crates/deccp-evm-settlement/src/spec.rs:20`
- `DECCP:COLLATERAL-RELEASE:v1` — `crates/deccp-core/src/digests.rs:66`
- `DECCP:COLLATERAL-SEIZURE-APPROVAL:v1` — `crates/deccp-core/src/digests.rs:81`
- `DECCP:COLLATERAL-SEIZURE:v1` — `crates/deccp-core/src/digests.rs:70`
- `DECCP:CONFIDENTIAL-GUARANTEE-CLAIM-CONTEXT:v1` — `crates/deccp-core/src/digests.rs:245`
- `DECCP:CONFIDENTIAL-GUARANTEE-FACILITY:v1` — `crates/deccp-core/src/digests.rs:319`
- `DECCP:CONFIDENTIAL-GUARANTEE-RELEASE-CONTEXT:v1` — `crates/deccp-core/src/digests.rs:229`
- `DECCP:COORDINATOR:NET-LEG:v1` — `crates/deccp-evm-settlement/src/coordinator/mod.rs:173`
- `DECCP:DECLARE-DEFAULT:v1` — `crates/deccp-core/src/digests.rs:392`
- `DECCP:DEFAULT-FUND-RETURN-APPROVAL:v1` — `crates/deccp-core/src/digests.rs:54`
- `DECCP:DEFAULT-FUND-RETURN:v1` — `crates/deccp-core/src/digests.rs:41`
- `DECCP:DEFAULT-RESOLUTION:v1` — `crates/deccp-core/src/digests.rs:447`
- `DECCP:DEFAULT-SETTLEMENT-CONTEXT:v1` — `crates/deccp-core/src/digests.rs:429`
- `DECCP:GUARANTEE-CLAIM-CONTEXT:v1` — `crates/deccp-core/src/digests.rs:216`
- `DECCP:GUARANTEE-FACILITY:v1` — `crates/deccp-core/src/digests.rs:292`
- `DECCP:GUARANTEE-RELEASE-CONTEXT:v1` — `crates/deccp-core/src/digests.rs:222`
- `DECCP:HYBRID-APPROVAL:v2` — `crates/deccp-core/src/authority.rs:104`
- `DECCP:HYBRID-AUTHORITY:v2` — `crates/deccp-core/src/authority.rs:95`
- `DECCP:MARGIN:v1` — `crates/deccp-core/src/digests.rs:351`
- `DECCP:NETTING-PROPOSAL:v1` — `crates/deccp-core/src/digests.rs:267`
- `DECCP:OBLIGATION-ROOT:v1` — `crates/deccp-core/src/digests.rs:181`
- `DECCP:OBLIGATION:v1` — `crates/deccp-core/src/digests.rs:164`
- `DECCP:OPEN-CYCLE:v1` — `crates/deccp-core/src/digests.rs:372`
- `DECCP:PARTICIPANT-ADMISSION:v1` — `crates/deccp-core/src/types.rs:167`
- `DECCP:PARTICIPANT-STATUS:v1` — `crates/deccp-core/src/digests.rs:27`
- `DECCP:PQC-COLLATERAL-LOCK:v2` — `crates/deccp-core/src/pqc.rs:17`
- `DECCP:PQC-NET-EXPOSURE:v1` — `crates/deccp-core/src/pqc.rs:18`
- `DECCP:SNAPSHOT:v1` — `crates/deccp-core/src/types.rs:668`
- `DECCP:ZKPI-CONTEXT:v1` — `crates/deccp-core/src/digests.rs:198`
- `DEFMI:ASSET:STABLECOIN-EVM:v2` — `crates/deccp-evm-settlement/src/spec.rs:19`
- `DEFMI:EVM-SETTLEMENT-RECEIPT:v1` — `crates/deccp-evm-settlement/src/verifier.rs:26`
- `DEFMI:STABLECOIN-ENDPOINT:v1` — `crates/deccp-evm-settlement/src/spec.rs:21`
- `DEFMI:STABLECOIN-NET-SETTLEMENT:v1` — `crates/deccp-evm-settlement/src/plan.rs:19`
- `DEFMI:ZERO-TRANSFER-OFFSET-RECEIPT:v1` — `crates/deccp-evm-settlement/src/plan.rs:20`

### `zkpi` (128 tags)

- `DEFMI:OPTIMISTIC:COMMAND:v1` — `rust/zkpi-optimistic/src/lib.rs:18`
- `QOMM:ADMISSION-ATTESTATIONS:v2` — `rust/zkpi-committee/src/order.rs:21`
- `QOMM:APPLICATION-KEY-FINGERPRINT:v2` — `rust/zkpi-committee/src/application_crypto.rs:31`
- `QOMM:AUDIT:v2` — `rust/qomm-audit/src/receipts.rs:11`
- `QOMM:CIRCUIT:SHAPE:v1` — `rust/zkpi-committee/src/executor.rs:715`
- `QOMM:CORPORATE-OUTBOX:v1` — `rust/zkpi-committee/src/corporate_outbox.rs:23`
- `QOMM:DEFMI:ACCOUNT:v1` — `rust/zkpi-committee/src/standing_pool.rs:614`
- `QOMM:DEFMI:ASSET-SCALAR:v1` — `rust/zkpi/src/lib.rs:206`
- `QOMM:DEFMI:NOTE-OUTPUT:v2` — `rust/zkpi-committee/src/standing_pool.rs:18`
- `QOMM:DEFMI:PRETRADE-ACK:v2` — `rust/zkpi-committee/src/pretrade_authority.rs:35`
- `QOMM:DEFMI:STANDING-NOTE-POOL-ALLOCATION-SIGNING:v1` — `rust/zkpi-committee/src/standing_pool.rs:22`
- `QOMM:DEFMI:STANDING-NOTE-POOL-DELEGATION:v1` — `rust/zkpi-committee/src/standing_pool.rs:20`
- `QOMM:DEFMI:STANDING-NOTE-POOL-ID:v1` — `rust/zkpi-committee/src/standing_pool.rs:19`
- `QOMM:DEFMI:STANDING-POOL-ASSET-BINDING:v1` — `rust/zkpi-committee/src/standing_pool.rs:26`
- `QOMM:DEFMI:STANDING-POOL-RESERVE-NULLIFIER:v1` — `rust/zkpi-committee/src/standing_pool.rs:25`
- `QOMM:DEFMI:STANDING-POOL-TYPED-RESERVE:v1` — `rust/zkpi-committee/src/standing_pool.rs:23`
- `QOMM:DEFMI:THRESHOLD-DVP-PACKAGE:v1` — `rust/zkpi-committee/src/standing_pool.rs:27`
- `QOMM:DEFMI:THRESHOLD-RANGE-DIGEST:v1` — `rust/zkpi-committee/src/standing_pool.rs:28`
- `QOMM:DISTRIBUTED-DP:v1` — `rust/qomm-audit/src/distributed_dp.rs:5`
- `QOMM:DP:BUDGET-ALLOCATION:v1` — `rust/qomm-audit/src/publication_ledger.rs:23`
- `QOMM:DP:BUDGET-KEY:v1` — `rust/qomm-audit/src/publication_ledger.rs:233`
- `QOMM:ENTITY:v1` — `rust/zkpi-committee/src/order.rs:850`
- `QOMM:EXECUTION-ATTESTATIONS:v2` — `rust/zkpi-committee/src/order.rs:20`
- `QOMM:EXTERNAL-KYB:ASSERTION:v3` — `rust/zkpi-committee/src/external_kyb.rs:27`
- `QOMM:EXTERNAL-KYB:BUNDLE:v2` — `rust/zkpi-committee/src/external_kyb.rs:264`
- `QOMM:EXTERNAL-KYB:CONTROL-GROUP:v2` — `rust/zkpi-committee/src/external_kyb.rs:28`
- `QOMM:EXTERNAL-KYB:EVIDENCE:v3` — `rust/zkpi-committee/src/external_kyb.rs:29`
- `QOMM:FROST:DKG-BROADCASTS:v1` — `rust/zkpi-committee/src/proof_party/dispatch_frost.rs:161`, `rust/zkpi-committee/src/proof_party/dispatch_frost.rs:289`
- `QOMM:FROST:DKG-EXCHANGE:v2` — `rust/zkpi-committee/src/proof_party/mod.rs:120`
- `QOMM:FROST:DKG-FINALIZE:v1` — `rust/zkpi-committee/src/proof_party/dispatch_frost.rs:262`
- `QOMM:FROST:HEALTH:v1` — `rust/zkpi-committee/src/proof_party/dispatch_authorize.rs:691`
- `QOMM:FROST:PEER-CONFIRM:v3` — `rust/zkpi-committee/src/proof_party/mod.rs:117`
- `QOMM:FROST:PEER-IDENTITY:v3` — `rust/zkpi-committee/src/proof_party/mod.rs:115`
- `QOMM:FROST:PEER-MANIFEST:v3` — `rust/zkpi-committee/src/proof_party/mod.rs:116`
- `QOMM:FROST:SIGNING-JOB:v1` — `rust/zkpi-committee/src/frost_cluster.rs:494`, `rust/zkpi-committee/src/frost_coordinator.rs:230`, `rust/zkpi-committee/src/proof_party/helpers.rs:324`
- `QOMM:KEY-ID:v1` — `rust/zkpi-committee/src/key_management.rs:582`
- `QOMM:KEY-MANIFEST:v2` — `rust/zkpi-committee/src/key_management.rs:36`
- `QOMM:KEYSTORE:v1` — `rust/zkpi-committee/src/key_management.rs:35`
- `QOMM:KYB:FACILITY-ENTITY:v1` — `rust/zkpi-proofs/src/kyb.rs:273`
- `QOMM:KYB:HYBRID-REGISTRY:v2:` — `rust/zkpi-proofs/src/kyb.rs:163`
- `QOMM:KYB:PRESENTATION:v1` — `rust/zkpi-proofs/src/kyb.rs:230`
- `QOMM:KYB:SCOPE-BINDING:v1` — `rust/zkpi-proofs/src/kyb.rs:257`
- `QOMM:LIVE-PROOF-JOB:v1` — `rust/zkpi-committee/src/order.rs:26`
- `QOMM:LIVE-QUOTE-PROOF:v1` — `rust/zkpi-committee/src/order.rs:25`
- `QOMM:LIVE:COMPLETE-QUOTE-CONTEXT:v1` — `rust/zkpi-committee/src/order.rs:27`
- `QOMM:MAKER-MANDATE:WIRE:v2` — `rust/zkpi-committee/src/mandate.rs:15`
- `QOMM:MAKER:POLICY-MANDATE:v2` — `rust/zkpi-committee/src/mandate.rs:13`
- `QOMM:MANDATE:ADMISSION-RECEIPT:v2` — `rust/zkpi-committee/src/mandate.rs:523`
- `QOMM:MPC-SECRET-STATE:v1` — `rust/zkpi-committee/src/resident_mpc.rs:54`
- `QOMM:MPC-SETTLEMENT-COMMITTEE:v1` — `rust/zkpi-committee/src/proof_party/pqc.rs:79`, `rust/zkpi-committee/src/proof_party/pqc.rs:123`
- `QOMM:MPC:CLAIM-OPENING-ENVELOPE:v2` — `rust/zkpi-proofs/src/opening_envelope.rs:24`
- `QOMM:MPC:EXECUTION-RECEIPT:v1` — `rust/zkpi-committee/src/order.rs:18`, `rust/zkpi-committee/src/resident_mpc.rs:52`
- `QOMM:MPC:FILL-MASK-COMMITMENT:v1` — `rust/zkpi-committee/src/mpc_result.rs:15`
- `QOMM:MPC:PUBLIC-RESULT-LANE:v1` — `rust/zkpi-committee/src/mpc_result.rs:14`
- `QOMM:MPC:PUBLIC-RESULT-NODE:v2` — `rust/zkpi-committee/src/mpc_result.rs:13`
- `QOMM:MPC:STANDING-POOL-STATE-RECEIPT:v1` — `rust/zkpi-committee/src/resident_mpc.rs:516`
- `QOMM:NODE:EXPECTED-PRINCIPALS:v1` — `rust/zkpi-committee/src/node_service/store.rs:852`
- `QOMM:NODE:INSTANCE:v1` — `rust/zkpi-committee/src/node_service/server.rs:303`
- `QOMM:NODE:PRINCIPAL-TICKET:v1` — `rust/zkpi-committee/src/order.rs:23`
- `QOMM:NODE:SEALED-ORDER:v1` — `rust/zkpi-committee/src/node_service/store.rs:883`
- `QOMM:NODE:SLOT-ROTATION:v1` — `rust/zkpi-committee/src/node_service/store.rs:950`
- `QOMM:ORDER:ADMISSION:v1` — `rust/zkpi-committee/src/order.rs:14`
- `QOMM:ORDER:BEACON:v2` — `rust/zkpi-committee/src/order.rs:11`
- `QOMM:ORDER:CERTIFIED-ADMISSION:v1` — `rust/zkpi-committee/src/order.rs:15`
- `QOMM:ORDER:CLUSTER-BATCH:v1` — `rust/zkpi-committee/src/order.rs:22`
- `QOMM:ORDER:EXECUTION-LANE:v1` — `rust/zkpi-committee/src/order.rs:19`
- `QOMM:ORDER:KEY:v1` — `rust/zkpi-committee/src/order.rs:13`
- `QOMM:ORDER:MANIFEST:v2` — `rust/zkpi-committee/src/order.rs:12`
- `QOMM:ORDER:NODE-ADMISSION:v2` — `rust/zkpi-committee/src/order.rs:16`
- `QOMM:ORDER:NODE-ADMISSION:v2:fixture` — `rust/zkpi-committee/src/application_crypto.rs:187`
- `QOMM:ORDER:NODE-EXECUTION:v2` — `rust/zkpi-committee/src/order.rs:17`
- `QOMM:ORDER:NODE-EXECUTION:v2:fixture` — `rust/zkpi-committee/src/application_crypto.rs:219`
- `QOMM:ORDER:PRINCIPAL:v1` — `rust/zkpi-committee/src/order.rs:24`
- `QOMM:ORDER:RECEIPT:v2` — `rust/zkpi-committee/src/order.rs:10`
- `QOMM:ORDER:TICKET:v2` — `rust/zkpi-committee/src/order.rs:9`
- `QOMM:OS-INSTALLATION-BOUNDARY:v1` — `rust/zkpi-committee/src/node_service/mod.rs:92`
- `QOMM:PROGRAM-DIGEST:v1` — `rust/qomm-dsl/src/registry.rs:31`
- `QOMM:PROOF-PARTY-STATE:v1` — `rust/zkpi-committee/src/proof_party/mod.rs:125`
- `QOMM:PROOF-PARTY:INSTANCE:v3` — `rust/zkpi-committee/src/proof_party/lifecycle.rs:543`
- `QOMM:PROOF-PARTY:SECURITY-CONFIG:v2` — `rust/zkpi-committee/src/proof_party/types.rs:194`
- `QOMM:PUBLICATION-CERTIFICATE:v2` — `rust/qomm-audit/src/publication.rs:14`
- `QOMM:QUOTE-PROOF-DIGEST:v1` — `rust/zkpi/src/lib.rs:267`, `rust/zkpi/src/lib.rs:544`, `rust/zkpi/src/lib.rs:725`
- `QOMM:QUOTE:PRODUCT-ROUND:v1` — `rust/zkpi-proofs/src/threshold_quote/statements.rs:489`
- `QOMM:QUOTE:PROOF-DIGEST:v2` — `rust/zkpi-proofs/src/quote_proof.rs:280`
- `QOMM:QUOTE:REGISTERED-POLICY:v1` — `rust/zkpi-proofs/src/quote_proof.rs:181`
- `QOMM:QUOTE:REGISTRY:v2` — `rust/zkpi-proofs/src/quote_proof.rs:197`
- `QOMM:QUOTE:STATEMENT:v3` — `rust/zkpi-proofs/src/quote_proof.rs:601`
- `QOMM:QUOTE:WINNER-ROUND:v1` — `rust/zkpi-proofs/src/threshold_quote/statements.rs:546`
- `QOMM:RULE-DIGEST:v1` — `rust/qomm-dsl/src/registry.rs:30`
- `QOMM:SEALED:BATCH:v1` — `rust/zkpi-committee/src/executor.rs:289`, `rust/zkpi-committee/src/node_service/store.rs:863`, `rust/zkpi-committee/src/resident_mpc.rs:51`
- `QOMM:TAKER-MANDATE:WIRE:v2` — `rust/zkpi-committee/src/mandate.rs:16`
- `QOMM:TAKER:EXECUTION-MANDATE:v2` — `rust/zkpi-committee/src/mandate.rs:14`
- `QOMM:TAKER:PRICE-LIMIT:v1` — `rust/zkpi-proofs/src/price_limit.rs:16`
- `QOMM:TAKER:THRESHOLD-PRICE-LIMIT:v1` — `rust/zkpi-proofs/src/price_limit.rs:81`
- `QOMM:THRESHOLD-OPENING:ROUND1:v1` — `rust/zkpi-proofs/src/threshold_sigma.rs:412`
- `QOMM:THRESHOLD-PRODUCT:ROUND1:v1` — `rust/zkpi-proofs/src/threshold_gadgets.rs:450`
- `QOMM:THRESHOLD-RANGE:ROUND1:v1` — `rust/zkpi-proofs/src/threshold_range.rs:472`
- `QOMM:WINNER:ENVELOPE:v2` — `rust/zkpi-committee/src/selective_disclosure.rs:22`
- `QOMM:WINNER:ENVELOPE:v3` — `rust/zkpi-committee/src/selective_disclosure.rs:21`
- `QOMM:WINNER:PAYLOAD:v3` — `rust/zkpi-committee/src/selective_disclosure.rs:23`
- `QOMM:ZK:v1` — `rust/zkpi-harness/src/zk_bench_support.rs:26`
- `QOMM:ZKPI:CROSS-DOMAIN-DVP:v1` — `rust/zkpi/src/cross_domain_dvp.rs:11`
- `QOMM:ZKPI:CROSS-DOMAIN-EVENT:v1` — `rust/zkpi/src/cross_domain_dvp.rs:14`
- `QOMM:ZKPI:CROSS-DOMAIN-PROJECTION:v1` — `rust/zkpi/src/cross_domain_dvp.rs:12`
- `QOMM:ZKPI:CROSS-DOMAIN-RELATION:v1` — `rust/zkpi/src/cross_domain_dvp.rs:13`
- `QOMM:ZKPI:HANDLE:v1` — `rust/zkpi/src/handles.rs:33`
- `QOMM:ZKPI:NUL:v1` — `rust/zkpi/src/lib.rs:297`
- `QOMM:ZKPI:PQC-COMMITMENT-POINT:v1` — `rust/zkpi/src/lib.rs:620`
- `QOMM:ZKPI:PQC-COMMITMENTS:v1` — `rust/zkpi/src/lib.rs:280`, `rust/zkpi/src/lib.rs:738`
- `QOMM:ZKPI:TYPED:v1` — `rust/zkpi/src/typed.rs:292`
- `QOMM:ZKPI:WIRE:v1` — `rust/zkpi/src/wire.rs:449`
- `QOMM:ZKPI:v2` — `rust/zkpi/src/lib.rs:250`, `rust/zkpi/src/lib.rs:527`, `rust/zkpi/src/lib.rs:708`
- `QOMMCTX1` — `rust/zkpi/src/typed_wire.rs:13`
- `QOMMDPF1` — `rust/zkpi-committee/src/proof_codec.rs:20`
- `QOMMDVPR` — `rust/zkpi-committee/src/dvp_wire.rs:24`
- `QOMMKEY1` — `rust/zkpi-committee/src/key_management.rs:34`
- `QOMMMPC1` — `rust/zkpi-committee/src/resident_mpc.rs:53`
- `QOMMOUT1` — `rust/zkpi-committee/src/corporate_outbox.rs:22`
- `QOMMPS01` — `rust/zkpi-committee/src/proof_party/mod.rs:121`
- `QOMMQPF1` — `rust/zkpi-committee/src/proof_codec.rs:21`
- `QOMMRES2` — `rust/zkpi-committee/src/mpc_result.rs:16`
- `QOMMRPF1` — `rust/zkpi-committee/src/proof_codec.rs:19`
- `QOMMTZPI` — `rust/zkpi/src/typed_wire.rs:10`
- `QOMMWIRE` — `rust/zkpi-committee/src/wire.rs:7`
- `QOMMZKPI` — `rust/zkpi/src/wire.rs:66`
- `QOMMZKPR` — `rust/zkpi-committee/src/zkpi_wire.rs:24`
- `ZKPI:COMMITTEE:PQC-AMOUNT:v1` — `rust/zkpi-committee/src/zkpi_issuer.rs:500`
- `ZKPI:COMMITTEE:PQC-PRICE:v1` — `rust/zkpi-committee/src/zkpi_issuer.rs:506`

### `defmi` (196 tags)

- `DEFMI:APPLICATION:FILL-BATCH:v1` — `rust/defmi/src/application_settlement/batch.rs:88`
- `DEFMI:APPLICATION:FILL-GROUP:v1` — `rust/defmi/src/application_settlement/batch.rs:51`
- `DEFMI:APPLICATION:HYBRID-RESERVE-SCOPE:v2` — `rust/defmi/src/application_reservation.rs:83`
- `DEFMI:APPLICATION:NOTE-FILL:v2` — `rust/defmi/src/application_settlement.rs:26`
- `DEFMI:APPLICATION:NOTE-RELEASE:v2` — `rust/defmi/src/application_settlement.rs:27`
- `DEFMI:APPLICATION:NOTE-RESERVATION:v1` — `rust/defmi/src/application_reservation.rs:34`
- `DEFMI:APPLICATION:RECEIVABLE-SPEND:v1` — `rust/defmi-avalanche-vm/src/application_note.rs:254`
- `DEFMI:APPLICATION:RECEIVABLE-VERIFY-COINS:v1` — `rust/defmi-avalanche-vm/src/application_note.rs:334`
- `DEFMI:APPLICATION:RESERVE-DELEGATION:v1` — `rust/defmi/src/application_reservation.rs:33`
- `DEFMI:APPLICATION:RESERVE-IDENTITY:v1` — `rust/defmi/src/application_reservation.rs:31`
- `DEFMI:APPLICATION:RESERVE-MANDATE:v2` — `rust/defmi/src/application_reservation.rs:30`
- `DEFMI:APPLICATION:RESERVE-SCOPE:v1` — `rust/defmi/src/application_reservation.rs:72`
- `DEFMI:APPLICATION:RESERVE-SPEND:v1` — `rust/defmi/src/application_reservation.rs:32`
- `DEFMI:APPLICATION:RESERVE-VERIFY-COINS:v1` — `rust/defmi-avalanche-vm/src/execution/application_reservation.rs:137`
- `DEFMI:CONFIDENTIAL-ASSET:CDS-OR:v1` — `rust/defmi/src/confidential_assets.rs:115`
- `DEFMI:CONFIDENTIAL-ASSET:GENERATOR:v1` — `rust/defmi/src/confidential_assets.rs:28`
- `DEFMI:CONFIDENTIAL-ASSET:REGISTRY:v1` — `rust/defmi/src/confidential_assets.rs:68`
- `DEFMI:CONFIDENTIAL:APPLICATION-FILL:v1` — `rust/defmi/src/confidential_notes/application.rs:180`
- `DEFMI:CONFIDENTIAL:ASSET-IDENTITY:v1` — `rust/defmi/src/confidential_notes.rs:70`
- `DEFMI:CONFIDENTIAL:CLAIM-ASSET-OPENING:v1` — `rust/defmi/src/confidential_notes/application.rs:25`
- `DEFMI:CONFIDENTIAL:CLAIM-VALUE:v1` — `rust/defmi/src/confidential_notes/application.rs:84`
- `DEFMI:CONFIDENTIAL:FILL-ASSET:v1` — `rust/defmi/src/confidential_notes/application.rs:137`
- `DEFMI:CONFIDENTIAL:FILL-CLAIM:v1` — `rust/defmi/src/confidential_notes/application.rs:158`
- `DEFMI:CONFIDENTIAL:ISSUE-PROOFS:v1` — `rust/defmi/src/confidential_notes.rs:386`
- `DEFMI:CONFIDENTIAL:ISSUE-RANGE:v1` — `rust/defmi/src/confidential_notes.rs:325`, `rust/defmi/src/confidential_notes.rs:339`
- `DEFMI:CONFIDENTIAL:ISSUE:v1` — `rust/defmi/src/confidential_notes.rs:405`
- `DEFMI:CONFIDENTIAL:REGISTER-IDENTITY:v1` — `rust/defmi/src/confidential_notes.rs:120`
- `DEFMI:CONFIDENTIAL:RESERVATION:v1` — `rust/defmi/src/confidential_notes.rs:577`
- `DEFMI:CONFIDENTIAL:RESERVE-SPEND:v1` — `rust/defmi/src/confidential_notes.rs:552`
- `DEFMI:CONFIDENTIAL:RESERVE-VALUE:v1` — `rust/defmi/src/confidential_notes.rs:559`
- `DEFMI:CONFIDENTIAL:TRANSFER-CONTEXT:v1` — `rust/defmi/src/confidential_notes.rs:479`
- `DEFMI:CONFIDENTIAL:TRANSFER:v1` — `rust/defmi/src/confidential_notes.rs:507`
- `DEFMI:CONFIDENTIAL:VALUE-LINK:v1` — `rust/defmi/src/confidential_notes.rs:138`
- `DEFMI:CONFIDENTIAL:VERIFY-COINS:v1` — `rust/defmi-avalanche-vm/src/execution/confidential.rs:182`
- `DEFMI:IDENTITY:ML-DSA-65:v1` — `rust/defmi/src/viewing/mod.rs:109`
- `DEFMI:NOTE-CLAIM-AUTH-FINGERPRINT:v1` — `rust/defmi/src/claim_redemption.rs:29`
- `DEFMI:NOTE-CLAIM-AUTH-KEY-RECORD:v1` — `rust/defmi/src/claim_redemption.rs:30`
- `DEFMI:NOTE-CLAIM-AUTH-PARTICIPANT:v1` — `rust/defmi/src/claim_redemption.rs:28`
- `DEFMI:NOTE-CLAIM-REDEMPTION:v2` — `rust/defmi/src/claim_redemption.rs:27`
- `DEFMI:NOTE:BODY:v3` — `rust/defmi/src/notes/mod.rs:476`
- `DEFMI:NOTE:DESTINATIONS:v2` — `rust/defmi/src/notes/ledger.rs:349`
- `DEFMI:NOTE:INELIGIBLE:v2` — `rust/defmi/src/note_membership.rs:91`
- `DEFMI:NOTE:MEMBERSHIP:v2` — `rust/defmi/src/note_membership.rs:114`
- `DEFMI:NOTE:OPENING:v3` — `rust/defmi/src/notes/mod.rs:491`
- `DEFMI:NOTE:SEALED-PAYLOAD:v3` — `rust/defmi-avalanche-vm/src/state/apply.rs:181`
- `DEFMI:PQC-NOTE-DELIVERY:v1` — `rust/defmi/src/pqc_notes.rs:45`
- `DEFMI:PQC-NOTE-ISSUANCE:v1` — `rust/defmi/src/pqc_notes/proof.rs:61`
- `DEFMI:PQC-NOTE-MEMBERSHIP:v1` — `rust/defmi/src/pqc_notes/proof.rs:60`
- `DEFMI:PQC-NOTE-NULLIFIER:v1` — `rust/defmi/src/pqc_notes.rs:43`
- `DEFMI:PQC-NOTE-OPENING:v1` — `rust/defmi/src/pqc_notes.rs:42`
- `DEFMI:PQC-NOTE-RELATION:v1` — `rust/defmi/src/pqc_notes/proof.rs:62`
- `DEFMI:PQC-NOTE-RESERVATION-SALT:v1` — `rust/defmi/src/pqc_notes/venue/salt.rs:11`
- `DEFMI:PQC-NOTE-SPENDING-KEY:v1` — `rust/defmi/src/pqc_notes.rs:44`
- `DEFMI:PQC-NOTE-TRANSITION:v1` — `rust/defmi/src/pqc_notes.rs:559`
- `DEFMI:PQC-NOTE-VENUE-FILL:v1` — `rust/defmi/src/pqc_notes/venue/circuit.rs:39`
- `DEFMI:PQC-NOTE-VENUE-HELD:v1` — `rust/defmi/src/pqc_notes/venue/circuit.rs:38`
- `DEFMI:PQC-NOTE-VENUE-KEY-DIGEST:v1` — `rust/defmi/src/pqc_notes/venue/circuit.rs:37`
- `DEFMI:PQC-NOTE-VENUE-KEY-SHARES:v1` — `rust/defmi/src/pqc_notes/venue.rs:83`
- `DEFMI:PQC-NOTE-VENUE-KEY:v1` — `rust/defmi/src/pqc_notes/venue/circuit.rs:36`
- `DEFMI:PQC-NOTE-VENUE-RELATION:v1` — `rust/defmi/src/pqc_notes/venue/relation.rs:16`
- `DEFMI:PQC-NOTE:v1` — `rust/defmi/src/pqc_notes.rs:388`
- `DEFMI:PQC-VENUE-MESH-CHANNEL:v1` — `rust/defmi/src/pqc_notes/venue/transport.rs:35`
- `DEFMI:PQC-VENUE-MESH-HANDSHAKE:v1` — `rust/defmi/src/pqc_notes/venue/transport.rs:34`
- `DEFMI:SCOPED:ML-KEM-768:v1` — `rust/defmi/src/viewing/mod.rs:138`
- `DEFMI:SCOPED:X25519:v1` — `rust/defmi/src/viewing/mod.rs:130`
- `QOMM:CHAIN:STATE:v1` — `rust/defmi/src/chain.rs:44`
- `QOMM:DEFMI:ACCOUNT:v1` — `rust/defmi/src/facility/mod.rs:35`
- `QOMM:DEFMI:ADMISSION-ADVANCE:v1` — `rust/defmi/src/facility/mod.rs:51`
- `QOMM:DEFMI:ADMISSION-BATCH:v1` — `rust/defmi/src/facility/mod.rs:49`
- `QOMM:DEFMI:ADMISSION-COMMITTEE:v2` — `rust/defmi/src/facility/mod.rs:50`
- `QOMM:DEFMI:ARCHIVE-CHECKPOINT:v1` — `rust/defmi-avalanche-vm/src/recovery.rs:20`
- `QOMM:DEFMI:ARCHIVED-RECORDS:v1` — `rust/defmi-avalanche-vm/src/recovery.rs:151`, `rust/defmi-avalanche-vm/src/recovery.rs:317`
- `QOMM:DEFMI:ASSET-LINK:DIGEST:v1` — `rust/defmi/src/asset_link.rs:74`
- `QOMM:DEFMI:ASSET-LINK:v1` — `rust/defmi/src/asset_link.rs:27`
- `QOMM:DEFMI:ASSET:v1` — `rust/defmi/src/facility/mod.rs:34`
- `QOMM:DEFMI:AUTOMATIC-MANDATE-TRANSITION:v1` — `rust/defmi/src/participant/mod.rs:33`
- `QOMM:DEFMI:BATCH-ATTESTATION:v1` — `rust/defmi/src/netting.rs:121`
- `QOMM:DEFMI:BOJ-LIQUIDITY:v1` — `rust/defmi/src/central_bank_liquidity/mod.rs:35`
- `QOMM:DEFMI:BOUND-RESERVATION:v1` — `rust/defmi/src/facility/mod.rs:47`
- `QOMM:DEFMI:CCP:v1` — `rust/defmi/src/ccp.rs:58`
- `QOMM:DEFMI:CREDIT:AMENDMENT:CONTEXT:v1` — `rust/defmi/src/facility/mod.rs:41`
- `QOMM:DEFMI:CREDIT:AMENDMENT:PROOF:v1` — `rust/defmi/src/facility/mod.rs:42`
- `QOMM:DEFMI:CREDIT:AMENDMENT:v1` — `rust/defmi/src/facility/mod.rs:40`
- `QOMM:DEFMI:CREDIT:CONTROL:v1` — `rust/defmi/src/facility/mod.rs:39`
- `QOMM:DEFMI:CREDIT:GRANT:v1` — `rust/defmi/src/facility/mod.rs:37`
- `QOMM:DEFMI:CREDIT:RELATION:CONTEXT:v1` — `rust/defmi/src/facility/mod.rs:43`
- `QOMM:DEFMI:CREDIT:RELATION:PROOF:v1` — `rust/defmi/src/facility/mod.rs:44`
- `QOMM:DEFMI:CREDIT:THRESHOLD-DVP-RELATION:v1` — `rust/defmi/src/facility/mod.rs:45`
- `QOMM:DEFMI:CREDIT:TRANSITION:v1` — `rust/defmi/src/facility/mod.rs:38`
- `QOMM:DEFMI:CROSS-DOMAIN-ACTION:v1` — `rust/defmi/src/cross_domain.rs:756`
- `QOMM:DEFMI:CROSS-DOMAIN-CONFIG:v1` — `rust/defmi/src/cross_domain.rs:768`
- `QOMM:DEFMI:CSD-ISSUER-CONTROL:v1` — `rust/defmi/src/note_chain/mod.rs:58`
- `QOMM:DEFMI:CSD-ISSUER:v2` — `rust/defmi/src/note_chain/mod.rs:57`
- `QOMM:DEFMI:CSD-NOTE-AUTHORIZATION:v2` — `rust/defmi/src/note_chain/mod.rs:59`
- `QOMM:DEFMI:CYCLE:v1` — `rust/defmi/src/netting.rs:428`
- `QOMM:DEFMI:CYCLE:v1:batch` — `rust/defmi/src/netting.rs:603`
- `QOMM:DEFMI:DELEGATED-NOTE-SETTLEMENT:v1` — `rust/defmi/src/note_chain/mod.rs:44`
- `QOMM:DEFMI:DVP-PACKAGE:v1` — `rust/defmi/src/settlement.rs:125`
- `QOMM:DEFMI:DVP:v1` — `rust/defmi/src/settlement.rs:45`
- `QOMM:DEFMI:ENTITY-SIGNATURE:v1` — `rust/defmi/src/participant/mod.rs:34`
- `QOMM:DEFMI:ESCROW-CLAIM-SERIAL:v1` — `rust/defmi/src/note_chain/claims.rs:194`
- `QOMM:DEFMI:FACILITY-RESERVE-HANDLE:v1` — `rust/defmi/src/facility/admission.rs:278`
- `QOMM:DEFMI:FACILITY:v3` — `rust/defmi/src/facility/mod.rs:33`
- `QOMM:DEFMI:GOVERNANCE-COMMITTEE:v2` — `rust/defmi/src/facility/quorum.rs:160`
- `QOMM:DEFMI:GOVERNANCE-COMMITTEE:v3` — `rust/defmi/src/facility/quorum.rs:150`
- `QOMM:DEFMI:GUARANTOR:SIGNATURE:v1` — `rust/defmi/src/facility/mod.rs:46`
- `QOMM:DEFMI:GUARANTOR:v1` — `rust/defmi/src/facility/mod.rs:36`
- `QOMM:DEFMI:ISSUE:v1` — `rust/defmi/src/ledger.rs:79`
- `QOMM:DEFMI:LEDGER:v1` — `rust/defmi/src/ledger.rs:505`
- `QOMM:DEFMI:MANDATE-RESERVATION-TRANSITION:v1` — `rust/defmi/src/participant/mod.rs:32`
- `QOMM:DEFMI:MANDATE-RESERVATION:v1` — `rust/defmi/src/participant/mod.rs:31`
- `QOMM:DEFMI:MPC-NO-FILL-EVIDENCE:v1` — `rust/defmi/src/product_evidence.rs:30`
- `QOMM:DEFMI:MPC-SERVICE:v1` — `rust/defmi/src/participant/mod.rs:27`
- `QOMM:DEFMI:NOTE-CLAIM-MATERIALIZE:v1` — `rust/defmi/src/note_chain/mod.rs:45`
- `QOMM:DEFMI:NOTE-CLAIM-OWNERSHIP:v1` — `rust/defmi/src/note_chain/mod.rs:56`
- `QOMM:DEFMI:NOTE-CLAIM-RECIPIENT:v1` — `rust/defmi/src/note_chain/mod.rs:46`
- `QOMM:DEFMI:NOTE-CLAIM:v1` — `rust/defmi/src/note_chain/mod.rs:43`
- `QOMM:DEFMI:NOTE-DVP-PACKAGE:v2` — `rust/defmi/src/note_settlement.rs:109`
- `QOMM:DEFMI:NOTE-DVP:v1` — `rust/defmi/src/note_settlement.rs:34`
- `QOMM:DEFMI:NOTE-ISSUE:v1` — `rust/defmi/src/notes/mod.rs:521`
- `QOMM:DEFMI:NOTE-ISSUE:v2` — `rust/defmi/src/note_chain/mod.rs:40`
- `QOMM:DEFMI:NOTE-OUTPUT:v2` — `rust/defmi/src/note_chain/mod.rs:39`
- `QOMM:DEFMI:NOTE-RESERVATION-ESCROW:v1` — `rust/defmi/src/note_chain/mod.rs:47`
- `QOMM:DEFMI:NOTE-RING:v1` — `rust/defmi/src/note_chain/mod.rs:41`
- `QOMM:DEFMI:NOTE-SETTLEMENT:v1` — `rust/defmi/src/note_chain/mod.rs:42`
- `QOMM:DEFMI:NOTE-SPEND-PROOF:v2` — `rust/defmi/src/notes/mod.rs:436`
- `QOMM:DEFMI:NOTES:v1` — `rust/defmi/src/notes/ledger.rs:6`
- `QOMM:DEFMI:PARTICIPANT-ACCOUNT:v1` — `rust/defmi/src/participant/mod.rs:26`
- `QOMM:DEFMI:PARTICIPANT-CONFIG:v1` — `rust/defmi/src/participant/mod.rs:22`
- `QOMM:DEFMI:PARTICIPANT-CONTROL:v1` — `rust/defmi/src/participant/mod.rs:24`
- `QOMM:DEFMI:PARTICIPANT-KEY-ROTATION:v1` — `rust/defmi/src/participant/mod.rs:25`
- `QOMM:DEFMI:PARTICIPANT-PRODUCT-RESERVATION:v1` — `rust/defmi-avalanche-vm/src/execution/participant.rs:23`
- `QOMM:DEFMI:PARTICIPANT-SERVICE:v1` — `rust/defmi/src/participant/mod.rs:28`
- `QOMM:DEFMI:PARTICIPANT:v1` — `rust/defmi/src/participant/mod.rs:23`
- `QOMM:DEFMI:PRODUCT-NOTE-NO-FILL-RELEASE:v1` — `rust/defmi/src/note_chain/mod.rs:51`
- `QOMM:DEFMI:PRODUCT-NOTE-RELEASE:v1` — `rust/defmi/src/note_chain/mod.rs:50`
- `QOMM:DEFMI:PRODUCT-NOTE-SETTLEMENT:v1` — `rust/defmi/src/note_chain/mod.rs:52`
- `QOMM:DEFMI:PRODUCT-RELEASE:v1` — `rust/defmi/src/facility/mod.rs:52`
- `QOMM:DEFMI:PRODUCT-SETTLEMENT-BATCH:v1` — `rust/defmi/src/facility/mod.rs:55`, `rust/defmi/src/note_chain/mod.rs:55`
- `QOMM:DEFMI:PRODUCT-SETTLEMENT-EVIDENCE:v1` — `rust/defmi/src/product_evidence.rs:31`
- `QOMM:DEFMI:PRODUCT-SETTLEMENT:v1` — `rust/defmi/src/facility/mod.rs:54`
- `QOMM:DEFMI:RECEIPT:v2` — `rust/defmi/src/facility/mod.rs:56`
- `QOMM:DEFMI:RECONCILE:v1` — `rust/defmi/src/reconcile.rs:51`
- `QOMM:DEFMI:RESEARCH-COCODE:BEGIN:v1` — `rust/defmi-avalanche-vm/src/research_cocode/mod.rs:49`
- `QOMM:DEFMI:RESEARCH-COCODE:BOOK-KEY:v1` — `rust/defmi-avalanche-vm/src/research_cocode/mod.rs:52`
- `QOMM:DEFMI:RESEARCH-COCODE:BOOK:v1` — `rust/defmi-avalanche-vm/src/research_cocode/mod.rs:48`
- `QOMM:DEFMI:RESEARCH-COCODE:CHUNK:v1` — `rust/defmi-avalanche-vm/src/research_cocode/mod.rs:50`
- `QOMM:DEFMI:RESEARCH-COCODE:COMMIT:v1` — `rust/defmi-avalanche-vm/src/research_cocode/mod.rs:51`
- `QOMM:DEFMI:RESEARCH-COCODE:POLICY:v1` — `rust/defmi-avalanche-vm/src/research_cocode/mod.rs:47`
- `QOMM:DEFMI:RESEARCH-COCODE:STATE:v1` — `rust/defmi-avalanche-vm/src/research_cocode/mod.rs:53`
- `QOMM:DEFMI:RESEARCH-PQC-NOTES:ABORT:v1` — `rust/defmi-avalanche-vm/src/research_pqc_notes/wire.rs:22`
- `QOMM:DEFMI:RESEARCH-PQC-NOTES:BEGIN:v1` — `rust/defmi-avalanche-vm/src/research_pqc_notes/wire.rs:19`
- `QOMM:DEFMI:RESEARCH-PQC-NOTES:CHUNK:v1` — `rust/defmi-avalanche-vm/src/research_pqc_notes/wire.rs:20`
- `QOMM:DEFMI:RESEARCH-PQC-NOTES:COMMIT:v1` — `rust/defmi-avalanche-vm/src/research_pqc_notes/wire.rs:21`
- `QOMM:DEFMI:RESEARCH-PQC-NOTES:NOTE:v1` — `rust/defmi-avalanche-vm/src/research_pqc_notes/ledger.rs:20`
- `QOMM:DEFMI:RESEARCH-PQC-NOTES:STATE:v1` — `rust/defmi-avalanche-vm/src/research_pqc_notes/ledger.rs:19`
- `QOMM:DEFMI:RESERVATION-ESCROW:v1` — `rust/defmi/src/facility/mod.rs:48`
- `QOMM:DEFMI:RESERVE-ESCROW:v1` — `rust/defmi/src/product.rs:48`
- `QOMM:DEFMI:RESOLUTION:v1` — `rust/defmi/src/credit.rs:569`
- `QOMM:DEFMI:RESTORE-AUTHORIZATION:v1` — `rust/defmi-avalanche-vm/src/recovery.rs:21`
- `QOMM:DEFMI:SETTLEMENT-VERIFIER-KEY:v1` — `rust/defmi/src/settlement_verifier.rs:17`
- `QOMM:DEFMI:SETTLEMENT-VERIFIER:v2` — `rust/defmi/src/settlement_verifier.rs:11`
- `QOMM:DEFMI:SETTLEMENT:v1` — `rust/defmi/src/facility/mod.rs:53`
- `QOMM:DEFMI:STANDING-MANDATE-CONTROL:v1` — `rust/defmi/src/participant/mod.rs:30`
- `QOMM:DEFMI:STANDING-MANDATE:v1` — `rust/defmi/src/participant/mod.rs:29`
- `QOMM:DEFMI:STANDING-NOTE-POOL-ALLOCATION:v2` — `rust/defmi/src/note_chain/mod.rs:49`
- `QOMM:DEFMI:STANDING-NOTE-POOL:v1` — `rust/defmi/src/note_chain/mod.rs:48`
- `QOMM:DEFMI:STANDING-POOL-PRODUCT-SETTLEMENT:v1` — `rust/defmi/src/note_chain/mod.rs:54`
- `QOMM:DEFMI:STATE:v3` — `rust/defmi-avalanche-vm/src/state/mod.rs:29`, `rust/defmi/src/facility/mod.rs:60`
- `QOMM:DEFMI:TRANSFER-PROOF:v1` — `rust/defmi/src/ledger.rs:529`
- `QOMM:PERSISTED-STATE:CHUNK:v1` — `rust/defmi-avalanche-vm/src/state_store/mod.rs:37`
- `QOMM:PERSISTED-STATE:PAYLOAD:v1` — `rust/defmi-avalanche-vm/src/state_store/mod.rs:36`
- `QOMM:PERSISTED-STATE:STATE:v1` — `rust/defmi-avalanche-vm/src/state_store/mod.rs:35`
- `QOMM:STATE-SYNC:LEAF:v1` — `rust/defmi-avalanche-vm/src/state_sync.rs:19`
- `QOMM:STATE-SYNC:NODE:v1` — `rust/defmi-avalanche-vm/src/state_sync.rs:20`
- `QOMM:STATE-SYNC:SNAPSHOT:v1` — `rust/defmi-avalanche-vm/src/state_sync.rs:21`
- `QOMMBLK1` — `rust/defmi-avalanche-vm/src/block.rs:3`
- `QOMMGEN1` — `rust/defmi-avalanche-vm/src/genesis.rs:313`
- `QOMMGEN2` — `rust/defmi-avalanche-vm/src/genesis.rs:8`, `rust/defmi-avalanche-vm/src/genesis.rs:310`
- `QOMMGEN3` — `rust/defmi-avalanche-vm/src/genesis.rs:9`, `rust/defmi-avalanche-vm/src/genesis.rs:349`
- `QOMMNSP2` — `rust/defmi/src/notes/mod.rs:243`
- `QOMMPSM1` — `rust/defmi-avalanche-vm/src/state_store/mod.rs:30`
- `QOMMSNP1` — `rust/defmi-avalanche-vm/src/state_sync.rs:15`
- `QOMMSSD1` — `rust/defmi-avalanche-vm/src/state_sync.rs:17`
- `QOMMSSM1` — `rust/defmi-avalanche-vm/src/state_sync.rs:14`
- `QOMMSSR1` — `rust/defmi-avalanche-vm/src/state_sync.rs:16`
- `ZKPI:DEFMI:APPLICATION-EXECUTION:v1` — `rust/zkpi-defmi-sdk/src/execution.rs:8`
- `ZKPI:DEFMI:APPLICATION-FINALITY:v1` — `rust/zkpi-defmi-sdk/src/finality.rs:6`
- `ZKPI:DEFMI:APPLICATION-MANIFEST:v1` — `rust/zkpi-defmi-sdk/src/application.rs:5`
- `ZKPI:DEFMI:APPLICATION-RESERVATION-DIGEST:v2` — `rust/zkpi-defmi-sdk/src/reservation/mod.rs:27`
- `ZKPI:DEFMI:APPLICATION-RESERVATION-PERMIT:v3` — `rust/zkpi-defmi-sdk/src/reservation/mod.rs:26`
- `ZKPI:DEFMI:APPLICATION-SCHEMA:v1` — `rust/zkpi-defmi-sdk/src/application.rs:6`
- `ZKPI:DEFMI:CANONICAL-READBACK:v1` — `rust/zkpi-defmi-sdk/src/finality.rs:7`
- `ZKPI:DEFMI:PRIVATE-ORDER-AUTHORIZATION:v1` — `rust/zkpi-defmi-sdk/src/reservation/mod.rs:553`
- `ZKPI:DEFMI:RESERVATION-ADMISSION:v2` — `rust/zkpi-defmi-sdk/src/admission.rs:21`
- `ZKPI:DEFMI:RESERVATION-PRIVATE-TAG:v1` — `rust/zkpi-defmi-sdk/src/admission.rs:22`

### `qomm` (118 tags)

- `QOMM:CORPORATE-QUEUED-RFQ:v1` — `rust/qomm-demo/src/distributed_mpc/wire.rs:632`
- `QOMM:DEFMI:ENTITY-SIGNATURE:v1` — `rust/qomm-demo/src/participant_node/signing.rs:30`
- `QOMM:DEMO:ADMISSION-BATCH:OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/settle.rs:482`
- `QOMM:DEMO:ADMISSION-BATCH:v1` — `rust/qomm-demo/src/defmi_bootstrap/settle.rs:474`
- `QOMM:DEMO:ADMISSION-COMMITTEE:OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/settle.rs:449`
- `QOMM:DEMO:ALLOCATION-NOTE:EPHEMERAL:v1` — `rust/qomm-demo/src/distributed_mpc/wire.rs:560`
- `QOMM:DEMO:ALLOCATION-NOTE:ONE-TIME:v1` — `rust/qomm-demo/src/distributed_mpc/wire.rs:558`
- `QOMM:DEMO:ASSET-TERMS:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:245`, `rust/qomm-demo/src/defmi_bootstrap/maker.rs:482`
- `QOMM:DEMO:CASH-ASSET:v1` — `rust/qomm-demo/src/asset_ids.rs:19`
- `QOMM:DEMO:COVER-ADMISSION-CLAIM:v1` — `rust/qomm-demo/src/distributed_mpc/engine.rs:670`
- `QOMM:DEMO:CSD-ISSUANCE-EVIDENCE:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:927`
- `QOMM:DEMO:CSD-ISSUER-KEY:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:249`, `rust/qomm-demo/src/defmi_bootstrap/maker.rs:487`
- `QOMM:DEMO:CSD-ISSUER:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:254`, `rust/qomm-demo/src/defmi_bootstrap/maker.rs:493`
- `QOMM:DEMO:CSD-OPERATOR:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:257`, `rust/qomm-demo/src/defmi_bootstrap/maker.rs:499`
- `QOMM:DEMO:CSD-POLICY:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:263`, `rust/qomm-demo/src/defmi_bootstrap/maker.rs:506`
- `QOMM:DEMO:DEFMI-STATE:v1` — `rust/qomm-demo/src/room/setup.rs:592`
- `QOMM:DEMO:DELEGATED-TAKER-RESERVATION:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:219`
- `QOMM:DEMO:DISTRIBUTED-MPC-ROUND:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:690`
- `QOMM:DEMO:EXPIRY-REFUND-BLINDING:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:191`
- `QOMM:DEMO:EXPIRY-REFUND-PROOF-RNG:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:202`
- `QOMM:DEMO:FIXED-SLOT-ORDER:v1` — `rust/qomm-demo/src/distributed_mpc/engine.rs:678`
- `QOMM:DEMO:FROST-COMMITTEE:v1` — `rust/qomm-demo/src/distributed_mpc/engine.rs:174`, `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:783`
- `QOMM:DEMO:JOINT-SETTLEMENT-RESERVE:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1717`
- `QOMM:DEMO:KYB-CONTEXT:v1` — `rust/qomm-demo/src/defmi_bootstrap/bootstrap.rs:76`
- `QOMM:DEMO:KYB-SCOPE:v1` — `rust/qomm-demo/src/defmi_bootstrap/bootstrap.rs:74`
- `QOMM:DEMO:MAKER-CONSUME-OP:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1909`
- `QOMM:DEMO:MAKER-DECOY-BLINDING:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:539`
- `QOMM:DEMO:MAKER-DECOY-SPEND:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:847`
- `QOMM:DEMO:MAKER-DECOY-VIEW:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:846`
- `QOMM:DEMO:MAKER-FACILITY-BLINDING-DOMAIN:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:389`
- `QOMM:DEMO:MAKER-FACILITY-BLINDING:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:406`
- `QOMM:DEMO:MAKER-FACILITY-CAP:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:395`
- `QOMM:DEMO:MAKER-FACILITY-GRANT-PROOF:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:801`
- `QOMM:DEMO:MAKER-FACILITY-NONCE:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:806`
- `QOMM:DEMO:MAKER-FACILITY-OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:781`
- `QOMM:DEMO:MAKER-FACILITY:v2` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:201`
- `QOMM:DEMO:MAKER-GUARANTOR-KEY:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:705`
- `QOMM:DEMO:MAKER-GUARANTOR:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:712`
- `QOMM:DEMO:MAKER-NOTE-NONCE:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:919`
- `QOMM:DEMO:MAKER-NOTE-OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:917`
- `QOMM:DEMO:MAKER-NOTE-RNG:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:866`
- `QOMM:DEMO:MAKER-RESERVE:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:234`
- `QOMM:DEMO:MAKER-RISK-POLICY:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:727`
- `QOMM:DEMO:MARKET-EPOCH:v4` — `rust/qomm-demo/src/defmi_bootstrap/settle.rs:359`
- `QOMM:DEMO:MPC-SERVICE:OPERATION:v2` — `rust/qomm-demo/src/defmi_bootstrap/bootstrap.rs:161`
- `QOMM:DEMO:MPC-SERVICE:v2` — `rust/qomm-demo/src/defmi_bootstrap/bootstrap.rs:47`
- `QOMM:DEMO:NO-FILL-REFUND-BLINDING:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:601`
- `QOMM:DEMO:NO-FILL-REFUND-PROOF-RNG:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:612`
- `QOMM:DEMO:NOTE-CONSOLIDATION-INSTRUCTION:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:459`
- `QOMM:DEMO:NOTE-CONSOLIDATION-MARKET:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:464`
- `QOMM:DEMO:NOTE-CONSOLIDATION-NULLIFIER:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:453`
- `QOMM:DEMO:NOTE-CONSOLIDATION-OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:447`
- `QOMM:DEMO:NOTE-CONSOLIDATION-PROOF:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:469`
- `QOMM:DEMO:NOTE-CONSOLIDATION-SPEND:v1` — `rust/qomm-demo/src/participant_client/ops.rs:674`, `rust/qomm-demo/src/participant_node/signing.rs:568`
- `QOMM:DEMO:NOTE-EXPIRY-RELEASE:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:196`
- `QOMM:DEMO:NOTE-NO-FILL-RELEASE:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:606`
- `QOMM:DEMO:NOTE-RESERVATION-ADDRESS:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:109`, `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:523`, `rust/qomm-demo/src/participant_node/signing.rs:765`
- `QOMM:DEMO:NOTE-RESERVATION-SPEND:v1` — `rust/qomm-demo/src/participant_client/ops.rs:803`, `rust/qomm-demo/src/participant_node/signing.rs:787`
- `QOMM:DEMO:PARTICIPANT-HANDLE:v1` — `rust/qomm-demo/src/distributed_mpc/helpers.rs:333`, `rust/qomm-demo/src/participant_client/mod.rs:302`, `rust/qomm-demo/src/participant_node/http.rs:304`
- `QOMM:DEMO:PRETRADE-AUTHORITY:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1671`
- `QOMM:DEMO:PRODUCT-SETTLEMENT-OP:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1863`
- `QOMM:DEMO:REFERENCE-MARKET:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1227`
- `QOMM:DEMO:REGISTERED-MAKER-POLICY:v1` — `rust/qomm-demo/src/distributed_mpc/engine.rs:379`
- `QOMM:DEMO:RFQ-NULLIFIER:v1` — `rust/qomm-demo/src/distributed_mpc/engine.rs:591`
- `QOMM:DEMO:SERVICE-BINDING:v2` — `rust/qomm-demo/src/defmi_bootstrap/bootstrap.rs:290`
- `QOMM:DEMO:STANDING-POOL-ADDRESS:v1` — `rust/qomm-demo/src/participant_node/signing.rs:355`
- `QOMM:DEMO:STANDING-POOL-ALLOCATION-OP:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1476`
- `QOMM:DEMO:STANDING-POOL-CREDIT-RELATION:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1504`
- `QOMM:DEMO:STANDING-POOL-HOLD:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1469`
- `QOMM:DEMO:STANDING-POOL-OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:604`
- `QOMM:DEMO:STANDING-POOL-SPEND:v1` — `rust/qomm-demo/src/participant_client/ops.rs:536`, `rust/qomm-demo/src/participant_node/signing.rs:372`
- `QOMM:DEMO:TAKER-CLAIM-MATERIALIZATION:v1` — `rust/qomm-demo/src/participant_node/portfolio.rs:936`
- `QOMM:DEMO:TAKER-CONSUME-OP:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:1919`
- `QOMM:DEMO:TAKER-DECOY-BLINDING:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:291`
- `QOMM:DEMO:TAKER-EXPIRY-ASSET-LINK:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:279`
- `QOMM:DEMO:TAKER-EXPIRY-CREDIT-RELATION:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:262`
- `QOMM:DEMO:TAKER-EXPIRY-RELEASE-NULLIFIER:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:273`
- `QOMM:DEMO:TAKER-EXPIRY-RELEASE-OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:234`
- `QOMM:DEMO:TAKER-EXPIRY-RELEASE:v1` — `rust/qomm-demo/src/defmi_bootstrap/maker.rs:186`
- `QOMM:DEMO:TAKER-FACILITY-CAP-BLINDING:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:572`, `rust/qomm-demo/src/defmi_bootstrap/maker.rs:93`, `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:504` (+1)
- `QOMM:DEMO:TAKER-FACILITY-GRANT-PROOF:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:614`
- `QOMM:DEMO:TAKER-FACILITY-NONCE:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:619`
- `QOMM:DEMO:TAKER-FACILITY-OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:594`
- `QOMM:DEMO:TAKER-FACILITY:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:522`, `rust/qomm-demo/src/defmi_bootstrap/maker.rs:54`, `rust/qomm-demo/src/participant_node/portfolio.rs:551`
- `QOMM:DEMO:TAKER-GUARANTOR-KEY:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:528`
- `QOMM:DEMO:TAKER-GUARANTOR:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:535`
- `QOMM:DEMO:TAKER-HOLD-OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:161`, `rust/qomm-demo/src/participant_node/portfolio.rs:758`
- `QOMM:DEMO:TAKER-NO-FILL-ASSET-LINK:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:699`
- `QOMM:DEMO:TAKER-NO-FILL-CREDIT-RELATION:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:674`
- `QOMM:DEMO:TAKER-NO-FILL-RELEASE-NULLIFIER:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:693`
- `QOMM:DEMO:TAKER-NO-FILL-RELEASE-OP:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:645`
- `QOMM:DEMO:TAKER-NO-FILL-TYPED-EVIDENCE:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:689`
- `QOMM:DEMO:TAKER-OPENING-BLINDING:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:278`
- `QOMM:DEMO:TAKER-OPENING-FUNDING:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:269`
- `QOMM:DEMO:TAKER-RESERVE-MAKER-PLACEHOLDER:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:300`
- `QOMM:DEMO:TAKER-RESERVE-QUOTE-KEY:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:254`
- `QOMM:DEMO:TAKER-RESERVE-ZKPI-NONCE:v1` — `rust/qomm-demo/src/defmi_bootstrap/reserve.rs:250`
- `QOMM:DEMO:TAKER-RESERVE:v1` — `rust/qomm-demo/src/distributed_mpc/engine.rs:628`
- `QOMM:DEMO:TAKER-RISK-POLICY:v1` — `rust/qomm-demo/src/defmi_bootstrap/funding.rs:547`
- `QOMM:DEMO:TRADED-ASSET:v1` — `rust/qomm-demo/src/asset_ids.rs:11`
- `QOMM:KYB:APPEAL:v1` — `rust/qomm-transport/src/kyb_lifecycle.rs:568`
- `QOMM:KYB:CONTROL-GROUP:v1` — `rust/qomm-transport/src/kyb_lifecycle.rs:292`
- `QOMM:KYB:LIFECYCLE-EVENT:v2` — `rust/qomm-transport/src/kyb_lifecycle.rs:32`
- `QOMM:KYB:LIFECYCLE-STATE:v2` — `rust/qomm-transport/src/kyb_lifecycle.rs:31`
- `QOMM:LIQUIDITY:v1` — `rust/qomm-proofs/src/liquidity.rs:25`
- `QOMM:MAKER-AUTHORITY-SET:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:443`
- `QOMM:MAKER:PARTICIPANT-DERIVED-VALUE:v1` — `rust/qomm-demo/src/distributed_mpc/wire.rs:531`
- `QOMM:MAKER:POLICY-BLINDING-DOMAIN:v1` — `rust/qomm-demo/src/distributed_mpc/quote_impl.rs:156`
- `QOMM:MAKER:POLICY-MANDATE:v2` — `rust/qomm-demo/src/participant_node/mod.rs:57`
- `QOMM:MPC:EXECUTION-INPUT:v1` — `rust/qomm-demo/src/distributed_mpc/helpers.rs:513`
- `QOMM:PARTICIPANT:POLICY-SIGNATURE:v1` — `rust/qomm-demo/src/participant_node/signing.rs:84`
- `QOMM:PQC-LIQUIDITY-AUDIT:v1` — `rust/qomm-proofs/src/pqc.rs:15`
- `QOMM:PQC-QUOTE-FILL:v1` — `rust/qomm-proofs/src/pqc.rs:16`
- `QOMM:TAKER:EXECUTION-MANDATE:v2` — `rust/qomm-demo/src/participant_node/mod.rs:58`
- `QOMM:TRANSPORT:SHARE:v2` — `rust/qomm-transport/src/roles.rs:204`
- `QOMM:WAN:AUTHORITY-RESPONSE:v1` — `rust/qomm-transport/src/wan_deployment/mod.rs:61`
- `QOMMKYB1` — `rust/qomm-transport/src/kyb_lifecycle.rs:171`
- `QOMMKYB2` — `rust/qomm-transport/src/kyb_lifecycle.rs:30`

### `oclob` (129 tags)

- `OCLOB:ADMISSION-AND-COLLABORATIVE-DVP-PROOF:v1` — `rust/oclob-settlement/src/settle.rs:250`
- `OCLOB:ADMISSION-AND-DVP-PROOF:v1` — `rust/oclob-settlement/src/settle.rs:116`
- `OCLOB:APPLICATION-KEY-FINGERPRINT:v2` — `rust/oclob-core/src/application_crypto.rs:31`
- `OCLOB:CANCELLATION-COMMITMENT:v2` — `rust/oclob-core/src/lib.rs:22`
- `OCLOB:CANCELLATION-STATEMENT:v2` — `rust/oclob-proofs/src/lib.rs:21`
- `OCLOB:CANCELLATION:v2` — `rust/oclob-core/src/lib.rs:21`
- `OCLOB:CAPABILITY-KEY-SHARE-CLEAR:v2` — `rust/oclob-edge/src/lib.rs:55`
- `OCLOB:CAPABILITY-KEY-SHARE-DIGEST:v2` — `rust/oclob-edge/src/lib.rs:53`
- `OCLOB:CAPABILITY-KEY-SHARE-ENVELOPE:v2` — `rust/oclob-edge/src/lib.rs:54`
- `OCLOB:CAPABILITY-KEY-SHARE-SIGNATURE:v2` — `rust/oclob-edge/src/lib.rs:52`
- `OCLOB:CASH-RAIL` — `rust/oclob-settlement/src/settle.rs:529`, `rust/oclob-settlement/src/settle.rs:895`
- `OCLOB:CLAIM-AUTHORIZATION-RECORD:v1` — `rust/oclob-node/src/corporate_journal/mod.rs:304`
- `OCLOB:COLLABORATIVE-FILL:v1` — `rust/oclob-node/src/proof_network.rs:29`, `rust/oclob-settlement/src/collaborative/mod.rs:285`
- `OCLOB:CORPORATE-AUTHORIZATION:v1` — `rust/oclob-node/src/corporate_authorization.rs:114`
- `OCLOB:CORPORATE-EXPIRY:v1` — `rust/oclob-node/src/corporate_expiry.rs:158`
- `OCLOB:CORPORATE-INPUT:v1` — `rust/oclob-node/src/corporate_journal/journal.rs:141`
- `OCLOB:DEFMI-ATOMIC-BATCH:v1` — `rust/oclob-settlement/src/helpers.rs:237`
- `OCLOB:DEFMI-BLOCK:v1` — `rust/oclob-settlement/src/settle.rs:507`, `rust/oclob-settlement/src/settle.rs:873`
- `OCLOB:DEFMI-CANONICAL-STATE:v1` — `rust/oclob-settlement/src/helpers.rs:180`
- `OCLOB:DEFMI-RESERVATION-RECEIPT:v1` — `rust/oclob-settlement/src/helpers.rs:204`
- `OCLOB:DEFMI-RESERVATIONS:v3` — `rust/oclob-settlement/src/reservation.rs:528`
- `OCLOB:DEFMI-RESOURCE:v1` — `rust/oclob-settlement/src/helpers.rs:273`
- `OCLOB:DEFMI:ACCOUNT-OPENING:v1` — `rust/oclob-settlement/src/avalanche.rs:233`
- `OCLOB:DEFMI:ACCOUNT:RESERVATION-STATE:v1` — `rust/oclob-settlement/src/helpers.rs:49`
- `OCLOB:DEFMI:ADMISSION-RESERVATION-PROOF:v1` — `rust/oclob-settlement/src/settle.rs:67`, `rust/oclob-settlement/src/settle.rs:199`
- `OCLOB:DEFMI:ASSET:CASH:v1` — `rust/oclob-settlement/src/helpers.rs:24`
- `OCLOB:DEFMI:ASSET:RESERVATION-STATE:v1` — `rust/oclob-settlement/src/helpers.rs:40`
- `OCLOB:DEFMI:ASSET:SECURITIES:v1` — `rust/oclob-settlement/src/helpers.rs:31`
- `OCLOB:DEFMI:CANONICAL-BINDING:v1` — `rust/oclob-settlement/src/helpers.rs:106`
- `OCLOB:DEFMI:CANONICAL-OPERATION:v1` — `rust/oclob-settlement/src/types.rs:477`
- `OCLOB:DEFMI:CASH-TERMS:v1` — `rust/oclob-settlement/src/avalanche.rs:194`
- `OCLOB:DEFMI:RESERVATION-CODE:v1` — `rust/oclob-settlement/src/avalanche.rs:208`
- `OCLOB:DEFMI:RESERVATION-HANDLE:v1` — `rust/oclob-settlement/src/engine.rs:515`
- `OCLOB:DEFMI:RESERVATION-PROOF:v1` — `rust/oclob-settlement/src/engine.rs:420`
- `OCLOB:DEFMI:RESERVATION-STATE-TERMS:v1` — `rust/oclob-settlement/src/avalanche.rs:214`
- `OCLOB:DEFMI:SECURITIES-TERMS:v1` — `rust/oclob-settlement/src/avalanche.rs:201`
- `OCLOB:DEFMI:SETTLEMENT-NULLIFIER:v1` — `rust/oclob-settlement/src/types.rs:486`
- `OCLOB:DEFMI:SETTLEMENT-OPERATION:v1` — `rust/oclob-settlement/src/avalanche.rs:513`, `rust/oclob-settlement/src/avalanche.rs:514`
- `OCLOB:DEKYX:ACTION:SUBMIT-ORDER:v1` — `rust/oclob-dekyx/src/lib.rs:355`
- `OCLOB:DEKYX:AUDIENCE:v1` — `rust/oclob-dekyx/src/lib.rs:354`
- `OCLOB:DEKYX:POLICY:v1` — `rust/oclob-dekyx/src/lib.rs:349`
- `OCLOB:DEKYX:QUALIFICATION:v1` — `rust/oclob-dekyx/src/lib.rs:352`
- `OCLOB:DEKYX:SCOPE:v1` — `rust/oclob-dekyx/src/lib.rs:348`
- `OCLOB:DEMO:CREDENTIAL:v1` — `rust/oclob-dekyx/src/lib.rs:206`
- `OCLOB:DEMO:ISSUER-ID:v1` — `rust/oclob-dekyx/src/lib.rs:335`
- `OCLOB:DEMO:ISSUER-NAMESPACE:v1` — `rust/oclob-dekyx/src/lib.rs:343`
- `OCLOB:DEMO:PRIVATE-CONTROL:v1` — `rust/oclob-demo/src/server.rs:601`
- `OCLOB:DISTRIBUTED-PARTY-RECEIPT:v2` — `rust/oclob-node/src/executor.rs:27`
- `OCLOB:DISTRIBUTED-ROUND-PLAN:v2` — `rust/oclob-node/src/executor.rs:26`
- `OCLOB:DVP-PROOF-BATCH:v1` — `rust/oclob-settlement/src/engine.rs:609`, `rust/oclob-settlement/src/engine.rs:673`
- `OCLOB:EDGE-ADMISSION-RECEIPT:v3` — `rust/oclob-node/src/edge_client.rs:637`
- `OCLOB:EDGE-MANIFEST-SIGNATURE:v2` — `rust/oclob-edge/src/lib.rs:46`
- `OCLOB:EDGE-MANIFEST:v2` — `rust/oclob-edge/src/lib.rs:45`
- `OCLOB:EDGE-SHARE-CLEAR:v2` — `rust/oclob-edge/src/lib.rs:49`
- `OCLOB:EDGE-SHARE-ENVELOPE:v2` — `rust/oclob-edge/src/lib.rs:48`
- `OCLOB:EDGE-SHARE-SIGNATURE:v2` — `rust/oclob-edge/src/lib.rs:47`
- `OCLOB:ELIGIBILITY-CUSTODY:v1` — `rust/oclob-dekyx/src/lib.rs:155`, `rust/oclob-dekyx/src/lib.rs:244`
- `OCLOB:EXPIRY-COMMITMENT:v2` — `rust/oclob-core/src/lib.rs:23`
- `OCLOB:EXPIRY-STATEMENT:v2` — `rust/oclob-proofs/src/lib.rs:22`
- `OCLOB:HYBRID-NODE-KEY:v2` — `rust/oclob-edge/src/types.rs:349`
- `OCLOB:MARKET-INGRESS-DIGEST:v2` — `rust/oclob-node/src/market_network.rs:180`
- `OCLOB:MARKET-INGRESS:v2` — `rust/oclob-node/src/market_network.rs:149`
- `OCLOB:MARKET-JOURNAL:v1` — `rust/oclob-node/src/market_journal.rs:131`
- `OCLOB:MARKET-LIFECYCLE-INGRESS:v1` — `rust/oclob-node/src/market_network.rs:109`
- `OCLOB:MARKET-LIFECYCLE-INGRESS:v2` — `rust/oclob-node/src/market_network.rs:132`
- `OCLOB:MP-SPDZ-ARTIFACT:v2` — `rust/oclob-node/src/executor.rs:28`
- `OCLOB:MPC-PUBLIC-OUTPUT:v1` — `rust/oclob-mpc/src/lib.rs:752`
- `OCLOB:MPC-PUBLIC-OUTPUT:v2` — `rust/oclob-mpc/src/lib.rs:750`
- `OCLOB:NATIVE-CLAIM-AUTHORIZATION-ISSUE-VIEW:v1` — `rust/oclob-settlement/src/native/mod.rs:294`
- `OCLOB:NATIVE-CLAIM-AUTHORIZATIONS:v1` — `rust/oclob-settlement/src/native/mod.rs:374`
- `OCLOB:NATIVE-DISPATCH-KEY:v1` — `rust/oclob-node/src/corporate_dispatch.rs:93`
- `OCLOB:NATIVE-EXECUTED-RESERVES:v2` — `rust/oclob-settlement/src/native/mod.rs:80`
- `OCLOB:NATIVE-JOURNAL-CONTEXT:v1` — `rust/oclob-node/src/corporate_journal/journal.rs:115`
- `OCLOB:NATIVE-LIFECYCLE:v2` — `rust/oclob-node/src/native_lifecycle.rs:97`
- `OCLOB:NATIVE-LIFECYCLE:v2:fixture` — `rust/oclob-core/src/application_crypto.rs:211`
- `OCLOB:NATIVE-NOTE-FILL:v1` — `rust/oclob-settlement/src/native/verifier.rs:356`
- `OCLOB:NATIVE-ROUND-FINALITY:v1` — `rust/oclob-node/src/native_finality.rs:283`
- `OCLOB:NATIVE:CLAIM-REDEEM:v1` — `rust/oclob-node/src/native_wallet.rs:65`
- `OCLOB:NODE-ADMISSION-RECEIPT:v2` — `rust/oclob-node/src/network/mod.rs:38`
- `OCLOB:NODE-CAPABILITY-RELEASE:v2` — `rust/oclob-node/src/network/mod.rs:39`
- `OCLOB:NODE-PRIVATE-STATE-RECEIPT:v2` — `rust/oclob-node/src/network/mod.rs:40`
- `OCLOB:NODE-ROUND:v1` — `rust/oclob-node/src/lib.rs:560`
- `OCLOB:OPTIMISTIC:NATIVE-RECEIPT:v1` — `rust/oclob-settlement/src/avalanche/optimistic.rs:213`
- `OCLOB:ORDER-AUTHORITY:v2` — `rust/oclob-core/src/lib.rs:17`
- `OCLOB:ORDER-AUTHORITY:v2:fixture` — `rust/oclob-core/src/application_crypto.rs:206`
- `OCLOB:ORDER-CERTIFICATE:v2` — `rust/oclob-ordering/src/lib.rs:13`
- `OCLOB:ORDER-COMMITMENT:v2` — `rust/oclob-core/src/lib.rs:16`
- `OCLOB:ORDER-CONTROL:v2` — `rust/oclob-core/src/lib.rs:20`
- `OCLOB:ORDER-VOTE:v2` — `rust/oclob-ordering/src/lib.rs:12`
- `OCLOB:PQC-FILL-MESH-SESSION:v1` — `rust/oclob-node/src/pqc_producer.rs:48`
- `OCLOB:PQC-FILL-OPERATION-ID:v1` — `rust/oclob-node/src/pqc_producer.rs:47`
- `OCLOB:PQC-MARKET-ID:v1` — `rust/oclob-node/src/pqc_settlement.rs:55`
- `OCLOB:PQC-MATCH-ID:v1` — `rust/oclob-node/src/pqc_settlement.rs:68`
- `OCLOB:PQC-MATCH-SETTLEMENT-RELATION:v3` — `rust/oclob-node/src/pqc_settlement.rs:40`
- `OCLOB:PQC-SETTLED-ROUND:v1` — `rust/oclob-node/src/pqc_rpc.rs:524`
- `OCLOB:PQC-SETTLEMENT:v3` — `rust/oclob-node/src/pqc_settlement.rs:38`
- `OCLOB:PREAUTHORIZED-SETTLEMENT:v2` — `rust/oclob-edge/src/lib.rs:58`
- `OCLOB:PRIVATE-BOOK-PARENTS:v1` — `rust/oclob-node/src/store_rounds.rs:504`
- `OCLOB:PRIVATE-BOOK:v2` — `rust/oclob-core/src/lib.rs:18`
- `OCLOB:PROOF-SLOT-METADATA:v2` — `rust/oclob-node/src/executor.rs:29`
- `OCLOB:PUBLIC-BOOK:v2` — `rust/oclob-core/src/lib.rs:19`
- `OCLOB:PUBLIC-DEPTH-ATTESTATION:v2` — `rust/oclob-node/src/public_depth.rs:76`
- `OCLOB:PUBLIC-FILL:v2` — `rust/oclob-proofs/src/lib.rs:19`
- `OCLOB:PUBLIC-PRICE-LEVELS:v1` — `rust/oclob-mpc/src/lib.rs:768`
- `OCLOB:RESERVATION-AUTHORITY:v3` — `rust/oclob-edge/src/lib.rs:59`
- `OCLOB:RESERVATION-RELEASE-BATCH:v1` — `rust/oclob-settlement/src/engine.rs:252`
- `OCLOB:SECURITIES-RAIL` — `rust/oclob-settlement/src/settle.rs:523`, `rust/oclob-settlement/src/settle.rs:889`
- `OCLOB:SETTLEMENT-CAPABILITY-CLEAR:v2` — `rust/oclob-edge/src/lib.rs:57`
- `OCLOB:SETTLEMENT-CAPABILITY-COMMITMENT:v2` — `rust/oclob-edge/src/lib.rs:50`
- `OCLOB:SETTLEMENT-CAPABILITY-SIGNATURE:v2` — `rust/oclob-edge/src/lib.rs:51`
- `OCLOB:SETTLEMENT-KEY-DIGEST:v2` — `rust/oclob-edge/src/lib.rs:60`
- `OCLOB:SETTLEMENT-KEY-SHARE-COMMIT:v2` — `rust/oclob-edge/src/lib.rs:61`
- `OCLOB:SIGNED-TAKER-LIMIT:v1` — `rust/oclob-node/src/market_runtime.rs:629`
- `OCLOB:THRESHOLD-SETTLEMENT-CAPABILITY:v2` — `rust/oclob-edge/src/lib.rs:56`
- `OCLOB:TRANSITION-COMMITTEE:v2` — `rust/oclob-proofs/src/lib.rs:20`
- `OCLOB:TRANSITION-STATEMENT:v3` — `rust/oclob-proofs/src/lib.rs:18`
- `OCLOB:ZKPI-ADMISSION-AND-DVP:v1` — `rust/oclob-settlement/src/settle.rs:108`
- `OCLOB:ZKPI-ADMISSION-AND-DVP:v2` — `rust/oclob-settlement/src/settle.rs:242`
- `OCLOB:ZKPI-BATCH:v1` — `rust/oclob-settlement/src/engine.rs:605`, `rust/oclob-settlement/src/engine.rs:669`
- `OCLOB:ZKPI-NONCE:v2` — `rust/oclob-settlement/src/settle.rs:699`
- `OCLOB:ZKPI:RESERVATION-NONCE:v1` — `rust/oclob-settlement/src/engine.rs:520`
- `OCLOB:ZKPI:RESERVATION-RANGES:v1` — `rust/oclob-settlement/src/engine.rs:560`
- `OCLOB:optimistic:transition-input:v1` — `rust/oclob-proofs/src/optimistic.rs:221`
- `OCLOB:optimistic:transition-verifier:v1` — `rust/oclob-proofs/src/optimistic.rs:27`
- `OCLOBN01` — `rust/oclob-node/src/lib.rs:59`
- `OCLOBOR2` — `rust/oclob-core/src/lib.rs:24`
- `OCLOBRQ2` — `rust/oclob-node/src/network/mod.rs:36`
- `OCLOBRS2` — `rust/oclob-node/src/network/mod.rs:37`
- `ZKFMI:SALTED-COMMITMENT:SHA512:v1` — `rust/oclob-node/src/pqc_settlement.rs:39`

### `aethel` (94 tags)

- `AETHEL-DECCP:ACTION:ADMISSION:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:37`
- `AETHEL-DECCP:ADMISSION-REQUEST:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:38`
- `AETHEL-DECCP:CCP-CAPITAL-LOCK:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:39`
- `AETHEL-DECCP:CLEARING-BOOK:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:34`
- `AETHEL-DECCP:CLEARING-MEMBERSHIP-AUDIENCE:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:36`
- `AETHEL-DECCP:CLEARING-MEMBERSHIP-SCOPE:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:35`
- `AETHEL-DECCP:DEFAULT-FUND-LOCK:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:40`
- `AETHEL-DECCP:FACILITY-STATE:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:41`
- `AETHEL-DECCP:FACILITY-TRANSITION:v1` — `crates/aethel-defmi-host/src/execution/deccp.rs:42`
- `AETHEL:BOOK:v2` — `crates/aethel-core/src/book/mod.rs:22`
- `AETHEL:CASH-OWNER-CONSENT:v1` — `crates/aethel-defmi-host/src/collateral.rs:81`
- `AETHEL:CIRCULATION-REQUEST:v1` — `crates/aethel-distribution/src/lib.rs:26`
- `AETHEL:CLAIM-LIMIT-PRODUCT:v1` — `crates/aethel-defmi-host/src/onchain_servicing/claim_limit.rs:48`
- `AETHEL:CLEARING-CASH-LOCK:v1` — `crates/aethel-defmi-host/src/collateral.rs:154`
- `AETHEL:CLEARING-CASH-SPEND:v1` — `crates/aethel-defmi-host/src/collateral.rs:159`
- `AETHEL:COLLECTION-TERMS:v1` — `crates/aethel-defmi-host/src/onchain_servicing.rs:83`
- `AETHEL:CREDENTIAL-ISSUER:v1` — `crates/aethel-dekyx/src/credential.rs:14`
- `AETHEL:CREDENTIAL-STATUS:v1` — `crates/aethel-dekyx/src/credential.rs:15`
- `AETHEL:CREDIT-BACKING:v1` — `crates/aethel-defmi-host/src/rail.rs:135`
- `AETHEL:CREDIT-DECISION:v2` — `crates/aethel-provider-sdk/src/artifacts.rs:20`
- `AETHEL:CREDITOR-POSTED-RECEIPT:v1` — `crates/aethel-defmi-host/src/onchain_servicing.rs:143`
- `AETHEL:CREDITOR-RECEIPT-SOURCE:v1` — `crates/aethel-defmi-host/src/onchain_servicing.rs:609`
- `AETHEL:DEFAULT-ATTESTATION:v1` — `crates/aethel-provider-sdk/src/artifacts.rs:23`
- `AETHEL:DEFAULT-EVENT:v1` — `crates/aethel-servicing/src/lib.rs:34`
- `AETHEL:DEFAULT-REASON:v1` — `crates/aethel-servicing/src/lib.rs:35`
- `AETHEL:DEFMI:HOST:v1` — `crates/aethel-defmi-host/src/main.rs:6`
- `AETHEL:DEFMI:STREAM-PAYMENT-DELTA:v1` — `crates/aethel-defmi-host/src/incoming_payment.rs:33`
- `AETHEL:DISTRIBUTION-BOOK:v1` — `crates/aethel-distribution/src/lib.rs:31`
- `AETHEL:EXPIRED-FUNDING:v1` — `crates/aethel-defmi-host/src/collateral.rs:95`
- `AETHEL:FUNDING-QUOTE:v2` — `crates/aethel-provider-sdk/src/artifacts.rs:22`
- `AETHEL:GUARANTEE-CLAIM:v2` — `crates/aethel-core/src/receivable.rs:9`
- `AETHEL:GUARANTEE-COMMITMENT:v2` — `crates/aethel-provider-sdk/src/artifacts.rs:21`
- `AETHEL:GUARANTEE-FUNDING:v1` — `crates/aethel-defmi-host/src/collateral.rs:71`
- `AETHEL:GUARANTEE-RELEASE:v2` — `crates/aethel-provider-sdk/src/artifacts.rs:24`
- `AETHEL:GUARANTEED-RECEIVABLE-SUCCESSOR:v1` — `crates/aethel-defmi-host/src/collateral.rs:181`
- `AETHEL:ISSUANCE-AUTHORIZATION:v1` — `crates/aethel-tokenization/src/lib.rs:33`
- `AETHEL:NATIVE-GUARANTEE-DRAW:v1` — `crates/aethel-defmi-host/src/collateral.rs:121`
- `AETHEL:NATIVE-GUARANTEE-INTENT:v1` — `crates/aethel-defmi-host/src/collateral.rs:103`
- `AETHEL:OBLIGATION-WALLET:v1` — `crates/aethel-obligation-wallet/src/lib.rs:36`
- `AETHEL:OBLIGOR-PAYMENT:v1` — `crates/aethel-obligation-wallet/src/lib.rs:35`
- `AETHEL:ONCHAIN-COLLECTION-RANGE:v1` — `crates/aethel-defmi-host/src/onchain_servicing/proof.rs:84`
- `AETHEL:ONCHAIN-DEFAULT-REASON:v1` — `crates/aethel-defmi-host/src/onchain_servicing.rs:238`
- `AETHEL:ONCHAIN-SERVICING-COMMAND:v1` — `crates/aethel-defmi-host/src/onchain_servicing.rs:183`
- `AETHEL:ONCHAIN-SHORTFALL:v1` — `crates/aethel-defmi-host/src/onchain_servicing.rs:237`
- `AETHEL:PAYMENT-EVIDENCE:v1` — `crates/aethel-servicing/src/lib.rs:33`
- `AETHEL:PQC-CLAIM-GUARANTEE:v1` — `crates/aethel-defmi-host/src/execution/pqc.rs:166`
- `AETHEL:PQC-COLLECTION-RANGE:v1` — `crates/aethel-defmi-host/src/onchain_servicing/proof.rs:126`
- `AETHEL:PQC-CREDITOR-PAYMENT:v1` — `crates/aethel-defmi-host/src/onchain_servicing/pqc.rs:169`
- `AETHEL:PQC-FUND-GUARANTEE:v1` — `crates/aethel-defmi-host/src/execution/pqc.rs:59`
- `AETHEL:PQC-REFUND-GUARANTEE:v1` — `crates/aethel-defmi-host/src/execution/pqc.rs:226`
- `AETHEL:PQC-SERVICING-ACTION:v1` — `crates/aethel-defmi-host/src/execution/pqc.rs:103`
- `AETHEL:PQC-SERVICING:v1` — `crates/aethel-defmi-host/src/onchain_servicing/pqc.rs:73`
- `AETHEL:PQC-SHORTFALL-EVENT:v1` — `crates/aethel-defmi-host/src/onchain_servicing/pqc.rs:617`
- `AETHEL:PRESENTATION-USE:v1` — `crates/aethel-core/src/book/mod.rs:23`
- `AETHEL:PROVIDER-ED25519-ARTIFACT:v1` — `crates/aethel-provider-sdk/src/keys.rs:34`
- `AETHEL:PROVIDER-HYBRID-ARTIFACT:v2` — `crates/aethel-provider-sdk/src/keys.rs:36`
- `AETHEL:PROVIDER-KEY-ROTATION:v1` — `crates/aethel-provider-sdk/src/provider.rs:14`
- `AETHEL:PROVIDER-STATUS:v1` — `crates/aethel-provider-sdk/src/provider.rs:15`
- `AETHEL:PROVIDER:v1` — `crates/aethel-provider-sdk/src/provider.rs:13`
- `AETHEL:QUALIFICATION:ATTESTED:ATTESTATION:v1` — `crates/aethel-rail-attested/src/qualification.rs:23`
- `AETHEL:QUALIFICATION:ATTESTED:ISSUER-KEY:v1` — `crates/aethel-rail-attested/src/qualification.rs:21`
- `AETHEL:QUALIFICATION:ATTESTED:LINE:v1` — `crates/aethel-rail-attested/src/qualification.rs:24`
- `AETHEL:QUALIFICATION:ATTESTED:REQUEST:v1` — `crates/aethel-rail-attested/src/qualification.rs:22`
- `AETHEL:RAIL:ATTESTED:HOLD:v1` — `crates/aethel-rail-attested/src/rail.rs:19`
- `AETHEL:RAIL:ATTESTED:OPERATOR:v1` — `crates/aethel-rail-attested/src/rail.rs:18`
- `AETHEL:RAIL:ATTESTED:RESERVATION:v1` — `crates/aethel-rail-attested/src/rail.rs:20`
- `AETHEL:RAIL:ATTESTED:SETTLEMENT:v1` — `crates/aethel-rail-attested/src/rail.rs:21`
- `AETHEL:RAIL:ATTESTED:v1` — `crates/aethel-rail-attested/src/rail.rs:17`
- `AETHEL:RAIL:DEFMI:v1` — `crates/aethel-defmi-host/src/rail.rs:32`
- `AETHEL:RAIL:EVM-STABLECOIN:ACTION:v1` — `crates/aethel-rail-evm-stablecoin/src/records.rs:21`
- `AETHEL:RAIL:EVM-STABLECOIN:HOLD:v1` — `crates/aethel-rail-evm-stablecoin/src/records.rs:19`
- `AETHEL:RAIL:EVM-STABLECOIN:OPERATOR:v1` — `crates/aethel-rail-evm-stablecoin/src/records.rs:18`
- `AETHEL:RAIL:EVM-STABLECOIN:RESERVATION:v1` — `crates/aethel-rail-evm-stablecoin/src/records.rs:20`
- `AETHEL:RECEIVABLE-ASSIGNMENT:v1` — `crates/aethel-defmi-host/src/note_assignment.rs:40`
- `AETHEL:RECEIVABLE-ISSUANCE:v2` — `crates/aethel-core/src/receivable.rs:8`
- `AETHEL:RECEIVABLE-SERIES:v2` — `crates/aethel-core/src/receivable.rs:7`
- `AETHEL:REGISTER-PQC-ACCOUNT:v1` — `crates/aethel-defmi-host/src/execution/collateral.rs:582`
- `AETHEL:REGISTER-PQC-GUARANTEE-COVERAGE:v1` — `crates/aethel-defmi-host/src/execution/collateral.rs:646`
- `AETHEL:SERVICING-BOOK:v1` — `crates/aethel-servicing/src/lib.rs:36`
- `AETHEL:SETTLEMENT-CONTEXT:v1` — `crates/aethel-distribution/src/lib.rs:28`
- `AETHEL:SETTLEMENT-NULLIFIER:v1` — `crates/aethel-distribution/src/lib.rs:29`
- `AETHEL:STREAM-REGISTRATION:v1` — `crates/aethel-provider-sdk/src/stream.rs:8`
- `AETHEL:STREAM-STATE:v1` — `crates/aethel-provider-sdk/src/stream.rs:7`
- `AETHEL:STREAM-TRANSITION:v1` — `crates/aethel-provider-sdk/src/stream.rs:9`
- `AETHEL:SUBJECT-ACTION:CREDIT-DECISION:v1` — `crates/aethel-core/src/subject.rs:17`
- `AETHEL:SUBJECT-ACTION:GUARANTEE:v1` — `crates/aethel-core/src/subject.rs:18`
- `AETHEL:SUPPLY-INTENT:v1` — `crates/aethel-tokenization/src/lib.rs:34`
- `AETHEL:TOKEN-SERIES:v1` — `crates/aethel-tokenization/src/lib.rs:32`
- `AETHEL:TOKENIZATION-BOOK:v1` — `crates/aethel-tokenization/src/lib.rs:35`
- `AETHEL:TRANSFER-RESTRICTION:v1` — `crates/aethel-distribution/src/lib.rs:30`
- `AETHEL:VENUE-FILL:v1` — `crates/aethel-distribution/src/lib.rs:27`
- `AETHEL:ZKPI:ELIGIBILITY-PROOF:v1` — `crates/aethel-zkpi/src/receivable.rs:15`
- `AETHEL:ZKPI:RECEIVABLE:v1` — `crates/aethel-zkpi/src/receivable.rs:14`
- `DECCP:AETHEL-GUARANTEE-PURPOSE:v1` — `crates/aethel-deccp/src/lib.rs:251`
