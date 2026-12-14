//! `roku.player.ir` pressed into a fake `ir_out` port. See `commands.toml`.

use driver_sdk::ir::{Rig, to_pronto};
use serde_json::json;

fn rig() -> Rig {
    Rig::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")), "roku.player.ir").unwrap()
}

fn code(form: &str) -> Option<String> {
    Some(to_pronto(form).unwrap())
}

#[test]
fn passes_the_pack_check() {
    let r = rig().check();
    assert!(r.errors.is_empty(), "{:#?}", r.errors);
    // The one deliberate gap: a Roku remote has no Menu key.
    assert_eq!(r.notes.len(), 1, "{:#?}", r.notes);
    assert!(r.notes[0].contains("menu"));
}

#[test]
fn keys_reach_the_port_as_the_remote_sends_them() {
    let roku = rig();
    assert_eq!(roku.press("media_player", "dpad", json!({ "key": "home" })).unwrap().code, code("NEC1 234 199 3"));
    assert_eq!(roku.press("media_player", "stop", json!({})).unwrap().code, code("NEC1 234 199 102"));
    assert_eq!(roku.press("media_player", "scan_reverse", json!({})).unwrap().code, code("NEC1 234 199 52"));
    assert!(roku.press("media_player", "launch_app", json!({ "app": "Netflix" })).is_err(), "no apps over IR");
}

/// The house's emitter is an openHC controller, whose ports cannot hold a key. Everything this
/// driver offers has to work there too.
#[test]
fn works_on_a_port_that_cannot_hold() {
    let r = rig().on_port(json!({ "supports_repeat": false })).check();
    assert!(r.errors.is_empty(), "{:#?}", r.errors);
}
