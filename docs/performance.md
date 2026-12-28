# Performance

How XylarBlox compares with [Sober](https://sober.vinegarhq.org) and [Quadra](https://github.com/QuadraHQ/Quadra) today, what makes it fast and what we're still working on. We publish the results we lose too.

**In short, on our test laptop:**

- **Against Sober:** at a 60 FPS cap XylarBlox has the smoother worst moments. Without a cap Sober is still ahead, and it uses less memory.
- **Against Quadra:** XylarBlox is about 36% faster and uses about 300 MB less memory, with both on their own defaults.

[Sober at 60 FPS](#sober-at-60-fps) · [Sober without a cap](#sober-without-an-fps-cap) · [Quadra](#quadra-without-an-fps-cap) · [What makes it fast](#what-xylarblox-does-to-be-fast) · [How we tested](#how-we-tested)

## Sober, at 60 FPS

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/performance/sober-60-low-dark.svg">
  <img src="../assets/performance/sober-60-low-light.svg" alt="1% low FPS at a 60 FPS cap: XylarBlox 46, Sober 37" width="860">
</picture>

| | XylarBlox | Sober | Better |
| --- | --- | --- | --- |
| Average FPS | 60 | 60 | Tie |
| **1% low FPS** (higher is smoother) | **46** | 37 | **XylarBlox, by 25%** |
| Slowest 1% of frames take at least | **19.6 ms** | 23.5 ms | **XylarBlox** |
| CPU (100% is one core) | 83% | 77% | Too close to call |
| Memory | 1.6 GB | **0.9 GB** | Sober |

Every XylarBlox match had a better 1% low than every Sober match, but it was only three each and close at the edges: the worst XylarBlox match (42.7) only just beat the best Sober match (42.4).

This is what it looks like frame by frame. For each app we took the match in the middle, not the best one:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/performance/frame-times-dark.svg">
  <img src="../assets/performance/frame-times-light.svg" alt="Time between frames over 8 seconds: the longest is 22 ms on XylarBlox and 31 ms on Sober" width="860">
</picture>

And these are those two matches:

<img src="../assets/performance/scene-sober.webp" alt="The same place in Flex Your FPS on XylarBlox and on Sober" width="860">

## Sober, without an FPS cap

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/performance/sober-uncapped-dark.svg">
  <img src="../assets/performance/sober-uncapped-light.svg" alt="Average FPS without a cap: XylarBlox 150, Sober 172" width="860">
</picture>

| | XylarBlox | Sober | Better |
| --- | --- | --- | --- |
| Average FPS | 150 | **172** | Sober, by 14% |
| 1% low FPS | 69 | **81** | Sober |
| CPU | 252% | 252% | Tie |
| Memory | 1.6 GB | **0.9 GB** | Sober |

## Quadra, without an FPS cap

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/performance/quadra-uncapped-dark.svg">
  <img src="../assets/performance/quadra-uncapped-light.svg" alt="Average FPS without a cap: XylarBlox 124, Quadra 91" width="860">
</picture>

| | XylarBlox | Quadra | Better |
| --- | --- | --- | --- |
| **Average FPS** | **124** | 91 | **XylarBlox, by 36%** |
| **1% low FPS** | **61** | 42 | **XylarBlox, by 44%** |
| CPU | 289% | **244%** | Quadra, while drawing fewer frames |
| **Memory** | **1.7 GB** | 2.0 GB | **XylarBlox** |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/performance/quadra-memory-dark.svg">
  <img src="../assets/performance/quadra-memory-light.svg" alt="Memory in use: XylarBlox 1,702 MB, Quadra 2,009 MB" width="860">
</picture>

<img src="../assets/performance/scene-quadra.webp" alt="The same place in Flex Your FPS on XylarBlox and on Quadra" width="860">

A separate match on each, with MangoHud on screen. Over ten seconds XylarBlox moved between 139 and 160 FPS and Quadra between 97 and 102. The RAM line is the whole computer's:

<img src="../assets/performance/mangohud-quadra.webp" alt="MangoHud showing 157 FPS on XylarBlox and 102 FPS on Quadra" width="860">

Much of this lead likely comes from the renderer. On this laptop XylarBlox picks OpenGL by itself, while Quadra starts with Metal. Quadra has an OpenGL setting too, so turning it on should close part of the gap. We haven't compared the two on graphics cards where both use Metal.

These matches used normal graphics, so don't compare them with the Sober ones above.

## What XylarBlox does to be fast

In the current release:

- **Picks the faster renderer.** On older built-in AMD graphics it uses OpenGL by itself. On our test laptop three matches ran at 115, 181 and 229 FPS, against 71, 78 and 94 through Vulkan. The view changed between matches, so read it as a big gain and not as an exact one.
- **Power profile.** Holds your PC's fastest profile while you play.

Measured and coming in a later release:

- **No more wasted pass over the whole window** with the Mac-style title bar and OpenGL: about 5% more FPS.
- **A smarter CPU core limit**, for anyone who sets one. It takes separate, faster cores first instead of two threads of the same core. With a limit of 4 on our laptop, four busy programs got 70% more work done. It changes nothing without a limit.
- **An FPS cap that reaches its number.** In a separate timing test the frame pacing for a 240 FPS cap ran at 236 and now runs at 240. Not measured inside Roblox yet.
- **Gamescope with FSR upscaling**, optional. At 67% resolution we saw about 15% more FPS than at full resolution inside Gamescope, in one or two matches per scene. The picture is a little softer.

## Where we're going

We're working on beating Sober without an FPS cap too. That's the goal, and this page changes when the numbers do.

**Memory is the exception: beating Sober there is practically impossible.** Sober runs the Android version of Roblox, made for phones. XylarBlox runs the desktop macOS version, plus what it takes to run a Mac app on Linux. We can keep lowering our number, but we don't expect to get under Sober's.

## How we tested

- **Computer:** a laptop with an AMD Ryzen 7 5825U, its built-in graphics, 14 GB of usable memory and CachyOS.
- **Game:** Flex Your FPS, at 1920×1080, from the same starting view. Matches that started in the light part of the map were played again.
- **Against Sober:** the lowest quality on both sides, with the same FastFlags. XylarBlox used the Low-end PC preset it had then, which the next release removes, OpenGL and the system title bar. Sober 1.8.0 against a XylarBlox test build with the first two improvements that aren't released yet.
- **Against Quadra:** both on their default graphics settings, with the system title bar. Quadra 0.55.1 with its own Rosemary (0.6.1-quadra.3) against XylarBlox with the Rosemary it had released.
- **When:** 27 December 2026.
- **Measuring:** the frames each app hands to the desktop, over the last 8 seconds of each match, on a virtual screen. The 1% low is the average of the slowest 1% of frames.
- **Screenshots:** other players' names and the chat are blurred. Nothing else is changed, apart from the labels.
- **Correction:** the first version of this page counted a fourth XylarBlox match at 60 FPS. It had started in the light part of the map, so we took it out.

This is one laptop, one game and a few short matches. Your computer can give a different answer.

<details>
<summary>Every match</summary>

| Match | FPS | 1% low | CPU | GPU | Memory |
| --- | --- | --- | --- | --- | --- |
| XylarBlox, lowest graphics, 60 FPS, 1 | 60.0 | 47.1 | 85% | 51% | 1719 MB |
| XylarBlox, lowest graphics, 60 FPS, 2 | 60.0 | 42.7 | 90% | 52% | 1607 MB |
| XylarBlox, lowest graphics, 60 FPS, 3 | 60.0 | 48.3 | 73% | 49% | 1513 MB |
| Sober, lowest graphics, 60 FPS, 1 | 60.0 | 35.3 | 75% | 54% | 920 MB |
| Sober, lowest graphics, 60 FPS, 2 | 60.0 | 33.1 | 74% | 55% | 908 MB |
| Sober, lowest graphics, 60 FPS, 3 | 60.0 | 42.4 | 81% | 52% | 935 MB |
| XylarBlox, lowest graphics, no cap, 1 | 139.9 | 72.3 | 264% | 95% | 1590 MB |
| XylarBlox, lowest graphics, no cap, 2 | 136.0 | 63.4 | 255% | 93% | 1510 MB |
| XylarBlox, lowest graphics, no cap, 3 | 163.9 | 74.5 | 243% | 97% | 1576 MB |
| XylarBlox, lowest graphics, no cap, 4 | 160.5 | 66.0 | 247% | 95% | 1529 MB |
| Sober, lowest graphics, no cap, 1 | 160.3 | 75.0 | 284% | 99% | 938 MB |
| Sober, lowest graphics, no cap, 2 | 169.6 | 84.4 | 268% | 99% | 898 MB |
| Sober, lowest graphics, no cap, 3 | 167.2 | 90.5 | 277% | 97% | 902 MB |
| Sober, lowest graphics, no cap, 4 | 151.4 | 71.5 | 280% | 97% | 918 MB |
| Sober, lowest graphics, no cap, 5 | 180.4 | 83.3 | 224% | 99% | 901 MB |
| Sober, lowest graphics, no cap, 6 | 184.2 | 89.4 | 244% | 98% | 884 MB |
| Sober, lowest graphics, no cap, 7 | 169.5 | 68.1 | 210% | 99% | 883 MB |
| Sober, lowest graphics, no cap, 8 | 190.8 | 86.8 | 230% | 99% | 877 MB |
| XylarBlox, normal graphics, no cap, 1 | 120.5 | 61.1 | 287% | 93% | 1712 MB |
| XylarBlox, normal graphics, no cap, 2 | 125.0 | 56.8 | 293% | 96% | 1735 MB |
| XylarBlox, normal graphics, no cap, 3 | 127.4 | 65.1 | 288% | 90% | 1660 MB |
| Quadra, normal graphics, no cap, 1 | 92.0 | 47.6 | 249% | 99% | 2025 MB |
| Quadra, normal graphics, no cap, 2 | 89.3 | 41.2 | 236% | 99% | 2029 MB |
| Quadra, normal graphics, no cap, 3 | 92.3 | 38.0 | 248% | 99% | 1972 MB |

</details>

Got different numbers? Tell us your computer, the game and the settings on [Discord](https://discord.gg/CQ6Et3Kws7) or in an [issue](https://github.com/XylarBloxHQ/XylarBlox/issues).
