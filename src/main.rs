mod lib;

use std::{collections::HashMap, process::Command};

use lib::*;

fn main() -> anyhow::Result<()> {
    let x = Command::new("niri")
        .args(["msg", "--json", "outputs"])
        .output()
        .unwrap();
    dbg!(&String::from_utf8_lossy(&x.stdout));
    let outputs =
        serde_json::from_str::<HashMap<String, Output>>(&String::from_utf8_lossy(&x.stdout))?;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "My egui App",
        options,
        Box::new(|cc| Ok(Box::<App>::new(App::new(outputs)))),
    )?;

    Ok(())
}
