use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Output {
    // for saving to kdl to identify exact hardware
    serial: Option<String>,
    logical: Option<LogicalSize>,
}

#[derive(Deserialize, Debug)]
pub struct LogicalSize {
    pub x: u32,
    pub y: u32,
}

pub struct App {
    outputs: HashMap<String, Output>,
}

impl App {
    pub fn new(outputs: HashMap<String, Output>) -> Self {
        Self { outputs }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    // do something
                }
            });
        });
    }
}
