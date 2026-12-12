// SPDX-License-Identifier: GPL-3.0-or-later
//! Per-user view settings, independent of drawings, undo and export.
use crate::{
    format::write_file,
    grid::{GridOptions, GridShape},
    model::Res,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Preferences {
    pub dark: bool,
    pub light_canvas: bool,
    pub grid: GridOptions,
}

impl Preferences {
    pub fn path() -> Option<PathBuf> {
        directories::ProjectDirs::from("io", "Knotter", "knotter-rs")
            .map(|dirs| dirs.config_dir().join("view.conf"))
    }
    pub fn read(path: &Path) -> Self {
        let mut p = Self::default();
        let Ok(input) = fs::read_to_string(path) else {
            return p;
        };
        for (key, value) in input.lines().filter_map(|l| l.split_once('=')) {
            let v = value.trim();
            match key.trim() {
                "dark" => p.dark = v.parse().unwrap_or(p.dark),
                "light_canvas" => p.light_canvas = v.parse().unwrap_or(p.light_canvas),
                "grid" => p.grid.visible = v.parse().unwrap_or(p.grid.visible),
                "snap" => p.grid.snap = v.parse().unwrap_or(p.grid.snap),
                "dots" => p.grid.dots = v.parse().unwrap_or(p.grid.dots),
                "spacing" => {
                    if let Ok(s @ 1..=512) = v.parse::<u16>() {
                        p.grid.step = s
                    }
                }
                "contrast" => {
                    if let Ok(s @ 15..=100) = v.parse::<u8>() {
                        p.grid.contrast = s
                    }
                }
                "shape" => {
                    p.grid.shape = match v {
                        "triangle" => GridShape::Triangular,
                        "vertical" => GridShape::Vertical,
                        _ => GridShape::Square,
                    }
                }
                _ => (),
            }
        }
        p
    }
    pub fn save(self, path: &Path) -> Res<()> {
        let grid = self.grid;
        let shape = match grid.shape {
            GridShape::Square => "square",
            GridShape::Triangular => "triangle",
            GridShape::Vertical => "vertical",
        };
        let data = format!(
            "dark={}\nlight_canvas={}\ngrid={}\nsnap={}\ndots={}\nshape={shape}\nspacing={}\ncontrast={}\n",
            self.dark, self.light_canvas, grid.visible, grid.snap, grid.dots, grid.step, grid.contrast
        );
        fs::create_dir_all(path.parent().ok_or("Invalid preferences path")?)
            .map_err(|e| e.to_string())?;
        write_file(path, data.as_bytes())
    }
}
