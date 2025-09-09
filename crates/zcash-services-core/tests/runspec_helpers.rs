use zcash_protocol::consensus::BlockHeight;
use zcash_services_core::{ImageOrCmd, LocalNetwork, RunSpec};

#[test]
fn runspec_helpers_are_sane() {
    let c = RunSpec::cmd("/bin/echo", vec!["hi".into()]);
    match c.image_or_cmd {
        ImageOrCmd::Cmd { .. } => {}
        _ => panic!("expected Cmd"),
    }
    assert!(c.env.is_empty() && c.expose.is_empty());

    let i = RunSpec::image("ghcr.io/x:y", vec!["foo".into()]);
    match i.image_or_cmd {
        ImageOrCmd::Image { .. } => {}
        _ => panic!("expected Image"),
    }
}

#[test]
fn localnetwork_reexport_compiles() {
    // This compiles and ensures the re-export exists.
    let _ln = LocalNetwork {
        overwinter: Some(BlockHeight::from_u32(1)),
        sapling: Some(BlockHeight::from_u32(1)),
        blossom: Some(BlockHeight::from_u32(1)),
        heartwood: Some(BlockHeight::from_u32(1)),
        canopy: Some(BlockHeight::from_u32(1)),
        nu5: Some(BlockHeight::from_u32(1)),
        nu6: Some(BlockHeight::from_u32(1)),
        nu6_1: Some(BlockHeight::from_u32(1)),
    };
}
