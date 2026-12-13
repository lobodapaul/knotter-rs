// SPDX-License-Identifier: GPL-3.0-or-later
use super::{menu::Panel, *};
use crate::actions::{Effect, Options};

pub(super) struct Desk {
    pub bars: [bool; 4],
    pub plugins: [bool; 3],
    pub panel: Option<Panel>,
    pub effect: Option<(Effect, Options)>,
    angle: f32,
    scale: f32,
    commands: String,
    result: String,
    apps: [String; 3],
    format: usize,
}
impl Default for Desk {
    fn default() -> Self {
        Self {
            bars: [true; 4],
            plugins: [true; 3],
            panel: None,
            effect: None,
            angle: 45.,
            scale: 125.,
            commands: String::new(),
            result: String::new(),
            apps: ["inkscape".into(), "gimp".into(), String::new()],
            format: 0,
        }
    }
}
impl Desk {
    pub(super) fn restore(&mut self, path: &Path) {
        let Ok(input) = std::fs::read_to_string(path) else {
            return;
        };
        for (key, v) in input.lines().filter_map(|s| s.split_once('=')) {
            match key {
                "bars" => {
                    for (toggle, val) in self.bars.iter_mut().zip(v.bytes()) {
                        *toggle = val == b'1';
                    }
                }
                "plugins" => {
                    for (toggle, val) in self.plugins.iter_mut().zip(v.bytes()) {
                        *toggle = val == b'1';
                    }
                }
                "inkscape" => self.apps[0] = v.into(),
                "gimp" => self.apps[1] = v.into(),
                "other" => self.apps[2] = v.into(),
                "format" => self.format = v.parse::<usize>().unwrap_or(0).min(2),
                _ => {}
            }
        }
    }
    fn store(&self, path: &Path) -> Res<()> {
        let flags = |list: &[bool]| {
            list.iter()
                .map(|on| if *on { '1' } else { '0' })
                .collect::<String>()
        };
        let body = format!(
            "bars={}\nplugins={}\ninkscape={}\ngimp={}\nother={}\nformat={}\n",
            flags(&self.bars),
            flags(&self.plugins),
            self.apps[0],
            self.apps[1],
            self.apps[2],
            self.format
        );
        std::fs::create_dir_all(path.parent().ok_or("Invalid settings folder.")?)
            .map_err(|e| e.to_string())?;
        format::write_file(path, body.as_bytes())
    }
}
impl App {
    pub(super) fn save_tools(&mut self, ctx: &Context) {
        if let Some((path, _)) = &self.preferences {
            if let Err(e) = self.desk.store(&path.with_file_name("tools.conf")) {
                self.notify(ctx, format!("Could not save tool settings. {e}"));
            } else {
                self.notify(ctx, "Tool settings saved.".into());
            }
        }
    }
    pub(super) fn open_external(&mut self, ctx: &Context, i: usize) -> Res<()> {
        let program = self.desk.apps[i].trim();
        if program.is_empty() {
            self.desk.panel = Some(Panel::Plugins);
            return Ok(());
        }
        let ext = match i {
            0 => "svg",
            1 => "png",
            _ => ["svg", "png", "eps"][self.desk.format],
        };
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dest =
            std::env::temp_dir().join(format!("knotter-{}-{stamp}.{ext}", std::process::id()));
        render::export(&dest, &self.ed.g, self.output)?;
        match std::process::Command::new(program).arg(&dest).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                self.notify(
                    ctx,
                    format!(
                        "Opened a temporary {ext} copy. Save your edits in the external program."
                    ),
                );
                Ok(())
            }
            Err(e) => {
                let _ = std::fs::remove_file(dest);
                Err(format!("Could not launch {program}. {e} Set the executable path under Plugins → Configure Plugins."))
            }
        }
    }
    pub(super) fn panels(&mut self, ctx: &Context) {
        if self.error.is_some()
            || self.pending.is_some()
            || self.job.is_some()
            || self.patterns_open
            || self.help
            || self.export_open
        {
            return;
        }
        if self.desk.effect.is_some() {
            self.effect_dialog(ctx);
            return;
        }
        let Some(panel) = self.desk.panel else {
            return;
        };
        let mut opened = true;
        let (_, title) = panel.title();
        let width = if panel == Panel::Console || panel == Panel::Plugins {
            415.
        } else {
            308.
        };
        let win = Window::new(title)
            .open(&mut opened)
            .collapsible(false)
            .resizable(true)
            .default_width(width)
            .min_width(274.)
            .default_pos(pos2(62., 118.))
            .max_size((ctx.screen_rect().size() - vec2(90., 200.)).max(vec2(285., 220.)));
        win.show(ctx, |ui|{
                ScrollArea::vertical().auto_shrink([false,true]).show(ui,|ui|{
                    match panel{
                        Panel::Nodes|Panel::Edges=>{
                            if panel==Panel::Nodes && !self.ed.selected.is_empty() || panel==Panel::Edges && self.ed.edge.is_some(){
                                selection(ui,&mut self.ed);
                            }else{ui.label(if panel==Panel::Nodes{"Select nodes on the canvas to edit their overrides."}else{"Select an edge on the canvas to change its type and crossing."});}
                        }
                        Panel::Appearance=>style_panel(ui,&mut self.ed,StylePart::Appearance),
                        Panel::Border=>style_panel(ui,&mut self.ed,StylePart::Border),
                        Panel::Style=>style_panel(ui,&mut self.ed,StylePart::Default),
                        Panel::Background=>{
                            if self.ed.view.dark {ui.checkbox(&mut self.ed.view.light_canvas,"Light canvas");}
                            self.trace_controls(ui);
                        }
                        Panel::Grid=>{
                            ui.horizontal(|ui|{ui.checkbox(&mut self.ed.view.grid.visible,"Show grid");ui.checkbox(&mut self.ed.view.grid.snap,"Snap");});
                            grid_controls(ui,&mut self.ed);
                        }
                        Panel::History=>{
                            let (step,names)=self.ed.history_entries();
                            let base=std::iter::once("Initial state").chain(names);
                            for (i,name) in base.enumerate() {
                                let label=RichText::new(format!("{i:02}   {name}")).color(if i<=step{ui.visuals().text_color()}else{muted(ui)});
                                if ui.selectable_label(i==step,label).clicked(){self.ed.go_to(i);}
                            }
                        }
                        Panel::Transform=>{
                            let rotate=self.ed.rotate_handles;
                            ui.label(if rotate{"Drag a circular corner handle. Hold Shift for 15° increments."}else{"Drag a square corner handle. Hold Shift to keep proportions."});
                            ui.horizontal(|ui|{
                                if rotate {ui.label("Angle");ui.add(DragValue::new(&mut self.desk.angle).range(-360.0..=360.).suffix("°"));}
                                else {ui.label("Scale");ui.add(DragValue::new(&mut self.desk.scale).range(1.0..=1000.).suffix("%"));}
                                if ui.add_enabled(self.ed.selected.len()>=2,Button::new("Apply")).clicked(){
                                    let (theta,factor)=if rotate{(self.desk.angle,1.)}else{(0.,self.desk.scale*0.01)};
                                    self.ed.transform(theta,Point::splat(factor),Point::ZERO);
                                }
                            });
                        }
                        Panel::Settings=>{
                            ui.checkbox(&mut self.ed.view.dark,"Dark mode");
                            if self.ed.view.dark{ui.checkbox(&mut self.ed.view.light_canvas,"Light canvas");}
                            section(ui,"TOOLBARS");
                            for (item,label) in self.desk.bars.iter_mut().zip(["Main toolbar","Drawing tools","Transform tools","Inspector"]){ui.checkbox(item,label);}
                            if primary(ui,"Save layout").clicked(){self.save_tools(ctx);}
                        }
                        Panel::Plugins=>{
                            ui.label("Choose which groups appear in the Plugins menu.");
                            ui.horizontal(|ui|{
                                for (v,name) in self.desk.plugins.iter_mut().zip(["Other","External","Insert"]){ui.checkbox(v,name);}
                            });
                            section(ui,"EXTERNAL PROGRAMS");
                            ui.label("Enter an executable name or full path. A temporary copy opens in the selected program.");
                            for (program,label) in self.desk.apps.iter_mut().zip(["Inkscape · SVG","GIMP · PNG","Other program"]){
                                ui.label(label);ui.add(TextEdit::singleline(program).desired_width(320.));
                            }
                            ui.horizontal(|ui|{
                                for (i,label) in ["SVG","PNG","EPS"].iter().enumerate(){ui.selectable_value(&mut self.desk.format,i,*label);}
                                if ui.button("Open copy").clicked(){self.error=self.open_external(ctx,2).err();}
                            });
                            if primary(ui,"Save settings").clicked(){self.save_tools(ctx);}
                        }
                        Panel::Console=>{
                            ui.label("Run Knotter RS commands, one per line. Node numbers start at 1. One Undo restores the entire batch.");
                            ui.monospace("node x y    edge a b    select 1 2    all\nconnect    disconnect    merge    linked\nmove x y   rotate degrees   scale percent");
                            ui.add(TextEdit::multiline(&mut self.desk.commands).code_editor().desired_rows(6).desired_width(370.));
                            ui.horizontal(|ui|{
                                if primary(ui,"Run").clicked(){
                                    self.desk.result=crate::actions::script(&mut self.ed,&self.desk.commands).unwrap_or_else(|e|e);
                                }
                                if ui.button("Example").clicked(){
                                    self.desk.commands="all\nrotate 45\nscale 90".into();
                                }
                                if ui.button("Clear").clicked(){self.desk.commands.clear();self.desk.result.clear();}
                            });
                            ui.label(&self.desk.result);
                        }
                    }
                });
            });
        if !opened {
            self.desk.panel = None;
        }
    }
    fn effect_dialog(&mut self, ctx: &Context) {
        let Some((kind, o)) = &mut self.desk.effect else {
            return;
        };
        let mut apply = false;
        let mut cancel = false;
        let dialog=Modal::new("plugin-dialog".into()).show(ctx,|ui|{
            ui.set_width(365.);
            ui.heading(kind.name());
            ui.colored_label(muted(ui),format!("{} nodes selected",self.ed.selected.len()));
            ui.separator();
            match kind {
                Effect::Frame=>{
                    ui.label("Build nested frames from a selected loop or its outer boundary.");
                    ui.add(Slider::new(&mut o.steps,1..=32).text("Inner frames"));
                    ui.add(DragValue::new(&mut o.size).range(0.01..=1e6).prefix("Total width  "));
                    ui.checkbox(&mut o.join,"Connect adjacent frames");
                    ui.checkbox(&mut o.replace,"Replace original selection");
                }
                Effect::Fill=>{
                    ui.horizontal(|ui|{ui.selectable_value(&mut o.follow_loop,false,"Convex hull");ui.selectable_value(&mut o.follow_loop,true,"Edge loop");});
                    ui.add(DragValue::new(&mut o.size).range(0.1..=1e6).prefix("Grid spacing  "));
                    ui.checkbox(&mut o.outline,"Outline only");
                    if o.outline{
                        ui.checkbox(&mut o.outset,"Outside the boundary");
                        ui.add(DragValue::new(&mut o.thickness).range(0.1..=1e6).prefix("Thickness  "));
                    }
                    ui.checkbox(&mut o.replace,"Replace original selection");
                }
                Effect::Mirror=>{
                    ui.label("Copy selected geometry across the document origin. For live symmetry, choose the Mirror tool.");
                    ui.checkbox(&mut o.x,"Reflect left and right");
                    ui.checkbox(&mut o.y,"Reflect up and down");
                }
                Effect::Random=>{ui.add(DragValue::new(&mut o.size).range(0.0..=1e6).prefix("Maximum distance  "));}
                Effect::Duplicates=>{
                    ui.label("Merge nearby nodes throughout the drawing. Remove duplicate edges and loops back to the same node.");
                    ui.add(DragValue::new(&mut o.size).range(0.0..=1e6).speed(0.05).prefix("Radius  "));
                }
            }
            ui.separator();
            ui.horizontal(|ui|{cancel=ui.button("Cancel").clicked();apply=primary(ui,"Apply").clicked();});
        });
        if apply {
            self.error = self.ed.effect(*kind, o).err();
        }
        if cancel || apply || dialog.should_close() {
            self.desk.effect = None;
        }
    }
}
