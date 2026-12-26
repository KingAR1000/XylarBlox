# Custom Roblox UI (BETA)

Two extra windows that XylarBlox draws itself. They sit next to Roblox and are off until you turn them on in **Settings → Experimental Features**.

| Window | What it's for | Command |
| --- | --- | --- |
| Menu UI | People, Roblox's settings, captures, reporting, help | `xylarblox --menu-ui` |
| In-Game UI | Home, games, Marketplace, avatar, friends, activity | `xylarblox --in-game-ui` |

Each command opens the window, or closes it when it's already open, so you can give it a key in your desktop's settings. On Hyprland:

```
bind = SUPER, F1, exec, xylarblox --menu-ui
bind = SUPER, F2, exec, xylarblox --in-game-ui
```

`Esc` closes the Menu UI.

## Going back

**Restore Original UI** closes both windows and turns the feature off. **Reset Configuration** also forgets your choices. Neither touches Roblox, because nothing in Roblox was changed.

## Your sign-in

Friends, requests and your avatar need your account. With **Use my Roblox sign-in** on, XylarBlox reads the session Roblox saved in the XylarBlox prefix and sends it only to `roblox.com`. It isn't copied anywhere else. The switch is off by default, and the public pages work without it.

## What it can't do

Roblox's own in-game menu is part of its client. Replacing it would mean modifying the client, which XylarBlox doesn't do. That has consequences:

- The windows appear next to or above Roblox, not inside it. Roblox's own menu still opens with `Esc`. Over an exclusive fullscreen game, your desktop decides whether the window can be on top.
- Roblox doesn't tell other programs who is in your server, so People lists your friends and friend requests instead.
- There's no volume or mute per player. The slider, **Mute All** and the microphone button act on all of Roblox, and need `pactl`.
- **Invite Friends** copies a link to your server. Roblox decides who may use it, and private servers refuse it.
- Reporting, blocking and buying open the matching page on roblox.com.
- Some settings are only read by Roblox when it starts, and they can't be saved while it runs.
- The avatar preview is Roblox's rendered picture, not a 3D model, and can take a few seconds to update.
- Roblox sometimes asks for an extra check, for example before a friend request. That has to be done on roblox.com.

These windows use Roblox's web services, which can change without notice. That's why this is a beta.
