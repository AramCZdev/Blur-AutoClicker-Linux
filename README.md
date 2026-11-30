<div align="center">
  <p align="center">
    <a href="https://github.com/AramCZdev/Blur-AutoClicker-Linux/releases"><img src="https://img.shields.io/github/downloads/AramCZdev/Blur-AutoClicker-Linux/total?style=for-the-badge&label=downloads" alt="Downloads"></a>
    <img src="https://img.shields.io/github/package-json/v/AramCZdev/Blur-AutoClicker-Linux?style=for-the-badge&label=version" alt="Version">
    <img src="https://img.shields.io/github/license/AramCZdev/Blur-AutoClicker-Linux?style=for-the-badge" alt="License">
    <img src="https://img.shields.io/github/stars/AramCZdev/Blur-AutoClicker-Linux?style=for-the-badge&label=stars" alt="Stars">
    <a href="https://discord.gg/x8m4NjEaSs"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
  </p>

  

  # Blur Auto Clicker Linux

  **THIS IS NOT THE ORIGINAL PROJECT THIS IS JUST A FORK THAT MAKES IT RUN ON LINUX. CHECK OUT THE ORIGINAL PROJECT [HERE](https://github.com/Blur009/Blur-AutoClicker)**

> [!WARNING]
> **This is a modified version of [Blur009/Blur-AutoClicker](https://github.com/Blur009/Blur-AutoClicker).**
> Original work © Blur009, licensed under GPL-3.0. Linux/X11 port modifications © 2026 the
> Blur-AutoClicker-Linux contributors, also licensed under GPL-3.0. No affiliation or
> endorsement is implied by Blur009. Upstream remains the canonical Windows build; bug reports
> and feature requests for the Windows version belong there, not here.
>
> **This fork targets Linux only.** Win32 runtime paths are being replaced with X11
> implementations; until that work is complete, the merged upstream code is kept behind
> compatibility stubs so the project builds on Linux. There is no Windows build here and no
> plan for one.
>
> **Status: the Linux port is in progress.** The Rust workspace builds and its tests pass on
> Linux, and the first X11 mouse backend is in place. Global hotkeys, keyboard injection,
> window/process integration, pickers, and overlay behavior are still outstanding. The rest of
> this README describes the upstream Windows release. See
> [`docs/linux-port-plan.md`](docs/linux-port-plan.md) for the migration plan and phase status.

  <img src="https://github.com/Blur009/Blur-AutoClicker/blob/main/screenshots/advanced_dark.png" width="600"/>

  <p align="center"><em>An auto clicker that actually clicks at the speed you set.</em></p>
  
  <a href="https://ko-fi.com/blur009">
    <img src="https://ko-fi.com/img/githubbutton_sm.svg" alt="Donate on Ko-fi" width="350">
  </a>

  ---

  <a href="#features">Features</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#license">License</a>
  
  

</div>

---
Most auto clickers aren't accurate at high speeds. Set it to 50 CPS and you might get 40. Or 60. This one actually hits the speed you set. It also bundles the useful features from other auto clickers into one place, and adds a few extras. RAM is around 100mb and stays under 200mb (yes its a lot but sadly it cant be reduced due to Webview2).

---

## Features

**Simple Mode:**
- On/off indicator (logo turns green when running)
- Left, right, or middle mouse button
- Keyboard key pressing with case control
- Hold or toggle activation
- Customizable hotkeys

**Advanced Mode** (everything in Simple, plus):
- Adjustable click timing (duty cycle)
- Random CPS within a range
- Corner and edge stopping (auto-off near screen edges)
- Click and time limits
- Double clicks
- Position clicking (pick a spot, mouse moves and clicks there)
- Per second, minute, hour, or day


## Quick Start

<a href="https://github.com/Blur009/Blur-AutoClicker/releases/latest">
  <img src="https://github.com/machiav3lli/oandbackupx/blob/034b226cea5c1b30eb4f6a6f313e4dadcbb0ece4/badge_github.png" alt="Download from GitHub" height="50">
</a>

Installed to `%localappdata%/BlurAutoClicker/BlurAutoClicker.exe`.  
Config and stats are saved in `%appdata%/BlurAutoClicker`.


---

## FAQ

<details>
<summary><b>Why is CPS capped at 500?</b></summary>

Windows has a limit of around 500 CPS for mouse events. The timer resolution bottoms out at about 1ms (1000 CPS), but Windows also needs to do other things, so the practical limit is around 800 CPS. Since I can't guarantee that on every machine, it's set to 500. (A 1000 cps setting is available but not recommended.)
</details>

<details>
<summary><b>Windows SmartScreen warning?</b></summary>

The installer isn't signed, so Windows may show a SmartScreen warning. Tauri updater signing is separate from Windows Authenticode signing. See <a href="docs/windows-release-trust.md">docs/windows-release-trust.md</a> for details.
</details>

<details>
<summary><b>Can I build from source?</b></summary>

Yes — see <a href="BUILDING.md">BUILDING.md</a> for setup, build, and validation commands. For contributing guidelines, see <a href="CONTRIBUTING.md">CONTRIBUTING.md</a>.
</details>

---

## License

Licensed under the [GNU General Public License v3.0](LICENSE) — the licence is unchanged from
upstream. As a modified version, this fork is distributed under the same terms, with the changes
noted above and in [`CHANGELOG.md`](CHANGELOG.md).

## Note
*Everything in this section refers to the upstream Windows release and does not apply to this fork.*

This project has been accepted into Windows Package Manager (winget). You can install it with the command:

```powershell
winget install -e --id Blur009.BlurAutoClicker --source winget --silent
```
---
It has also been accepted into **Chris Titus Tech's winutils**.
https://github.com/ChrisTitusTech/winutil/pull/4383

---
This project is not code signed, so Windows may show a SmartScreen warning. See [microsoft](https://learn.microsoft.com/en-us/windows/security/operating-system-security/virus-and-threat-protection/microsoft-defender-smartscreen/) for information on SmartScreen. Importantly, a SmartScreen warning does not mean the software is malicious, it just means it is not code signed which is an expensive process.
