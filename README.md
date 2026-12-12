<h1 align="center">Uad Manley Massive Passive - Passive Tube EQ Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ea580c?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Uad Manley Massive Passive - passive tube EQ, mastering equalizer, UAD plugin, tonal shaping</i></p>

<p align="center"><img src="./assets/cover.png" alt="Uad Manley Massive Passive on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Windows Install Guide</h2>

<p align="center">
  <a href="https://branch-link-sync.github.io/uad-manley-massive-passive/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Uad Manley Massive Passive

Uad Manley Massive Passive is a Windows plugin from Universal Audio that emulates the Manley Laboratories Massive Passive passive tube equalizer. It delivers broad shelving and bell shaping across four bands, aimed at mastering and mix bus work inside a UAD host.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 or Ryzen 7 |
| RAM | 8 GB | 16 GB |
| GPU | Any DirectX 11 capable adapter | Dedicated GPU, 2 GB VRAM |
| Storage | 500 MB free | 2 GB free SSD |
| Host | VST3 or AAX 64-bit DAW | UAD-2 or Apollo hardware for DSP |

## Recipes

### Recipe 1: Cut mud on a master bus

Trim low-mid buildup before final limiting.

1. Insert Uad Manley Massive Passive on the master bus and open the plugin window.
2. Set the low-mid band to Bell and dial the frequency near 250 Hz.
3. Lower that band gain by 1 to 2 dB and widen the bandwidth slightly.
4. A/B against bypass with the host's bypass button to confirm the cleanup.

**Gotcha:** Wide bandwidths on the low-mid band can scoop the body out of the mix, so keep cuts shallow.
​
### Recipe 2: Add air with the high shelf

Open up the top end without harshness.
​
1. Switch the high band to Shelf mode and set its frequency around 10 kHz.
2. Raise gain in small steps while watching a spectrum analyzer on the master.
3. Reduce the shelf gain if cymbals start to sizzle.
4. Save the adjusted setting as a preset in the plugin preset menu.

**Gotcha:** The passive shelf curve affects a wide region, so a 2 dB lift can sound like much more on bright sources.

### Recipe 3: Match gain after EQ moves

Keep loudness consistent so comparisons stay honest.

1. Note the output level before touching any band.
2. Make your EQ boosts and cuts across the four bands.
3. Use the plugin output trim to compensate for any net gain change.
4. Toggle bypass repeatedly and confirm the perceived level matches.

**Gotcha:** Boosts and cuts across multiple bands rarely cancel out, so recheck the trim after every band change.

### Recipe 4: Shape a kick drum track
​
Give a kick more weight and click using the low and high bands.

1. Insert the plugin on the kick channel and enable the low shelf.
2. Set the low shelf near 60 Hz and add gain for weight.
3. Switch the high band to Bell near 4 kHz and lift for click.
4. Narrow the high bell bandwidth so only the beater transient is touched.

**Gotcha:** Stacking a low shelf boost with a low-mid bell boost can overload the channel, so watch the meter.

### Recipe 5: Save and recall a mastering chain preset

Reuse a trusted mastering setup across projects.

1. Dial in your bands, then open the preset dropdown in the plugin header.
2. Choose Save Preset and give it a descriptive name such as MasterWarm.
3. Switch to another project and load the DAW's mastering template.
4. Load the saved preset from the dropdown and verify band settings match.

**Gotcha:** Presets store band values but not host gain staging, so rebalance the master fader after loading.

### Recipe 6: Automate a band in the DAW

Move one EQ band over time instead of leaving it static.

1. Right-click the band gain control and choose the host's automate option.
2. Arm the parameter in the DAW automation lane.
3. Draw a slow curve that lifts the high shelf across the final chorus.
4. Play back and watch the plugin window to confirm the knob follows the curve.

**Gotcha:** Automating frequency and gain on the same band can cause stepping artifacts, so smooth the lane points.

## FAQ

### Does Uad Manley Massive Passive run without UAD hardware?

Yes, the native version processes on the CPU, while UAD-2 and Apollo owners can run it on DSP hardware.

### How many bands does the plugin expose?

Four bands with selectable shelf and bell shapes, plus low and high cut filters, mirroring the hardware layout.

### Can I use it on individual tracks as well as the master?

It works on any insert, though its broad curves are usually reserved for buses and the master chain.

### Does the plugin support preset sharing between projects?

Presets save through the plugin's own preset menu and reload in any project that hosts the same plugin.

## Notes

Manley Laboratories and Universal Audio are trademarks of their respective owners. Uad Manley Massive Passive is a Universal Audio product, and this page describes its Windows use only.

<!-- m:966e7e5f28 -->
