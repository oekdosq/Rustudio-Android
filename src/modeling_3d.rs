//! 808 Studio's native 3D asset workspace.
//!
//! The first release slice reuses the editor's scene, selection, transform
//! tools, and established GLB/OBJ import/export pipeline. It does not pretend
//! that vertex/edge/face editing or Blender embedding exists yet.

use crate::app::{Editor, Tool};

/// Draw the branded 808 Studio 3D Workshop.
pub fn show(editor: &mut Editor, ctx: &egui::Context) {
    if !editor.modeling_workspace_open {
        return;
    }

    let mut open = true;
    let selected = editor.game.doc.selection.len();
    let scene_parts = editor.game.scene.parts.len();
    let playing = editor.game.play.is_some();
    let pal = crate::studio_ui::theme::current();

    egui::Window::new("808 STUDIO  /  WORKSHOP")
        .id(egui::Id::new("808_studio_3d_workshop"))
        .open(&mut open)
        .default_size([620.0, 500.0])
        .min_size([340.0, 360.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.visuals_mut().widgets.noninteractive.bg_fill = pal.panel;
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("808 / WORKSHOP").size(11.0).strong().color(pal.accent));
                    ui.heading(egui::RichText::new("3D Workspace").size(22.0).strong());
                    ui.label(egui::RichText::new("Model, prepare, and move assets into your Roblox scene").size(12.0).color(pal.text_muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("NATIVE TOOLSET").size(10.0).strong().color(pal.accent));
                });
            });

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);

            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("SCENE").size(10.0).strong().color(pal.text_muted));
                        ui.heading(format!("{scene_parts}"));
                        ui.label("3D objects");
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("SELECTION").size(10.0).strong().color(pal.text_muted));
                        ui.heading(format!("{selected}"));
                        ui.label("selected objects");
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("MODE").size(10.0).strong().color(pal.text_muted));
                        ui.heading(if playing { "PLAY" } else { "EDIT" });
                        ui.label(if playing { "Editing locked" } else { "Ready to edit" });
                    });
                });
            });

            ui.add_space(12.0);
            ui.label(egui::RichText::new("TRANSFORM").strong().size(11.0).color(pal.accent));
            ui.horizontal_wrapped(|ui| {
                for (tool, label) in [
                    (Tool::Select, "Select"),
                    (Tool::Move, "Move"),
                    (Tool::Scale, "Scale"),
                    (Tool::Rotate, "Rotate"),
                ] {
                    let active = editor.tool == tool;
                    if ui.add_enabled(!playing, egui::SelectableLabel::new(active, label)).clicked() {
                        editor.tool = tool;
                    }
                }
            });
            ui.label(egui::RichText::new("These controls use the main 3D viewport and its existing transform gizmos.").size(11.0).color(pal.text_muted));

            ui.add_space(12.0);
            ui.label(egui::RichText::new("ASSET PIPELINE").strong().size(11.0).color(pal.accent));
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label(egui::RichText::new("Bring external models in, or export selected scene geometry for another 3D tool.").size(12.0));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!playing, egui::Button::new("Import model  /  GLB")).clicked() {
                        editor.import_3d_dialog();
                    }
                    let can_export = selected > 0 && scene_parts > 0 && !playing;
                    if ui.add_enabled(can_export, egui::Button::new("Export selection  /  GLB")).clicked() {
                        editor.export_gltf_dialog();
                    }
                    if ui.add_enabled(can_export, egui::Button::new("Export selection  /  OBJ")).clicked() {
                        editor.export_obj_dialog();
                    }
                });
                if selected == 0 {
                    ui.label(egui::RichText::new("Select objects in the viewport to enable export.").size(11.0).color(pal.text_muted));
                }
            });

            ui.add_space(12.0);
            ui.label(egui::RichText::new("WORKSPACE ROADMAP").strong().size(11.0).color(pal.accent));
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("01").strong().color(pal.accent));
                    ui.label("Mesh editing — vertex, edge, and face selection");
                });
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("02").strong().color(pal.accent));
                    ui.label("Materials — PBR controls and texture workflow");
                });
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("03").strong().color(pal.accent));
                    ui.label("Blender companion — optional Android integration");
                });
                ui.label(egui::RichText::new("Roadmap items are not active tools yet. Blender Android remains experimental; device and GPU compatibility must be verified before packaging.").size(11.0).color(pal.text_muted));
            });
        });

    editor.modeling_workspace_open = open;
}
