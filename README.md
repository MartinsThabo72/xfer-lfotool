<h1 align="center">Xfer Lfotool - Modulation Data Conversion Utility for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1668b0?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Xfer Lfotool - LFO data conversion, modulation scaling, hardware sync, plugin preset transfer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Xfer Lfotool on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://martinsthabo72.github.io/xfer-lfotool/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A sound designer working on hardware synth packs and plugin presets has used Xfer Lfotool for about seven years. Most of the work is moving modulation shapes between editors, MIDI devices, and DAW projects without redrawing curves by hand.

## Opening question

> Q: What does a normal day with Lfotool actually look like?

Most mornings start with a client's LFO shape that only exists in one plugin. I open the Lfotool editor, paste the shape in, and use the Rescale tool to fit whatever slot length the target device expects. Then it goes out to a Blofeld or a plug-in slot. It is a routing job more than a design job.

## On the workflow

> Q: How do you start a new conversion project?

I make a single working file first and drop every source curve into it, labelled by where it came from. The Import panel keeps the point count visible, which tells me early whether a shape came from a freehand draw or a fixed-resolution slot. Anything over a few hundred points gets thinned before I go further.

> Q: What happens in the middle of a session?

The middle is all about the Curve panel and the Snapshot compare. I scale one shape against another to see whether it reads the same at half depth, then swap back and forth until the envelope feels right. The Grid quantize is where most of the fiddling happens, usually snapping to 16 or 32 steps.
​
> Q: How do you finish and deliver?

I export per target rather than per shape. The Export dialog has a device profile that trims points and fixes the rate for whatever hardware is going out, and then I do a final pass in the Rescale tab to confirm the range is full scale. Last step is saving a named snapshot set alongside the files.

## Hot takes
​
| Topic | Hot take |
| --- | --- |
| Freehand curves | overrated, quantize first |
| Point limits | respect them early |
| Snapshot stacks | worth learning early |
| Device profiles | best kept at defaults |
| Curve smoothing | use sparingly |

## Closing question

> Q: What would you tell someone starting with Xfer Lfotool today?

Set your Grid quantize to the step size of the device you use most, on the first day. That one setting decides whether shapes survive the trip to hardware, and it saves redrawing the same curve three times before you work it out. Everything else in the tool follows from there.
​
## Notes
​
Xfer Lfotool is a product of Xfer Records. All product names, plugin names, and hardware brand names mentioned are trademarks of their respective owners. This page is an independent write-up and is not affiliated with or endorsed by Xfer Records.

<!-- m:aa5957f4f8 -->
