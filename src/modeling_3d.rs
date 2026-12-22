//! 808 Studio's native 3D asset workspace.
//!
//! This surface reuses the editor's real scene, selection, transform tools,
//! and established GLB/OBJ import/export pipeline. Mesh component editing and
//! a material authoring suite are future work, not simulated controls.

use crate::app::{Editor, Tool};

fn section_label(ui: &mut egui::Ui, title: &str, accent: egui::Color32) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(title).size(10.5).strong().color(accent));
        ui.add_space(5.0);
        let remaining = ui.available_width();
        let (r, _) = ui.allocate_exact_size(egui::vec2(remaining, 1.0), egui::Sense::hover());
        ui.painter().line_segment([r.left_center(), r.right_center()], egui::Stroke::new(1.0, accent.gamma_multiply(0.25)));
    });
}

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
        .default_size([700.0, 570.0])
        .min_size([360.0, 420.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.visuals_mut().widgets.noninteractive.bg_fill = pal.panel;
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);

            egui::Frame::new()
                .fill(pal.chrome)
                .stroke(egui::Stroke::new(1.0, pal.border))
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        egui::Frame::new()
                            .fill(pal.accent)
                            .corner_radius(egui::CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(9, 7))
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("808").size(18.0).strong().color(pal.text_on_accent));
                            });
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("808 STUDIO  /  CREATOR TOOLS").size(10.0).strong().color(pal.accent));
                            ui.heading(egui::RichText::new("3D Workshop").size(24.0).strong());
                            ui.label(egui::RichText::new("Shape your scene and prepare assets for Roblox").size(12.0).color(pal.text_muted));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (label, color) = if playing { ("PLAY SESSION", pal.warning) } else { ("EDIT SESSION", pal.success) };
                            ui.label(egui::RichText::new(label).size(10.0).strong().color(color));
                        });
                    });
                });

            ui.add_space(12.0);
            section_label(ui, "SCENE OVERVIEW", pal.accent);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (label, value, note) in [
                    ("OBJECTS", scene_parts.to_string(), "in this scene"),
                    ("SELECTED", selected.to_string(), "active selection"),
                    ("MODE", if playing { "PLAY" } else { "EDIT" }.to_string(), if playing { "editing locked" } else { "ready to edit" }),
                ] {
                    egui::Frame::new()
                        .fill(pal.card)
                        .stroke(egui::Stroke::new(1.0, pal.border))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(11, 9))
                        .show(ui, |ui| {
                            ui.set_min_width((ui.available_width() / 3.0).max(82.0));
                            ui.label(egui::RichText::new(label).size(9.5).strong().color(pal.text_muted));
                            ui.label(egui::RichText::new(value).size(22.0).strong().color(if label == "MODE" { pal.accent } else { pal.text }));
                            ui.label(egui::RichText::new(note).size(10.5).color(pal.text_dim));
                        });
                }
            });

            ui.add_space(12.0);
            section_label(ui, "TRANSFORM TOOLS", pal.accent);
            ui.add_space(6.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (tool, icon, label, hint) in [
                        (Tool::Select, "cursor", "Select", "Pick scene objects"),
                        (Tool::Move, "move", "Move", "Reposition objects"),
                        (Tool::Scale, "resize", "Scale", "Change object size"),
                        (Tool::Rotate, "rotate-cw", "Rotate", "Adjust object rotation"),
                    ] {
                        let active = editor.tool == tool;
                        let text = if active { egui::RichText::new(format!("◆  {label}")).strong().color(pal.accent) } else { egui::RichText::new(format!("◇  {label}")).color(pal.text) };
                        if ui.add_enabled(!playing, egui::Button::new(text).min_size(egui::vec2(92.0, 34.0))).on_hover_text(hint).clicked() {
                            editor.tool = tool;
                        }
                        let _ = icon;
                    }
                });
                ui.label(egui::RichText::new("Tools control the main 3D viewport and its transform gizmos.").size(11.0).color(pal.text_muted));
            });

            ui.add_space(12.0);
            section_label(ui, "MODEL PIPELINE", pal.accent);
            ui.add_space(6.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("IMPORT / EXPORT").size(11.0).strong());
                        ui.label(egui::RichText::new("Move supported geometry between 808 Studio and external 3D tools.").size(11.0).color(pal.text_muted));
                    });
                });
                ui.add_space(7.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!playing, egui::Button::new("＋  Import GLB").min_size(egui::vec2(116.0, 34.0))).clicked() {
                        editor.import_3d_dialog();
                    }
                    let can_export = selected > 0 && scene_parts > 0 && !playing;
                    if ui.add_enabled(can_export, egui::Button::new("Export GLB").min_size(egui::vec2(105.0, 34.0))).clicked() {
                        editor.export_gltf_dialog();
                    }
                    if ui.add_enabled(can_export, egui::Button::new("Export OBJ").min_size(egui::vec2(105.0, 34.0))).clicked() {
                        editor.export_obj_dialog();
                    }
                });
                if selected == 0 {
                    ui.label(egui::RichText::new("Select one or more objects in the viewport to enable export.").size(10.5).color(pal.text_dim));
                }
            });

            ui.add_space(12.0);
            section_label(ui, "IN DEVELOPMENT", pal.accent);
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(pal.panel_alt)
                .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("01").strong().color(pal.accent));
                        ui.label("Mesh component editing");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("PLANNED").size(9.0).strong().color(pal.text_dim));
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("02").strong().color(pal.accent));
                        ui.label("PBR materials and texture authoring");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("PLANNED").size(9.0).strong().color(pal.text_dim));
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("03").strong().color(pal.accent));
                        ui.label("Optional Blender companion workflow");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("RESEARCH").size(9.0).strong().color(pal.text_dim));
                        });
                    });
                });
        });

    editor.modeling_workspace_open = open;
}
