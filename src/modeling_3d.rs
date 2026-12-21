//! 808 Studio's native 3D asset workspace (first integration slice).
//!
//! This workspace deliberately reuses the editor's existing import/export
//! pipeline instead of shipping a second renderer or duplicating mesh codecs.
//! Blender Android remains an optional companion integration until its
//! device compatibility, packaging size, and GPL distribution obligations
//! have been validated.

use crate::app::Editor;

/// Draw the 808 Studio 3D Workshop window when the person opens it.
pub fn show(editor: &mut Editor, ctx: &egui::Context) {
    if !editor.modeling_workspace_open {
        return;
    }

    let mut open = true;
    let selected = editor.game.doc.selection.len();
    let scene_parts = editor.game.scene.parts.len();
    egui::Window::new("808 Studio · 3D Workshop")
        .id(egui::Id::new("808_studio_3d_workshop"))
        .open(&mut open)
        .default_size([560.0, 430.0])
        .min_size([320.0, 280.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("Native 3D Workspace");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("808 STUDIO").strong());
                });
            });
            ui.label("Work with 3D assets in the current Roblox place.");
            ui.add_space(8.0);

            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label(egui::RichText::new("SCENE STATUS").strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{} scene parts", scene_parts));
                    ui.separator();
                    ui.label(format!("{} selected", selected));
                });
                if selected == 0 {
                    ui.label("Select one or more objects in the main viewport to export a selection.");
                }
            });

            ui.add_space(8.0);
            ui.label(egui::RichText::new("ASSET WORKFLOW").strong());
            ui.horizontal_wrapped(|ui| {
                if ui.button("Import 3D model…").clicked() {
                    editor.import_3d_dialog();
                }
                let can_export = selected > 0 && scene_parts > 0 && editor.game.play.is_none();
                if ui.add_enabled(can_export, egui::Button::new("Export selection · GLB")).clicked() {
                    editor.export_gltf_dialog();
                }
                if ui.add_enabled(can_export, egui::Button::new("Export selection · OBJ")).clicked() {
                    editor.export_obj_dialog();
                }
            });

            ui.add_space(8.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label(egui::RichText::new("BLENDER WORKSPACE").strong());
                ui.label("Blender Android is not bundled in this build yet.");
                ui.label("The Android port is experimental and its GPU support is not universal. 808 Studio will only package or launch it after compatibility and license checks.");
                ui.hyperlink_to("Blender Android development status", "https://projects.blender.org/blender/blender/issues/164191");
            });

            ui.add_space(8.0);
            ui.label(egui::RichText::new("NEXT NATIVE TOOLS").strong());
            ui.label("Dedicated mesh editing, vertex / edge / face selection, sculpting, UV tools, and PBR material editing are planned as native modules. They are not exposed as working tools yet.");
        });
    editor.modeling_workspace_open = open;
}
