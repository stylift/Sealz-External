use std::fs;
use std::ops::Add;
use egui::{Align2, Color32, Id, RichText};
use std::time::Instant;
use crate::core::config as ConfigModule;
use crate::core::{input,input::MouseButton};
use serde_json;
use egui::text::{LayoutJob, TextFormat};

pub static ACCENT_COLOR: Color32 = Color32::from_rgb(69, 249, 255);
pub static STROKE_COLOR: Color32 = Color32::from_rgb(88,88,88);
pub static HIGHLIGHT_COLOR: Color32 = Color32::from_rgb(77, 77, 77);
pub static VERSION_SMT: &'static str = "TUNG TUNG SAHUR";

pub fn draw_keybind_mode(ui: egui::Response , modecfg: &mut String) {
    ui.context_menu(|ui| {
        let data = modecfg.clone();

        if ui.selectable_label(data == "Hold".to_string(), "Hold").clicked() {
            *modecfg = "Hold".to_string();
        };

        if ui.selectable_label(data == "Toggle".to_string(), "Toggle").clicked() {
            *modecfg = "Toggle".to_string();
        };

        if ui.selectable_label(data == "Always-On".to_string(), "Always-On").clicked() {
            *modecfg = "Always-On".to_string();
        };
    });
}

pub fn animated_selectable( // "animated_selectable" made by ai (i just want animation vro)
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    job: LayoutJob,
    index: i32,
    selected: i32,
) -> egui::Response {
    let id = ui.make_persistent_id(id);

    let galley = ui.painter().layout_job(job);

    let width = galley.size().x + 24.0;

    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, 27.0),
        egui::Sense::click(),
    );

    let hover = ui.ctx().animate_bool_with_time(
        id.with("hover"),
        response.hovered(),
        0.2,
    );

    let selection = ui.ctx().animate_bool_with_time(
        id.with("selection"),
        selected == index,
        0.2,
    );

    let normal = Color32::from_rgb(35, 35, 35);
    let bg = normal.lerp_to_gamma(HIGHLIGHT_COLOR, hover);
    let bg = bg.lerp_to_gamma(STROKE_COLOR, selection);

    ui.painter().rect_filled(rect, 6.0, bg);

    let text_pos = rect.left_center()
        + egui::vec2(12.0, -galley.size().y / 2.0);

    ui.painter().galley(
        text_pos,
        galley,
        Color32::WHITE,
    );

    response
}

pub fn draw_keybind(ui: &mut egui::Ui, id: &str , keycfg: &mut String) -> egui::Response {
    let id = egui::Id::new(id);
    let mut list = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));

    let bth = if list {
        ui.button("...")  
    } else {
        ui.button(std::format!("{}",keycfg.clone()))   
    };

    if bth.clicked() {
        if list {
            ui.data_mut(|d|{d.insert_temp(id, false);});
        } else {
            ui.data_mut(|d|{d.insert_temp(id, true);});
        }
    }

    if list == true {
        let currentkey = input::get_key_press();
        let currentmouse = input::get_mouse_press();

        if !currentkey.is_none() {
            let key_str = currentkey.unwrap();
            *keycfg = key_str;
            ui.data_mut(|d|{d.insert_temp(id, false);});
        } else if !currentmouse.is_none() {
            let current = currentmouse.unwrap();
            let dk = match current {
                MouseButton::M1 => "M1",
                MouseButton::M2 => "M2",
                MouseButton::M3 => "M3",
                MouseButton::M4 => "M4",
                MouseButton::M5 => "M5",
            };

            *keycfg = dk.to_string();

            ui.data_mut(|d|{d.insert_temp(id, false);});
        }
    };

    bth
}

pub fn is_keybind_active(keycfg: String , modecfg: String) -> bool {
    if modecfg == "Always-On" {
        return true;
    } else if modecfg == "Toggle" {
        let vk = input::string_to_vk(&keycfg);
        
        if vk.is_none() {
            return false;
        };

        let keyvk = vk.unwrap();

        if input::is_mouse(keyvk) {
            let correct = input::mouse_to_type(keyvk);

            return input::is_mouse_toggled(correct);
        } else {
            return input::is_key_toggled(keyvk);
        };
    } else {
        let vk = input::string_to_vk(&keycfg);
        
        if vk.is_none() {
            return false;
        };

        let keyvk = vk.unwrap();

        if input::is_mouse(keyvk) {
            let correct = input::mouse_to_type(keyvk);

            return input::is_mouse_pressed(correct);
        } else {
            return input::is_key_pressed(keyvk);
        };
    };
}

fn new_label_icon(icon: &str ,iconcolor: Color32, label: &str, labelcolor: Color32) -> LayoutJob {
    let mut job: LayoutJob = LayoutJob::default();
    job.append(
        icon,0.0,TextFormat {
            color: iconcolor,
            ..Default::default()
    });

    job.append(
        label,5.0,TextFormat {
            color: labelcolor,
            ..Default::default()
    });

    return job;
}

pub fn start_drawing(ctx: &egui::Context,config: &mut std::sync::MutexGuard<'_, ConfigModule::SoftwareConfig>) {
    if config.interface_enable {
        egui::Window::new("Sealz External").title_bar(false).min_height(600.0).resizable(false).show(ctx, |ui|{
            ui.set_height(600.0);
            ui.set_max_width(640.0);
            let halfwidth: f32 = ui.available_width() * 1.2;
            let maxhigh = ui.available_height() - 65.0;

            ui.horizontal(|ui|{
                ui.vertical(|ui|{
                    ui.strong("Sealz");
                    ui.small("Roblox External")
                });

                ui.separator();
                
                ui.add_space(35.0);

                for (i,name) in [
                    new_label_icon(
                        "",
                        ACCENT_COLOR,
                        "Legit",
                        Color32::WHITE
                    ),
                    new_label_icon(
                        "",
                        ACCENT_COLOR,
                        "Visuals",
                        Color32::WHITE
                    ),
                    new_label_icon(
                        "",
                        ACCENT_COLOR,
                        "Misc",
                        Color32::WHITE
                    ),
                    new_label_icon(
                        "",
                        ACCENT_COLOR,
                        "Script",
                        Color32::WHITE
                    ),
                   new_label_icon(
                        "⚙",
                        ACCENT_COLOR,
                        "Settings",
                        Color32::WHITE
                    ) 
                ].iter().enumerate() {
                    let rd = animated_selectable(
                        ui,
                        format!("tab{}",i),
                        name.to_owned(),
                        i as i32 + 1,
                        config.tab_selection.clone(),
                    );

                    if rd.clicked() {
                        (*config).tab_selection = i as i32 + 1;
                    }
                };
               
                ui.add_space(35.0);

                ui.separator();

                ui.label(VERSION_SMT);
            });
            ui.separator();
            
            egui::frame::Frame::none()
                .inner_margin(egui::Margin::same(5.0))
                .rounding(8.0)
            .show(ui, |ui|{
                egui::ScrollArea::vertical().auto_shrink([false;2]).show(ui, |ui|{
                    if config.tab_selection == 1 { // legit tab
                        ui.horizontal(|ui|{

                            
                            ui.vertical(|ui|{
                                ui.set_max_width(halfwidth / 2.0);
                                ui.set_min_height(maxhigh);

                                egui::ScrollArea::vertical().auto_shrink([true , false]).show(ui, |ui|{
                                    
                                    ui.group(|ui|{
                                        ui.vertical(|ui|{
                                            let bound = new_label_icon(
                                                "",
                                                ACCENT_COLOR,
                                                "AIMBOT",
                                                Color32::WHITE
                                            );

                                            ui.label(bound);

                                            ui.separator();

                                            ui.horizontal(|ui|{
                                                ui.checkbox(&mut config.aimbot, "Enabled");
                                                let keybind_block = draw_keybind(ui, 
                                                    "AIMBOT_KEYBIND",
                                                &mut config.aimbot_key
                                                );

                                                draw_keybind_mode(keybind_block,&mut config.aimbot_keymode);
                                            });

                                            ui.checkbox(&mut config.aimbot_wallcheck, "Wallcheck");
                                            ui.checkbox(&mut config.aimbot_teamcheck, "Teamcheck");
                                            ui.checkbox(&mut config.aimbot_healthcheck, "Healthcheck");
                                            ui.checkbox(&mut config.aimbot_scope, "Scope check");

                                            egui::ComboBox::from_label("Hitbox").selected_text(config.aimbot_part.clone()).show_ui(ui, |ui|{
                                                ui.selectable_value(&mut config.aimbot_part, "Head".to_string(), "Head");
                                                ui.selectable_value(&mut config.aimbot_part, "Body".to_string(), "Body");
                                            });

                                            ui.horizontal(|ui|{
                                                ui.label("Field Of View");
                                                ui.add(
                                                    egui::Slider::new(&mut config.aimbot_fov, 1.5..=360.0)
                                                );
                                            });

                                            ui.horizontal(|ui|{
                                                ui.label("Mode");

                                                egui::ComboBox::from_id_salt("AimbotFovMode").selected_text(config.aimbot_fov_type.clone()).show_ui(ui, |ui|{
                                                    ui.selectable_value(&mut config.aimbot_fov_type, "Static".to_string(), "Static");
                                                    ui.selectable_value(&mut config.aimbot_fov_type, "Dynamic".to_string(), "Dynamic");
                                                });
                                            });

                                            ui.horizontal(|ui|{
                                                ui.label("Focus");
                                                
                                                egui::ComboBox::from_id_salt("AimbotFovFocus").selected_text(config.aimbot_focus.clone()).show_ui(ui, |ui|{
                                                    ui.selectable_value(&mut config.aimbot_focus, "Nearest Player".to_string(), "Nearest Player");
                                                    ui.selectable_value(&mut config.aimbot_focus, "Nearest Mouse".to_string(), "Nearest Mouse");
                                                    ui.selectable_value(&mut config.aimbot_focus, "Default".to_string(), "Default");
                                                });
                                            });

                                            ui.horizontal(|ui|{
                                                ui.checkbox(&mut config.aimbot_fov_draw, "Draw Circle");

                                                ui.color_edit_button_srgba(&mut config.aimbot_fov_draw_color);
                                            });

                                            ui.horizontal(|ui|{
                                                ui.checkbox(&mut config.aimbot_visualise, "Visualise");

                                                ui.color_edit_button_srgba(&mut config.aimbot_visualise_color);
                                            });

                                            
                                        });
                                    });

                                    ui.add_space(5.0);
                                    ui.group(|ui|{
                                        ui.vertical(|ui|{
                                            let bound = new_label_icon(
                                                "",
                                                ACCENT_COLOR,
                                                "SMOOTHNESS",
                                                Color32::WHITE
                                            );

                                            ui.label(bound);

                                            ui.separator();

                                            ui.add(
                                                    egui::Slider::new(&mut config.aimbot_smooth_x, 1.0..=100.0).text("X")
                                            );

                                            ui.add(
                                                    egui::Slider::new(&mut config.aimbot_smooth_y, 1.0..=100.0).text("Y")
                                            );
                                        });
                                    });

                                    ui.add_space(5.0);
                                    ui.group(|ui|{
                                        ui.vertical(|ui|{
                                            let bound = new_label_icon(
                                                "",
                                                ACCENT_COLOR,
                                                "RANDOMIZATION",
                                                Color32::WHITE
                                            );

                                            ui.label(bound);

                                            ui.separator();

                                            ui.checkbox(&mut config.aimbot_randimization, "Enabled");

                                            ui.add(
                                                    egui::Slider::new(&mut config.aimbot_random_power_x, 1.0..=25.0).text("X")
                                            );

                                            ui.add(
                                                    egui::Slider::new(&mut config.aimbot_random_power_y, 1.0..=25.0).text("Y")
                                            );
                                        });
                                    });

                                    ui.add_space(5.0);
                                    ui.group(|ui|{
                                        ui.vertical(|ui|{
                                            let bound = new_label_icon(
                                                "",
                                                ACCENT_COLOR,
                                                "PREDICTION",
                                                Color32::WHITE
                                            );

                                            ui.label(bound);

                                            ui.separator();

                                            ui.checkbox(&mut config.aimbot_prediction, "Enabled");

                                            ui.add(
                                                    egui::Slider::new(&mut config.aimbot_prediction_x, 1.0..=25.0).text("X")
                                            );

                                            ui.add(
                                                    egui::Slider::new(&mut config.aimbot_prediction_y, 1.0..=25.0).text("Y")
                                            );
                                        });
                                    });
                                });
                            });

                            ui.add_space(5.0);

                            ui.vertical(|ui|{
                                ui.group(|ui|{
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "",
                                            ACCENT_COLOR,
                                            "TRIGGERBOT",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();

                                        ui.horizontal(|ui|{
                                            ui.checkbox(&mut config.triggerbot, "Enabled");
                                            let keybind_block = draw_keybind(ui, 
                                                "TRIGGERBOT_KEYBIND",
                                            &mut config.triggerbot_key
                                            );

                                            draw_keybind_mode(keybind_block,&mut config.triggerbot_keymode);
                                        });

                                        ui.checkbox(&mut config.triggerbot_wallcheck, "Wallcheck");
                                        ui.checkbox(&mut config.triggerbot_teamcheck, "Teamcheck");
                                        ui.checkbox(&mut config.triggerbot_healthcheck, "Healthcheck");
                                        ui.checkbox(&mut config.triggerbot_scope, "Scope check");

                                        ui.checkbox(&mut config.triggerbot_repeat, "Repeat Mode");
                                        ui.push_id("tdg", |ui|{
                                            egui::ComboBox::from_label("Hitbox").selected_text(config.triggerbot_part.clone()).show_ui(ui, |ui|{
                                                ui.selectable_value(&mut config.triggerbot_part, "Head".to_string(), "Head");
                                                ui.selectable_value(&mut config.triggerbot_part, "Body".to_string(), "Body");
                                                ui.selectable_value(&mut config.triggerbot_part, "All".to_string(), "All");
                                            });
                                        });

                                        ui.horizontal(|ui|{
                                            ui.checkbox(&mut config.triggerbot_visualise, "Visualise");
                                            ui.color_edit_button_srgba(&mut config.triggerbot_visualise_color);
                                        });

                                        ui.add(
                                                egui::Slider::new(&mut config.triggerbot_multipoints, 1.0..=10.0).text("Multi Points").prefix("x")
                                        );
                                        ui.add(
                                                egui::Slider::new(&mut config.triggerbot_reactiontime, 1.0..=1000.0).text("Reaction Time").suffix("ms")
                                        );
                                    });
                                });

                                ui.add_space(5.0);

                                ui.group(|ui|{
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "",
                                            ACCENT_COLOR,
                                            "SPREAD",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();

                                        ui.checkbox(&mut config.spread, "Enabled");
                                        ui.horizontal(|ui|{
                                            ui.checkbox(&mut config.spread_visualise, "Visualise");
                                            ui.color_edit_button_srgba(&mut config.spread_visualise_color);
                                        });

                                        ui.add(
                                                egui::Slider::new(&mut config.spread_hitchance, 1.0..=100.0).text("Hit-Chance").suffix("%")
                                        );

                                        ui.add(
                                                egui::Slider::new(&mut config.spread_power, 1.0..=10.0).text("Power")
                                        );
                                    });
                                });
                            });
                        });
                    } else if config.tab_selection == 2 { // Visuals
                        ui.horizontal(|ui|{
                            ui.group(|ui|{
                                ui.set_max_width(halfwidth / 2.0);
                                ui.vertical(|ui|{
                                    let bound = new_label_icon(
                                        "",
                                        ACCENT_COLOR,
                                        "ESP",
                                        Color32::WHITE
                                    );

                                    ui.label(bound);
                                    ui.separator();

                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut config.esp_enable, "Enabled");

                                        let keybind_block = draw_keybind(ui, 
                                            "ESP_KEYBIND",
                                        &mut config.esp_keybind
                                        );

                                        draw_keybind_mode(keybind_block,&mut config.esp_keybind_mode);
                                    });

                                    ui.horizontal(|ui|{
                                        ui.color_edit_button_srgba(&mut config.esp_color);
                                        ui.color_edit_button_srgba(&mut config.esp_colorbehind);

                                        egui::ComboBox::from_id_salt("ESP MODE").selected_text(config.esp_type.clone()).show_ui(ui, |ui|{
                                            ui.selectable_value(&mut config.esp_type, "Box".to_string(), "Box");
                                            ui.selectable_value(&mut config.esp_type, "Corner".to_string(), "Corner");
                                            ui.selectable_value(&mut config.esp_type, "3D Box".to_string(), "3D Box");
                                        });
                                    });

                                    ui.checkbox(&mut config.esp_wallcheck, "Wallcheck");
                                    ui.checkbox(&mut config.esp_teamcheck, "Teamcheck");
                                    ui.checkbox(&mut config.esp_healthcheck, "Healthcheck");
                                    
                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut config.esp_name, "Name");
                                        ui.color_edit_button_srgba(&mut config.esp_name_color);
                                        
                                        egui::ComboBox::from_id_salt("ESP_NAME_TYPE").selected_text(config.esp_name_type.clone()).show_ui(ui, |ui|{
                                            ui.selectable_value(&mut config.esp_name_type, "Name".to_string(), "Name");
                                            ui.selectable_value(&mut config.esp_name_type, "Display Name".to_string(), "Display Name");
                                            ui.selectable_value(&mut config.esp_name_type, "UserId".to_string(), "UserId");
                                        });
                                    });

                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut config.esp_health, "Health");
                                        ui.color_edit_button_srgba(&mut config.esp_health_color);
                                    });

                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut config.esp_health_bar, "Health Bar");
                                        ui.color_edit_button_srgba(&mut config.esp_health_bar_color_top);
                                        ui.color_edit_button_srgba(&mut config.esp_health_bar_color_bottom);
                                    });

                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut config.esp_skeleton, "Skeleton");
                                        ui.color_edit_button_srgba(&mut config.esp_skeleton_color);
                                        ui.color_edit_button_srgba(&mut config.esp_skeleton_color_behindwall);
                                    });

                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut config.esp_distance, "Distance");
                                        ui.color_edit_button_srgba(&mut config.esp_distance_color);
                                    });

                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut config.esp_tracer, "Tracer");
                                        ui.color_edit_button_srgba(&mut config.esp_tracer_color);
                                        
                                        egui::ComboBox::from_id_salt("ESP_TRACER_TYPE").selected_text(config.esp_tracer_point.clone()).show_ui(ui, |ui|{
                                            ui.selectable_value(&mut config.esp_tracer_point, "Bottom".to_string(), "Bottom");
                                            ui.selectable_value(&mut config.esp_tracer_point, "Center".to_string(), "Center");
                                            ui.selectable_value(&mut config.esp_tracer_point, "Top".to_string(), "Top");
                                            ui.selectable_value(&mut config.esp_tracer_point, "Cursor".to_string(), "Cursor");
                                        });
                                    });323
                                });
                            });

                            ui.add_space(5.0);

                            ui.group(|ui|{
                                ui.vertical(|ui|{
                                    let bound = new_label_icon(
                                        "",
                                        ACCENT_COLOR,
                                        "MISCELLANEOUS",
                                        Color32::WHITE
                                    );

                                    ui.label(bound);

                                    ui.separator();

                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut config.field_of_view, RichText::new("Field Of View").color(Color32::YELLOW)).on_hover_text("This feature overwrite memory");
                                        ui.add(
                                            egui::Slider::new(&mut config.field_of_view_value, 1.0..=135.0)
                                        );
                                    });

                                    ui.checkbox(&mut config.indicator, "Indicators");
                                    ui.checkbox(&mut config.explorer, "Explorer");
                                });
                            });
                        });
                    }  else if config.tab_selection == 3 { // Misc
                        ui.horizontal(|ui|{
                            ui.vertical(|ui|{
                                ui.set_max_width(halfwidth / 2.0);

                                ui.group(|ui|{
                                    
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "",
                                            ACCENT_COLOR,
                                            "WALL CHECK",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();

                                        ui.horizontal(|ui|{
                                            ui.checkbox(&mut config.auto_rescan, "Auto Rescan");

                                            if ui.button("Force Rescan Map").clicked() {
                                                (*config).force_rescan = true;
                                                
                                            }
                                        });

                                        ui.checkbox(&mut config.debug_wallcheck, "Visualise (Not Recommend)");

                                        ui.label("Rescan current game map for wallcheck.");
                                        ui.label(format!("instances: {}",config.parts_resources.clone()))
                                    });
                                    
                                });

                                ui.add_space(5.0);


                                ui.group(|ui|{
                                    
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "",
                                            ACCENT_COLOR,
                                            "HEALTH CHECK",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();

                                        ui.add(
                                            egui::Slider::new(&mut config.minhealthcheck, 0.0..=1000.0).text("Minimum Health")
                                        );

                                        ui.checkbox(&mut config.ragdollcheck, "Ragdoll check");

                                        if config.ragdollcheck {
                                            ui.add(
                                                egui::Slider::new(&mut config.ragdoll_distance, 1.0..=100.0).text("Distance")
                                            );
                                        }
                                    });
                                });
                                ui.add_space(5.0);


                                ui.group(|ui|{
                                    
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "",
                                            ACCENT_COLOR,
                                            "SCOPE CHECK",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();

                                        ui.add(
                                            egui::Slider::new(&mut config.scope_fov, 1.0..=120.0).text("Maximum FOV")
                                        );

                                        ui.label(format!("Current fov: {}",config.current_fov));
                                    });
                                });
                                ui.add_space(5.0);


                                ui.group(|ui|{
                                    
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "",
                                            ACCENT_COLOR,
                                            "CLIENT",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();

                                        /*
                                        ui.horizontal(|ui|{
                                            ui.checkbox(&mut config.auto_jump, "Auto Jump");
                                            let keybind_block = draw_keybind(ui, 
                                                "AUTO_JUMP_KEY",
                                            &mut config.auto_jump_key
                                            );

                                            draw_keybind_mode(keybind_block,&mut config.auto_jump_keymode);
                                        }); */
                                    });
                                });
                            });

                            ui.add_space(5.0);

                            ui.vertical(|ui|{
                                ui.set_min_height(maxhigh);

                                egui::ScrollArea::vertical().auto_shrink([true , false]).show(ui, |ui|{
                                    ui.group(|ui|{
                                        ui.vertical(|ui|{
                                            
                                            let bound = new_label_icon(
                                                "",
                                                ACCENT_COLOR,
                                                "WHITELIST",
                                                Color32::WHITE
                                            );

                                            ui.label(bound);

                                            ui.separator();

                                            ui.group(|ui|{
                                                for dsx in config.player_whitelist_render.clone() {
                                                    if config.players_whitelist.contains(&dsx.clone()) {
                                                        continue;
                                                    }

                                                    ui.selectable_value(&mut config.player_whitelist_selected, dsx.clone(), dsx);
                                                }
                                            });

                                            if ui.button("Add").clicked() {
                                                let is_list = config.players_whitelist.contains(&config.player_whitelist_selected);

                                                if !is_list {
                                                    let t = config.player_whitelist_selected.clone();

                                                    config.players_whitelist.push(t);
                                                }
                                            };

                                            ui.separator();

                                            ui.group(|ui|{
                                                for nxc in config.players_whitelist.clone() {
                                                    ui.selectable_value(&mut config.player_alr_selected, nxc.clone(), nxc);
                                                }
                                            });

                                            if ui.button("Remove").clicked() {
                                                let is_list = config.players_whitelist.contains(&config.player_whitelist_selected);

                                                if is_list {
                                                    let selected = config.player_alr_selected.clone();

                                                    (*config).players_whitelist.retain(move |a| {
                                                        a.clone() != selected
                                                    });
                                                }
                                            };
                                        })
                                    });
                                });
                            });
                        });
                    }  else if config.tab_selection == 4 { // lua script
                        ui.vertical(|ui|{
                            ui.set_width(halfwidth);
                            ui.vertical(|ui|{
                                ui.checkbox(&mut config.lua_script, "Enabled");
                                ui.checkbox(&mut config.lua_console, "Console");
                            });
                            ui.separator();
                            egui::ScrollArea::vertical().auto_shrink([true , false]).show(ui, |ui|{
                                ui.add_sized(ui.available_size(),
                                    egui::TextEdit::multiline(&mut config.lua_source)
                                    .font(egui::TextStyle::Monospace)
                                    .code_editor()
                                    .lock_focus(true)
                                );
                            });
                        });
                    } else if config.tab_selection == 5 { // Settings
                        ui.horizontal(|ui|{
                            ui.vertical(|ui|{
                                ui.set_max_width((halfwidth / 2.0) + 15.0);
                                
                                ui.group(|ui|{
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "",
                                            ACCENT_COLOR,
                                            "EXTERNAL",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();
                                        ui.label(
                                        format!("GPU: {}",config.gpu_name.clone())
                                        );

                                        ui.label(
                                        format!("VENDOR: {}",config.gpu_vendor.clone())
                                        );

                                        if ui.button("Unload Cheat").clicked() {
                                            std::process::exit(200);
                                        }
                                    })
                                });

                                ui.add_space(5.0);

                                ui.group(|ui|{
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "⚙",
                                            ACCENT_COLOR,
                                            "SETTINGS",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();
                                        
                                        ui.checkbox(&mut config.streamproof,"Streamproof");
                                        ui.checkbox(&mut config.watermark,"Watermak");

                                        ui.add(
                                            egui::Slider::new(&mut config.fallback_fps, 30.0..=240.0).text("Fallback FPS")
                                        );

                                        ui.add(
                                            egui::Slider::new(&mut config.max_distance, 15.0..=10000.0).text("Max Render Distance")
                                        );
                                    })
                                });
                            });

                            ui.vertical(|ui|{
                                
                                ui.group(|ui|{
                                    
                                    ui.vertical(|ui|{
                                        let bound = new_label_icon(
                                            "⚙",
                                            ACCENT_COLOR,
                                            "CONFIG",
                                            Color32::WHITE
                                        );

                                        ui.label(bound);

                                        ui.separator();

                                        egui::ComboBox::from_label("Config List").selected_text(config.config_selected.clone()).show_ui(ui, |ui|{
                                            for d in config.configlist.clone() {
                                                ui.selectable_value(&mut config.config_selected, d.to_string() , d);
                                            }
                                        });

                                        ui.horizontal(|ui|{
                                            if ui.button("Load").clicked() {
                                                let path = format!("./Configs/{}",config.config_selected.clone());
                                                
                                                match fs::read_to_string(path) {
                                                    Ok(f) => {
                                                        match serde_json::from_str(f.as_str()) {
                                                            Ok(js) => {
                                                                let name = config.config_selected.clone();

                                                                send_notify(&mut config.global_notify, format!("Load config {}",name).as_str(), 5);

                                                                ConfigModule::load_from_js(config, &js);
                                                            },
                                                            Err(_) => println!("Sealz error json file"),
                                                        }
                                                    },
                                                    Err(_) => println!("Sealz error file system 1")
                                                };
                                            };

                                            if ui.button("Save").clicked() {
                                                let path = format!("./Configs/{}",config.config_selected.clone());

                                                let clr = config.clone();

                                                fs::write(path, ConfigModule::to_json(clr).to_string()).unwrap();

                                                let name = config.config_selected.clone();

                                                send_notify(&mut config.global_notify, format!("Saved config {}",name).as_str(), 5);
                                            };
                                        });

                                        ui.separator();

                                        ui.text_edit_singleline(&mut config.config_edit);

                                        if ui.button("Create").clicked() && !config.config_edit.is_empty() {
                                            let path = format!("./Configs/{}",config.config_edit.clone());

                                            let clr = config.clone();

                                            fs::write(path, ConfigModule::to_json(clr).to_string()).unwrap();

                                            let name = config.config_edit.clone();

                                            send_notify(&mut config.global_notify, format!("Created config {}",name).as_str(), 5);
                                        };
                                    })
                                });
                            });
                        });
                    }
                })
            });
        });
    };

    (*config).interface_enable = input::is_key_toggled(0x2D);
}

pub fn send_notify(c: &mut Vec<(String , u64, Instant)>, label: &str , duration: u64) {
    (*c).push((
        label.to_string(),
        duration.clone(),
        Instant::now()
    ));
}

pub fn notify(ctx: &egui::Context , data: &mut Vec<(String , u64, Instant)>) {
    let add = 28.5;
    let mut current = 50.0;

    for cdx in (0..data.len()).rev() {
        let cld = &data[cdx];

        if (std::time::Instant::now() - cld.2).as_secs() < cld.1 {
            /*egui::CentralPanel::default().show(ctx, |ui|{
        
    }); */
            egui::Window::new(format!("notify_window{}",cdx))
            .title_bar(false)
            .movable(false)
            .resizable(false)
            .anchor(
                Align2::LEFT_TOP, 
                egui::vec2(15.0, current.clone()
            )).show(ctx, move |ui|{
                ui.label(cld.0.clone());
            });

            current += add;
        } else {
            (*data).remove(cdx);
        }
    }

}

pub fn watermark(ctx: &egui::Context , clietnx:f32, clienty:f32 , fps: f32 , pings: f32) {

    egui::Window::new("WATERMAKR").title_bar(false).movable(false).current_pos(
        egui::Pos2::new(clietnx / 2.0, 15.0)
    ).anchor(Align2::RIGHT_TOP, egui::vec2(-15.0, 15.0)).resizable(false).show(ctx, |ui|{
        ui.horizontal(|ui|{
            let bound = new_label_icon(
                "",
                ACCENT_COLOR,
                "Sealz External",
                Color32::WHITE
            );

            let game = new_label_icon(
                "",
                ACCENT_COLOR,
                "Roblox",
                Color32::WHITE
            );

            let fpsdata = new_label_icon(
                "",
                ACCENT_COLOR,
                format!("{}FPS",fps.round()).as_str(),
                Color32::WHITE
            );

            let pingdata = new_label_icon(
                "",
                ACCENT_COLOR,
                format!("{}ms",pings).as_str(),
                Color32::WHITE
            );

            ui.label(bound);
            ui.separator();
            ui.label(game);
            ui.separator();
            ui.label(fpsdata);
            ui.separator();
           
            ui.label(pingdata);
            ui.separator();
            ui.label(VERSION_SMT);
        });
    });
}

pub fn indicator(ctx: &egui::Context , clietnx:f32, clienty:f32 , data: Vec<(&str, egui::RichText)>) {

    egui::Window::new("INDICATOR").title_bar(false).movable(false).current_pos(
        egui::Pos2::new(15.0, clienty / 2.0)
    ).resizable(false).show(ctx, |ui|{
        
        for d in data {
            ui.horizontal(|ui|{
                ui.label(d.0);
                ui.separator();
                ui.label(d.1);
            });
        }
    });
}