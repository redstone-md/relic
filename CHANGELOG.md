# Changelog

Notable changes to Relic. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1] - 2026-12-28

### Fixed

- Creating an account in the launcher works after a failed try. The old error
  used to block the form until it was left and opened again.

## [0.1.0] - 2026-12-26

### Added

- Four looks for the launcher, picked in its settings: Panorama, Shelf, Island
  and Library. Each lays the home screen out in its own way.
- Installers for the launcher: a setup program for Windows, a disk image for
  macOS that runs on Intel and Apple silicon, `.deb` and `.rpm` packages, and
  an install script for any other Linux.
- The launcher works from the keyboard: Tab reaches every button, Escape goes
  back, and 1 to 9 pick a server on the home screen.
- A launcher that cannot replace its own file, such as one from a package,
  says when a new version is out and links to it.
- Panel: the message of the day is typed straight into a copy of the
  multiplayer list, in its colors, with alignment and a warning when a line is
  too wide. The server icon is cut from any picture or from the server's
  landscape.
- Panel: ready styles (with friends, public, one life, building) that fill in
  several game rules, picture cards for the game mode and difficulty, and a map
  of chunks for the view and simulation distances.
- Panel: players are shown with the head of their skin, which turns to the
  pointer.
- An icon for the launcher in Windows Explorer and in Linux docks.

### Changed

- The launcher is redrawn: a landscape and a floating island for each of the
  five scenes in place of the animated shaft, large type, rounded panels and
  one typeface, Rubik.
- The panel is redrawn to match the launcher: a sidebar with every server, each
  in front of its landscape, smooth graphs, a scene picker made of pictures and
  a preview that looks like the real launcher.
- The launcher moves: servers unfold, islands drift, the landscape, the buttons
  and the progress bar glide from one state to the next.
- The figure on the skin screen is smooth, and at rest costs nothing to show.
- The launcher no longer needs the Visual C++ runtime on Windows, and the
  Linux build runs on Debian 12 and Ubuntu 22.04.
- Launcher settings: optional mods, look and language share one row, and a
  small window scrolls instead of cutting the last row off.
- The home screen shows how many optional mods are on in place of a second
  online count.

### Fixed

- The panel's content policy blocked its smaller font files.
- Text on orange and other mid-tone accent colors is dark where white was
  hard to read.
- The whole reason a launch failed is in a tooltip; it used to be cut at two
  lines.
- The file dialog for a skin is translated.

## [0.0.1] - 2026-11-12

The first public release.

### Added

- Daemon that installs and supervises several Minecraft servers: Fabric,
  Quilt, Forge and NeoForge, Minecraft 1.12.2 and newer, with the matching
  Java runtime downloaded automatically.
- Admin panel built into the daemon: dashboard, live console, file manager
  with a trash, game rules, worlds, players, backups, news and settings, in
  English and Russian, with light and dark themes.
- Modpack management: uploads, `.mrpack` import, search of Modrinth and
  CurseForge, a modpack catalogue, optional mods and automatic detection of
  the side each mod belongs to.
- Player accounts with invites, password reset codes, skins and capes,
  served to the game through authlib-injector.
- Launcher for Windows, Linux and macOS that installs the game, syncs the
  modpack by hash, starts the game and updates itself from signed releases.
- Docker image, systemd unit and release builds signed with minisign.

[Unreleased]: https://github.com/redstone-md/relic/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/redstone-md/relic/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/redstone-md/relic/compare/v0.0.6...v0.1.0
[0.0.1]: https://github.com/redstone-md/relic/releases/tag/v0.0.1
