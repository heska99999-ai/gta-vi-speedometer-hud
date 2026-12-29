# Speedometer

> [!IMPORTANT]
> **This is source code to read and reuse, not a mod to install.** The panel draws through FluidPort and does not run without it. To use it in the game, it is already part of [FluidPort](https://github.com/heska99999-ai/FluidPort).

![The speedometer at the lower left, beside the map, as FluidPort draws it](docs/in-game.webp)

<sub>FluidPort's own interface, without a picture of the game behind it. The trophy card and the subtitle are other parts of FluidPort, and the subtitle is a sample sentence.</sub>

How fast the player drives, and how far they have: bright numbers over the road, as a car throws them on its windscreen, with nothing behind them but a soft shadow. They come when the player takes the wheel and go when they let go of it, open a menu or are shown a scene.

- Speed in km/h or mph, from the game's own values, eased over an eighth of a second so the number does not jitter
- A rev bow over the speed, red from 90% of the engine's limit, with the gear under the speed; what has no engine to tell of, or flies, has its speed on the bow instead
- Trip distance for this drive, and total distance kept in `odometer.txt` beside the saves
- Sized to stand beside the map, clear of the game's own interface
- Easy to turn off (`LARP_SPEEDOMETER = 0` in FluidPort)

## Source

`speedo.rs` is the native D3D12 panel from [FluidPort](https://github.com/heska99999-ai/FluidPort) (snapshot of commit `c08efae`, v1.2.8). It draws through FluidPort's panel renderer (`panels::glass`, `panels::page`, `panels::paint`) and reads speed, revs, gear and driving state from FluidPort's `watch` module. It is published so the approach can be studied and reused.

Credit: how a speed is eased, and what is too fast to be one, are Kerosene's (ACDevkit, MIT).

No game files are included. GPL-3.0, same as FluidPort.
