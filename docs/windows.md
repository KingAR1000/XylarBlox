# XylarBlox on Windows

XylarBlox supports 64-bit Windows 10 and 11. **The Windows version is experimental**: things can break or change. Download it from its [pre-release](https://github.com/XylarBloxHQ/XylarBlox/releases/tag/v0.55.0-alpha.1).

It opens the Roblox you installed from [roblox.com](https://www.roblox.com/download) and adds FastFlags, mods, performance options and recent servers. It doesn't replace or change Roblox's own programs, and it doesn't work with the Roblox from the Microsoft Store.

## Install

Unpack the whole archive in a folder of your choice and open `XylarBlox\bin\XylarBlox.exe`. It never needs administrator rights.

## What it changes in Windows

XylarBlox only changes your own user account, and only these things:

| What | When | How to undo it |
| --- | --- | --- |
| The graphics card Windows picks for Roblox | **Performance boost**, on by default. A choice you already made stays | Turn it off |
| Roblox's priority and power saving, until Roblox closes | **Performance boost** and the options below it | Turn them off |
| The Windows power plan, until Roblox closes | Only with **High performance while playing** on | It goes back by itself |
| Which program opens Roblox links | Only with **Handle Roblox links** or **Handle Roblox Studio links** on | Turn it off, and the links go back to the program that had them |
| Files in Roblox's folder: FastFlags, mods and compression | When you use those options | Turn them off |

## Remove it

1. In XylarBlox, turn off the options in the table that you used.
2. Close XylarBlox, also from the tray.
3. Delete the folder you unpacked.
4. To delete your settings and history too, delete `%LOCALAPPDATA%\xylarblox`.

## Code signing policy

Windows builds aren't signed yet, so Windows may warn you that it doesn't know the publisher. We are applying to the [SignPath Foundation](https://signpath.org), which signs open source programs for free.

- Every Windows build comes from this repository and is made by [GitHub Actions](https://github.com/XylarBloxHQ/XylarBlox/blob/v0.55.0-alpha.1/.github/workflows/windows.yml).
- Committer, reviewer and approver: [mrmariixx](https://github.com/mrmariixx)
- Changes from anyone else are reviewed before they are merged.
- Privacy: see the [privacy policy](../PRIVACY.md).
