//! #4293: each named 4th-axis refusal of the Carvera post. A refused program carries one warning, and
//! nothing of the refused move or after it is written.
//!
//! Provenance: original record streams over our own machine file and post. No vendor material.
//!
//! Gate map (M4.4): covers assets/posts/carvera.cps, assets/machines/makera-carvera-air-4axis.mch,
//! camcraft_post::post::rotary_a, camcraft_post::post::engine.

use super::{four, four_with, post};
use crate::grbl_indexed_a::{face, mv, param, section, side, words};
use crate::grbl_turning_a::{on, turning, TURNS};
use camcraft_post::cl::CycleKind;
use camcraft_post::cl::MoveKind::{Feed, Rapid};
use camcraft_post::post::cnc;
use serde_json::{json, Value};

const INDEXED: &str = "3+2 indexed";

/// `records` on `mch`, with a face after them, post one warning with `cause` in it and `cuts` G1 blocks.
fn refused(mch: &Value, records: Vec<cnc::Record>, cause: &str, cuts: usize) {
    let out = post(mch, &[records, face("After")].concat());
    assert_eq!(out.warnings.len(), 1, "{:?}\n{}", out.warnings, out.program);
    assert!(out.warnings[0].contains(cause), "want {cause:?} in {:?}", out.warnings);
    assert_eq!(words(&out.program, 'G').iter().filter(|g| *g == "G1").count(), cuts, "{cause}\n{}", out.program);
}

/// An operation of `mode` that stands at 10 degrees on a 20 mm radius after one cut, then does `rest`.
fn then(mode: &str, rest: Vec<cnc::Record>) -> Vec<cnc::Record> {
    let mut moves = vec![on(Rapid, 0.0, 30.0, 10.0), on(Feed, 0.0, 20.0, 10.0)];
    moves.extend(rest);
    section("Op", mode, moves)
}

fn arc(mut r: cnc::Record) -> cnc::Record {
    if let cnc::Record::Move(m) = &mut r {
        m.center = Some((m.x - 5.0, m.y));
    }
    r
}

/// The stock firmware reads the F of an unknown G93 as mm/min: a turning cut is never written.
#[test]
fn a_cut_that_turns_a_is_refused_by_name() {
    let why = "operation Op: a cut that turns A - the stock Makera firmware has no inverse-time feed (G93). With Community firmware 2.1.0c or later, turn on the post option Turn A during cuts (G93)";
    refused(&four(), then(TURNS, vec![on(Feed, 5.0, 20.0, 15.0)]), why, 1);
    let out = post(&four(), &turning());
    assert_eq!(out.warnings.len(), 1, "{:?}", out.warnings);
    assert!(!out.program.contains("G93"), "{}", out.program);
}

#[test]
fn an_indexed_operation_refuses_by_name_what_it_cannot_write() {
    let m = four();
    refused(&m, then(INDEXED, vec![on(Feed, 5.0, 20.0, 15.0)]), "operation Op: A turns inside the operation - the Carvera post", 1);
    refused(&m, section("Op", INDEXED, vec![mv(Rapid, 0.0, 0.0, 30.0, Some([0.0, 30.0, 0.0]))]), "an A about X cannot reach it", 0);
    refused(&m, then(INDEXED, vec![arc(on(Feed, 10.0, 20.0, 10.0))]), "indexed arc - the Carvera post", 1);
    refused(&m, then(TURNS, vec![arc(on(Feed, 10.0, 20.0, 20.0))]), "arc while A turns - the Carvera post", 1);
    refused(&m, then(INDEXED, vec![mv(Rapid, 5.0, 2.0, 40.0, None)]), "without an A angle in or after an indexed section", 1);
    refused(&m, section("Op", INDEXED, vec![on(Feed, 5.0, 20.0, 90.0)]), "is a feed, and the section states no start point", 0);
    let drill = cnc::Record::Cycle(cnc::CycleRec {
        kind: CycleKind::Drill,
        x: 10.0,
        y: 0.0,
        r_z: 25.0,
        bottom_z: 15.0,
        entry_z: 20.0,
        peck: 0.0,
        dwell: 0.0,
        first_move: 0,
        feed: Some(100.0),
    });
    refused(&m, section("Op", INDEXED, vec![drill, on(Rapid, 10.0, 25.0, 90.0), on(Feed, 10.0, 15.0, 90.0)]), "indexed drill cycle", 0);
}

/// The travel is of the word that the machine reads: tool angle 90 is A-90 here.
#[test]
fn the_travel_is_checked_on_the_written_a() {
    let one_way = four_with(r#""min": -7200.0, "max": 7200.0"#, r#""min": -10.0, "max": 180.0"#);
    refused(&one_way, side("Op", 90.0), "A-90 is outside the stated A travel -10 to 180", 0);
    let out = post(&one_way, &side("Op", -90.0));
    assert!(out.warnings.is_empty() && words(&out.program, 'A') == ["A90"], "{:?}\n{}", out.warnings, out.program);
}

#[test]
fn a_setup_or_a_machine_that_the_a_cannot_serve_is_refused() {
    let turned = [vec![param("PartTurn", json!("1 0 0 0 0 -1 0 1 0")), param("PartShift", json!("0 0 0"))], face("Op")].concat();
    refused(&four(), turned, "operation Op: the setup turns the part", 0);
    refused(&four(), [vec![param("WcsYaw", json!(30.0))], face("Op")].concat(), "a work offset turned about Z", 0);
    refused(&four_with(r#" "safe_retract": -5.0,"#, ""), side("Op", 90.0), "the machine states no safe Z", 0);
    let mut back = four();
    back["kinematics"]["static"]["rotaries"][0]["direction"] = json!([-1.0, 0.0, 0.0]);
    let out = post(&back, &side("Op", 90.0));
    assert_eq!(out.warnings.len(), 1, "{:?}", out.warnings);
    assert!(out.warnings[0].starts_with("tilted move - the Carvera post indexes one A about +X"), "{:?}", out.warnings);
    assert!(out.warnings[0].ends_with("its axis is not +X"), "{:?}", out.warnings);
    assert!(words(&out.program, 'A').is_empty(), "{}", out.program);
}
