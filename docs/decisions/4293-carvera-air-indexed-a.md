## #4293 - Carvera post: the indexed A of the Carvera Air's 4th axis module (slice 1)

**What was decided.** On the machine model "Makera Carvera Air 4-axis",
`carvera.cps` writes an A index for a tilted operation and turns A between the
cuts of a rotary operation, at the safe height. It uses the shared law of
`crates/post/src/post/rotary_a.rs` (#8076). A cut that turns A is refused by
name. Every other machine file keeps its output and its refusals.

- *A machine file of its own*, `makera-carvera-air-4axis.mch`, an EXAMPLE
  template. The module is optional, so `makera-carvera-air.mch` stays 3-axis.
- *No turning cut.* The stock Makera firmware does not handle `G93`. It would
  read the F of a `G93` line as mm/min. The law writes turning cuts in `G93`
  only, so the new key `noTurnInCut` refuses them. Slice 2, below, adds them
  for the Community firmware.
- *+A turns the part.* The public controller says that A+ is counter-clockwise
  "when looking at rotary jaws". With the chuck on the left (-X) side that is
  right-handed about +X for the part: `sign_convention` `table_rh`. The law
  read `tool_rh` only. The new key `tableRh` makes it write minus the tool
  angle, and check the A travel on the written word. The Grbl and FluidNC
  posts do not state the key and refuse `table_rh` as before.
- *The owner can correct the sign.* `tool_rh` in the machine file changes the
  sign of each A word and the header note, and nothing else. The header asks
  for a `G0 A90` check before the first cut.
- *No nose to axis distance in the template.* No source states it, so the
  gate refuses the program until the setup has the measured value.

**Where each choice comes from**, read 2026-12-25 for behavior only.

| Choice | Source |
|---|---|
| `G53 G0 Z..` on one line, in machine coordinates | Community documentation, supported G-codes; `Robot.cpp` of MakeraInc/CarveraFirmware (master, notes of 1.0.9): `G53` holds for its own line |
| `G0 A..` is absolute in the work offset, in degrees | The same `Robot.cpp`, `process_move` |
| No `G93` | The same `Robot.cpp` and `GcodeDispatch.cpp`: no case for 93 or 94. The Community documentation lists it for the Community firmware only |
| `safe_retract` -5 | `ATCHandler.cpp`: `clearance_z` of the Air when no configuration states it. The Air's default configuration, `config2.default`, states -3, so `M6` ends 2 mm higher |
| The travels 301, 211 and 120 mm | `config2.default`: the soft limits X -302, Y -212, Z -121, each to -1 (`Robot.cpp`) |
| X and Y at 3000, Z at 2000 mm/min, A at 1800 degrees per minute | `config2.default`: `alpha_max_rate`, `beta_max_rate`, `gamma_max_rate`, `delta_max_rate` |
| The direction of A | `CNC.py` of the Carvera Controller, and its viewer, which turns the part by +A. The firmware's notes for 0.9.6 name the right-hand rule |

**Considered and dropped.**

- `[-1, 0, 0]` as the axis, to get the sign. The module's line is +X, and
  the law reads +X only.
- An A on `makera-carvera-air.mch`. An owner without the module would get A
  words.
- A turning cut in `G94`, for the stock firmware. It slows such a move by its
  own rule for the radius. That needs its own feed law and a bench test.
- The Carvera C1. `uprightReturnModel` holds one model name.

**Slice 2 (2026-12-27): a cut that turns A, in `G93`.** The post option
`turnInCut` ("Turn A during cuts (G93)") lets the shared law write the turning
cut. Without it the refusal stays.

- *Off by default.* The file is the same for both firmwares, and the post
  cannot read the version. The stock firmware would take the `G93` F as
  mm/min. The header names the firmware that the program needs.
- *Community firmware 2.1.0c or later.* Read 2026-12-27 for behavior only:
  `version.txt`, `Robot.cpp` and `GcodeDispatch.cpp` of
  Carvera_Community_Firmware at tag 2.3.1c. `G93 G1 ..` on one line is read as
  two commands. A move of X Y Z with A, and a move of A alone, take 1/F
  minutes. A feed line without F halts the machine. The law writes F on each.
- *Not in `G94`.* There the firmware scales a turning move by its own radius
  from Y and Z. In `G93` it does not, so the time is the one that the law
  calculated.
- *A travel -7200 to 7200.* A counts on in a cut, and with -180 to 180 a
  Rotary Parallel all the way round a bar was refused at its first full turn.
  The firmware states no soft limit for A. An index still goes to an angle
  within -180 to 180.
- *Close to the centerline the A limit rules.* The A of a cut at radius r mm
  runs at feed / r radians per minute, so 1800 degrees per minute allows about
  31 x r mm/min. A cut over it is refused, not slowed. So a pass that rolls
  over the end of a bar down to the axis needs a Bottom above the axis.
- *Still to test on a machine:* the time of a long `G93` cut against its
  stated time, and the joint between a move of A alone and a move with X.

**Seen on a machine (2026-12-27).** A Carvera Air with the module, its chuck on
the left, and Community firmware 2.3.1c. `G0 A90`, `G0 A0` and `G0 A10` were
sent by hand, with a line drawn on the back (+Y) of a bar at A0. At A90 the
line was on top, and the bar came back to the same place. So `table_rh` holds.
The angle was judged from a video, not measured.

**Not verified: only a bench test can settle it.** No posted program ran on a
machine.

- Machine Z -5 is clear of the part, the chuck and the tailstock.
- The module holds its angle during a cut.
- What `M6` and the tool setter do near the module. A stands at the angle of
  the last operation there.
- An index across the +/-180 seam: A does not roll over, so it turns the long
  way, close to a full turn, at the safe Z.

**Cost to change later.** Two optional keys of one helper, one script with one
post option, one template and their tests.
