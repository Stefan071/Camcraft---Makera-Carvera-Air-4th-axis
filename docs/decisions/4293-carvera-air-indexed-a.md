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
  only, so the new key `noTurnInCut` refuses them.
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
| `safe_retract` -5 | `ATCHandler.cpp`: the default `clearance_z` of the Air, the height that `M6` ends at |
| A at 1800 degrees per minute | `config.default`: `delta_max_rate` |
| The direction of A | `CNC.py` of the Carvera Controller, and its viewer, which turns the part by +A. The firmware's notes for 0.9.6 name the right-hand rule |

**Considered and dropped.**

- `[-1, 0, 0]` as the axis, to get the sign. The module's line is +X, and
  the law reads +X only.
- An A on `makera-carvera-air.mch`. An owner without the module would get A
  words.
- A turning cut in `G94`. The firmware slows such a move by its own rule for
  the radius. That needs its own feed law and a bench test.
- The Carvera C1. `uprightReturnModel` holds one model name.

**Not verified: only a bench test can settle it.** Nothing here ran on a
machine.

- `G0 A90` brings the +Y face up, by 90 degrees.
- Machine Z -5 is clear of the part, the chuck and the tailstock.
- The module holds its angle during a cut.
- What `M6` and the tool setter do near the module. A stands at the angle of
  the last operation there.
- An index across the +/-180 seam: A does not roll over, so it turns the long
  way, close to a full turn, at the safe Z.

**Cost to change later.** Two optional keys of one helper, one script, one
template and their tests.
