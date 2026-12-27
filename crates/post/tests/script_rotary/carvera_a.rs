//! #4293: on the machine model "Makera Carvera Air 4-axis" the Carvera post indexes the A of the 4th
//! axis module: Z to the machine's safe height, `G0 A..` alone, then the 3-axis moves in the turned
//! frame. A turns between the cuts only, unless the post option says that the firmware has G93
//! (`turning_cut`): the stock firmware has none. +A turns the part, not the
//! tool, right-handed about +X (`sign_convention` table_rh), so the written A is minus the tool angle.
//! Every other machine file keeps the 3-axis output and both of its refusals.
//!
//! Provenance: original record streams over our own machine files and post; the public sources named
//! in docs/decisions/4293-carvera-air-indexed-a.md. No vendor post text.
//!
//! Regenerate the golden after an intentional change, then read the diff:
//! `WRITE_GOLDEN=1 cargo test -p camcraft-post --test script_rotary carvera_a::`
//!
//! Gate map (M4.4): covers assets/posts/carvera.cps, assets/machines/makera-carvera-air-4axis.mch,
//! camcraft_post::post::rotary_a, camcraft_post::post::upright_after_tilt, camcraft_post::post::engine.

mod refusals; // one pin per named refusal
mod turning_cut; // the G93 cut of the Community firmware, on its post option

use super::grbl_indexed_a::{face, mirrored, param, section, side, words, ORG};
use super::grbl_turning_a::{between, on, turning, TURNS};
use camcraft_post::cl::MoveKind::{Feed, Rapid};
use camcraft_post::post::{cnc, engine};
use serde_json::{json, Value};
use std::path::Path;

const POST: &str = include_str!("../../../../assets/posts/carvera.cps");
const FOUR: &str = include_str!("../../../../assets/machines/makera-carvera-air-4axis.mch");
const AIR: &str = include_str!("../../../../assets/machines/makera-carvera-air.mch");
const TILT_3AXIS: &str = "tilted move - the Carvera post is 3-axis (the 4th axis module is not supported yet)";
const NOTES: [&str; 5] = [
    "(4TH AXIS OUTPUT NOT VERIFIED ON A MACHINE - AIR CUT FIRST)",
    "(HOME FIRST - A0 = PART UPRIGHT, +A TURNS ITS +Y FACE UP)",
    "(CHECK THAT DIRECTION WITH G0 A90 BEFORE THE FIRST CUT)",
    "(WORK ZERO: Y0 Z0 ON THE A CENTERLINE)",
    "(A TRAVEL CHECK ASSUMES A WORK OFFSET A0)",
];

fn four() -> Value {
    mirrored(FOUR)
}

fn four_with(from: &str, to: &str) -> Value {
    assert!(FOUR.contains(from), "the machine file states {from:?}");
    mirrored(&FOUR.replace(from, to))
}

/// The shared streams ask for no coolant word, and the Air has no flood: each section asks for Off.
fn dry(records: &[cnc::Record]) -> Vec<cnc::Record> {
    let mut out = Vec::new();
    for r in records {
        if matches!(r, cnc::Record::Section { begin: true }) {
            out.push(param("Coolant", json!("off")));
        }
        out.push(r.clone());
    }
    out
}

fn post(mch: &Value, records: &[cnc::Record]) -> engine::PostOutput {
    post_with(mch, records, &json!({}))
}

fn post_with(mch: &Value, records: &[cnc::Record], options: &Value) -> engine::PostOutput {
    engine::run_with(POST, mch, &cnc::serialize(&dry(records)), options).expect("the post runs")
}

/// The blocks of a program: every line that is no comment.
fn blocks(program: &str) -> Vec<&str> {
    program.lines().filter(|l| !l.starts_with('(')).collect()
}

fn golden(name: &str, text: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/script_rotary/carvera_a").join(name);
    if std::env::var_os("WRITE_GOLDEN").is_some() {
        std::fs::write(&path, text).expect("write the golden");
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read golden {}: {e}", path.display()));
    assert_eq!(want.replace("\r\n", "\n"), text, "golden {} is stale", path.display());
}

#[test]
fn a_tilted_operation_indexes_a_at_the_safe_z() {
    let records = [face("Face"), side("Front", 90.0), side("Back", -90.0), face("Face again")].concat();
    let out = post(&four(), &records);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    golden("indexed.nc", &out.program);
    assert!(NOTES.iter().all(|n| out.program.contains(n)), "{}", out.program);
    // The tool angle +90 is the front (-Y) face. +A brings the back (+Y) face up, so it is A-90 here.
    assert_eq!(words(&out.program, 'A'), ["A0", "A-90", "A90", "A0"], "each section states its angle once");
    let lines = blocks(&out.program);
    for (i, l) in lines.iter().enumerate().filter(|(_, l)| l.contains('A')) {
        assert_eq!(lines[i - 1], "G53 G0 Z-5", "Z is at the safe height before {l}");
        assert_eq!(l.split_whitespace().count(), 2, "A is alone: {l}");
        assert!(lines[i + 1].starts_with("G0 X") && !lines[i + 1].contains('Z'), "X Y alone after {l}: {}", lines[i + 1]);
    }
}

/// Turn the part by the written A, right-handed about +X (what the module does), and the point that
/// the stream asked for is where the tool goes. The other sign would cut a mirrored side.
#[test]
fn the_part_turned_by_the_written_a_meets_the_tool_at_the_point_of_the_stream() {
    for a in [-150.0, -90.0, -30.0, 0.5, 30.0, 90.0, 135.0, 180.0] {
        let records = side("Side", a);
        let out = post(&four(), &records);
        assert!(out.warnings.is_empty(), "A{a}: {:?}", out.warnings);
        let written: f64 = words(&out.program, 'A')[0][1..].parse().expect("an angle");
        let (s, c) = written.to_radians().sin_cos();
        let v = |l: &str, k: char| l.split_whitespace().find_map(|w| w.strip_prefix(k)?.parse::<f64>().ok());
        let tool: Vec<[f64; 3]> =
            blocks(&out.program).iter().filter_map(|l| Some([v(l, 'X')?, v(l, 'Y')?, v(l, 'Z')?])).collect();
        let part: Vec<[f64; 3]> = records
            .iter()
            .filter_map(|r| if let cnc::Record::Move(m) = r { Some([m.x - ORG[0], m.y - ORG[1], m.z - ORG[2]]) } else { None })
            .map(|[x, y, z]| [x, y * c - z * s, y * s + z * c])
            .collect();
        assert_eq!(tool.len(), part.len(), "A{a}:\n{}", out.program);
        assert!(tool.iter().zip(&part).all(|(t, p)| (0..3).all(|k| (t[k] - p[k]).abs() < 2e-3)), "A{a}: {tool:?} is not {part:?}");
    }
}

/// An owner whose module turns the other way states `tool_rh`: the A words change sign, nothing else.
#[test]
fn the_sign_convention_of_the_machine_file_sets_the_sign_of_a_only() {
    let records = [side("Front", 90.0), side("Lean", -30.0)].concat();
    let table = post(&four(), &records);
    let tool = post(&four_with(r#""table_rh""#, r#""tool_rh""#), &records);
    assert_eq!(words(&table.program, 'A'), ["A-90", "A30"]);
    assert_eq!(words(&tool.program, 'A'), ["A90", "A-30"]);
    let rest = |p: &str| blocks(p).into_iter().filter(|l| !l.starts_with("G0 A")).map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(rest(&table.program), rest(&tool.program));
    assert!(tool.program.contains("+A TURNS ITS -Y FACE UP)"), "{}", tool.program);
}

#[test]
fn a_rotary_operation_turns_a_between_its_cuts_at_the_safe_height() {
    let out = post(&four(), &[between(), face("Face")].concat());
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    golden("between.nc", &out.program);
    assert_eq!(words(&out.program, 'A'), ["A-170", "A-175", "A-180", "A175", "A0"]);
    assert!(blocks(&out.program).iter().all(|l| !l.contains('A') || l.starts_with("G0 A")), "{}", out.program);
}

/// `M6` takes the spindle away and back, so the lift and the index of a section come after it.
#[test]
fn a_tool_change_comes_before_the_lift_and_the_index_of_its_section() {
    let mut second = side("Side", 90.0);
    for r in &mut second {
        if let cnc::Record::Tool { number, .. } = r {
            *number = 4;
        }
    }
    let out = post(&four(), &[side("First", 30.0), second].concat());
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    assert!(out.program.contains("M6 T4\nM3 S6000\nG53 G0 Z-5\nG0 A-90\nG0 X10 Y-4\nG0 X10 Y-4 Z30\n"), "{}", out.program);
}

/// A section that opens with a feed goes to its own start: X Y at the safe height, then down in feed.
#[test]
fn a_section_that_opens_with_a_feed_starts_from_its_own_stated_point() {
    let start = [("StartX", ORG[0]), ("StartY", ORG[1]), ("StartZ", ORG[2] + 30.0)].map(|(n, v)| param(n, json!(v))).to_vec();
    let out = post(&four(), &[start, section("Op", "3+2 indexed", vec![on(Feed, 0.0, 20.0, 0.0)])].concat());
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    assert!(out.program.contains("G53 G0 Z-5\nG0 A0\nG0 X0 Y0\nG1 Z30 F600\nG1 X0 Y0 Z20 F600\n"), "{}", out.program);
}

#[test]
fn an_upright_program_on_the_4_axis_file_cuts_what_the_3_axis_file_cuts() {
    let (four, three) = (post(&four(), &face("Face")), post(&mirrored(AIR), &face("Face")));
    assert!(four.warnings.is_empty() && three.warnings.is_empty(), "{:?} {:?}", four.warnings, three.warnings);
    let cuts = |p: &str| blocks(p).into_iter().filter(|l| l.starts_with("G1")).map(str::to_owned).collect::<Vec<_>>();
    assert!(!cuts(&four.program).is_empty());
    assert_eq!(cuts(&four.program), cuts(&three.program));
}

#[test]
fn the_machine_file_says_what_the_owner_must_check() {
    let v: Value = serde_json::from_str(FOUR).expect("JSON");
    let said = v["general"]["description"].as_str().expect("a description");
    for part in ["Keep the model name", "send G0 A90 by hand", "set sign_convention to tool_rh", "Turn A during cuts", "nose to axis distance", "assumes an A offset of 0", "turns the long way", "not verified on a machine"] {
        assert!(said.contains(part), "{part:?} in {said}");
    }
}

/// Every other shipped machine, and the template under another name: the tilt is refused as before,
/// the upright operation after it too, and an upright program has no A word.
#[test]
fn every_other_machine_keeps_the_3_axis_output_and_both_refusals() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/machines");
    let shipped = std::fs::read_dir(dir).expect("the machine folder").filter_map(Result::ok).map(|e| e.path());
    let mut files: Vec<(String, Value)> = shipped
        .filter(|p| p.extension().is_some_and(|x| x == "mch") && !p.ends_with("makera-carvera-air-4axis.mch"))
        .map(|p| (p.display().to_string(), mirrored(&std::fs::read_to_string(&p).expect("the machine file"))))
        .collect();
    files.push(("renamed".into(), four_with(r#""model": "Makera Carvera Air 4-axis""#, r#""model": "My mill""#)));
    let mut judged = 0;
    for (name, mch) in &files {
        let run = |r: &[cnc::Record]| engine::run_with(POST, mch, &cnc::serialize(&dry(r)), &json!({}));
        // Some shipped machines are refused by the engine before the script runs.
        let Ok(up) = run(&face("Face")) else { continue };
        assert!(words(&up.program, 'A').is_empty() && NOTES.iter().all(|n| !up.program.contains(n)), "{name}: {}", up.program);
        for tilted in [side("Side", 90.0), between(), turning()] {
            let Ok(out) = run(&[tilted, face("Face")].concat()) else { continue };
            // Beside them only a slow spindle is named.
            let said: Vec<&String> = out.warnings.iter().filter(|w| *w != "spindle rpm over machine maximum").collect();
            assert!(said.len() == 2 && said[0] == TILT_3AXIS, "{name}: {said:?}");
            assert!(said[1].contains("the post script does not declare uprightReturn"), "{name}: {said:?}");
            assert!(words(&out.program, 'A').is_empty(), "{name}: {}", out.program);
            judged += 1;
        }
    }
    assert!(judged > 150, "{judged}");
}

/// The first motion after a turning rapid goes to the end of that rapid from the safe height.
#[test]
fn the_tool_goes_down_to_the_end_of_a_turning_rapid_before_the_next_cut() {
    let moves = vec![on(Rapid, 0.0, 30.0, 0.0), on(Feed, 0.0, 20.0, 0.0), on(Rapid, 5.0, 30.0, 20.0), on(Feed, 5.0, 20.0, 20.0)];
    let out = post(&four(), &section("Wrap", TURNS, moves));
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    assert!(out.program.contains("G53 G0 Z-5\nG0 A-20\nG0 X5 Y0\nG0 X5 Y0 Z30\nG1 X5 Y0 Z20 F600\n"), "{}", out.program);
}
