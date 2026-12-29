#![cfg(all(feature = "client", feature = "server"))]

use crownos_protocols::surface_visibility::v1::{
    client::crownos_surface_visibility_v1 as client,
    server::crownos_surface_visibility_v1 as server,
};
use wayland_client::Proxy;
use wayland_server::Resource;

#[test]
fn visibility_updates_end_with_done_on_both_sides() {
    for interface in [
        client::CrownosSurfaceVisibilityV1::interface(),
        server::CrownosSurfaceVisibilityV1::interface(),
    ] {
        let names: Vec<_> = interface.events.iter().map(|event| event.name).collect();
        assert_eq!(names, ["state", "thumbnail_scale", "done"]);
    }
    for (wire, state) in [
        (0_u32, server::State::Visible),
        (1, server::State::Occluded),
        (2, server::State::Hidden),
    ] {
        assert_eq!(u32::from(state), wire);
    }
    assert_eq!(client::State::try_from(1), Ok(client::State::Occluded));
    assert_eq!(client::State::try_from(2), Ok(client::State::Hidden));
}
