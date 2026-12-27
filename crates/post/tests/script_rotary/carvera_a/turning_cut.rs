//! #4293: a cut that turns A on the Carvera, in G93. The stock Makera firmware does not know G93 and
//! would read its F as mm/min, so the output is behind a post option that is off by default. The
//! Community firmware has G93 from 2.1.0c.
//!
//! Provenance: original record streams over our own machine file and post; the public sources named
//! in docs/decisions/4293-carvera-air-indexed-a.md. No vendor post text.
//!
//! Gate map (M4.4): covers assets/posts/carvera.cps, assets/machines/makera-carvera-air-4axis.mch,
//! camcraft_post::post::rotary_a, camcraft_post::post::options.

use super::{POST, TILT_3AXIS, blocks, four, four_with, golden, post, post_with};
use crate::grbl_indexed_a::{face, mirrored, section, side, words};
use crate::grbl_turning_a::{TURNS, between, follows, inverse_times_hold, on, turning};
use camcraft_post::cl::MoveKind::{Feed, Rapid};
use camcraft_post::post::options::{OptionValue, declared_options};
use serde_json::{Value, json};

const FIRMWARE: &str = "(THE FIRMWARE MUST HAVE G93: COMMUNITY 2.1.0C OR LATER)";

fn on_g93() -> Value {
    json!({ "turnInCut": true })
}

/// The same machine with an A that turns the tool sense: the written A is the angle of the stream.
fn tool_sense() -> Value {
    four_with(r#""table_rh""#, r#""tool_rh""#)
}

#[test]
fn the_option_is_declared_and_off() {
    let all = declared_options(POST).expect("the options parse");
    let own = all
        .iter()
        .find(|o| o.key == "turnInCut")
        .expect("turnInCut is declared");
    assert_eq!(own.default, OptionValue::Bool(false));
    assert_eq!(own.title, "Turn A during cuts (G93)");
}

#[test]
fn a_cut_that_turns_a_is_g93_with_an_f_on_every_line() {
    let records = [turning(), face("Face")].concat();
    let out = post_with(&four(), &records, &on_g93());
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    golden("turning.nc", &out.program);
    assert!(out.program.contains(FIRMWARE), "{}", out.program);
    let same = post_with(&tool_sense(), &records, &on_g93()).program;
    assert!(
        inverse_times_hold(&same, 600.0) > 13,
        "the long turn is split\n{same}"
    );
    follows(&same, &turning(), 0.005 + 2e-3);
    // The part turns the other way: the A words change sign, and no other word.
    let signs = |p: &str| {
        words(p, 'A')
            .iter()
            .map(|a| a[1..].parse::<f64>().expect("an angle"))
            .collect::<Vec<_>>()
    };
    let (table, tool) = (signs(&out.program), signs(&same));
    assert!(
        table.len() == tool.len() && table.iter().zip(&tool).all(|(a, b)| *a == -*b),
        "{table:?} {tool:?}"
    );
    let rest = |p: &str| {
        let no_a = |l: &str| {
            l.split_whitespace()
                .filter(|w| !w.starts_with('A'))
                .collect::<Vec<_>>()
                .join(" ")
        };
        blocks(p).into_iter().map(no_a).collect::<Vec<_>>()
    };
    assert_eq!(rest(&out.program), rest(&same));
}

/// The Community firmware halts on a G1 without F in G93, and a G0 must not run in it.
#[test]
fn no_rapid_and_no_feed_without_f_stands_in_g93() {
    let nc = post_with(&four(), &[turning(), face("Face")].concat(), &on_g93()).program;
    let mut inverse = false;
    let mut cuts = 0;
    for l in blocks(&nc) {
        inverse = (inverse || l.starts_with("G93")) && l != "G94";
        if inverse {
            assert!(l.contains("G1 ") && l.contains(" F"), "{l}\n{nc}");
            cuts += 1;
        }
    }
    assert!(cuts > 13 && !inverse, "{nc}");
}

/// The option changes a cut that turns A only: the rest is the same program, with no G93 note.
#[test]
fn the_option_changes_no_program_without_a_turning_cut() {
    for records in [between(), side("Side", 90.0), face("Face")] {
        let (off, on) = (
            post(&four(), &records),
            post_with(&four(), &records, &on_g93()),
        );
        assert!(
            off.warnings.is_empty() && on.warnings.is_empty(),
            "{:?} {:?}",
            off.warnings,
            on.warnings
        );
        assert_eq!(off.program, on.program);
        assert!(!on.program.contains("G93"), "{}", on.program);
    }
}

/// 1,800 degrees per minute is the limit of the firmware: a faster turn is refused, with the feed that fits.
#[test]
fn a_turn_faster_than_the_axis_is_refused_with_the_feed_that_fits() {
    // 600 mm/min on a 5 mm radius is 6,876 degrees per minute, a little more on the split chords.
    let moves = vec![
        on(Rapid, 0.0, 30.0, 0.0),
        on(Feed, 0.0, 5.0, 0.0),
        on(Feed, 0.0, 5.0, 10.0),
    ];
    let out = post_with(&four(), &section("Op", TURNS, moves), &on_g93());
    assert_eq!(out.warnings.len(), 1, "{:?}", out.warnings);
    assert!(
        out.warnings[0].contains("over the 1800 deg/min that the machine states"),
        "{:?}",
        out.warnings
    );
    assert!(
        out.warnings[0].contains("the feed can be 156 mm/min at most"),
        "{:?}",
        out.warnings
    );
    assert!(!out.program.contains("G1 X0 Y0 Z5 A"), "{}", out.program);
}

/// The option gives no A to a machine without the module.
#[test]
fn another_machine_stays_3_axis_with_the_option_on() {
    let air = mirrored(super::AIR);
    let out = post_with(&air, &turning(), &on_g93());
    assert!(
        out.warnings.iter().any(|w| w == TILT_3AXIS),
        "{:?}",
        out.warnings
    );
    assert!(
        words(&out.program, 'A').is_empty() && !out.program.contains("G93"),
        "{}",
        out.program
    );
}
