<h1 align="center">Waves F6 Rta - Floating-Point Dynamic EQ on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-44cc11?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Waves F6 Rta - dynamic EQ, real-time analyzer, per-band compression, parametric EQ</i></p>

<p align="center"><img src="./assets/cover.png" alt="Waves F6 Rta on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Open the Setup Guide</h2>
​
<p align="center">
  <a href="https://sandstudio6658.github.io/waves-f6-rta/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Waves F6 Rta is a floating-point dynamic EQ with a real-time analyzer in one window.
* Load it on a track and shape six bands while watching the spectrum move.
* Press play and each band compresses only when its frequency range exceeds threshold.

## First 3 clicks
​
1. Click the band node in the analyzer graph to select it, then drag to set frequency and gain.
2. Click the Dynamics section on the selected band and drag the threshold handle down until the gain reduction meter moves.
3. Click the analyzer toggle at the top right to freeze the curve and compare before and after.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | Reset all bands to flat |
| Ctrl+S | Save the current preset |
| Ctrl+Z | Undo the last band edit |
| Ctrl+Shift+Z | Redo the last band edit |
| Ctrl+A | Toggle the real-time analyzer on or off |
| Ctrl+H | Hold the analyzer peak curve |
| B | Add a new EQ band |
| Delete | Remove the selected band |
| Tab | Cycle to the next band |
| Space | Bypass the plugin |

## Next steps

* **Save your own preset** - Dial in a vocal chain and store it as a user preset for recall.
* **Sidechain a band** - Route a kick into band two so the low end ducks on every hit.
* **Match two tracks** - Copy a band's dynamic settings onto a second instance for consistency.

## FAQ

### Can I run the analyzer without audio passing through the plugin?
Yes, the analyzer reads the incoming signal and stays active whenever the plugin is instantiated, even at low levels.

### How many bands can compress at the same time?
All six bands can run their own compression independently, each with its own threshold, range, and attack.

### Does the plugin add latency to my session?
Waves F6 Rta reports its latency to the host, so any delay is compensated automatically during mixing.

## Notes

Waves and F6 are trademarks of Waves Audio Ltd. This page is an unofficial quick-start reference and is not affiliated with or endorsed by Waves Audio.

<!-- m:e445d8a0da -->
