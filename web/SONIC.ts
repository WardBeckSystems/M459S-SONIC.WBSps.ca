/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M459S, SONIC, the distortion module (user, 2026-12-09: "another effect called Sonic. This is a distortion
 * plugin that has one knob called Magic that just takes the signal and distorts it and mixes in the distortion";
 * "this module to be DIST.WBSps.ca").
 *
 * - One large red MAGIC knob. It sets the drive of the signal and the level of the distortion mixed in with the clean
 *   signal (0: no change).
 * - The amber HEAT lamp is lit while the distortion mixed in is above −60 dBFS.
 * - The red IN key at the bottom.
 *
 * The id stays SONIC (the insert, its flows, its settings). Only the number on the face is M459S; the name SONIC is
 * engraved above MAGIC (user, 2026-12-17).
 *
 * The DSP (Digital Signal Processing) is Ward-Beck-Plugin-Core inserts/src/sonic.rs. The TAP, the plugins and the page use the same DSP.
 *
 * Why a separate file: the REVERB rack shows this face through the shell. Used by: src/modules/fx-faces.ts.
 */

import type { InsertFace, Panel } from '../../src/modules/insert-rack';

/** The width of the panel and its centre line, millimetres. */
const PANEL_WIDTH = 55.49, CENTRE = PANEL_WIDTH / 2;

/** The SONIC panel: its name, MAGIC, the HEAT lamp, tape and IN. */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'text', at: [CENTRE, 184], text: 'SONIC', size: 5 },
    { kind: 'knob', key: 'magic', label: 'MAGIC', at: [CENTRE, 150], diameter: 30, barrel: true, cap: 'red', minimum: 0, maximum: 1, step: 0.01, ticks: 11,
      fmt: (value) => `${Math.round(value * 100)} %`, scale: [[0, '0'], [0.5, '5'], [1, '10']] },
    { kind: 'text', at: [CENTRE, 122], text: 'MAGIC', size: 3 },
    { kind: 'led', label: 'HEAT (the distortion mixed in)', at: [CENTRE, 90], colour: 'amber', meter: 'on', when: ['insert'], size: 6 },
    // A piece of masking tape. IN is next to its key, a little lower (user, 2026-12-10).
    { kind: 'html', key: 'tape', at: [CENTRE, 64], width: 44 },
    { kind: 'push', key: 'insert', label: 'IN', at: [CENTRE, 42], diameter: 9, colour: 'red' },
    // IN reads from its key to the lamp on the right (user, 2026-12-23)
    { kind: 'text', at: [CENTRE + 7.4, 42], text: 'IN', size: 2.4 },
    { kind: 'led', label: 'IN', at: [CENTRE + 13.5, 42], colour: 'red', when: ['insert'] },
  ],
};

/** The SONIC face. Why: the REVERB rack puts two in its rack. */
export const SONIC: InsertFace = { id: 'SONIC', model: 'M459S', label: 'DISTORTION', groups: [], panel: PANEL };
