<p align="center">
  <img src="docs/assets/banner.svg" alt="Relic" width="100%">
</p>

<p align="center">
  A self-hosted daemon and launcher for private modded Minecraft servers.
</p>

<p align="center">
  <a href="https://github.com/redstone-md/relic/actions/workflows/ci.yml"><img src="https://github.com/redstone-md/relic/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/redstone-md/relic/releases/latest"><img src="https://img.shields.io/github/v/release/redstone-md/relic?include_prereleases&label=release&color=fb7013" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-fb7013" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/rust-1.88%2B-fb7013" alt="Rust 1.88 or newer">
</p>

Relic keeps a modded server and its players on the same modpack. You run one
daemon on your machine; it installs and supervises the Minecraft servers,
serves the modpack, holds the player accounts and carries its own admin panel.
Players get one launcher: they type your address, sign in and press Play. The
launcher installs the game, the loader and Java, downloads only the files that
changed and starts the game.

<p align="center">
  <img src="docs/screenshots/launcher.png" alt="The launcher: server list, news, account and the Play button" width="820">
</p>

## What it does

**Daemon** (`admin-core`)

- Runs several Minecraft servers side by side, each with its own version,
  loader, port, memory limit and modpack.
- Installs the server jar, Fabric, Quilt, Forge or NeoForge and the matching
  Temurin Java runtime by itself. Minecraft 1.12.2 and newer.
- Live console, automatic restart after a crash with a growing delay, crash
  reports, scheduled world backups.
- A file manager with a trash, worlds and player lists.
- Game rules with pictures: the message and icon are edited in a copy of the
  multiplayer list, view distances on a map of chunks, and ready styles fill in
  several settings at once.
- Mods from an upload or a search of Modrinth and CurseForge; whole
  modpacks from either catalogue or from a `.mrpack` or CurseForge zip.
  Each jar is inspected to tell client-only, server-only and
  shared mods apart.
- Player accounts with invites, skins and capes. Servers and clients
  authenticate against the daemon through
  [authlib-injector](https://github.com/yushijinhun/authlib-injector).
- One binary with the panel inside; all state in one folder, SQLite included.

**Launcher** (`relic-launcher`)

- Finds the daemon from a domain name, then shows your servers, news and links.
- Installs Minecraft, the loader and Java into its own folder and leaves the
  system alone.
- Syncs the modpack by SHA-256: downloads what changed, removes what was
  dropped, resumes interrupted downloads. Optional mods are the player's
  choice; what else players may add is a per-server policy.
- Takes its colors and its background scene or banner from the server. The
  player picks one of four looks, each with a home screen of its own.
- Updates itself from GitHub releases and refuses a build that is not signed
  with the project's key.
- Installers for Windows, macOS and Linux. English and Russian.

## Screenshots

<p align="center">
  <img src="docs/screenshots/panel.jpg" alt="The panel's overview: host graphs and every server in front of its landscape" width="820">
</p>

| | |
|---|---|
| ![Server console](docs/screenshots/console.png) | ![Game rules](docs/screenshots/rules.png) |
| ![File manager](docs/screenshots/files.png) | ![Instance settings](docs/screenshots/settings.png) |

## Run the daemon

Grab `relic-admin-*` for your system from the
[releases page](https://github.com/redstone-md/relic/releases) and start it:

```sh
RELIC_DATA_DIR=/var/lib/relic RELIC_BIND=127.0.0.1:8080 ./relic-admin-linux-x86_64
```

The first start prints a one-time setup token. Open the panel at the address
you bound, paste the token and create the administrator account. From there
the panel walks you through the first server.

| Variable | Default | Meaning |
|---|---|---|
| `RELIC_DATA_DIR` | `./data` | Where the database, mods, servers and backups live |
| `RELIC_BIND` | `0.0.0.0:8080` | Address of the panel and the launcher API |
| `RELIC_TRUST_PROXY` | off | Set to `1` behind a reverse proxy so rate limits see real client addresses |

### Docker

```sh
docker run -d --name relic \
  -p 8080:8080 -p 25565:25565 \
  -v relic-data:/data \
  ghcr.io/redstone-md/relic:latest

docker logs relic   # the setup token is here
```

Publish one more port for every extra server you create.

### systemd

[`deploy/relic.service`](deploy/relic.service) is a hardened unit; the
commands to install it are at the top of the file.

### TLS

The launcher talks to the daemon over HTTPS. Put a reverse proxy that
terminates TLS (Caddy, nginx, Traefik) in front of port 8080 and set
`RELIC_TRUST_PROXY=1`. Players type the domain; an optional
`_mcadmin._tcp` SRV record lets the panel live on another host or port.

## Give players the launcher

Send them the file for their system from the
[latest release](https://github.com/redstone-md/relic/releases/latest):

| System | File |
|---|---|
| Windows 10 and 11 | `relic-launcher-windows-x86_64-setup.exe` |
| macOS 11 and newer, Intel and Apple silicon | `relic-launcher-macos-universal.dmg` |
| Debian 12, Ubuntu 22.04 and newer | `relic-launcher-linux-x86_64.deb` |
| Fedora and its relatives | `relic-launcher-linux-x86_64.rpm` |
| Any other Linux | the command below |

```sh
curl -fsSL https://github.com/redstone-md/relic/releases/latest/download/install.sh | bash
```

The Windows installer and the script need no administrator rights, and the
launcher they install updates itself. One that came from a `.deb` or `.rpm`
cannot replace its own file; it says when a new version is out and opens the
download page. Removing the launcher keeps worlds and settings.

The builds carry no paid certificate, so each system asks once:

- Windows: "More info", then "Run anyway".
- macOS: open the app, close the warning, then "Open Anyway" in System
  Settings, Privacy & Security.

The plain `relic-launcher-*` binaries run without installing anything. On
first start the launcher asks for your domain and an invite code, if your
registration policy needs one.

### Looks

"Look" in the launcher's settings changes the home screen: Panorama, Shelf,
Island or Library. The server's colors apply to all four. A server without a
banner of its own gets one of five landscapes, picked in the panel.

<p align="center">
  <img src="docs/screenshots/launcher-looks.jpg" alt="The home screen in four looks: Panorama, Shelf, Island and Library" width="820">
</p>

## Build from source

You need Rust 1.88 or newer, Node 22 and pnpm 9. On Linux the launcher also
needs the development packages listed in
[`.github/workflows/ci.yml`](.github/workflows/ci.yml).

```sh
# The daemon embeds the panel, so build that first.
cd web && pnpm install --frozen-lockfile && pnpm build && cd ..

cargo build --release -p admin-core
cargo build --release -p launcher-client   # binary: relic-launcher
```

For work on the panel, run the daemon and then `pnpm dev` in `web/`; requests
to `/api` are proxied to `127.0.0.1:8080` (change it with `RELIC_DEV_API`).

```
crates/
  relic-proto       types shared by the daemon and the launcher
  relic-jar         reads mod metadata out of jars
  relic-mc          installs Minecraft, loaders and Java
  admin-core        the daemon
  launcher-client   the launcher
web/                the admin panel (React, built into the daemon)
deploy/             systemd unit
packaging/          installers of the launcher
docs/               product requirements (in Russian), images
```

## Releases and signing

Pushing a tag `vX.Y.Z` that matches the version in `Cargo.toml` builds every
binary and installer, signs each one with
[minisign](https://jedisct1.github.io/minisign/) and publishes a GitHub
release with `SHA256SUMS`. The public key is compiled
into the launcher, so only releases signed with the matching secret key are
accepted as updates.

A fork that wants its own update channel needs its own key pair:

```sh
minisign -G -W -p relic.pub -s relic.key
```

Store the contents of `relic.key` as the repository secret
`MINISIGN_SECRET_KEY` and the base64 line of `relic.pub` as the repository
variable `MINISIGN_PUBLIC_KEY`.

Official releases are signed with this key. To check a download by hand:

```sh
minisign -Vm relic-admin-linux-x86_64 -P RWSyEgh1DyLAkEkcgwO01yN3QxHzr/zphZZgqIXzyuw7EPdfhHdqWaUX
```

## What you are trusting

A Relic server hands its players code to run: mods, and the Java that runs
them. A player who types a domain into the launcher trusts whoever runs that
domain, the same way they would trust a modpack downloaded from them. Run the
daemon behind TLS, and only join servers run by people you know.

Security problems go through a
[private report](https://github.com/redstone-md/relic/security/advisories/new);
see [SECURITY.md](SECURITY.md).

## Contributing

Bug reports and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md)
covers the setup and the checks CI runs.

## Credits

- The launcher is set in [Rubik](https://github.com/googlefonts/rubik) by the
  Rubik Project Authors, SIL Open Font License 1.1.
- Its landscapes are made by the project itself, with
  [Blender](https://www.blender.org) and the scripts in `packaging/art`.

Details are in
[`crates/launcher-client/assets/CREDITS.md`](crates/launcher-client/assets/CREDITS.md).

## License

[MIT](LICENSE).

Relic is not an official Minecraft product and is not approved by or
associated with Mojang or Microsoft. It ships no game files; the game is
downloaded from Mojang's servers on the player's machine.
