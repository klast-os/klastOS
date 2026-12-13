# Chapter 5: Networking, Encrypted Web (`klast`) & Console E-mail

## 5.1 `NetActor` Internals: `smoltcp`, Hardware RNG & TLS 1.3

Networking in KlastOS is encapsulated inside **`NetActor<D: NetDevice, R: RngSource, C: ClockSource>`** (`crates/services/src/net.rs`, `ActorId(3)`), providing a complete `#![no_std]`, `#![forbid(unsafe_code)]` IPv4 and **TLS 1.3** transport service to user-space actors via typed messages (`NetQueryStatus`, `NetSyncNtp`, `NetSetEpoch`, `NetIcmpPing`, and `HttpFetchRequest` / `HttpFetchResponse`).

```text
+-----------------------+     +-----------------------+     +------------------+
|  KlastBrowserActor    |     |      ShellActor       |     |   MailActor      |
|  ("klast" GUI Reader) |     | (fetch / ping / ntp)  |     | (Milestone 7)    |
+-----------+-----------+     +-----------+-----------+     +--------+---------+
            \                             |                          /
             +----------------------------+-------------------------+
                                          | Message::HttpFetchRequest / Net*
                                          v
             +------------------------------------------------------+
             |                NetActor ("net", #3)                  |
             |  - embedded-tls 0.17: TLS 1.3 (AES-128-GCM-SHA256)   |
             |  - KlastEpochClock + KlastTlsTimeValidator           |
             |  - Bcm283xRng (HRNG 0x104000 + ChaCha20 CSPRNG)      |
             |  - smoltcp 0.12: TCP (32 KiB), UDP, DNS, DHCP, ICMP  |
             +----------------------------+-------------------------+
                                          | klastos_hal::NetDevice (L2 Frames)
                     +--------------------+--------------------+
                     |                    |                    |
          +----------+---------+ +--------+---------+ +--------+---------+
          |   SlipNetDevice    | |  CYW43 SDIO WiFi | | USB CDC-ECM NIC  |
          | (RFC 1055 / UART1) | | (brcmfmac blobs) | | (DWC2 OTG Gadget)|
          +--------------------+ +------------------+ +------------------+
```

### Key Cryptographic & Protocol Subsystems

1. **TCP/IPv4 Stack (`smoltcp 0.12`):**
   - Configured with `medium-ethernet`, `proto-ipv4`, `proto-dhcpv4`, `proto-dns`, `socket-icmp`, `socket-udp`, and `socket-tcp` (`32 KiB` RX and `32 KiB` TX ring buffers per active stream).
   - **Zero-Config DHCPv4 + Deterministic Fallback:** At boot, `NetActor` initiates DHCPv4 discovery. If no DHCP offer arrives within `1.5 seconds`, it configures static IPv4 `10.0.2.15/24` (gateway `10.0.2.2`, DNS `10.0.2.3`), matching `tools/slip_gateway.py` and QEMU user-mode networking conventions.
   - **Automatic SNTPv4 Wall-Clock Sync:** Upon link readiness (or when `net ntp` is run), `NetActor` queries an NTP server over `UDP/123` (local port `12300`) and updates the atomic `KlastEpochClock` (`DEFAULT_BOOT_EPOCH_SECS = 1_796_680_800` fallback), enabling both X.509 certificate validity checks and accurate FAT32 file modification timestamps.
2. **Cryptographic Entropy (`Bcm283xRng` — `crates/bcm283x/src/rng.rs`):**
   - Drives the Broadcom Hardware Random Number Generator at `PERIPHERAL_BASE + 0x0010_4000` (`RNG_HW_WARMUP_COUNT = 0x0004_0000`, discarding initial warm-up words) and whitens output by XORing hardware entropy into a **20-round ChaCha20 CSPRNG** seeded with `SystemTimer` jitter (`SplitMix64`). Even inside QEMU (where the BCM283x HRNG peripheral is unemulated), `Bcm283xRng` falls back smoothly without hanging boot.
3. **Pure-Rust TLS 1.3 (`embedded-tls 0.17`):**
   - `NetActor` negotiates **TLS 1.3** (`Aes128GcmSha256`, ephemeral X25519 ECDHE key exchange, `16,640 B` RX record buffer, `4,096 B` TX record buffer) directly in-kernel-space without OpenSSL or C bindings, enforcing a non-blocking `6.0 second` (`NET_OP_TIMEOUT_US`) cooperative deadline so slow remote servers never stall the GUI.

---

## 5.2 CYW43 Wi-Fi Firmware Bootstrap & Wireless Configuration

Raspberry Pi Zero W (`CYW43430` / `BCM43438`) and Raspberry Pi Zero 2 W (`CYW43436`) use an on-board Cypress/Broadcom FullMAC Wi-Fi transceiver over SDIO (`GPIO 34..39`) that requires uploading ~400 KiB of proprietary firmware and board NVRAM text parameters at every cold boot.

### Non-Blocking Boot Firmware Pipeline (`WifiBootstrapActor`, `v0.1.0` Live)

Rather than embedding 800+ KiB of proprietary blobs inside the GPLv3 `kernel.img` / `kernel8.img` binaries, KlastOS loads them dynamically from `/firmware/` on the FAT32 SD card:

1. Run **`make fetch-firmware`** on your host computer before flashing the SD card; this stages `brcmfmac43430-sdio.{bin,txt}` and `brcmfmac43436-sdio.{bin,txt}` into `/firmware/`.
2. At boot, `WifiBootstrapActor` (`crates/services/src/firmware.rs`, `ActorId(2)`, `"wifi-fw"`) starts in **`ActorLifecycleState::WaitingForFirmware`** (`FW_WT` in `top`) and sends `StorageCmd::ReadBlob` to `StorageActor`.
3. `StorageActor` streams both files in `2,048`-byte (`4`-sector) cooperative chunks (`StorageEvent::BlobChunk`), computing an IEEE 802.3 **CRC-32** (`0xEDB8_8320`) digest before `WifiBootstrapActor` transitions to **`ActorLifecycleState::Ready`**.
4. Inspect or hot-reload firmware blobs anytime from the shell:
   ```text
   klastos> fw status
   klastos> fw reload
   ```

### Wireless Association & `/wifi.conf` (Milestone 7 `WifiActor` Data Plane)

Building directly atop `WifiBootstrapActor`'s verified firmware images, the Milestone 7 `CYW43` SDIO `NetDevice` driver (`WifiActor`) reads persistent WPA2-PSK credentials from **`/wifi.conf`** on the FAT32 root:

```ini
# /wifi.conf — KlastOS Wireless Station Configuration
ssid = "MochiWorkshop_2G"
psk  = "correct-horse-battery-staple"
country = "RO"
dhcp = true
```

Interactive CLI workflow once SDIO association is active (`v0.1.0` systems over UART/QEMU use `net status`, `net ntp`, and `make run-net` immediately):
- `fw status` — Verify CYW43 firmware & NVRAM CRC-32 readiness.
- `wifi scan` *(Milestone 7)* — Perform active 2.4 GHz 802.11 b/g/n SSID scan via CYW43 ioctl mailbox.
- `wifi connect <ssid> [psk]` *(Milestone 7)* — Associate WPA2-PSK and trigger `NetActor` DHCPv4 + SNTPv4 sync.

---

## 5.3 User Guide: `klast` Distraction-Free Web & Markdown Browser

Launched via **`klast [url_or_path]`** (alias `browser`), **`KlastBrowserActor`** (`crates/services/src/browser.rs`) embeds the shared `#![no_std]` + `alloc` **`klast-core`** document engine (`vendor/klast/crates/klast-core`, maintained in the standalone `https://github.com/klast-os/klast` submodule and shared with the cross-platform `klast` desktop browser for Linux, BSD, macOS, and Windows). It natively parses **HTML, Markdown, and Gemtext** documents, lays them out via `klast_core::layout_document` using the `MIDNIGHT_READER` palette, and emits retained `DrawList` commands to `CompositorActor`. Running `klast` with no arguments opens `/bookmarks.md`, providing instant links to both the **KlastOS System Manual** (`/os-manual/`) and the **KlastScript Programming Textbook** (`/manual/`), as well as HTTPS web endpoints.

### Privacy Rewriter & Bloat Stripper

Every remote link passes automatically through `klast`'s deterministic sanitizer (`rewrite_url`):
1. **Tracker Parameter Stripping:** Removes `utm_*`, `fbclid`, `gclid`, `dclid`, `msclkid`, `twclid`, `yclid`, `mc_cid`, `mc_eid`, `igshid`, `si`, `_hsenc`, `_hsmi`, `vero_id`, `spm`, `ref_src`, and `ref_url`.
2. **Lightweight Frontend Rewriting:** Automatically rewrites heavy JavaScript portals to clean semantic frontends:
   - `wikipedia.org` / `<lang>.wikipedia.org` $\rightarrow$ **`<lang>.m.wikipedia.org`**
   - `reddit.com` / `www.reddit.com` / `new.reddit.com` $\rightarrow$ **`old.reddit.com`**
3. **DOM Ad & Cookie-Banner Pruning:** The streaming single-pass HTML parser discards `<script>`, `<style>`, `<svg>`, and any subtree whose `id` or `class` matches `COOKIE_TRACKER_PATTERNS` (`cookie-banner`, `onetrust`, `cookiebot`, `gdpr-banner`, `newsletter-popup`, `ad-banner`).

### `klast` Keyboard Navigation & Offline Archival

| Key / Command | Action in `KlastBrowser` |
| :--- | :--- |
| **`j` / `k`** or **Up / Down** | Scroll document down or up by 2 lines. |
| **`Space` / `d` / `PgDn`** | Scroll down one full viewport page. |
| **`u` / `PgUp`** | Scroll up one full viewport page. |
| **`gg` / `G`** (`Home` / `End`) | Jump to top (`0%`) or bottom (`100%`) of document. |
| **`g`** $\rightarrow$ `<number>` + `Enter` | Follow numbered hyperlink badge **`[1]`**, **`[2]`**, ... (works across HTTPS links and local FAT32 `.md` chapters!). |
| **`o`** $\rightarrow$ `<url\|path>` + `Enter` | Open any new `https://` URL or `/path/to/file.md` directly. |
| **`b`** or **`Backspace`** | Navigate backward in session history (`[Back:N]`). |
| **`r`** | Reload the current URL or FAT32 file. |
| **`s`** | **Save Offline Markdown:** Serializes the parsed `DomNode` AST into clean, tracker-free Markdown (`render_dom_to_markdown`) and saves it persistently under **`/bookmarks/<slug>.md`** via `StorageActor`! |
| **`q`** or **`Ctrl+C`** | Close the `KlastBrowser` window and return focus to `ShellActor`. |

---

## 5.4 Console E-mail Architecture (`MailActor` — Milestone 7 Specification)

In keeping with KlastOS's distraction-free, text-first philosophy, e-mail is designed not as a bloated HTML webmail tab, but as an isolated **`MailActor`** communicating over `NetActor`'s pure-Rust TLS 1.3 TCP sockets (`IMAPS` on port `993` for inbox retrieval and `SMTPS` on port `465` for outbound submission).

### `/mail.conf` Configuration Schema

Store credentials on the FAT32 SD card root in **`/mail.conf`** (editable inside KlastOS via `edit /mail.conf`):

```ini
# /mail.conf — KlastOS Plain-Text TLS 1.3 Mail Configuration
real_name  = "Alex Explorer"
address    = "alex@example.org"
imap_host  = "imap.example.org"
imap_port  = 993
smtp_host  = "smtp.example.org"
smtp_port  = 465
username   = "alex@example.org"
password   = "app-specific-token-here"
inbox_limit = 20
```

### Planned `mail` CLI Workflow

- **`mail list`** — Connects over TLS 1.3 IMAPS, fetches the latest `inbox_limit` `ENVELOPE` headers (`SELECT INBOX`, `FETCH`), and prints a compact sender/date/subject table without downloading megabyte attachments.
- **`mail read <id>`** — Fetches the `text/plain` MIME part of message `<id>` (or converts `text/html` via `klast`'s `render_body_as_plain_text` stripper) into the built-in 20-line terminal pager, with optional archival to `/mail/<id>.md`.
- **`mail send <to> <subject>`** — Opens a clean composition buffer (or reads `/mail/draft.txt` written in `KlastEdit`) and transmits an RFC 5322 `text/plain; charset=utf-8` message over TLS 1.3 `SMTPS` (`AUTH PLAIN`).
