// render drawing in lua something something.

use egui::{Color32 , Pos2 , Vec2 , Rect , Stroke , Align2 , FontId , FontData, FontDefinitions, FontFamily};

use crate::core::userdata;
pub fn render_lua(drawing: &egui::Painter,data: Result<(mlua::Value, mlua::Value), mlua::Error>) {
    match data {
        Ok(result) => {
            if result.1.is_table() {
                let main_tav = result.1.as_table();

                if !main_tav.is_none() {
                    let draw_data = main_tav.unwrap();

                    let draw_type: mlua::String = draw_data.get("Type").unwrap();

                    match draw_type.to_string_lossy().as_str() {
                        "Text" => {
                            let text: mlua::String = draw_data.get("Text").unwrap();
                            let size: mlua::Number = draw_data.get("Size").unwrap();
                            let center: bool = draw_data.get("Center").unwrap();
                            let pos: mlua::UserDataRef<userdata::Vector2> = draw_data.get("Position").unwrap();
                            let color: mlua::UserDataRef<userdata::Color3> = draw_data.get("Color").unwrap();

                            let ali = if center {
                                Align2::CENTER_CENTER
                            } else {
                                Align2::LEFT_CENTER
                            };

                            drawing.text(
                                Pos2::new(pos.x, pos.y), 
                            ali, text.to_string_lossy(), FontId::monospace(size as f32), 
                            Color32::from_rgb((color.r * 255.0) as u8, (color.g * 255.0) as u8, (color.b * 255.0) as u8)
                            );
                        },
                        "Line" => {
                            let color: mlua::UserDataRef<userdata::Color3> = draw_data.get("Color").unwrap();
                            let resolvecolor = Color32::from_rgb((color.r * 255.0) as u8, (color.g * 255.0) as u8, (color.b * 255.0) as u8);

                            let from: mlua::UserDataRef<userdata::Vector2> = draw_data.get("From").unwrap();
                            let to: mlua::UserDataRef<userdata::Vector2> = draw_data.get("To").unwrap();
                            let thickness: mlua::Number = draw_data.get("Thickness").unwrap();

                            drawing.line_segment([
                                Pos2::new(from.x, from.y),
                                Pos2::new(to.x, to.y)
                            ], Stroke::new(thickness as f32, resolvecolor));
                        },
                        "Circle" => {
                            let color: mlua::UserDataRef<userdata::Color3> = draw_data.get("Color").unwrap();
                            let resolvecolor = Color32::from_rgb((color.r * 255.0) as u8, (color.g * 255.0) as u8, (color.b * 255.0) as u8);
                            let thickness: mlua::Number = draw_data.get("Thickness").unwrap();
                            let radius: mlua::Number = draw_data.get("Radius").unwrap();
                            let filled: bool = draw_data.get("Filled").unwrap();
                            let pos: mlua::UserDataRef<userdata::Vector2> = draw_data.get("Position").unwrap();

                            if filled == true {
                                drawing.circle_filled(
                                    Pos2::new(pos.x, pos.y),
                                    radius as f32, resolvecolor);
                            } else {
                                drawing.circle_stroke(
                                    Pos2::new(pos.x, pos.y),
                                    radius as f32, Stroke::new(thickness as f32, resolvecolor));
                            };
                        },
                        "Square" => {
                            let color: mlua::UserDataRef<userdata::Color3> = draw_data.get("Color").unwrap();
                            let resolvecolor = Color32::from_rgb((color.r * 255.0) as u8, (color.g * 255.0) as u8, (color.b * 255.0) as u8);
                            let thickness: mlua::Number = draw_data.get("Thickness").unwrap();
                            let filled: bool = draw_data.get("Filled").unwrap();
                            let pos: mlua::UserDataRef<userdata::Vector2> = draw_data.get("Position").unwrap();

                            let size: mlua::UserDataRef<userdata::Vector2> = draw_data.get("Size").unwrap();

                            let rect = Rect::from_center_size(
                                Pos2::new(pos.x, pos.y),
                                Vec2::new(size.x, size.y)
                            );

                            if filled == true {
                                drawing.rect_filled(
                                    rect
                                , 0.0, resolvecolor);
                            } else {
                                drawing.rect_stroke(
                                    rect
                                , 0.0, Stroke::new(
                                    thickness as f32,
                                    resolvecolor
                                ));
                            }
                        },
                        "Quad" => {
                            let color: mlua::UserDataRef<userdata::Color3> = draw_data.get("Color").unwrap();
                            let resolvecolor = Color32::from_rgb((color.r * 255.0) as u8, (color.g * 255.0) as u8, (color.b * 255.0) as u8);
                            let thickness: mlua::Number = draw_data.get("Thickness").unwrap();
                            let filled: bool = draw_data.get("Filled").unwrap();

                            let a: mlua::UserDataRef<userdata::Vector2> = draw_data.get("A").unwrap();
                            let b: mlua::UserDataRef<userdata::Vector2> = draw_data.get("B").unwrap();
                            let c: mlua::UserDataRef<userdata::Vector2> = draw_data.get("C").unwrap();
                            let d: mlua::UserDataRef<userdata::Vector2> = draw_data.get("D").unwrap();

                            let resolve_points = vec![
                                Pos2::new(a.x, a.y),
                                Pos2::new(b.x, b.y),
                                Pos2::new(d.x, d.y),
                                Pos2::new(c.x, c.y),
                            ];

                            if filled == true {
                                drawing.add(
                                    egui::Shape::convex_polygon(resolve_points, resolvecolor,Stroke::new(thickness as f32, resolvecolor))
                                );
                            } else {
                                drawing.add(
                                    egui::Shape::closed_line(resolve_points, Stroke::new(thickness as f32, resolvecolor))
                                );
                            }
                        },
                        _ => {}
                    }
                }
            }
        },
        Err(_) => {

        }
    }
}
