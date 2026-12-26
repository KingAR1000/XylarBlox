# Custom Roblox UI (BETA)

A light menu made by XylarBlox that opens instead of Roblox's own home. It's off until you turn it on in **Settings → Experimental Features**.

1. Press **Play**. If you aren't signed in, XylarBlox asks you to do that first, on Roblox's own page. The menu opens by itself when you're done.
2. Look around: home, games, Marketplace, avatar, friends, activity, captures and Roblox's settings. Roblox isn't running yet.
3. Pick a game. Only now Roblox starts, straight into that game.
4. Leave the game and Roblox closes, so you're back in the menu.

Links from the website still go straight into their game.

## Going back

**Restore Original UI** makes Play open Roblox again. **Reset Configuration** also forgets your choices. Neither touches Roblox, because nothing in Roblox was changed.

## Your sign-in

The menu can't open without your account. XylarBlox reads the session Roblox saved in the XylarBlox prefix and sends it only to `roblox.com`. It never sees your password, and the session isn't copied anywhere else. Turn off **Use my Roblox sign-in** to take the permission back.

## What it can't do

- Once you're in a game, everything on screen is Roblox's own, including the menu behind `Esc`. Replacing that would mean modifying the client, which XylarBlox doesn't do.
- Going back to the menu relies on what Roblox writes in its log. If that changes, close Roblox yourself and the menu still comes back.
- Buying and reporting open the matching page on roblox.com.
- The avatar preview is Roblox's rendered picture, not a 3D model, and can take a few seconds to update.
- Roblox sometimes asks for an extra check, for example before a friend request. That has to be done on roblox.com.

The menu uses Roblox's web services, which can change without notice. That's why this is a beta.
