# Roku

Roku TVs and Roku players, over ECP on port 8060.

One package, two drivers. A Roku TV is genuinely two things — a streamer and a display — so it
carries both a `media_player` and a `tv` proxy: "watch Netflix" goes to one, volume to the
other. A player is the same box without the screen, and the same control code drives both, so
shipping them apart would mean maintaining one implementation twice.

| Driver | Proxies | Leads with |
| --- | --- | --- |
| `roku.tv` | `tv`, `media_player` | `tv` — it is a television, with a streamer in it |
| `roku.player` | `media_player` | `media_player` |

Which of the two you get is not a question anybody is asked. Both are `roku:ecp` on port 8060
and nothing on the wire separates them, so only `roku.player` declares discovery; setup reads
`is-tv` out of `/query/device-info` before it offers anything and hands back whichever id the
box says it is.

## Setup

Discovered over SSDP (`roku:ecp`). Nothing to pair — ECP is unauthenticated on the LAN, which
is Roku's design, not ours.

## Over IR: `roku.player.ir`

For a player that is not on the network. Pick the IR variant when adding it and bind an
emitter pointed at its IR window. Set-top players (Express, Premiere, Ultra) have one; the
Streaming Sticks do not.

| | `roku.player` | `roku.player.ir` |
|---|---|---|
| how | ECP, over the network | IR emitter |
| runtime | wasm | `commands.toml`, no code |
| apps, deep links, search | yes | no — nothing to read a list from, no way to type |
| d-pad, play/pause, scan, Home | yes | yes — a held key is repeated presses |
| state | reported | none |

Codes: Flipper-IRDB (CC0) at `677dcea60a8b`, Roku3.ir (NEC1 234/199). Roku has shipped remotes
on more than one IR address — Roku2.ir is 234/194 — so if the player ignores these, switch the
subdevice before suspecting anything else.

Over IR nothing comes back, so this driver reports no state — not power, not input, not what
is playing — rather than guess one that goes stale the first time somebody picks up the real
remote. That decides what is mapped: core's pathfinder sends `on` and `set_input` on every
route unless the device has *reported* already being there, so those are mapped only to
discrete codes, never to a toggle. `cargo test --test ir` drives every command into a fake
emitter with driver-sdk's `ir::Rig`; `junodrv check` runs the same check at pack time.

No `hold`: a driver cannot see whether its emitter can keep a key down, and an openHC
controller's cannot, so a held button is repeated presses.

Codes are written in protocol form (`NEC1 D S F`) and rendered to Pronto by `junodrv pack`. A
key the table lacks can be learned from the real remote — capture it (a Flipper Zero is the
simplest) and `junodrv ir <capture.ir>` prints the line to add.

## Building

```bash
cargo build --release
```

Releases are built by [`junohouse/driver-ci`](https://github.com/junohouse/driver-ci): push to
`main` for a beta, tag `v1.2.0` for a release. To work on this against a local core checkout,
uncomment the `[patch]` block in `Cargo.toml`.
