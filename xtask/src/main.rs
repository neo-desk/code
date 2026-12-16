//! Project tasks for NeoCode: `cargo xtask install`, `install --from stable`,
//! `uninstall`, `icons`, `package` and `manifest`. See `neo_xtask`.

use std::process::ExitCode;

use neo_theme::{Color, icons};
use neo_xtask::{AppInfo, Project};

const APPS: &[AppInfo] = &[
    AppInfo { bin: "neo-code", id: "org.neo.Code", name: "NeoCode", former: "Neo Code", glyph: icons::CODE, top: Color::hex(0x2F3542), bottom: Color::hex(0x14171C), ink: Color::hex(0x889FEC), background: false },
];

fn main() -> ExitCode {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lives in the workspace").to_path_buf();
    neo_xtask::main(Project { root, apps: APPS, repository: env!("CARGO_PKG_REPOSITORY") })
}
