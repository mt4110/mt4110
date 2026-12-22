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
  subgraph Edge["Edge / Secret Exchange"]
    vault["veil-vault<br/>CF Workers 1-Shot KV"]
    drop["veil-drop<br/>AES-256-GCM URL Share"]
    fence["leak-fence<br/>API Response &amp; Quota Guard"]
    zt["zt-gateway<br/>Local File Sanitize &amp; Sign"]
  end

  subgraph Observe["Observe / Deception"]
    lure["veil-lure<br/>AI Agent Decoy"]
    decoy["veil-decoy<br/>Honeytoken Trap"]
    tell["veil-tell<br/>CLI Egress Wrapper"]
    pace["veil-pace<br/>Synthetic TTD Lab"]
  end

  subgraph Enforce["Protect / Enforce"]
    warden["veil-warden<br/>eBPF Process &amp; Net Guard"]
    rs["veil-rs<br/>Secret &amp; PII Scanner"]
    keeper["veil-keeper<br/>cgroup &amp; nftables Verifier"]
    dbguard["veil-db-guard<br/>RDS Path &amp; Auth Guard"]
  end

  subgraph Lab["Disposable Virtual Labs"]
    arena["veil-arena<br/>eBPF / kind Sandbox"]
    pivot["veil-pivot<br/>VPN vs Zero-Trust Lab"]
  end

  Edge --> Observe --> Enforce
  Lab -.->|"verify &amp; break"| Observe
  Lab -.->|"verify &amp; break"| Enforce
```

> Experimental and open-source components built for defensive engineering, boundary verification in isolated virtual environments, and technical writeups.

| Repository | Layer | Role | Status |
| :--- | :--- | :--- | :--- |
| [veil-vault](https://github.com/mt4110/veil-vault) | Edge / Exchange | Zero-trust, read-once secret broker on Cloudflare Workers; payloads self-destruct from KV on first fetch | `Active` |
| [veil-drop](https://github.com/mt4110/veil-drop) | Edge / Exchange | Short-secret sharing via Rust CLI AES-256-GCM encryption and browser-side Web Crypto API decryption | `Active` |
| [leak-fence](https://github.com/mt4110/leak-fence) | Edge / Exchange | Rust / Cloudflare Workers guard that inspects API payloads and persistent quotas before data leaves | `Active` |
| [zt-gateway](https://github.com/mt4110/zt-gateway) | Edge / Exchange | Local file exchange gateway for scanning, sanitizing, signing, encrypting, and verifying payloads | `Active` |
| [veil-decoy](https://github.com/mt4110/veil-decoy) | Observe / Deception | Honeytoken defense tool that plants realistic decoy API keys and alerts with caller telemetry on use | `Active` |
| [veil-tell](https://github.com/mt4110/veil-tell) | Observe / Deception | Local-only CLI wrapper that inspects outbound destinations and blocks unknown hosts without `sudo` | `Active` |
| [veil-lure](https://github.com/mt4110/veil-lure) | Observe / Deception | Single-binary local decoy server that detects and stalls automated AI attack agents via hidden lures | `Experimental` |
| [veil-pace](https://github.com/mt4110/veil-pace) | Observe / Deception | Isolated Linux timing lab (`bubblewrap` + `seccomp`) comparing TTD and false alerts across synthetic paces | `Experimental` |
| [veil-warden](https://github.com/mt4110/veil-warden) | Protect / Enforce | Linux eBPF process and egress defense monitor with secret-leak warnings and an interactive TUI | `Active` |
| [veil-rs](https://github.com/mt4110/veil-rs) | Protect / Enforce | Rust CLI for secret and PII detection/masking with strict scan guarantees and signed local RulePacks | `Active` |
| [veil-keeper](https://github.com/mt4110/veil-keeper) | Protect / Enforce | Read-only `systemd` cgroup planning and isolated `nftables` verification written in Rust | `Active` |
| [veil-db-guard](https://github.com/mt4110/veil-db-guard) | Protect / Enforce | Local-first tooling to configure and verify authentication, access paths, and controls for Amazon RDS | `Active` |
| [veil-arena](https://github.com/mt4110/veil-arena) | Virtual Testbed | Disposable single-node / `kind` Kubernetes sandbox for safe eBPF and Rust experimentation | `Active` |
| [veil-pivot](https://github.com/mt4110/veil-pivot) | Virtual Testbed | Closed synthetic-data lab comparing flat VPN vs per-app zero-trust lateral movement and backup survival | `Experimental` |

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
