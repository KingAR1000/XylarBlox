# Performance

How XylarBlox compares with [Sober](https://sober.vinegarhq.org) today, what makes it fast and what we're still working on. We publish the results we lose too.

**In short:** at a 60 FPS cap XylarBlox has the smoother worst moments. Without a cap Sober is still ahead, and it uses less memory.

## At 60 FPS

| | XylarBlox | Sober | Better |
| --- | --- | --- | --- |
| Average FPS | 60 | 60 | Tie |
| **1% low FPS** (higher is smoother) | **45** | 37 | **XylarBlox, by 23%** |
| Slowest 1% of frames take at least | 20.3 ms | 23.5 ms | XylarBlox, but the matches overlap |
| CPU (100% is one core) | 79% | 77% | Tie |
| Memory | 1.6 GB | **0.9 GB** | Sober |

The 1% low is the result we trust most here: the worst XylarBlox match (42.7) still beat the best Sober match (42.4).

## Without an FPS cap

| | XylarBlox | Sober | Better |
| --- | --- | --- | --- |
| Average FPS | 150 | **172** | Sober, by 14% |
| 1% low FPS | 69 | **81** | Sober |
| CPU | 252% | 252% | Tie |
| Memory | 1.6 GB | **0.9 GB** | Sober |

## What XylarBlox does to be fast

In the current release:

- **Picks the faster renderer.** On older built-in AMD graphics it uses OpenGL by itself. On our test laptop three matches ran at 115, 181 and 229 FPS, against 71, 78 and 94 through Vulkan. The view changed between matches, so read it as a big gain and not as an exact one.
- **Low-end PC preset.** Lowest quality and no shadows, for weak laptops.
- **Ultra Performance preset.** Lighter graphics that keep lights and shadows.
- **Power profile.** Holds your PC's fastest profile while you play.

Measured and coming in a later release:

- **No more wasted pass over the whole window** with the Mac-style title bar and OpenGL: about 5% more FPS.
- **Fewer Roblox worker threads** in the Low-end PC preset: about 120 MB less memory, and about 10% less CPU without an FPS cap.

## Where we're going

We're working on beating Sober without an FPS cap too. That's the goal, and this page changes when the numbers do.

**Memory is the exception: beating Sober there is practically impossible.** Sober runs the Android version of Roblox, made for phones. XylarBlox runs the desktop macOS version, plus what it takes to run a Mac app on Linux. We can keep lowering our number, but we don't expect to get under Sober's.

## How we tested

- **Computer:** a laptop with an AMD Ryzen 7 5825U, its built-in graphics, 14 GB of usable memory and CachyOS.
- **Game:** Flex Your FPS, at 1920×1080, from the same starting view. Matches that started in the light part of the map were played again.
- **Graphics:** the lowest quality on both sides, with the same FastFlags. XylarBlox used the Low-end PC preset, OpenGL and the system title bar.
- **Versions, on 27 December 2026:** Sober 1.8.0 and a XylarBlox test build with the two improvements that aren't released yet.
- **Measuring:** the frames each app hands to the desktop, over the last 8 seconds of each match, on a virtual screen. The 1% low is the average of the slowest 1% of frames.

This is one laptop, one game and a few short matches. Your computer can give a different answer.

<details>
<summary>Every match</summary>

| Match | FPS | 1% low | CPU | GPU | Memory |
| --- | --- | --- | --- | --- | --- |
| XylarBlox, 60 FPS, 1 | 60.0 | 43.6 | 68% | 34% | 1535 MB |
| XylarBlox, 60 FPS, 2 | 60.0 | 47.1 | 85% | 51% | 1719 MB |
| XylarBlox, 60 FPS, 3 | 60.0 | 42.7 | 90% | 52% | 1607 MB |
| XylarBlox, 60 FPS, 4 | 60.0 | 48.3 | 73% | 49% | 1513 MB |
| Sober, 60 FPS, 1 | 60.0 | 35.3 | 75% | 54% | 920 MB |
| Sober, 60 FPS, 2 | 60.0 | 33.1 | 74% | 55% | 908 MB |
| Sober, 60 FPS, 3 | 60.0 | 42.4 | 81% | 52% | 935 MB |
| XylarBlox, no cap, 1 | 139.9 | 72.3 | 264% | 95% | 1590 MB |
| XylarBlox, no cap, 2 | 136.0 | 63.4 | 255% | 93% | 1510 MB |
| XylarBlox, no cap, 3 | 163.9 | 74.5 | 243% | 97% | 1576 MB |
| XylarBlox, no cap, 4 | 160.5 | 66.0 | 247% | 95% | 1529 MB |
| Sober, no cap, 1 | 160.3 | 75.0 | 284% | 99% | 938 MB |
| Sober, no cap, 2 | 169.6 | 84.4 | 268% | 99% | 898 MB |
| Sober, no cap, 3 | 167.2 | 90.5 | 277% | 97% | 902 MB |
| Sober, no cap, 4 | 151.4 | 71.5 | 280% | 97% | 918 MB |
| Sober, no cap, 5 | 180.4 | 83.3 | 224% | 99% | 901 MB |
| Sober, no cap, 6 | 184.2 | 89.4 | 244% | 98% | 884 MB |
| Sober, no cap, 7 | 169.5 | 68.1 | 210% | 99% | 883 MB |
| Sober, no cap, 8 | 190.8 | 86.8 | 230% | 99% | 877 MB |

</details>

Got different numbers? Tell us your computer, the game and the settings on [Discord](https://discord.gg/CQ6Et3Kws7) or in an [issue](https://github.com/XylarBloxHQ/XylarBlox/issues).
