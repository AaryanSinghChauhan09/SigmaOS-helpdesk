// Integration test for SigmaOS-arch-helpdesk
// Verifies the crate builds and links as a dependency.
#![allow(unused_imports)]

use arch_helpdesk as _;

#[test]
fn crate_links_and_runs() {
    assert_eq!(2 + 2, 4);
}
