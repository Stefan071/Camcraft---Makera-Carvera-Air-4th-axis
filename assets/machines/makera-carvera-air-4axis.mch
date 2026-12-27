{
  "general": { "model": "Makera Carvera Air 4-axis", "vendor": "Camcraft", "kind": "mill",
    "description": "EXAMPLE: a Carvera Air with Makera's 4th axis module, an A rotary about +X with its chuck on the left (-X) side. Keep the model name when calibrating this template: the Makera Carvera post writes A only for it. The post turns A between the cuts of a tilted or a rotary operation. It turns A during a cut only with its post option Turn A during cuts (G93), which needs Community firmware 2.1.0c or later: the stock Makera firmware has no inverse-time feed (G93). Its 4th-axis output is not verified on a machine: run an air cut first. Before the first program, home the machine and send G0 A90 by hand: the back (+Y) face of the part must come up. This is sign_convention table_rh, read from the public Carvera controller. If the front (-Y) face comes up, set sign_convention to tool_rh. Firmware before 0.9.6 turned A the other way. safe_retract is machine Z -5: confirm on the machine that it clears the part. The travels are the lengths between the soft limits, and the speeds the highest rates, of the Air in the public firmware's default configuration: 1800 degrees per minute for A. State the measured spindle nose to axis distance, with Z at safe_retract, on each setup: the program is refused without it. Align each work zero Y0 Z0 with the A centerline, and set the A of the work offset so that A0 is the part upright. The post cannot see the A work offset, so its travel check assumes an A offset of 0. A does not roll over: an index across the +/-180 seam turns the long way, close to a full turn, at the safe Z. The part and the chuck must clear that whole swing there." },
  "kinematics": { "default": {
    "units": { "length": "mm", "angle": "degrees" },
    "parts": [
      { "id": "base", "name": "table", "type": "table", "parts": [
        { "id": "col", "name": "Z", "type": "linear", "travel": { "min": -120.0, "max": 120.0 }, "safe_retract": -5.0, "parts": [
          { "id": "ram", "name": "Y", "type": "linear", "travel": { "min": -211.0, "max": 211.0 }, "parts": [
            { "id": "sld", "name": "X", "type": "linear", "travel": { "min": -301.0, "max": 301.0 } }
          ] }
        ] },
        { "id": "a_axis", "name": "A", "type": "rotary", "axis": [1.0, 0.0, 0.0], "sign_convention": "table_rh",
          "travel": { "min": -7200.0, "max": 7200.0 }, "resolution": 0.001, "rollover": false },
        { "id": "head", "name": "head", "type": "head",
          "spindle": { "max_speed": 13000.0, "power": 0.2 },
          "tool_station": {
            "coolants": [
              { "name": "Air", "mCode": "M7" }
            ] } }
      ] }
    ] } },
  "controller": { "post": "Makera Carvera", "rtcp": false, "synced_configuration": { "parts": {
    "X": { "coordinate": 0, "max_normal_speed": 3000.0, "max_rapid_speed": 3000.0 },
    "Y": { "coordinate": 1, "max_normal_speed": 3000.0, "max_rapid_speed": 3000.0 },
    "Z": { "coordinate": 2, "max_normal_speed": 2000.0, "max_rapid_speed": 2000.0 },
    "A": { "coordinate": 3, "max_normal_speed": 1800.0, "max_rapid_speed": 1800.0 }
  } } }
}
