# M459S-SONIC.WBSps.ca: M459S SONIC

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M459S SONIC Distortion** | MIXES DISTORTION WITH THE CLEAN SIGNAL | [#reverb](https://xtm.wbsps.ca/#reverb) | new; from [M459](https://github.com/WardBeckSystems/MODULES.ROUTING.M459-Effects-Switcher-Module) | [wbs-inserts](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts/src) |
<!-- /made:top -->

The M459S SONIC is the Ward-Beck distortion module. It has one knob: **MAGIC**. It is a new module, not a copy of an
older one. Its number comes from the M459 Effects Switcher family.

- The XTM shows two M459S modules in the REVERB bucket (**EFFECTS → REVERB**).
- The Audio Tap runs it as an insert (`/api/racks`).
- `plugin/` builds it as a VST3 / CLAP plugin.
- The user asked for it (user, 2026-12-09: "another effect called Sonic. This is a distortion plugin that has one
  knob called Magic that just takes the signal and distorts it and mixes in the distortion"; "this module to be
  DIST.WBSps.ca").

MAGIC drives the signal into a soft clipper (max. +32 dB, with a small bias for even harmonics, low-pass at 7 kHz).
It mixes this distortion in with the clean signal, and keeps the level. At 0, the audio does not change.

The number on the face is M459S. The insert id, its flows and its settings keep the name `SONIC`.

Manual of the plugin: [plugin/MANUAL.md](plugin/MANUAL.md) (the panel, each control, the signal flow).

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M459S SONIC Distortion

#### What it is for

The M459S adds distortion to a sound with one knob. Use it for a radio voice, a stinger or a guitar.

#### How it works

The Audio Tap runs the M459S as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Distorted at the end; the source flow does not change. The clean sound always passes. MAGIC drives a copy of it into distortion and mixes that copy in. A low pass at 7 kHz keeps the distortion from sounding sharp.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Distorted, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **MAGIC** | Sets how strong the distortion is and how much of it you hear, from 0 to 100 %. The scale shows 0 to 10. It starts at 0, which changes nothing. |
| 3 | **HEAT** | The amber lamp lights while the module mixes distortion in. |
| 4 | **Masking tape** | A strip to write on. Click it to write, to colour it or to draw on it. |
| 5 | **IN** | The red key puts the module in or out. It starts in. The lamp at its right lights while it is in. When it is out, the sound goes straight through. |

#### How to make a voice sound like a cheap radio

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push IN until its lamp lights.
3. Turn MAGIC up from 0 while the voice plays.
4. Look that HEAT lights.
5. At an M470W, pick the .Distorted flow at HEADPHONE and push LISTEN.

**Result:** The voice is rough, and HEAT lights with each word.

#### How to compare the effect with the clean sound

1. Push IN out and listen.
2. Push IN again and listen.
3. Turn MAGIC down when the effect is too strong.

**Result:** You hear what the distortion adds.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The sound does not change and HEAT is dark. | MAGIC is at 0. The module starts so. | Turn MAGIC up. |
| HEAT goes out on quiet sound. | The distortion is too low to light the lamp. | Turn MAGIC up, or give the source more level. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M459S SONIC Distortion" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: REVERB in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M459S for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#reverb](https://xtm.wbsps.ca/#reverb). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH IN until it lights.
5. TURN MAGIC up from 0.
6. WATCH the amber lamp light: the sound changes.
<!-- /made:use -->

## Controls

| Control | What it does |
|---|---|
| MAGIC | The drive and the level of the distortion mixed in (0 … 10). |
| HEAT | The amber lamp. It is lit while the distortion mixed in is above −60 dBFS. |
| IN | The red key. Puts the module in or out. A new module starts with IN pushed in. |
| RECEIVER | Push the bottom screw to open it. Picks the MXL flow that the module takes. |
| Masking tape | A name on the module (the REVERB bucket keeps it). |

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| SONIC | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| SONIC | out | `wbs-rack-sonic`, named `<source>.Distorted` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/sonic/magic` is `GetRacksSonicMagic` and `SetRacksSonicMagic`; by OSC, the address `/racks/sonic/magic`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `SONIC.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "SONIC",
  "module": "SONIC",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": { "insert": true, "magic": 0, "pre_gain_db": 0, "pre_drive": 0, "out_drive": 0, "out_db": 0 },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"SONIC","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"SONIC","settings":{"magic":0}}'
curl -s localhost:8467/api/racks -d '{"id":"SONIC","on":false}'   # out: straight through
```
<!-- /made:api -->

```
POST /api/racks    {id: "SONIC", source, settings: {magic: 0…1, insert}}
GET  /api/racks    {modules, racks}
```

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/sonic/on` | M459S · IN | bool | true, false | – | – | get, set |
| `racks/sonic/insert` | M459S · INSERT | bool | true, false | – | – | get, set |
| `racks/sonic/magic` | M459S · MAGIC | number | 0 … 1 | – | – | get, set |
| `racks/sonic/pre_gain_db` | M459S · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/sonic/pre_drive` | M459S · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/sonic/out_drive` | M459S · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/sonic/out_db` | M459S · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts/src). The code states no latency.

<details>
<summary>65 public items</summary>

| Public item | What it does |
|---|---|
| `trait Dsp: Send` | One module's DSP behind a common face. |
| `struct ModuleDef` | A module that can be inserted. |
| `const MODULES: &[ModuleDef]` | – |
| `const RETIRED: &[(&str, &str)] = &[("M807", "redundant with the AUTOFADER (P1 …` | Modules that were retired with nothing in their place: a saved one loads as nothing (the audio passes) and says so. |
| `fn modules_json() -> Value` | – |
| `struct Insert` | – |
| `fn new(module: &str) -> Option<Insert>` (`Insert`) | – |
| `fn json(&self, meters: bool) -> Value` (`Insert`) | – |
| `struct Chains` | Chains of inserts by slot name. |
| `type Change = String` | What a `Chains::post` did, for a host's log. |
| `fn new(slots: &[&str]) -> Chains` (`Chains`) | – |
| `fn active(&self, slot: &str) -> bool` (`Chains`) | – |
| `fn process(&mut self, slot: &str, sample_rate: u32, chans: &mut [&mut [f32]])` (`Chains`) | – |
| `fn status(&self) -> Value` (`Chains`) | Every slot's chain, with meters, and the modules on offer. |
| `fn meters(&self) -> Value` (`Chains`) | Every slot's meters only (cheap to poll). |
| `fn save(&self) -> Value` (`Chains`) | The chains without meters: what a host saves. |
| `fn load(&mut self, saved: &Value)` (`Chains`) | Chains as `Chains::save` wrote them; unknown modules and bad settings are skipped, a retired one (RETIRED) with a line on stderr. |
| `fn post(&mut self, d: &Map<String, Value>) -> Result<Change, String>` (`Chains`) | Applies one command (the grammar above). |
| `struct Pre` | The preamp in front of every module and the trim after it: GAIN into the module, DRIVE IN a soft clip (tanh(k·x) / tanh(k), k = 10 × drive: none at 0, its … |
| `fn new(inner: Box<dyn Dsp>) -> Pre` (`Pre`) | – |
| `const C: f64 = 343.2` (`xtc`) | The speed of sound the Python uses, m/s. |
| `const THRESHOLD_DB: f64 = -70.0` (`xtc`) | `recursive_cancel`'s stop: a copy's peak under this, dB from the channel's peak. |
| `struct Geometry` (`xtc`) | Where the speakers and the listener are, metres (the Python's -s, -l, -e). |
| `const PYTHON: Geometry = Geometry` (`xtc`, `Geometry`) | The Python's defaults: laptop speakers a foot apart, 22 in away, a 21.5 cm head. |
| `struct Paths` (`xtc`) | What the geometry gives (`compute_geometry` and `cancel_crosstalk`'s first lines). |
| `fn delta_d(&self) -> f64` (`xtc`, `Paths`) | Δd, the extra path round the head, m |
| `fn delay_s(&self) -> f64` (`xtc`, `Paths`) | the crosstalk's delay, s |
| `fn attenuation(&self) -> f64` (`xtc`, `Paths`) | the crosstalk's level (inverse distance), as a gain |
| `fn geometry(g: Geometry) -> Paths` (`xtc`) | The Python's `compute_geometry`. |
| `fn headshadow(azimuth: f64, r: f64, sr: f64) -> (f64, f64, f64)` (`xtc`) | The Python's `headshadow_filter_coefficients` (Zölzer, DAFX 2011, pp. |
| `struct SpatialIntercom` (`xtc`) | Spatial Intercom's per-user XTC settings (`XTCSettings`, Admin › Users › user › XTC), centimetres. |
| `fn to_geometry(&self) -> Geometry` (`xtc`, `SpatialIntercom`) | – |
| `const ROOMS: [(&str, &str); 5] = [("A", "red"), ("B", "blue"), ("C", "green") …` (`xtc`) | The rooms, as Spatial Intercom names them, and their badge colours (its `roomcolors`). |
| `struct Room` (`xtc`) | One of Spatial Intercom's rooms (`RoomData`, Admin › Rooms › ROOM A … E; `rooms_defs.ts` `defaultRoom`). |
| `const WALLS: [&str; 6] = ["front", "back", "left", "right", "ceiling", "f …` (`xtc`) | The attenuation keys, in `Room::attn`'s order. |
| `fn new(letter: &str) -> Option<Room>` (`xtc`, `Room`) | `defaultRoom(letter)`; None for a letter that is not A … E. |
| `fn colour(&self) -> &'static str` (`xtc`, `Room`) | The badge colour (A red, B blue, C green, D pink, E amber). |
| `fn to_json(&self) -> serde_json::Value` (`xtc`, `Room`) | As Spatial Intercom sends it (`node.rooms`, `-rooms.modify`). |
| `fn set_json(&mut self, v: &serde_json::Value) -> Result<(), String>` (`xtc`, `Room`) | Changes from a Spatial Intercom `RoomData` (whole or in part), each value checked against its slider's range. |
| `fn filtfilt(b0: f64, b1: f64, a1: f64, x: &[f64]) -> Vec<f64>` (`xtc`) | scipy `filtfilt(b, a, x)` for a first-order filter: odd padding of 3 × max(len a, len b) = 6 samples, the steady-state start (`lfilter_zi`) scaled by the edge … |
| `fn cancel_crosstalk(signal: &[f64], p: Paths, hs: (f64, f64, f64), sr: f64) -> (Vec<f64>, Vec<f64>, usize)` (`xtc`) | `cancel_crosstalk`: (near-ear copies summed, far-ear copies summed) for one channel, and how many passes it took. |
| `fn cancel_file(left: &[f64], right: &[f64], sr: f64, g: Geometry) -> [Vec<f64>; 2]` (`xtc`) | The whole of the Python's `process_file` between reading and writing: a binaural pair in, the speaker feeds out (longer than the input by the cancelling tail … |
| `const HEAT_LIT: f32 = -60.0` (`sonic`) | dBFS of the distortion mixed in over which the HEAT lamp lights |
| `struct Sonic` (`sonic`) | – |
| `fn new() -> Sonic` (`sonic`, `Sonic`) | – |
| `fn set_magic(&mut self, m: f32)` (`sonic`, `Sonic`) | MAGIC, 0 … 1 (clamped) |
| `fn set_insert(&mut self, on: bool)` (`sonic`, `Sonic`) | – |
| `fn heat(&self) -> f32` (`sonic`, `Sonic`) | the distortion mixed in, dBFS (−120: none) |
| `fn heat_lit(insert: bool, heat: f32) -> bool` (`sonic`, `Sonic`) | the HEAT lamp: IN, and the distortion mixed in above HEAT_LIT dBFS (the plugin panel and the XTM face alike) |
| `const COEF: [[f32; 12]; 4]` (`truepeak`) | The 48 coefficients: `COEF[p][k]` = phase p, tap k (tap k multiplies the sample k back). |
| `const SPAN: usize = 12` (`truepeak`) | The span of one true peak, in samples: the samples n − SPAN + 1 … n make the peak found at n. |
| `struct TruePeak` (`truepeak`) | The interpolator of one channel: the last 12 samples, written twice so a window is always contiguous. |
| `fn step(&mut self, x: f32) -> f32` (`truepeak`, `TruePeak`) | Pushes one sample and gives its true peak magnitude (linear). |
| `fn dbtp(x: &[f32]) -> f64` (`truepeak`) | The true peak of a whole signal in dBTP (−200 at silence). |
| `const CEILING_DBTP: (f32, f32) = (-12.0, 0.0)` (`truepeak`) | The ranges of the controls. |
| `const LOOKAHEAD_MS: (f32, f32) = (0.5, 5.0)` (`truepeak`) | – |
| `const RELEASE_MS: (f32, f32) = (10.0, 1000.0)` (`truepeak`) | – |
| `const DRIVE_DB: (f32, f32) = (0.0, 20.0)` (`truepeak`) | – |
| `struct TpLimiter` (`truepeak`) | The true-peak look-ahead limiter of the M466L (TP in): its controls, the delay line, the detectors and the meters. |
| `fn new() -> TpLimiter` (`truepeak`, `TpLimiter`) | In, CEILING −1 dBTP (the usual delivery rule), LOOK-AHEAD 1.5 ms, RELEASE 100 ms, DRIVE 0, LINK in. |
| `fn lookahead_samples(&self, rate: u32) -> usize` (`truepeak`, `TpLimiter`) | The look-ahead in samples at `rate`: LOOK-AHEAD to the sample, at least one true peak's span. |
| `fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]])` (`truepeak`, `TpLimiter`) | Limits `chans` in place (planar). |
| `fn settings(&self) -> Value` (`truepeak`, `TpLimiter`) | The controls as JSON. |
| `fn set(&mut self, c: &Map<String, Value>) -> Result<(), String>` (`truepeak`, `TpLimiter`) | Changes the controls named in `c`, each checked; nothing changes when one is wrong. |
| `fn meters(&self) -> Value` (`truepeak`, `TpLimiter`) | The meters: IN lamp, gain reduction (held, falling 20 dB/s), LIM (1 dB or more), the output's true peak, and the latency (the look-ahead, to the sample; 0 when out). |

</details>

Insert id: `SONIC`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `on`, `heat`.

### Face

| Export | File | What it is |
|---|---|---|
| `const SONIC` | [web/SONIC.ts](web/SONIC.ts) | The SONIC face. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `magic`, `insert`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-sonic = { git = "https://github.com/WardBeckSystems/M459S-SONIC.WBSps.ca" }
```

The example [plugin/src/lib.rs](plugin/src/lib.rs):

```rust
use wbs_inserts::{sonic::Sonic, Dsp};

let mut sonic = Sonic::new();
sonic.set_magic(0.5); // MAGIC 5 on the face
let mut left = vec![0.5f32; 480];
let mut right = left.clone();
sonic.process(48_000, &mut [&mut left, &mut right]); // in place, one slice for each channel
assert!(Sonic::heat_lit(true, sonic.heat())); // the HEAT lamp
```

Build and test:

```sh
cargo test --manifest-path plugin/Cargo.toml

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

The DSP is the crate `wbs-inserts` (Ward-Beck-Plugin-Core, `inserts/src/sonic.rs`). Add it to `Cargo.toml`:

```toml
wbs-inserts = { git = "https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core" }
serde_json = "1"
```

This example is a test of the plugin crate ([plugin/src/lib.rs](plugin/src/lib.rs)):

```rust
use wbs_inserts::{sonic::Sonic, Dsp};

let mut sonic = Sonic::new();
sonic.set_magic(0.5); // MAGIC 5 on the face
let mut left = vec![0.5f32; 480];
let mut right = left.clone();
sonic.process(48_000, &mut [&mut left, &mut right]); // in place, one slice for each channel
assert!(Sonic::heat_lit(true, sonic.heat())); // the HEAT lamp
```

Test it: `cargo test --no-default-features` in `plugin/`.

## Reuse it

<!-- made:reuse -->
- **As a crate**: the DSP is [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts/src), in its own repo.
- **As an insert**: `SONIC` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a plugin** (VST3, CLAP): the crate `wbs-sonic` in [plugin/](plugin/Cargo.toml).
- **As a face**: the XTM mounts this repo as `DIST.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/modules/fx-faces.ts`):

  ```ts
  export { SONIC } from '../../DIST.WBSps.ca/web/SONIC';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **In Rust:** the crate above. It has no I/O and no threads. The latency is 0 samples.
- **In the Audio Tap or the XTM:** the insert id is `SONIC` (a second copy: `SONIC.2`).
- **In a DAW:** the VST3 / CLAP plugin in `plugin/`.
- **The face:** `SONIC` from `web/SONIC.ts` is data (an `InsertFace`). The XTM's `InsertRack` draws it.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs DIST.WBSps.ca
```
<!-- /made:test -->

## Files

| File | Job |
|---|---|
| `web/SONIC.ts` | The XTM face. The REVERB bucket gets it through the shell (`src/modules/fx-faces.ts`). |
| `plugin/src/lib.rs` | The VST3 / CLAP plugin: parameters, process, ids |
| `plugin/src/editor.rs` | The panel of the plugin (egui) |
| `plugin/src/bin/standalone.rs` | The plugin as a standalone app (feature `standalone`) |
| `plugin/xtask/src/main.rs` | `cargo xtask bundle wbs-sonic --release` |
| `test/module-test.json` | The view, the models and the API keys that `tools/module-test.mjs` checks |

The DSP is Ward-Beck-Plugin-Core `inserts/src/sonic.rs`. The Tap, the plugins and the page use the same DSP.

To build the plugin, deploy it to `~/.vst3` and `~/.clap`, and load it in REAPER: `python3 tools/build_plugins.py
SONIC` in WBSps.ca.

## MIDI 2.0

The MIDI (Musical Instrument Digital Interface) 2.0 profile is a draft. It is not registered with the MIDI Association.
Read [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json). The tool `tools/midi2_profiles.py`
(WBSps.ca) writes them. Do not edit them by hand.

The profile names the plugin `racks`, bucket CONTROL, profile `7D 00 00 13 01`. It lists the parameters of all inserts.
The parameters of this module are `racks/sonic/*`. The MIDI module of the Tap does not send the insert racks to other
Taps (`modules/MIDI.WBSps.ca/rust/src/buckets.rs`). Use the profile only as a draft list.

## Install and deploy

1. Install the Ward-Beck Audio Tap on your computer. On Linux, get the download from the
   [Tap README](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap#-quick-start) and run `bash install.sh`.
2. Open the XTM (Ward-Beck XTM console) at https://xtm.wbsps.ca.
3. Open **EFFECTS → REVERB**.

To build and install the plugin, run these commands in `plugin/`. The full plugin needs the X11 development libraries
on Linux.

```sh
cargo xtask bundle wbs-sonic --release
```

Then copy `target/bundled/wbs-sonic.vst3` to your VST3 folder and `wbs-sonic.clap` to your CLAP folder. The table in
[plugin/MANUAL.md](plugin/MANUAL.md) gives the folders.

For a developer: the XTM builds the face. In the XTM folder, run `npm install`, then `npm run dev` for a local page or
`npm run build` to write `dist/`. The maintainer deploys the site with `python3 deploy.py` from the XTM folder. This
repo has no deploy step of its own.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
