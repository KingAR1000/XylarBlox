# XylarBlox on FreeBSD through Linuxulator

**We have not tested FreeBSD support. None of our testers had FreeBSD.**

This is an experimental route for amd64. It runs the Linux build of XylarBlox in a Linux userspace on FreeBSD. Use a graphical session that already runs Linux GTK apps and exposes the display, desktop session bus, sound server and GPU to Linux processes.

1. Set up a 64-bit Linux userspace with the [FreeBSD Handbook](https://docs.freebsd.org/en/books/handbook/linuxemu/). Configure its Linux graphics libraries and drivers for your GPU. Check OpenGL and Vulkan independently with Linux `glxinfo -B` and `vulkaninfo --summary` in the same graphical session.
2. Download the `FreeBSD-amd64-Linuxulator.tar.gz` asset from the [XylarBlox releases](https://github.com/XylarBloxHQ/XylarBlox/releases) in a directory visible to that userspace. Extract it and, inside your Linux userspace as your desktop user, run:

   ```sh
   ./XylarBlox-FreeBSD-amd64/xylarblox
   ```

   The launcher uses the bundled Linux AppImage in extraction mode, without relying on FUSE.

3. In XylarBlox, test Android with Vulkan and OpenGL ES in separate runs. Use Rosemary for Studio. Check sound, input, window sizing, the Mods settings and saving a new Studio project locally. Test browser links from a Linux browser in the same userspace.

For browser integration on the FreeBSD host, the Linux desktop entry and MIME registrations only apply to applications that can see the same Linux userspace and configuration. GPU detection alone does not establish that the driver can present frames. Gamescope, GameMode, MangoHud, VR and desktop portals need compatible services or libraries inside the Linux environment.

[Nightcap's Linuxulator notes](https://github.com/CoderDayton/nightcap/blob/main/packaging/freebsd/README.md) document GPU and display issues observed with another Android runtime. The steps above still need validation on FreeBSD. Full feature parity and native FreeBSD binaries are unverified.
