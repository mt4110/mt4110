<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/hero-light.svg" />
  <img alt="mt4110 — Systems &amp; Security Engineering in Rust / eBPF" src="assets/hero-dark.svg" width="100%" />
</picture>

[日本語](README.md) | **English**

# mt4110

Never hesitant to reinvent the wheel — building small across low-level systems and applications, breaking them inside disposable virtual sandboxes, and publishing verified behavior and lessons learned as primary-source technical writeups.

> Hardware-level security is also an ongoing focus area, though it is kept strictly private and excluded from public repositories. Thank you for your understanding.

<img src="assets/divider.svg" alt="" width="100%" />

## Core Focus: `Veil-*` Security & Zero-Trust Suite

```mermaid
flowchart LR
  subgraph PreExec["1. Pre-Exec &amp; Supply Chain"]
    presign["veil-presign<br/>Ed25519 / O_PATH Exec Gate"]
    rs["veil-rs<br/>Secret &amp; PII Scanner"]
  end

  subgraph OS["2. OS &amp; Kernel Isolation"]
    tell["veil-tell<br/>Zero-IP / Seatbelt / Zero-.env"]
    warden["veil-warden<br/>Fail-Closed eBPF LSM Guard"]
    keeper["veil-keeper<br/>cgroup v2 &amp; nftables Policy"]
    amnesia["veil-amnesia<br/>/dev/fuse Ephemeral Erasure"]
  end

  subgraph DataEdge["3. Egress, AI, API &amp; DB"]
    proxy["veil-proxy<br/>DLP / MCP / IMDS / Broker"]
    fence["leak-fence<br/>API IDOR &amp; Quota Guard"]
    dbguard["veil-db-guard<br/>RDS &amp; PostgreSQL RLS Guard"]
    zt["zt-gateway<br/>Local File CDR &amp; Sign"]
  end

  subgraph Deception["4. Lateral, Deception &amp; Speed"]
    pivot["veil-pivot<br/>VPN vs Zero-Trust Lab"]
    lure["veil-lure<br/>AI Agent Decoy &amp; Stall"]
    decoy["veil-decoy<br/>Honeytoken TTD Trap"]
    pace["veil-pace<br/>AI-Speed TTD Lab"]
  end

  subgraph Proof["5. Proof &amp; Verification Engine"]
    arena["veil-arena<br/>VeilProof v1 &amp; Proof Cards"]
    mesh["veil-mesh-consensus<br/>BFT Quorum &amp; XDP/LSM"]
  end

  subgraph Util["6. Secret-Sharing Utilities"]
    drop["veil-drop<br/>AES-256-GCM URL Share"]
    vault["veil-vault<br/>CF Workers 1-Shot D1"]
  end

  PreExec --> OS --> DataEdge --> Deception
  Proof -.->|"simulate &amp; prove"| PreExec
  Proof -.->|"simulate &amp; prove"| OS
  Proof -.->|"simulate &amp; prove"| DataEdge
  Proof -.->|"simulate &amp; prove"| Deception
```

> A Pure-Rust-first open-source defense suite built to simulate real-world published security incidents across multi-layer barriers and prove containment with **quantitative primary evidence** (`VeilProof v1` signed bundles & Proof Cards).

| Repository | Barrier Layer | Role | Status |
| :--- | :--- | :--- | :--- |
| [veil-presign](https://github.com/mt4110/veil-presign) | Pre-Exec / L5 | Fail-closed Ed25519, SHA-256, monotonic epoch, and Linux `O_PATH` TOCTOU pre-execution admission gate (Kani verified) | `Active` |
| [veil-rs](https://github.com/mt4110/veil-rs) | Pre-Exec / L6-L7 | Rust CLI for secret and PII detection/masking with strict scan guarantees and signed local RulePacks | `Active` |
| [veil-tell](https://github.com/mt4110/veil-tell) | OS Isolation / L2-L5 | Local isolation wrapper with Linux zero-IP `seccomp`/Landlock, macOS `(deny default)` Seatbelt, and zero-`.env` `env-run` | `Active` |
| [veil-warden](https://github.com/mt4110/veil-warden) | OS Isolation / L2-L4 | Linux kernel eBPF LSM (`lsm enforce`) guard blocking unauthorized process, UDP/QUIC, and `ptrace` activity fail-closed | `Active` |
| [veil-keeper](https://github.com/mt4110/veil-keeper) | OS Isolation / L3-L4 | Service-scoped `systemd` cgroup v2 and `nftables` egress policy planner and isolated verifier in Rust | `Active` |
| [veil-amnesia](https://github.com/mt4110/veil-amnesia) | OS Isolation / L1 | Ephemeral encrypted Linux `/dev/fuse` workspace with deterministic cryptographic key erasure on exit or abort | `Active` |
| [veil-proxy](https://github.com/mt4110/veil-proxy) | Egress & AI / L3-L7 | Resident DLP proxy with credential brokering, split-secret reconstruction, IMDS/SSRF blocking, MCP gate, and Kill-Switch | `Active` |
| [leak-fence](https://github.com/mt4110/leak-fence) | API Guard / L7 | Rust / Workers guard stopping API IDOR, unapproved fields, and quota scraping fail-closed (with local `http-guard`) | `Active` |
| [veil-db-guard](https://github.com/mt4110/veil-db-guard) | DB Guard / L7 | Local-first verifier and isolated PostgreSQL RLS/least-privilege benchmark (`bench-rls`) for PostgreSQL/MySQL/RDS | `Active` |
| [zt-gateway](https://github.com/mt4110/zt-gateway) | File CDR / L7 | Local file exchange gateway for scanning, sanitizing (CDR), signing, encrypting, and verifying payloads | `Active` |
| [veil-pivot](https://github.com/mt4110/veil-pivot) | Lateral Lab / L3 | Closed synthetic lab comparing flat VPN vs per-app zero-trust lateral reachability and backup survival hashes | `Active` |
| [veil-lure](https://github.com/mt4110/veil-lure) | Deception / L7 | Single-binary local decoy server that detects and stalls AI attack agents and triggers `veil-proxy` Kill-Switch | `Active` |
| [veil-decoy](https://github.com/mt4110/veil-decoy) | Deception / L7 | Honeytoken generator and local/edge HTTP trap (`listen`) measuring exact sub-millisecond TTD on unauthorized use | `Active` |
| [veil-pace](https://github.com/mt4110/veil-pace) | Speed Lab / L4 | Isolated timing lab comparing human vs AI-burst TTD, stage lead time, and background false alerts | `Active` |
| [veil-arena](https://github.com/mt4110/veil-arena) | Proof Engine | Disposable sandbox and composable `VeilProof v1` engine generating signed quantitative Defense Proof Cards for any incident | `Active` |
| [veil-mesh-consensus](https://github.com/mt4110/veil-mesh-consensus) | Proof / BFT | Byzantine-resilient QUIC multi-sig QuorumCertificate consensus bridged with Linux eBPF XDP/LSM | `Active` |
| [veil-drop](https://github.com/mt4110/veil-drop) | Utility | Short-secret sharing via Rust CLI AES-256-GCM encryption and browser-side Web Crypto decryption | `Utility` |
| [veil-vault](https://github.com/mt4110/veil-vault) | Utility | Zero-trust read-once secret broker on Cloudflare Workers + D1 (`DELETE ... RETURNING`) | `Utility` |

<img src="assets/divider.svg" alt="" width="100%" />

## Released Products / Apps

End-to-end shipped product outside low-level systems work — covering concept, design, implementation, App Store review, and release.

| Product | Platform | Summary | Store |
| :--- | :--- | :--- | :--- |
| **Neural-pulse ~ 天啓の廻り** | iOS | Solo-developed iOS puzzle game shipped from initial concept through App Store release | [App Store](https://apps.apple.com/jp/app/neural-pulse-%E5%A4%A9%E5%95%93%E3%81%AE%E5%BB%BB%E3%82%8A/id6837266634) |

<img src="assets/divider.svg" alt="" width="100%" />

## Tech Stack & Verification Workflow

| Domain | Core Stack |
| :--- | :--- |
| **Systems & Security** | Rust, Linux Kernel / eBPF (`aya`), Zero-Trust Networking, `nftables` / `seccomp` |
| **Cloud & Edge** | Cloudflare Workers, Kubernetes (`kind`), Terraform |
| **App & Interactive** | Swift / SwiftUI, Tauri, TypeScript, Unity |

<img src="assets/divider.svg" alt="" width="100%" />

## Public Repository Index

The auto-synced catalog of all public repositories (updated daily around 09:17 JST) is maintained in the Japanese README:

- [Public Repository Index (Japanese / Auto-synced)](README.md#public-repository-index)
- [All Public Repositories on GitHub](https://github.com/mt4110?tab=repositories)
