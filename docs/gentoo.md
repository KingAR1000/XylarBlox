# Compiling everything on Gentoo

One command compiles XylarBlox and Rosemary on your computer, for your exact processor:

```sh
git clone https://github.com/XylarBloxHQ/XylarBlox && cd XylarBlox
sudo ./build/gentoo/compile-everything.sh
```

Portage shows what it is about to install, and any USE flag it needs to change, and asks before starting. Then open XylarBlox: it finds the Rosemary you compiled and uses it instead of downloading one.

To also recompile the libraries that draw, play sound and open windows (Mesa, SDL, PipeWire, GTK, WebKitGTK and a few more):

```sh
sudo ./build/gentoo/compile-everything.sh --with-libraries
```

WebKitGTK alone can take hours. If your `make.conf` already has `-march=native` and you don't use binary packages, your libraries are built this way already and you can skip this option.

## What gets compiled

| Part | Compiled here |
| --- | --- |
| XylarBlox and its private web window | Yes |
| Rosemary | Yes, from the newest `xbhq` release |
| Graphics, sound and window libraries | With `--with-libraries` |
| Roblox and Roblox Studio | No, Roblox only publishes them already compiled |

Expect the largest difference in the work Rosemary and your graphics driver do. Roblox's own code runs exactly as Roblox built it.

## Updating

Run `git pull`, then the same command again. XylarBlox doesn't update a Rosemary you compiled yourself.

## Good to know

- The programs only run on processors like yours. To share them with other computers, turn off the `native-cpu` USE flag for both packages.
- To compile only XylarBlox and let it download Rosemary, turn off the `rosemary` USE flag of `games-util/xylarblox`.
- `CFLAGS`, `RUSTFLAGS` and `MAKEOPTS` from your `make.conf` are kept.
- With `--pretend` you see the plan without compiling anything.

## Removing it

```sh
sudo ./build/gentoo/compile-everything.sh --uninstall
```

Your Roblox sign-in and settings stay.
