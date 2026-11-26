> **Language:** English | [简体中文](vault_sync_spec.zh-CN.md)

# Rooster Term (`rooster-term`) — Encrypted Vault & Multi-Backend Sync Specification (v2.0)

This document specifies the file-based end-to-end encrypted vault and multi-backend incremental synchronization architecture for [`alexleft/rooster-term`](https://github.com/alexleft/rooster-term) (Rust 2024 Edition, `unsafe_code = "forbid"`).

> [!IMPORTANT]
> **Core Architectural Principles**
> 1. **Zero OS Keyring Dependency:** Eliminates hard reliance on OS-native credential stores (Windows Credential Manager / macOS Keychain / Linux Secret Service) for 100% self-contained, cross-platform consistent, headless-friendly, and true USB-portable operation.
> 2. **End-to-End Zero-Knowledge Encryption:** Uses **SM4-GCM** authenticated encryption with **deterministic composite 96-bit Nonces** across all vault records; remote backends (GitHub / S3 / WebDAV) store only ciphertext and public key-envelope headers.
> 3. **Safety & Engineering Baseline:** 100% Pure Safe Rust (`unsafe_code = "forbid"`), strict memory clearing of plaintext secrets via `zeroize`, and fully asynchronous networking so sync never blocks the `egui` UI thread.

---

## 1. Cross-Platform Storage Layout & Hierarchy

### 1.1 Root Directory Resolution (`<ROOSTER_ROOT>`)

The application resolves `<ROOSTER_ROOT>` at startup in the following priority order:

| Mode / Platform | Detection Condition & `<ROOSTER_ROOT>` | Notes |
| :--- | :--- | :--- |
| **Portable Mode** | `rooster-term.toml`, legacy `rooster.toml`, or `portable` marker next to the executable → `<exe_dir>/` | Highest priority; all data stays inside the portable folder without touching host system directories. |
| **Windows (Standard)** | `%APPDATA%\rooster-term\` (typically `C:\Users\<User>\AppData\Roaming\rooster-term\`) | Default installed location on Windows. |
| **macOS (Standard)** | `~/Library/Application Support/rooster-term/` | Follows Apple Application Support conventions. |
| **Linux / BSD (Standard)** | `$XDG_CONFIG_HOME/rooster-term/` (fallback `~/.config/rooster-term/`) | Follows the XDG Base Directory specification. |

### 1.2 Directory Responsibilities

Files under `<ROOSTER_ROOT>` are strictly partitioned by sync scope and sensitivity:

```text
<ROOSTER_ROOT>/
│
├── config.toml                # [Cross-platform UI Preferences] theme, font size, scrollback, tmux settings
├── local.toml                 # [Machine-local State - NEVER Synced] device_id, local paths, nonce_counter, sync cursor
├── local_secrets.enc          # [Machine-local Encrypted Credentials - NEVER Synced] sync backend creds encrypted via DEK
│
└── vault/                     # [E2EE Vault - Synced Root (1:1 identical local and remote structure)]
    ├── vault.json             # Key-envelope header (KDF params, master password slot, 24-word BIP-39 recovery slot)
    ├── manifest.enc           # Encrypted global incremental index (logical revision, timestamps, SHA-256, tombstones)
    ├── known_hosts.enc        # Encrypted trusted SSH server host-key fingerprints
    ├── profiles/
    │   └── <profile-uuid>.enc # Encrypted session profile (references managed key via key_sha256)
    ├── passwords/
    │   └── <profile-uuid>.enc # Encrypted session password (1:1 with profile ID, decrypted on demand)
    ├── keys/
    │   └── <key-sha256>.enc   # Encrypted managed SSH private key (first-class asset, deduplicated by SHA-256)
    └── scripts/
        └── <script-uuid>.enc  # Encrypted Rhai automation script
```

### 1.3 `local.toml` (Machine-Local State, Never Synced)

`local.toml` stores only host-specific runtime state and is **never uploaded** to any remote backend:

```toml
# Globally unique identifier for this device (random UUIDv4 generated on first launch)
device_id = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6"
device_name = "Alex-Workstation"

# Strictly monotonic SM4-GCM deterministic nonce counter (atomically incremented and persisted before each encryption)
nonce_counter = 1042

# Host-local paths (relative paths supported in portable mode, e.g. "./downloads")
download_dir = "./downloads"
last_download_to = ""
log_dir = "./logs"
skipped_version = ""

# Idle auto-lock timeout in seconds (0 = clear in-memory DEK only on exit)
auto_lock_timeout_secs = 1800

[sync]
enabled = true
backend = "github" # "none" | "github" | "s3" | "webdav"
endpoint = "https://api.github.com/repos/alexleft/rooster-vault-private"
branch = "main"
auto_sync_interval_secs = 300
last_synced_manifest_hash = "9f86d081884c7d659a2feaa0c55ad015"
last_synced_sequence = 48
```

### 1.4 Replacing OS Keyring: `local_secrets.enc`

To eliminate host OS Keyring dependencies (enabling USB portability, headless Linux support, and avoiding OS permission prompts):
* **Daily Unlock:** On launch, the user's master password unlocks the master data encryption key `DEK`, held in `zeroize::Zeroizing<[u8; 16]>` memory and cleared on exit or after `auto_lock_timeout_secs`.
* **Cloud Sync Credentials:**
  * GitHub PATs, S3 Access/Secret keys, and WebDAV passwords are **never written in plaintext to `local.toml`**; instead, `LocalSyncCredentials` is encrypted into `<ROOSTER_ROOT>/local_secrets.enc`.
  * Derived encryption key: `K_local = HKDF-SHA256(ikm = DEK, salt = device_id, info = b"rooster-term-local-secrets-v1")`.
  * Unlocking the vault automatically unlocks `local_secrets.enc` so cloud sync works seamlessly across machines in portable mode without re-entering sync credentials.

---

## 2. Cryptographic Specification (`crates/rooster-vault`)

All primitives use Pure Safe Rust crates from the RustCrypto ecosystem:
* **Password KDF:** `Argon2id` ($m = 64\text{ MiB}, t = 3, p = 4$).
* **Subkey Derivation:** `HKDF-SHA256`.
* **Content Addressing:** `SHA-256`.
* **Authenticated Encryption (AEAD):** **SM4-GCM** (`sm4` + `aes-gcm::AesGcm<Sm4, U12>`, 128-bit key, 96-bit Nonce, 128-bit Tag).
* **Offline Recovery:** Standard **BIP-39 English mnemonic (24 words, 256-bit entropy)**.

### 2.1 Dual-Slot Key Envelope (`vault/vault.json`)

At vault initialization, a 16-byte (128-bit) random **`DEK`** and 32-byte (256-bit) mnemonic entropy are generated from `OsRng`. `DEK` is wrapped into two independent slots inside `vault.json`:

1. **Slot 1: Master Password (`password_slot`)**
   * $\text{KEK}_{\text{pw}} = \text{Argon2id}(\text{password}, \text{salt}_{\text{pw}}, m=64\text{MB}, t=3, p=4) \rightarrow 16\text{ bytes}$
   * $\text{wrapped\_dek}_1 = \text{SM4-GCM}_{\text{KEK}_{\text{pw}}}(\text{nonce}_1, \text{AAD}=\text{"password\_slot:v1"}, \text{DEK})$
2. **Slot 2: Recovery Mnemonic (`recovery_slot`)**
   * Validates and decodes the 24 BIP-39 English words back to 32-byte raw $\text{entropy}_{32}$.
   * $\text{KEK}_{\text{mnemonic}} = \text{HKDF-SHA256}(\text{ikm}=\text{entropy}_{32}, \text{salt}=\text{salt}_{\text{rec}}, \text{info}=\text{"rooster-vault-recovery-v1"}) \rightarrow 16\text{ bytes}$
   * $\text{wrapped\_dek}_2 = \text{SM4-GCM}_{\text{KEK}_{\text{mnemonic}}}(\text{nonce}_2, \text{AAD}=\text{"recovery\_slot:v1"}, \text{DEK})$

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultHeader {
    pub version: u8,          // Fixed at 1
    pub vault_id: String,     // Unique vault UUID (prevents cross-vault file mixing)
    pub kdf: Argon2Params,    // Persists m_cost, t_cost, p_cost for future upgrades
    pub password_slot: KeySlot,
    pub recovery_slot: KeySlot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeySlot {
    pub salt: [u8; 16],
    pub nonce: [u8; 12],
    /// SM4-GCM wrapped 16-byte DEK + 16-byte authentication tag (32 bytes total)
    pub wrapped_dek: Vec<u8>,
}
```

### 2.2 Deterministic Composite SM4-GCM Nonce

Because GCM (96-bit Nonce) has zero tolerance for nonce reuse and concurrent offline writers cannot rely on purely random nonces without birthday-bound risk, every record uses a **deterministic composite nonce**:

```text
|<-------------- 12 Bytes (96-bit) SM4-GCM Nonce -------------->|
+-------------------------------+-------------------------------+
|    Device Prefix (4 Bytes)    |  Monotonic Counter (8 Bytes)  |
|   SHA-256(device_id)[0..4]    |   u64 Big-Endian (Strict ++)  |
+-------------------------------+-------------------------------+
```

* **Cross-Device Isolation:** Each device generates a unique UUIDv4 `device_id`, partitioning the nonce space via its 4-byte SHA-256 prefix.
* **Strict Local Monotonicity:** Before each encryption, `nonce_counter` in `local.toml` is incremented and atomically persisted via temp-file + rename.
* **Slot Wrapping Nonces:** The two slots in `vault.json` are written only during initialization or password rotation using random 12-byte nonces from `OsRng` under unique per-operation salts.

### 2.3 Record Envelope & Canonical AAD Binding (`.enc`)

Every `.enc` file uses a unified `EncryptedRecord` envelope:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Manifest = 1,
    KnownHosts = 2,
    Profile = 3,
    Password = 4,
    SshKey = 5,
    Script = 6,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedRecord {
    pub version: u8,           // Protocol version, fixed at 1
    pub vault_id: String,      // Owning vault UUID
    pub id: String,            // Record UUID (or 64-char lowercase hex SHA-256 for keys/)
    pub kind: RecordKind,
    pub revision: u64,         // Monotonic logical revision (eliminates clock-skew issues)
    pub updated_at: u64,       // Last-modified UTC millisecond timestamp (advisory/display)
    pub base_hash: [u8; 32],   // Ciphertext SHA-256 hash of the prior baseline revision
    pub nonce: [u8; 12],       // Deterministic composite 12-byte Nonce
    pub ciphertext: Vec<u8>,   // SM4-GCM encrypted JSON plaintext + 16-byte Tag
}
```

#### Canonical AAD Construction
To prevent metadata tampering or **file-substitution/renaming attacks** (e.g., swapping `profiles/A.enc` onto `profiles/B.enc`), AAD is serialized deterministically:

$$\text{AAD} = \text{version (1B)} \mathbin{\Vert} \text{kind (1B)} \mathbin{\Vert} \text{vault\_id\_len (2B BE)} \mathbin{\Vert} \text{vault\_id} \mathbin{\Vert} \text{id\_len (2B BE)} \mathbin{\Vert} \text{id} \mathbin{\Vert} \text{revision (8B BE)} \mathbin{\Vert} \text{updated\_at (8B BE)} \mathbin{\Vert} \text{base\_hash (32B)}$$

**Strict Decryption Checks:**
1. When reading `<dir>/<filename>.enc`, verify `record.id == <filename>` and `record.vault_id == VaultHeader.vault_id`.
2. Recompute Canonical AAD and verify the SM4-GCM authentication tag; any tampering or file swap fails immediately.

### 2.4 Full Vault Re-keying

If a device is lost or `DEK` compromise is suspected, users can rotate all vault keys:
1. Generate a fresh `DEK_new` and a new 24-word BIP-39 mnemonic (verified via confirmation quiz).
2. Re-encrypt all `.enc` records, `vault.json`, and `local_secrets.enc` under `DEK_new` in a staging directory.
3. Atomically replace `vault/` and push the re-encrypted snapshot to the remote backend, permanently invalidating the old `DEK` and recovery mnemonic.

---

## 3. Core Data Models & First-Class Assets

### 3.1 SSH Private Keys as First-Class Deduplicated Assets (`vault/keys/<sha256>.enc`)

SSH private keys are managed as **first-class independent assets** inside the vault rather than host-dependent file paths:

1. **Normalization & Deduplication:** Importing OpenSSH or PuTTY `.ppk` (v2/v3) keys—or generating new keys—normalizes the private key to canonical OpenSSH PEM and hashes its content with `SHA-256` (64 lowercase hex chars). Existing `vault/keys/<sha256>.enc` assets are reused automatically.
2. **Independent Lifecycle (No Implicit GC):** Keys can exist without being bound to any `Profile`. Deleting a `Profile` **never** deletes or tombstones its referenced key; keys are tombstoned (`deleted = true`) only on explicit deletion in the Key Manager (listing affected profiles if still referenced).
3. **Passphrase Confirmation & On-Demand Decryption:**
   * Setting or importing a passphrase requires double confirmation and lets the user choose either **Managed Passphrase** (stored encrypted inside `VaultSshKey`) or **Prompt Every Connect** (`require_passphrase_prompt = true`, passphrase never saved).
   * Keys remain encrypted at rest after unlock and are decrypted on demand only during connection handshakes or loading into the built-in SSH agent, then zeroized immediately.

### 3.2 Core Struct Definitions

```rust
/// Decrypted session profile stored in vault/profiles/<uuid>.enc
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub folder: String,
    pub tags: Vec<String>,
    pub protocol: Protocol,
    pub host: String,
    pub port: Option<u16>,
    pub user: String,
    /// Managed SSH private key asset (maps to vault/keys/<key_sha256>.enc)
    pub key_sha256: Option<String>,
    pub use_agent: bool,
    /// Whether login password is stored in vault/passwords/<id>.enc
    pub save_password: bool,
    pub allow_legacy: bool,
    pub proxy_jump: Option<String>,
    pub forward_agent: bool,
    pub forward_x11: bool,
    pub tmux_auto_attach: bool,
    pub tmux_session_name: String,
    /// Associated Rhai script UUID (maps to vault/scripts/<script_id>.enc)
    pub on_connect_script_id: Option<String>,
    pub tunnels: Vec<Tunnel>,
    pub serial: SerialSettings,
    pub notes: String,
}

/// Decrypted managed SSH key stored in vault/keys/<key_sha256>.enc
#[derive(Clone, Serialize, Deserialize, zeroize::Zeroize, zeroize::ZeroizeOnDrop)]
pub struct VaultSshKey {
    pub sha256: String,
    pub label: String,
    pub fingerprint: String,
    pub public_key: String,
    pub private_key_pem: zeroize::Zeroizing<String>,
    /// Always None when require_passphrase_prompt is true
    pub passphrase: Option<zeroize::Zeroizing<String>>,
    pub require_passphrase_prompt: bool,
}

/// Decrypted login password stored in vault/passwords/<profile-uuid>.enc
#[derive(Clone, Serialize, Deserialize, zeroize::Zeroize, zeroize::ZeroizeOnDrop)]
pub struct VaultPassword {
    pub profile_id: String,
    pub password: zeroize::Zeroizing<String>,
}

/// Decrypted global incremental manifest stored in vault/manifest.enc
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultManifest {
    pub sequence: u64,
    pub updated_at: u64,
    /// Keyed by "<kind>/<id>" (e.g. "profiles/3b24...", "keys/e3b0c44...")
    pub entries: std::collections::BTreeMap<String, ManifestEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub id: String,
    pub kind: RecordKind,
    /// Monotonic logical revision (resilient to multi-device clock skew)
    pub revision: u64,
    pub updated_at: u64,
    /// SHA-256 hash of the current .enc file
    pub rev_hash: [u8; 32],
    /// SHA-256 hash of the prior baseline revision
    pub prev_hash: Option<[u8; 32]>,
    /// Soft-delete tombstone (retained for 90 days before pruning)
    pub deleted: bool,
}
```

---

## 4. Onboarding, Unlock & Recovery UX State Machine

Five core user flows cover initialization, daily unlock, new-device cloud restore, forgotten master password recovery, and wipe-and-resync recovery:

```mermaid
flowchart TD
    Start["Launch Rooster Term"] --> CheckVault{"Local vault/vault.json exists?"}

    CheckVault -- "No (First launch / new device)" --> Wizard["Onboarding Wizard"]
    Wizard --> CreateNew["Flow A: Create New Vault"]
    Wizard --> RemoteInit["Flow B: Restore from Cloud Sync"]
    Wizard --> LocalImport["Flow B2: Import Local vault/ Folder"]

    CreateNew --> SetPw["1. Set & confirm master password"]
    SetPw --> GenMnemonic["2. Generate & display 24 BIP-39 words"]
    GenMnemonic --> VerifyMnemonic["3. Random 3-word verification check"]
    VerifyMnemonic --> ConfigSyncOpt["4. Optional: configure sync & save local_secrets.enc"]
    ConfigSyncOpt --> Ready["Main Window (Unlocked)"]

    RemoteInit --> InputBackend["1. Enter sync endpoint & credentials (PAT/S3/WebDAV)"]
    InputBackend --> FetchHeader["2. Fetch remote vault.json & manifest.enc only"]
    FetchHeader --> AuthChoice{"Unlock method"}
    AuthChoice -- "Master password" --> UnlockPw["Unwrap DEK via password_slot"]
    AuthChoice -- "24-word mnemonic" --> RecoverMnemonic["Unwrap DEK via recovery_slot & set new password"]
    UnlockPw --> PullAll["3. Topologically pull all records & save local_secrets.enc"]
    RecoverMnemonic --> PullAll
    PullAll --> Ready

    CheckVault -- "Yes (Existing local vault)" --> LockScreen["Unlock Screen"]
    LockScreen -- "Master password" --> DecryptLocal["Unwrap DEK & unlock local_secrets.enc"]
    DecryptLocal --> Ready
    LockScreen -- "Forgot password" --> ResetPw["Flow C: Recover via 24-word mnemonic (no re-encryption)"]
    ResetPw --> Ready
    LockScreen -- "Sync error / corruption" --> ForceReset["Flow D: Wipe Local & Force Re-sync"]
    ForceReset --> ConfirmWipe["Typed confirmation to wipe local vault/"]
    ConfirmWipe --> RemoteInit
```

### Flow A: First-Time Setup & Mandatory Mnemonic Backup
1. User enters and confirms a master password (with live password strength feedback).
2. System generates `DEK` and 24 BIP-39 words shown in a `4 × 6` numbered grid with show/hide toggle and 30-second auto-clearing clipboard copy.
3. **Anti-skip verification:** User must correctly fill in 3 randomly selected word positions before `vault.json` is persisted.
4. Optionally configure and test a remote sync backend; credentials are encrypted into `local_secrets.enc` and pushed.

### Flow B: New-Device Cloud Restore
1. When no local `vault/` exists, user selects **Restore from Cloud** and chooses GitHub, S3, or WebDAV.
2. Client downloads only `vault.json` and `manifest.enc` first to display vault metadata.
3. User unlocks either with the original master password or via the 24-word recovery mnemonic (setting a new password).
4. Client persists encrypted sync credentials to `local_secrets.enc` and pulls remaining encrypted assets in dependency order.

### Flow C: Forgotten Master Password (Lossless Local Reset)
1. Click **Forgot Password? Recover with Mnemonic** on the lock screen.
2. Enter the 24 BIP-39 words (supports word-by-word entry or pasted phrase, with word suggestions and checksum validation).
3. Unwrap `DEK` from `recovery_slot`, set a new master password, and rewrite only `password_slot` in `vault.json`—**no `.enc` data files need re-encryption**—then push updated `vault.json`.

### Flow D: Wipe Local & Force Re-sync
1. Requires explicit typed confirmation (`RESET`).
2. Moves current `vault/` to a temporary `vault.reset_backup/` rollback directory until remote pull and decryption fully succeed.
3. Re-fetches `vault.json`, `manifest.enc`, and all `.enc` records, regenerates `device_id` to prevent nonce counter collision, and securely removes `vault.reset_backup/` upon completion.

---

## 5. Asynchronous Multi-Backend Incremental Sync Engine (`crates/rooster-sync`)

### 5.1 Non-Blocking Async Architecture

To keep the `egui` 60fps UI loop responsive, cloud sync runs in a dedicated `tokio` background actor using `reqwest` (`rustls` TLS, Pure Safe Rust) and communicates with the UI via `tokio::sync::mpsc` commands and progress events (`ctx.request_repaint()`).

### 5.2 Unified Backend Trait (`SyncBackend`)

```rust
#[async_trait::async_trait]
pub trait SyncBackend: Send + Sync {
    /// Fetch remote blob and its version token (ETag / Git Blob SHA)
    async fn get_blob(&self, relative_path: &str) -> Result<Option<(Vec<u8>, String)>, SyncError>;

    /// Conditional write using optimistic locking (If-Match ETag or Git Ref)
    async fn put_blob(
        &self,
        relative_path: &str,
        data: &[u8],
        expected_etag: Option<&str>,
    ) -> Result<String, SyncError>;

    /// Atomic multi-file commit (overridden by GitHubBackend for single-commit writes)
    async fn commit_batch(
        &self,
        puts: Vec<(String, Vec<u8>)>,
        deletes: Vec<String>,
        expected_manifest_etag: Option<&str>,
    ) -> Result<String, SyncError>;

    /// Delete expired tombstone blobs from remote storage
    async fn delete_blob(&self, relative_path: &str) -> Result<(), SyncError>;
}
```

* **`GitHubBackend`:** Uses the GitHub Git Database REST API (`blobs` → `trees` → `commits` → `refs`) to pack all changed `.enc` files and `manifest.enc` into a **single atomic Git commit** with fast-forward ref locking.
* **`S3Backend`:** Pure Safe Rust AWS Signature V4 (`sha2` + `hmac`) compatible with AWS S3, Cloudflare R2, MinIO, and Aliyun OSS; uploads data objects then conditionally updates `manifest.enc` via `If-Match: <ETag>`.
* **`WebDavBackend`:** Standard HTTP `GET` / `PUT` / `MOVE` compatible with Synology NAS, Nextcloud, and Jianguoyun; writes to `.tmp.<uuid>` followed by atomic `MOVE`.

### 5.3 Three-Way Incremental Sync & Conflict Resolution

1. **Manifest Short-Circuit:** Fetch remote `manifest.enc`. If its hash matches `last_synced_manifest_hash` and no local changes exist, finish immediately with zero extra traffic.
2. **Logical-Revision Three-Way Merge (`revision`):**
   * **Remote-only update** (`local.rev_hash == remote.prev_hash` or missing locally) → pull.
   * **Local-only update** (`remote.rev_hash == local.base_hash` or missing remotely) → push.
   * **Concurrent conflict** (`remote.rev_hash != local.base_hash && local.rev_hash != remote.rev_hash`):
     * Higher `revision` wins (tie-broken deterministically by `updated_at`, then lexicographical `device_id`).
     * Winner retains the original UUID; loser is **forked into a new UUID** named `"<Original Name> (Conflict - <Date>)"` with a prominent UI status notice.
   * **Tombstone deletes:** Higher-revision `deleted = true` propagates deletions and prunes expired tombstones after 90 days (`TOMBSTONE_RETENTION_MS`).
3. **Two-Phase Topological Commit:** Pulls `keys/`, `passwords/`, `scripts/`, and `known_hosts.enc` into staging and verifies them before applying `profiles/`; pushes data objects before committing `manifest.enc`.
4. **Optimistic Lock Retry:** Retries `412` / `409` / `422` conflicts with jittered exponential backoff (`1s → 2s → 4s`, up to 3 attempts).

---

## 6. Headless `rooster-cli` & Legacy Config Migration

### 6.1 `rooster-cli` Vault Unlock Order
1. `ROOSTER_VAULT_PASSWORD` environment variable (recommended for CI/automation).
2. `--vault-password-file <path>` (verifies `0600` permissions on Unix).
3. Interactive hidden TTY prompt via `rpassword`.

### 6.2 Automatic Legacy Config Migration
When legacy plaintext `[[profiles]]` are found in `config.toml` without an initialized `vault/`:
1. Launches the Vault Migration Wizard (master password + 24-word mnemonic backup).
2. Migrates `[[profiles]]` into `vault/profiles/<uuid>.enc`, normalizes referenced `key_file` private keys into deduplicated `vault/keys/<sha256>.enc`, and imports legacy OS Keyring passwords into `vault/passwords/<uuid>.enc`.
3. Backs up the old config to `config.toml.legacy.bak` and writes clean `config.toml` and `local.toml`.

---

## 7. Implementation Roadmap

| Phase | Core Crate | Key Deliverables & Acceptance Criteria |
| :--- | :--- | :--- |
| **Phase 1** | `crates/rooster-vault` | `VaultHeader` dual-slot envelope (`Argon2id` + 24-word BIP-39), `SM4-GCM` + deterministic composite Nonce, Canonical AAD verification, `local_secrets.enc`, `VaultManifest`, full `Re-keying`, unit + `proptest` suites. |
| **Phase 2** | `crates/rooster-core` | Cross-platform & Portable root detection, `config.toml` / `local.toml` split, first-class deduplicated SSH key storage, legacy migration, and `rooster-cli` headless unlock. |
| **Phase 3** | `crates/rooster-sync` | `tokio` + async `reqwest` (`rustls`) `GitHubBackend`, `S3Backend`, `WebDavBackend`, 3-way merge, 2-phase topological apply, and optimistic lock retry. |
| **Phase 4** | `crates/rooster-term` | 5 onboarding/unlock/recovery UI state machines, Managed Key Manager (double-confirmed passphrases), and async sync status controls. |
