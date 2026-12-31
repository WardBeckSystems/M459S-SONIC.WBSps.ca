# Test: M459S SONIC

The M459S SONIC distortion module: one knob, MAGIC.

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a
submodule):

```sh
node tools/module-test.mjs DIST.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| Links | Each link in the Markdown and HTML of this repo goes to a file that git tracks, and each `#anchor` goes to a heading. |
| The XTM, headless, on EFFECTS → REVERB | The M459S shows. No part is outside its module. No script error. |
| `GET /api/racks` (only when the Tap answers on :8467) | Status 200, JSON with the keys `modules` and `racks` |

Exit 0: each check passed or was skipped. On a failure, the reason is below the summary table. The screenshot is in
the scratch folder.

The plugin: `cargo check --offline --no-default-features` in `plugin/` checks the DSP part. The full plugin
(feature `vst`) needs the X11 development libraries (`x11-xcb`).

The front panel: `cargo test` in `plugin/` (needs the same libraries, no window). It drags the MAGIC knob, turns it with the
wheel, puts it back with a double click, clicks IN, and checks the labels and the HEAT lamp. Without the libraries, use
the shims of Plugin-Core (`build-shims/linux`, see its README).

## Test by hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open EFFECTS → REVERB. The two M459S SONIC are the last two modules of bucket 1.
2. On its RECEIVER, pick an input of the router. At MAGIC 0, make sure that the audio does not change (the IN and
   OUT bars are the same).
3. Turn MAGIC up. Make sure that the distortion is mixed in with the clean signal, and that the level stays the same.
4. The plugin: run `python3 tools/build_plugins.py SONIC` in WBSps.ca. It builds the plugin and loads it in REAPER
   (see plugin/MANUAL.md).

Last test by hand: not recorded.

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks each Markdown link on each push, each pull request
and each week (two at a time; a 429 counts as a pass). To check outside links too, add `--external` to the command
above.
