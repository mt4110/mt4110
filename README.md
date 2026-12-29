<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/hero-light.svg" />
  <img alt="mt4110 — Systems &amp; Security Engineering in Rust / eBPF" src="assets/hero-dark.svg" width="100%" />
</picture>

**日本語** | [English](README.en.md)

# mt4110

車輪の再発明を恐れず、低レイヤからアプリケーションまで小さく作り、使い捨ての仮想環境（Disposable Sandbox）で壊して確かめる。
得られた挙動と詰まりどころを、検証ログおよび一次情報の技術記事として還元することを軸に開発しています。

> ハードウェア系のセキュリティも課題として取り組んでいますが、性質上こちらは非公開としています。悪しからずご了承ください。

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

> 実在のセキュリティ記事・侵害手口を、多層の防御障壁と**定量的な一次情報（Before/After 漏えい量・到達範囲・TTD・誤検知・署名付き再現手順）**で検証・実証するための Pure Rust 中心の OSS スイートです。

| Repository | Barrier Layer | Role | Status |
| :--- | :--- | :--- | :--- |
| [veil-presign](https://github.com/mt4110/veil-presign) | Pre-Exec / L5 | Ed25519・SHA-256・単調エポック・Linux `O_PATH` TOCTOU 遮断を行う実行前暗号ゲート（Kani 検証済） | `Active` |
| [veil-rs](https://github.com/mt4110/veil-rs) | Pre-Exec / L6-L7 | コード・ログ内のシークレットと PII を検出・マスキングし、署名付きローカル RulePack に対応する Rust CLI | `Active` |
| [veil-tell](https://github.com/mt4110/veil-tell) | OS Isolation / L2-L5 | Linux ゼロ IP `seccomp`/Landlock・macOS `(deny default)` Seatbelt・ゼロ `.env` メモリ注入 (`env-run`) を備える隔離ラッパー | `Active` |
| [veil-warden](https://github.com/mt4110/veil-warden) | OS Isolation / L2-L4 | Linux カーネル eBPF LSM (`lsm enforce`) でプロセス・UDP/QUIC・`ptrace` を Fail-Closed 遮断する防衛ツール | `Active` |
| [veil-keeper](https://github.com/mt4110/veil-keeper) | OS Isolation / L3-L4 | Rust による `systemd` cgroup v2 単位の `nftables` 通信ホワイトリスト計画・隔離検証ツール | `Active` |
| [veil-amnesia](https://github.com/mt4110/veil-amnesia) | OS Isolation / L1 | 終了・遮断時に暗号鍵を確定消去する Linux `/dev/fuse` 揮発暗号化ワークスペース | `Active` |
| [veil-proxy](https://github.com/mt4110/veil-proxy) | Egress & AI / L3-L7 | 資格情報代理注入・ステルス分割再構成・IMDS/SSRF 遮断・MCP 改ざん検知・Kill-Switch を統合した常駐 DLP プロキシ | `Active` |
| [leak-fence](https://github.com/mt4110/leak-fence) | API Guard / L7 | API レスポンス送信前に IDOR（他テナント行）・未許可項目・取得枠超過を遮断する Rust / Workers OSS（`http-guard` 対応） | `Active` |
| [veil-db-guard](https://github.com/mt4110/veil-db-guard) | DB Guard / L7 | 既存 PostgreSQL/MySQL/RDS の権限・列権限・RLS・接続経路を隔離検証（`bench-rls`）および監査するローカル OSS | `Active` |
| [zt-gateway](https://github.com/mt4110/zt-gateway) | File CDR / L7 | ファイルの走査・サニタイズ（CDR）・署名・暗号化・検証を行うローカルファイル交換ゲートウェイ | `Active` |
| [veil-pivot](https://github.com/mt4110/veil-pivot) | Lateral Lab / L3 | 境界型 VPN 侵害後の横移動とアプリ単位ゼロトラストの到達範囲・バックアップ生存を定量比較する閉域ラボ | `Active` |
| [veil-lure](https://github.com/mt4110/veil-lure) | Deception / L7 | 偽管理画面・隠し指示で自律 AI 攻撃エージェントを検知・足止めし、`veil-proxy` Kill-Switch と連動するおとりサーバ | `Active` |
| [veil-decoy](https://github.com/mt4110/veil-decoy) | Deception / L7 | ハニートークン生成とローカル/Edge HTTP 受信（`listen`）で不正利用の TTD を実測・通知する防衛ツール | `Active` |
| [veil-pace](https://github.com/mt4110/veil-pace) | Speed Lab / L4 | 人間速度 vs AI バースト攻撃の検知時間（TTD）と次段階までの余裕を比較計測する隔離タイミングラボ | `Active` |
| [veil-arena](https://github.com/mt4110/veil-arena) | Proof Engine | 使い捨て検証サンドボックスおよび任意記事の多層防御を定量一次情報＋Proof Card で証明する `VeilProof v1` エンジン | `Active` |
| [veil-mesh-consensus](https://github.com/mt4110/veil-mesh-consensus) | Proof / BFT | Ed25519 マルチシグ QuorumCertificate（BFT 合意）と eBPF XDP/LSM を接続する自律メッシュ防御基盤 | `Active` |
| [veil-drop](https://github.com/mt4110/veil-drop) | Utility | Rust CLI の AES-256-GCM 暗号化とブラウザ Web Crypto 復号による短文シークレット共有ユーティリティ | `Utility` |
| [veil-vault](https://github.com/mt4110/veil-vault) | Utility | Cloudflare Workers + D1 上で初回取得時に物理削除される一回読み切り型シークレット共有ユーティリティ | `Utility` |

<img src="assets/divider.svg" alt="" width="100%" />

## Released Products / Apps

低レイヤのシステム開発だけでなく、企画・実装・ストア審査・リリースまでを個人で完結させた公開プロダクトです。

| Product | Platform | Summary | Store |
| :--- | :--- | :--- | :--- |
| **Neural-pulse ~ 天啓の廻り** | iOS | 企画・設計・実装・App Store リリースまで個人で完結させたパズルゲーム | [App Store](https://apps.apple.com/jp/app/neural-pulse-%E5%A4%A9%E5%95%93%E3%81%AE%E5%BB%BB%E3%82%8A/id6837266634) |

<img src="assets/divider.svg" alt="" width="100%" />

## Tech Stack & Verification Workflow

| Domain | Core Stack |
| :--- | :--- |
| **Systems & Security** | Rust, Linux Kernel / eBPF (`aya`), Zero-Trust Networking, `nftables` / `seccomp` |
| **Cloud & Edge** | Cloudflare Workers, Kubernetes (`kind`), Terraform |
| **App & Interactive** | Swift / SwiftUI, Tauri, TypeScript, Unity |

<img src="assets/divider.svg" alt="" width="100%" />

## Public Repository Index

公開リポジトリの一覧は、毎日 09:17（JST）ごろに自動同期されます。

<!-- REPOS:START -->
<!-- この範囲は tools/readme-sync が上書きします。手で編集しないでください。 -->

## veil シリーズ（セキュリティOSS）

シークレットの検出や共有、通信経路の観測など、ローカルで完結するセキュリティ向けのOSSです。

- [leak-fence](https://github.com/mt4110/leak-fence) — LeakFenceは、APIが他人のレコード・許可していない項目・取得枠を超えるデータを返す前に止める、Rust／Cloudflare Workers向けセキュリティOSSです。既存の認証・認可へ接続し、送信前に内容と永続取得枠を検査。
- [veil-amnesia](https://github.com/mt4110/veil-amnesia) — Pure-Rust ephemeral encrypted Linux /dev/fuse workspace with deterministic cryptographic key erasure
- [veil-arena](https://github.com/mt4110/veil-arena) — ホストOSを壊さず安全に検証できるeBPF/Rust用の使い捨てサンドボックス環境（特権単一ノード/kindによるk8s）を構築。veil-arenaのセットアップとテストを即座に開始します。
- [veil-blackhole](https://github.com/mt4110/veil-blackhole) — Archived research prototype for read-only macOS DNS observation and offline replay. No traffic blocking.
- [veil-db-guard](https://github.com/mt4110/veil-db-guard) — 既存RDSの認証・接続経路・防御設定の構築と検証を支援するローカルファーストOSS
- [veil-decoy](https://github.com/mt4110/veil-decoy) — 内部不正やソースコード流出を検知・監視するためのゼロトラスト防衛ツールです。本物と区別のつかない偽のAPIキー（ハニートークン）を生成し、コードベースや環境変数に紛れ込ませます。万が一コード泥棒がそのキーを利用した場合、即座にアクセス元の情報をトラッキングしてアラートを発出。
- [veil-drop](https://github.com/mt4110/veil-drop) — 短いテキスト（APIキー等、パスワード）を暗号化し、URLで共有するツールです。Rust CLIがAES-256-GCMで暗号化し、 受信ページがブラウザー内のWeb Crypto APIで復号します。
- [veil-keeper](https://github.com/mt4110/veil-keeper) — Read-only systemd cgroup planning and isolated nftables verification in Rust
- [veil-lure](https://github.com/mt4110/veil-lure) — AI攻撃エージェントをおとりで見つけて足止めする、ローカル完結の小さなサーバ。偽の管理画面や文書に人が踏まない隠し指示を置き、それに従ったアクセスだけを記録する。Rustの単一バイナリ。テレメトリーなし。
- [veil-mesh-consensus](https://github.com/mt4110/veil-mesh-consensus) — Autonomous mesh defense & attack extermination bridging Byzantine-resilient QUIC consensus (Ed25519 + Multi-Sig QuorumCertificate) with Lin…
- [veil-pace](https://github.com/mt4110/veil-pace) — Isolated synthetic-pace detection timing lab in Rust for comparing TTD, stage lead time, and background false alerts via fixed stubs on Lin…
- [veil-pivot](https://github.com/mt4110/veil-pivot) — VPN機器が破られた後、攻撃者はどこまで届くのか。境界型VPNとアプリ単位のゼロトラストを閉じたラボに並べ、合成データだけで侵入、認証情報とセッションの使い回し、横移動、バックアップ破壊を再現する。
- [veil-presign](https://github.com/mt4110/veil-presign) — Fail-closed pure-Rust pre-execution and pre-load cryptographic admission gate (L1-L7 PreSignEnvelope v1)
- [veil-proxy](https://github.com/mt4110/veil-proxy) — Resident pure-Rust DLP proxy with cross-session taint/budget tracking, stealth split reconstruction, credential brokering, veil-amnesia, an…
- [veil-rs](https://github.com/mt4110/veil-rs) — コード・ログ内のシークレットや個人情報（PII）を検出・マスキングするRust製CLI。不完全なスキャンをエラーとして扱い、署名付きローカルRulePackに対応。
- [veil-tell](https://github.com/mt4110/veil-tell) — CLIが外のどこに何を送ろうとしたかを一覧で見せ、知らない送り先だけ止めるラッパー。sudo不要・ローカル完結・テレメトリーなし。
- [veil-vault](https://github.com/mt4110/veil-vault) — 取得された瞬間にKVから物理削除される、完全ゼロトラストな「一回読み切り型」シークレットブローカー。中継サーバーに痕跡を一切残さない自己破壊APIです。
- [veil-warden](https://github.com/mt4110/veil-warden) — eBPFを活用したLinuxサーバー向けのゼロトラスト防衛・監視ツール。カーネルレベルで不審なプロセスや不正なネットワーク接続をリアルタイムに検知・遮断します。機密情報の外部送信に対する警告機能（Secret Warning）を備え、直感的なTUIでシステム状態を可視化。
- [zt-gateway](https://github.com/mt4110/zt-gateway) — Local file exchange gateway: scan, sanitize, sign, encrypt and verify. Personal portfolio / Apache-2.0.

## 開発ツール

CLI、テンプレート、CI や作業の補助など、開発の手元で使う道具です。

- [.github](https://github.com/mt4110/.github) — Shared community health files and defaults for mt4110 repositories
- [bitshave](https://github.com/mt4110/bitshave) — (Image Optim.appのCLI版)冗長データを削って画像を軽量化する決定論的ロスレスCLI
- [ci-self-runner](https://github.com/mt4110/ci-self-runner) — 個人運用向け self-hosted CI runner kit for macOS。colima+docker+GitHub Actions を最短導入し、owner guard付きで verify を安全・再現的に実行する運用基盤。外部fork PRは拒否して事故を防止。
- [crossport](https://github.com/mt4110/crossport) — 「8080番、誰が使ってる？」をもう推測しない。Git/Docker/K8sのコンテキスト付きでポートを可視化・管理できる次世代のlsof代替ツール。
- [google-apple-cloudflare-whitelist](https://github.com/mt4110/google-apple-cloudflare-whitelist) — Google / Apple / Cloudflare Public IP Range Fetcher and Network Allowlist Generator
- [image-drop-input](https://github.com/mt4110/image-drop-input) — Product-safe React image field for durable image state.
- [local-ai-review](https://github.com/mt4110/local-ai-review) — Local LLM-powered PR review with GitHub Actions. Zero API cost, fast diff-based analysis using Qwen3-Coder on self-hosted runners.
- [npm-package-template](https://github.com/mt4110/npm-package-template) — Single-package npm repository template with a calm, explicit release lane.
- [ops-whisper](https://github.com/mt4110/ops-whisper) — 原文の位置・一致件数・省略件数を残し、返す量を絞るローカル検索CLI。共有前の伏せ字は任意。秘密の検出は veil-rs の担当。外部送信なし。
- [readme-gif-crafter](https://github.com/mt4110/readme-gif-crafter) — README用にMP4を最適化されたGIFに変換するRust製ツール。サイズ自動調整機能付き。
- [rec-watch](https://github.com/mt4110/rec-watch) — RecWatch は、macOSの画面収録などで作成された動画ファイルを、自動で監視・変換するCLIツールです。 フォルダに動画を保存するだけで、自動的に1080pのMP4（H.264）に変換し、完了を通知します。
- [review-firewall](https://github.com/mt4110/review-firewall) — Review the review. Protect the author.
- [specbackfill](https://github.com/mt4110/specbackfill) — git diff から、未回収の設計・テスト・移行・ドキュメント作業を逆算するルールベース CLI
- [webp-guard](https://github.com/mt4110/webp-guard) — Safe, resumable bulk JPEG/PNG-to-WebP conversion, verification, and delivery planning CLI. Go + cwebp; Nix dev environment.
- [xc-ops-bridge](https://github.com/mt4110/xc-ops-bridge) — 好きなエディタ（Antigravity/VSCode/Zed/JetBrains/nvim/Emacs）で Swift を編集し、ビルド/テストは Xcode（xcodebuild）に統一するための運用キット。

## 日本向けデータ変換

郵便番号や駅名など、日本の公開データを扱いやすくするための変換ツールです。

- [geo-line-ranker](https://github.com/mt4110/geo-line-ranker) — Deterministic geo-first and line-first recommendation engine for explainable school-event discovery.
- [postal_converter_ja](https://github.com/mt4110/postal_converter_ja) — 日本郵便局のデータを自動更新機能付き、Rustの非同期クローリングシステム。最加速で最新の郵便番号データの更新化がされます。
- [station_converter_ja](https://github.com/mt4110/station_converter_ja) — High-performance Japanese Station Converter & API.

## macOSアプリ

クラウド同期なしで使う、macOS向けのデスクトップアプリです。

- [md-viewer](https://github.com/mt4110/md-viewer) — Markdownの扱いに慣れていない人のためのローカルMarkdownビューアー。Rust + Tauri
- [prompt-recipe](https://github.com/mt4110/prompt-recipe) — クラウド同期なし、ローカルで完結するプロンプト管理ツール。Spotlight風UIで{{変数}}を展開し、キーボード操作ですばやくコピー。
- [still](https://github.com/mt4110/still) — AIとの開発で、使わなくなった生成物やコンテナが溜まっていませんか？ stillは、容量と中身を確認しながら整理できる無料のクリーナーです。

## 実験・研究

検証用の試作と、お遊びのCLIです。研究・実験用として置いています。

- [claude_ai_my_optim](https://github.com/mt4110/claude_ai_my_optim) — Claude AIを自分用にカスタマイズする土台
- [loto_cli](https://github.com/mt4110/loto_cli) — (お遊びコマンド)日本のロト6およびロト7のための、高機能乱数生成ツールです。 単なるランダム生成だけでなく、様々なアルゴリズムを選択して「狙った」数字を生成することができます。
- [memory-lifeboat](https://github.com/mt4110/memory-lifeboat) — Local-first, encrypted rescue of AI product memories and browser context.

## アーカイブ

開発を止めたリポジトリと、反例として残しているものです。

<details>
<summary>アーカイブ（8件）</summary>

- [drop-squash](https://github.com/mt4110/drop-squash)
- [musubi-foundation](https://github.com/mt4110/musubi-foundation) — Source-of-truth docs for MUSUBI: constitution, glossary, whitepaper drafts, ADRs, and architecture diagrams.
- [patchgate](https://github.com/mt4110/patchgate) — PatchGateはPR差分の危険度を即時に数値化し、テスト不足・破壊的変更・依存更新リスクを同一ポリシーで判定するローカルファースト品質ゲート。CIと開発フックを同期し、レビュー優先度を毎回自動で揃え、導入直後から運用負荷と見逃しを同時に減らします。
- [pi-musubi-core](https://github.com/mt4110/pi-musubi-core) — A Web3 dating dApp on Pi Network. Utilizing escrow payments to eliminate bots and ensure authentic matchmaking.
- [sns-signal-studio](https://github.com/mt4110/sns-signal-studio) — Alpha: openCrawお試しを強調したSNSニッチ探索と1分動画生成スタジオ (OpenClaw + Claude + Sora)
- [software-satellite-lab](https://github.com/mt4110/software-satellite-lab) — ソフトウェア開発特化のサテライトシステム実験室
- [veil-env](https://github.com/mt4110/veil-env) — 平文の .env を撲滅するゼロトラストCLI。外部ボルトからメモリへ直接シークレットを引き込み、子プロセスへ安全に注入します。
- [veil-L7](https://github.com/mt4110/veil-L7) — Veilシリーズの研究記録（開発見送り・アーカイブ済み）。クラウドDBの個人データ保護案を調査し、既存のOSSで足りる部分と残る課題から見送りを判断した記録と、旧案の設計メモを残しています。

</details>

## 未分類

グループ用トピックがまだ付いていない公開リポジトリです。topic を付けると、次回の更新で各グループへ移ります。

- [osv-concierge](https://github.com/mt4110/osv-concierge) — 開発者がセキュリティの専門家でなくても、日々の開発に水際対策を取り入れられる、無料・ローカル完結型のセキュリティツール。コミット前の異変検知から、依存関係、コード、設定、コンテナ、配布物の検査、修正候補の検証までを支援する。
- [repotick](https://github.com/mt4110/repotick) — 開発フォルダの依存関係を手動で点検する macOS アプリ

<!-- REPOS:END -->
