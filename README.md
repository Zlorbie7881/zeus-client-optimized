<p align="center">
  <img src="launcher/assets/logos/zeus-circle.png" alt="Zeus Client" width="180">
</p>

<h1 align="center">Zeus Client</h1>

<p align="center">
  <b>Optimized Rust-powered Minecraft client &amp; custom launcher.</b><br>
  Play on your existing worlds and servers with native performance and an Olympian Obsidian &amp; Metallic Sapphire interface.
</p>

<p align="center">
  <a href="https://github.com/Zlorbie7881/zeus-client-optimized/releases"><b>Releases</b></a> ·
  <a href="#features"><b>Features</b></a> ·
  <a href="#building-from-source"><b>Building from Source</b></a> ·
  <a href="#license--notices"><b>License</b></a>
</p>

<p align="center">
  <sub>You need your own copy of Minecraft: Java Edition. Zeus Client ships no copyrighted Minecraft assets and builds from your legitimate installation.</sub>
</p>

---

## Features

- **Custom Olympian Interface:** Built around an obsidian-navy and metallic sapphire aesthetic with an animated midnight mountain sky, framed Hero Banner Card, branded sidebar crest, and crisp architectural controls.
- **Native Rust Performance:** Fast startup, high frame rates, extended chunk render distances, HDR, dynamic lights, shader packs, and controller support.
- **Full Instance & Content Manager:** Manage Zeus Edition and Java Edition instances, mods, resource packs, shaders, worlds, saved servers, screenshots, and live logs from one place.
- **Secure Microsoft Sign-In:** Standard OAuth2 device-code authentication with OS keychain token storage and Minecraft: Java Edition ownership verification.
- **Multiplayer & Hosting:** Play on vanilla and Rust-powered servers, over LAN, via invite codes, or host your own server directly from the launcher.

---

## Requirements

- **Minecraft: Java Edition:** A legitimate Microsoft account owning Minecraft: Java Edition. Zeus Client does not include any Mojang game files.
- **Supported Platforms:** Windows (x64 / ARM64), macOS 12 or later, Linux (x86-64).

---

## Building from Source

```bash
git clone https://github.com/Zlorbie7881/zeus-client-optimized.git
cd zeus-client-optimized
cargo build --manifest-path launcher/Cargo.toml --release --locked
```

> **Note:** On Windows, static CRT linking (`-C target-feature=+crt-static`) is recommended for portable release builds. The built-in Azure Application ID can optionally be overridden at build or run time via `HORIZON_MSA_CLIENT_ID`.

---

## License & Notices

Zeus Client is released under the [GNU Lesser General Public License v3.0 or later](LICENSE), with earlier MIT-licensed portions remaining available under the [MIT license](LICENSES/MIT.txt). Third-party dependencies retain their respective licenses as listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Built on the open-source [Horizon](https://github.com/horizon-rust/horizon) Rust Minecraft engine and launcher architecture.

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft under the <a href="https://www.minecraft.net/en-us/eula">Minecraft EULA</a>.</sub>
