# Display protocol

The tracker (host) sends the players to show to the display over the ESP32-C6's USB serial
port. Text lines, fields separated by a tab, each line ended by `\n`.

```
M <mode> <map>
B <level>
P <faction> <elo> <wins> <losses> <streak> <country> <name>
E
```

| line | meaning |
|---|---|
| `M` | starts a frame and discards any unfinished one. `mode` is `1v1`..`4v4`; the display no longer shows it (since firmware 0.3.2), it stays in the frame so every firmware reads every app's frames. `map` is the map's title as the display should show it, at most 32 chars, made safe like `name` below. |
| `B` | optional, after `M`: how bright to show this match, `1` low, `2` normal (also when the line is missing), `3` high. Idle is always shown at the lowest brightness the panel has. Since firmware 1.2.0; older firmware ignores the line. |
| `P` | one player, at most 8 per frame. The display gives each one its own page, in this order. |
| `E` | ends the frame. The display redraws and answers `OK\n`, or `ERR display\n` if the board cannot reach its OLED over I2C. |
| `I` | idle: there is no match worth showing. A frame of its own, answered like `E`. The display stops showing the match and falls back to its idle screen. |

The display is an OLED, which wears where it is lit, so it only shows a match while one is
current:

- The host sends the match while it is being played and for 5 minutes after the player left
  it; before and after that it sends `I`, or the player's own ratings (below) while the game
  is running.
- A display that has heard nothing for 30 seconds goes idle on its own (the host is gone).
- Idle is a small tank (a Tiger or a Sherman) at the lowest brightness, driving across the screen below the top 16
  rows on a different row each time (the yellow part of the panel stays dark). After power-on and after a change of
  its WiFi state the display shows a status screen for 30 seconds first.

## The player's own ratings

While the game is open but no match is being shown, the host sends this frame in place of
`I` (since firmware 1.3.0; it can be switched off in the app):

```
S <name>
B <level>
R <mode> <usf> <ukf> <dak> <wehr>
E
```

| line | meaning |
|---|---|
| `S` | starts the frame and discards any unfinished one. `name` is the player's, made safe like a player's `name` below. |
| `R` | one per mode the user chose in the app, `1v1` to `4v4` (`3v3` and `4v4` since firmware 1.4.0): the ELO for each faction in this order, or `-` where the player has no games. The display shows one page per line, in the order they arrive. |
| `E` | ends the frame, answered as for a match. |

The display shows the name in its header and one page per mode. Like a match it goes idle
after 30 seconds without a frame.

A `B` line after `S` sets the brightness, with the same levels as for a match (since
firmware 1.3.2). Without one the ratings are shown at level 1, low, which is what firmware
1.3.0 and 1.3.1 always did.

Firmware before 1.3.0 does not know these lines and would not answer the frame. Over serial
the host only sends frames to a board whose firmware is current. In a UDP datagram, where
it cannot tell, it puts an `I` line in front of the frame: older firmware acts on that and
goes idle, newer firmware shows the last complete frame of a datagram, the ratings.

## Who is sent

The host only sends the opposing team. When the local player is not in the match (a replay),
it sends everyone.

Player fields:

- `faction`: `A` american, `B` british, `D` dak, `G` german, `?` anything else.
- `elo`, `wins`, `losses`, `streak`: integers for the match's mode and the player's faction, or
  `-` when unknown (unrated, AI, API down). `streak` is negative for a losing streak.
- `country`: two-letter code, or `-`.
- `name`: at most 24 chars and 80 bytes, UTF-8, without control characters. Firmware after
  2.0.0 draws Latin, Cyrillic, Greek, Chinese (GB2312), Japanese and Korean, and draws `?` for
  any other character. Firmware 2.0.0 and older draws only Latin-1 and keeps the first 48 bytes.

The host repeats the current frame every 5 seconds, so the display recovers on its own after
a reset or replug. Lines longer than 128 bytes and unknown line types are ignored by the display.

## Board management (serial only)

| line | reply | meaning |
|---|---|---|
| `S` | `STATUS fw=<version> wifi=<state> [ip=<address>]` | what the board runs. `state` is `unset` (no credentials), `off` (credentials unusable), `connecting` or `up`. Firmware before 0.2.0 leaves out `fw=`. |
| `W <ssid> <password>` | `OK`, then the board restarts | stores WiFi credentials in flash (tab-separated like everything else). An empty password means an open network; `W` alone wipes them. `ERR wifi` if they are too long or flash could not be written. |

The PC app treats a board that does not answer `S` as having no display firmware and offers
to install the firmware it carries. Credentials live at the start of the `nvs` partition,
which installing firmware does not touch, so they survive updates.

## Over WiFi

The same frames travel over UDP once the display has joined the network (credentials are
set with the `W` line above).

| direction | port | payload |
|---|---|---|
| display -> broadcast | 42424 | beacon `COH3DISPLAY 1 <mac>\n`, every 2 s |
| PC -> broadcast | 42425 | probe `COH3DISPLAY? 1\n`, every 2 s; a display answers with its beacon, sent to the probe's source |
| PC -> display | 42425 | one complete frame (`M`, `P`..., `E`) in a single datagram |
| display -> PC | frame's source port | `OK\n` or `ERR display\n` |

- Discovery works either way round. The probe exists because a PC firewall that blocks
  unsolicited traffic drops the display's broadcast but lets the answer to a probe through.
- The PC takes the display's address from the beacon's source; nothing is configured.
- Frames are resent every 5 seconds as on serial. A display silent for 10 seconds is forgotten.
- There is no authentication: anything on the LAN can send frames to the display.

Both sides share the wire format, which lives in the `protocol/` crate: frames and replies in
`frame.rs`, the board lines in `board.rs`, discovery and datagrams in `udp.rs`.

Host side: `src/display_link.rs` (serial), `src/display_link/udp.rs`, `src/firmware.rs`.
Device side: `firmware/src/serial.rs`, `firmware/src/net.rs`,
`firmware/src/credentials.rs`.
