mod app;
mod kernel;
mod persist;
mod ui;

use anyhow::Result;
use std::os::unix::process::CommandExt;
use std::process::Command;

fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

fn relaunch_as_root() {
    let exe = std::env::current_exe().expect("failed to get current exe");
    let err = Command::new("sudo").arg(exe).exec();
    eprintln!("sudo failed: {err}");
}

fn main() -> Result<()> {
    let privileged = is_root();

    if !privileged {
        relaunch_as_root();
        // reached only if sudo failed — continue in read-only mode
    }

    let mut app = app::App::new(privileged);
    app.run()
}
