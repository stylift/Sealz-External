use crate::core::internal;
use crate::core::memory;
use crate::core::menu;
use crate::core::config;
use crate::core::input;
use crate::core::offset::BASEPART::SHAPE;
use crate::core::overlay;
use crate::core::roblox::CFrame;
use crate::core::offset;
use crate::core::raycast;
use crate::core::script;
use crate::core::userdata;
use obfstr::obfstr;

use rand::Rng;
use egui::Button;
use egui::RichText;
use egui::panel::TopBottomSide::Bottom;
use egui_overlay::egui_render_three_d;
use egui_overlay::egui_render_three_d::glow::HasContext;
use egui_overlay::{
    EguiOverlay,
    egui_window_glfw_passthrough,
    egui_render_three_d::ThreeDBackend,
    egui_render_three_d::three_d::ElementBufferDataType
};
use egui::{Color32 , Pos2 , Vec2 , Rect , Stroke , Align2 , FontId , FontData, FontDefinitions, FontFamily};
use serde_json::Value::Null;
use egui::text::{LayoutJob, TextFormat};
use winapi::um::gl;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT , POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, GetForegroundWindow,
    SetWindowDisplayAffinity, GetWindowLongW , SetWindowLongW,
    WS_EX_APPWINDOW, WDA_EXCLUDEFROMCAPTURE, WDA_NONE ,
    GetClientRect, GWL_EXSTYLE , WS_EX_TOOLWINDOW
};
use std::ops::Add;
use std::ops::Mul;
use std::time::Instant;
use proc_mem;
use std::fs;
use rfd;

fn alert_error(msg: &str) {
    rfd::MessageDialog::new()
        .set_title(obfstr!("Sealz Error"))
        .set_description(msg)
        .set_level(rfd::MessageLevel::Error)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

pub fn start() {
    let prcs = match proc_mem::Process::with_name(obfstr!("RobloxPlayerBeta.exe")) {
        Ok(r)=>r,
        Err(_) => return alert_error(obfstr!("Roblox Not found")),
    };

    let cheat: std::sync::Arc<memory::RblxMem> = memory::RblxMem::new(prcs.pid().to_owned());
    let driver: input::InputDriver = input::InputDriver::new();
    
    if !cheat.verify() {
        return alert_error(format!("Invalid Roblox Version.\nTarget: {}",offset::ROBLOX_VERSION).as_str());
    };

    input::set_pressed(0x2D , true);

    fs::create_dir_all(obfstr!("./Configs")).unwrap();
    fs::create_dir_all(obfstr!("./Scripts")).unwrap();
    fs::create_dir_all(obfstr!("./Crosshairs")).unwrap();
    fs::create_dir_all(obfstr!("./Logs")).unwrap();

    let clientraycast = raycast::Raycast::new();
    let lua_runtime = script::LuaVM::new(std::sync::Arc::clone(&cheat));

    egui_overlay::start(SealzRuntime {
        cheat: cheat,
        driver: driver,
        selected_item: 0,
        raycast: clientraycast,
        last_update: Instant::now(),
        file_refresher: Instant::now(),
        raycast_map: Instant::now(),
        write_memory: Instant::now(),
        delta_time: Instant::now(),
        
        lua_runtime: lua_runtime,

        trigger_bot_reaction: Instant::now(),
        trigger_bot_activate: false,
        triggerbot_shoot_activated: false,

        console_log: "Empty :>".to_string(),

        fps_tick: Instant::now(),
        frame: 0,
        overlay_fps: 60,

        start: false,

        jump_bool_cache: false,

        players_chararcter_caches: Vec::with_capacity(100),
        players_chararcter_info_caches: Vec::with_capacity(100),

        player_refresh: Instant::now(),
        game_refresh: Instant::now(),

        last_game_block: 1,
    });
}

struct SealzRuntime {
    last_game_block: i32,

    cheat: std::sync::Arc<memory::RblxMem>,
    driver: input::InputDriver,
    delta_time: Instant,
    selected_item: usize,
    file_refresher: Instant,
    raycast_map: Instant,
    raycast: raycast::Raycast,
    last_update: Instant,
    write_memory: Instant,
    start: bool,
    fps_tick: Instant,

    lua_runtime: script::LuaVM,

    console_log: String,

    frame: i32,
    overlay_fps: i32,

    trigger_bot_reaction: Instant,
    trigger_bot_activate: bool,
    triggerbot_shoot_activated: bool,
    jump_bool_cache: bool,

    players_chararcter_caches: Vec<(usize , usize)>,
    players_chararcter_info_caches: Vec<(usize , (usize , usize , f32 , f32))>,

    player_refresh: Instant,
    game_refresh: Instant
}

fn get_roblox_rect(pid: u32) -> Option<(
    (i32, i32),
    (i32, i32),
    bool,
    i32
)> {
    unsafe {
        let mut found = HWND::default();
        let _ = EnumWindows(Some(cb), LPARAM(&mut (pid , &mut found) as *mut _ as _));
        if found.0.is_null() {
            return None;
        };

        let mut r =RECT::default();
        let mut forceus = GetForegroundWindow() == found;
        let mut clr = RECT::default();

        GetWindowRect(found, &mut r).ok()?;
        GetClientRect(found, &mut clr).ok()?;
        
        let mut pa: POINT = POINT { x: clr.left, y: clr.top };
        let mut ba: POINT = POINT { x: clr.right, y: clr.bottom };
        
        ClientToScreen(found, &mut pa).ok();
        ClientToScreen(found, &mut ba).ok();

        let dpi = GetDpiForWindow(found);
        let scale = dpi as f32 / 96.0;

        let width = ((clr.right - clr.left) as f32 / scale) as i32;
        let heigh = ((clr.bottom - clr.top) as f32 / scale) as i32;

        if !forceus {
            let mpid = std::process::id();
            let mut current = 0;

            GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut current));

            if current == mpid || GetForegroundWindow() == HWND::default() {
                forceus = true;
            }
        };

        Some((
            (pa.x,pa.y),
            (width,
            heigh),
            forceus,
            dpi as i32,
        ))
    }
}

unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let (pid, found) = &mut *(lparam.0 as *mut (u32, &mut HWND));
    let mut p = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut p));
    if p == *pid && IsWindowVisible(hwnd).as_bool() {
        **found = hwnd;
        return false.into(); // stop
    }
    true.into()
}

fn streamsproof(id: *mut std::ffi::c_void , enabled: bool) {
    unsafe {
        let hwnd = HWND(id);
        
        if enabled == true {
            let _ =SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
        } else {
            let _ =SetWindowDisplayAffinity(hwnd, WDA_NONE);
        }
    }
} 


fn list_config() -> Vec<String> {
    let mut l: Vec<String> = vec![];

    let f = fs::read_dir(obfstr!("./Configs")).unwrap();

    for n in f {
        let d = n.unwrap();
        let fname = d.file_name();
        let pth = fname.to_str().unwrap();

        l.push(pth.to_string());
    }

    l
}

fn hide_app_taskbar(id: *mut std::ffi::c_void) {
    unsafe {
        let hwnd = HWND(id);
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let new_style =
            (ex_style & !(WS_EX_APPWINDOW.0))
            | WS_EX_TOOLWINDOW.0;

        SetWindowLongW(
            hwnd,
            GWL_EXSTYLE,
            new_style as i32,
        );
    }
}

fn render_part_debug(drawing: &egui::Painter, cheat: &memory::RblxMem, cframe : CFrame , ssize : glam::Vec3 , clientx: f32 , clienty: f32) -> Vec<egui::Shape> {
    let size = ssize / 2.0;

    let lefttop = cheat.worldtoviewport(
        (cframe * CFrame::new(
        glam::vec3(size.x,size.y,-size.z)
    )).position()
    , clientx, clienty);

    if lefttop.1 == false {
        return vec![];
    };

    let leftbottom = cheat.worldtoviewport(
        (cframe * CFrame::new(
        glam::vec3(size.x,-size.y,-size.z)
    )).position()
    , clientx, clienty);

    let righttop = cheat.worldtoviewport(
        (cframe * CFrame::new(
        glam::vec3(-size.x,size.y,-size.z)
    )).position()
    , clientx, clienty);

    let rightbottom = cheat.worldtoviewport(
        (cframe * CFrame::new(
        glam::vec3(-size.x,-size.y,-size.z)
    )).position()
    , clientx, clienty);

    let backrightbottom = cheat.worldtoviewport(
        (cframe * CFrame::new(
        glam::vec3(-size.x,-size.y,size.z)
    )).position()
    , clientx, clienty);

    let backrighttop = cheat.worldtoviewport(
        (cframe * CFrame::new(
        glam::vec3(-size.x,size.y,size.z)
    )).position()
    , clientx, clienty);

    let backlefttop = cheat.worldtoviewport(
        (cframe * CFrame::new(
        glam::vec3(size.x,size.y,size.z)
    )).position()
    , clientx, clienty);

    let backleftbottom = cheat.worldtoviewport(
        (cframe * CFrame::new(
        glam::vec3(size.x,-size.y,size.z)
    )).position()
    , clientx, clienty);

    if backleftbottom.1 == false {
        return vec![];
    };

    let mut shpe: Vec<egui::Shape> = Vec::with_capacity(11);
    let mstroke = Stroke::new(1.0, Color32::WHITE);
    
    shpe.push(egui::Shape::LineSegment {
        points: [
            Pos2::new(lefttop.0.x,lefttop.0.y),
            Pos2::new(leftbottom.0.x,leftbottom.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe.push(egui::Shape::LineSegment {
        points: [
            Pos2::new(righttop.0.x,righttop.0.y),
            Pos2::new(rightbottom.0.x,rightbottom.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe.push(egui::Shape::LineSegment {
        points: [
            Pos2::new(backrightbottom.0.x,backrightbottom.0.y),
            Pos2::new(backrighttop.0.x,backrighttop.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe.push(egui::Shape::LineSegment {
        points: [
            Pos2::new(backlefttop.0.x,backlefttop.0.y),
            Pos2::new(backleftbottom.0.x,backleftbottom.0.y),
        ],
        stroke: mstroke.into(),
    });

    //

    shpe.push(egui::Shape::LineSegment {
        points: [
            Pos2::new(lefttop.0.x,lefttop.0.y),
            Pos2::new(righttop.0.x,righttop.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe.push(egui::Shape::LineSegment {
        points: [
            Pos2::new(righttop.0.x,righttop.0.y),
            Pos2::new(backrighttop.0.x,backrighttop.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe.push(egui::Shape::LineSegment {
        points:[
            Pos2::new(backrighttop.0.x,backrighttop.0.y),
            Pos2::new(backlefttop.0.x,backlefttop.0.y),
        ],
        stroke: mstroke.into(),
    });


    shpe.push(egui::Shape::LineSegment {
        points:[
            Pos2::new(lefttop.0.x,lefttop.0.y),
            Pos2::new(backlefttop.0.x,backlefttop.0.y),
        ],
        stroke: mstroke.into(),
    });

    //

    shpe.push(egui::Shape::LineSegment {
        points:[
            Pos2::new(leftbottom.0.x,leftbottom.0.y),
            Pos2::new(rightbottom.0.x,rightbottom.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe.push(egui::Shape::LineSegment {
        points:[
            Pos2::new(rightbottom.0.x,rightbottom.0.y),
            Pos2::new(backrightbottom.0.x,backrightbottom.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe.push(egui::Shape::LineSegment {
        points:[
            Pos2::new(backrightbottom.0.x,backrightbottom.0.y),
            Pos2::new(backleftbottom.0.x,backleftbottom.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe.push(egui::Shape::LineSegment {
        points:[
            Pos2::new(leftbottom.0.x,leftbottom.0.y),
            Pos2::new(backleftbottom.0.x,backleftbottom.0.y),
        ],
        stroke: mstroke.into(),
    });

    shpe
}

fn get_explorer_icon(class: &String) -> (&'static str , Color32) {
    match class.as_str() {
        "Workspace" => ("",Color32::from_rgb(51, 171, 79)),
        "Folder" => ("",Color32::from_rgb(212, 165, 66)),
        "Model" => ("",Color32::from_rgb(212, 83, 66)),
        "Camera" => ("",Color32::LIGHT_GRAY),
        "Terrain" => ("",Color32::from_rgb(51, 171, 79)),
        "Players" => ("",Color32::from_rgb(66, 212, 115)),
        "Lighting" => ("",Color32::from_rgb(230, 216, 71)),
        "ReplicatedFirst" => ("",Color32::from_rgb(71, 166, 230)),
        "ReplicatedStorage" => ("",Color32::from_rgb(230, 148, 71)),
        "ServerScriptService" => ("",Color32::from_rgb(143, 230, 71)),
        "ServerStorage" => ("",Color32::from_rgb(143, 230, 71)),
        "RunService" => ("",Color32::from_rgb(143, 230, 71)),
        "CFrameValue" => ("",Color32::from_rgb(98, 158, 140)),
        "VectorValue" => ("",Color32::from_rgb(98, 158, 140)),
        "StringValue" => ("",Color32::from_rgb(98, 158, 140)),
        "ObjectValue" => ("",Color32::from_rgb(98, 158, 140)),
        "IntValue" => ("",Color32::from_rgb(98, 158, 140)),
        "Vector3Value" => ("",Color32::from_rgb(98, 158, 140)),
        "UDimValue" => ("",Color32::from_rgb(98, 158, 140)),
        "UDim2Value" => ("",Color32::from_rgb(98, 158, 140)),
        "NumberValue" => ("",Color32::from_rgb(98, 158, 140)),
        "BoolValue" => ("",Color32::from_rgb(98, 158, 140)),
        "RemoteFunction" => ("",Color32::from_rgb(230, 71, 71)),
        "RemoteEvent" => ("",Color32::from_rgb(230, 71, 71)),
        "BindableFunction" => ("",Color32::from_rgb(230, 71, 71)),
        "BindableEvent" => ("",Color32::from_rgb(230, 71, 71)),
        "Script" => ("",Color32::from_rgb(72, 232, 232)),
        "LocalScript" => ("",Color32::from_rgb(72, 117, 232)),
        "ModuleScript" => ("",Color32::from_rgb(157, 72, 232)),
        "Attachment" => ("",Color32::from_rgb(155, 232, 72)),
        "Motor6D" => ("",Color32::from_rgb(155, 232, 72)),
        "Bone" => ("",Color32::from_rgb(72, 128, 232)),
        "Part" => ("",Color32::from_rgb(189, 189, 189)),
        "MeshPart" => ("",Color32::from_rgb(189, 189, 189)),
        "UnionOperation" => ("",Color32::from_rgb(189, 189, 189)),
        "Humanoid" => ("",Color32::from_rgb(230, 225, 80)),
        "AnimationController" => ("",Color32::from_rgb(230, 225, 80)),
        "Animator" => ("",Color32::from_rgb(230, 225, 80)),
        "Accessory" => ("",Color32::from_rgb(103, 230, 80)),
        "Player" => ("",Color32::from_rgb(46, 219, 113)),
        "CoreGui" => ("",Color32::from_rgb(219, 153, 46)),
        "PlayerGui" => ("",Color32::from_rgb(219, 153, 46)),
        "PlayerScripts" => ("",Color32::from_rgb(190, 219, 46)),
        "Backpack" => ("",Color32::from_rgb(219, 118, 46)),
        "StarterGear" => ("",Color32::from_rgb(219, 118, 46)),
        "Animation" => ("",Color32::from_rgb(95, 219, 46)),
        "Stats" => ("",Color32::from_rgb(219, 205, 46)),
        "StatsItem" => ("",Color32::from_rgb(115, 219, 46)),
        "ScreenGui" => ("",Color32::from_rgb(132, 167, 184)),
        "Frame" => ("",Color32::from_rgb(255, 221, 110)),
        "TextLabel" => ("",Color32::from_rgb(110, 144, 255)),
        "ImageLabel" => ("",Color32::from_rgb(76, 250, 60)),
        "ImageButton" => ("",Color32::from_rgb(76, 250, 60)),
        "TextButton" => ("",Color32::from_rgb(76, 250, 60)),
        "TextBox" => ("",Color32::from_rgb(76, 250, 60)),
        _ => ("",Color32::LIGHT_GRAY)
    }
}

fn explorer_reader(api: &memory::RblxMem,ui: &mut egui::Ui,addr: usize , explorer_selected: &mut usize) {
    let name = api.getname(addr);
    let class = api.getclass(addr);
    let childs = api.getchildren(addr);
    let icon = get_explorer_icon(&class);

    let formatname = format!("{} ({}) [{:#x}]",name,class , addr);
    let response = if childs.is_empty() {
        let ref_name = std::format!("{}",formatname);

        let rch = if explorer_selected.to_owned() == addr {
            egui::RichText::new(ref_name).color(menu::ACCENT_COLOR)
        } else {
            egui::RichText::new(ref_name)
        };

        ui.horizontal(|ui|{

            ui.label(RichText::new(format!("  {}",icon.0)).color(icon.1));

            ui.add(
                egui::Button::new(rch).frame(false)
            )
        }).inner
    } else {
        let rch = if explorer_selected.to_owned() == addr {
            menu::ACCENT_COLOR
        } else {
            Color32::GRAY
        };

        let mut job = LayoutJob::default();
        job.append(
            icon.0,0.0,TextFormat {
                color: icon.1,
                ..Default::default()
        });

        job.append(
            format!("{}",&formatname).as_str(),8.0,TextFormat {
                color: rch,
                ..Default::default()
        });
        
        egui::CollapsingHeader::new(job).show(ui, |ui|{
            if !childs.is_empty() {
                for d in childs {
                    explorer_reader(api, ui, d , explorer_selected);
                }
            }
        }).header_response
    };

    if response.clicked() {
        *explorer_selected = addr;
    }

    response.context_menu(|ui|{
        if ui.button("Copy Name").clicked() {
            ui.ctx().output_mut(|o|{
                o.copied_text = name.clone();
            });
        };

        if ui.button("Copy Class Name").clicked() {
            ui.ctx().output_mut(|o|{
                o.copied_text = class.clone();
            });
        };

        if ui.button("Copy Path").clicked() {
            ui.ctx().output_mut(|o|{
                let path = api.generate_path(addr);

                o.copied_text = path;
            });
        };

        if ui.button("Copy Path Code").clicked() {
            ui.ctx().output_mut(|o|{
                let path = api.generate_path_code(addr);

                o.copied_text = path;
            });
        };

        if ui.button("Copy Address").clicked() {
            ui.ctx().output_mut(|o|{
                o.copied_text = std::format!("{:#x}",addr);
            });
        };
    });
}

impl EguiOverlay for SealzRuntime {
    fn gui_run(
        &mut self,
        egui_context: &egui::Context,
        default_gfx_backend: &mut ThreeDBackend,
        glfw_backend: &mut egui_window_glfw_passthrough::GlfwBackend,
    )
    {
        let gpu_name = unsafe {
            default_gfx_backend.context.get_parameter_string(egui_render_three_d::three_d::context::RENDERER)
        };

        let gpu_vendor = unsafe {
            default_gfx_backend.context.get_parameter_string(egui_render_three_d::three_d::context::VENDOR)
        };
        
        if !self.start {
           
            let fontdata = FontData::from_static(include_bytes!("./assets/Icon.otf"));
            let replacefont = FontData::from_static(include_bytes!("./assets/Font.ttf"));

            let mut fonts = FontDefinitions::default();

            fonts.font_data.insert(
                "Icon".to_owned(),
                fontdata,
            );

            fonts.font_data.insert(
                "Jetbrain".to_owned(),
                replacefont,
            );

            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "Jetbrain".to_owned());

            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "Jetbrain".to_owned());

            if let Some(font_vec) = fonts.families.get_mut(&FontFamily::Proportional) {
                font_vec.push("Icon".to_owned());
            }

            if let Some(font_vec) = fonts.families.get_mut(&FontFamily::Monospace) {
                font_vec.push("Icon".to_owned());
            }

            egui_context.set_fonts(fonts);

            let mut visuals = egui::Visuals::default();
            let round_val = egui::Rounding::default().at_most(2.0).at_least(2.0);

            visuals.widgets.noninteractive.rounding = round_val;
            visuals.widgets.inactive.rounding = round_val;
            visuals.widgets.hovered.rounding = round_val;
            visuals.widgets.active.rounding = round_val;
            visuals.widgets.open.rounding = round_val;

            visuals.window_rounding = round_val;
            visuals.menu_rounding = round_val;

            visuals.panel_fill = egui::Color32::TRANSPARENT;
            //visuals.window_fill = egui::Color32::TRANSPARENT;

            visuals.selection.bg_fill = menu::HIGHLIGHT_COLOR;
            visuals.popup_shadow = egui::Shadow::NONE;
            visuals.window_shadow = egui::Shadow::NONE;

            egui_context.set_visuals(visuals);

            std::sync::Arc::make_mut(&mut self.cheat).update();
        };

        let mut cheat_config = config::CHEAT_CONFIG.lock().unwrap();

        (*cheat_config).gpu_name = gpu_name;
        (*cheat_config).gpu_vendor = gpu_vendor;

        let winid: *mut std::ffi::c_void = glfw_backend.window.get_win32_window();

        hide_app_taskbar(winid);

        let result = get_roblox_rect(self.cheat.pid);

        if result.is_none() {
            glfw_backend.set_passthrough(true);

            egui_context.request_repaint();
            return;
        };

        if cheat_config.streamproof {
            streamsproof(winid, true);
        } else {
            streamsproof(winid, false);
        };

        let ((posx, posy) , (width, heigh) , focus , dpi) = result.unwrap();

        glfw_backend.window.set_pos(posx, posy);
        
        if width > 1 && heigh > 1 {
            glfw_backend.set_window_size([(width as f32) - 0.001, (heigh as f32) - 0.001]);
        };

        glfw_backend.window.set_floating(true);
        glfw_backend.window.set_decorated(false);
        glfw_backend.window.set_resizable(false);

        if (Instant::now() - self.file_refresher).as_millis() > 5500 && cheat_config.interface_enable {
            self.file_refresher = Instant::now();

            (*cheat_config).configlist = list_config();
        };

        if focus {
            if cheat_config.interface_enable {
                glfw_backend.set_passthrough(false);
            } else {
                glfw_backend.set_passthrough(true);
            };

            menu::start_drawing(egui_context, &mut cheat_config);

            // cheat

            if (Instant::now() - self.game_refresh).as_millis() >= 5500 {
                self.game_refresh = Instant::now();

                std::sync::Arc::make_mut(&mut self.cheat).update();

                println!("GAME UPDATED");
            }

            let (clientx, clienty) = (width as f32 , heigh as f32);
            let drawing = egui_context.layer_painter(egui::LayerId::background());

            if (
                (
                (
                    cheat_config.auto_rescan &&
                    (Instant::now() - self.raycast_map).as_millis() > 5000 &&
                    (self.cheat.get_game_instance_count() - self.last_game_block).abs() >= 450
                )
            ) || cheat_config.force_rescan == true) && self.cheat.isready() == true {
                self.last_game_block = self.cheat.get_game_instance_count();
                self.raycast_map = Instant::now();

                menu::send_notify(&mut cheat_config.global_notify, "Parsing Map", 1);
                
                (*cheat_config).force_rescan = false;

                // raycast

                let map = self.cheat.parse_map(self.cheat.workspace);

                self.raycast.clear();
                for i in map {self.raycast.add(i.0,i.1)}

                (*cheat_config).parts_resources = self.raycast.len();

                menu::send_notify(&mut cheat_config.global_notify, format!("Map Loaded with {} instances.",self.raycast.len().clone()).as_str(), 3);
            };

            if (Instant::now() - self.write_memory).as_millis() > 1000 {
                self.write_memory = Instant::now();

                if cheat_config.field_of_view {
                    self.cheat.set_fov(cheat_config.field_of_view_value);
                }
            }

            if cheat_config.debug_wallcheck {
                let mut shaps: Vec<egui::Shape> = Vec::with_capacity(self.raycast.len() * 12);

                for i in self.raycast.get() {
                    let mut d = render_part_debug(
                        &drawing,
                        &self.cheat,
                        i.cframe,
                        i.size,
                        clientx,
                        clienty
                    );

                    shaps.append(&mut d);
                };

                drawing.extend(shaps);
            }

            let mut raycast_cache: Vec<(usize, bool)> = vec![];
            let mut indicator_texts = vec![];

            if cheat_config.explorer && cheat_config.interface_enable {
                if self.selected_item < 1 {
                    self.selected_item = self.cheat.workspace;
                };

                egui::Window::new("Explorer").title_bar(true).resizable(true).show(egui_context, |ui|{
                    let name = self.cheat.getname(self.selected_item);
                    let class = self.cheat.getclass(self.selected_item);
                    ui.strong(format!("{} - {} [{:#x}]" , name , class , self.selected_item));
                    ui.separator();

                    ui.vertical(|ui|{
                        ui.vertical(|ui|{
                            ui.set_max_height(450.0);
                            egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui|{
                                explorer_reader(&self.cheat ,ui , self.cheat.datamodel,&mut self.selected_item);
                            });
                        });

                        ui.separator();

                        // properties
                        ui.vertical(|ui|{
                            let props= self.cheat.get_properties(self.selected_item);

                            for (l,v) in props {
                                ui.horizontal(|ui|{
                                    ui.label(l);
                                    ui.separator();
                                    ui.label(format!("{:?}",v));
                                });
                            }
                        }); 
                    });
                });
            };

            let client_mouse_position = egui_context.input(|i| i.pointer.latest_pos()).unwrap_or(
                                                    Pos2::new(clientx / 2.0, clienty)
                                                );
             
            let rn_time = Instant::now() - self.fps_tick;
                            
            let deltatime = (Instant::now() - self.delta_time).as_secs_f32();

            if rn_time.as_millis() > 1000 {
                self.fps_tick = Instant::now();
                self.overlay_fps = self.frame;
                self.frame = 0;
            } else {
                self.frame += 1;
            }

            // self.cheat.get_process_heartbeat();
            let dts = cheat_config.fallback_fps.clone();

            let mut client_fps = dts as f64;

            let now = Instant::now();
                        
            {
                let target_duration = std::time::Duration::from_secs_f64(1.0 / client_fps);
                let elapsed = now.duration_since(self.last_update);
                if elapsed <= target_duration {
                    std::thread::sleep(target_duration - elapsed);
                }
            }
            self.last_update = Instant::now();

            if cheat_config.lua_console {
                egui::Window::new("Console").resizable(true).show(egui_context, |ui|{
                    ui.checkbox(&mut cheat_config.lua_console_auto_clear, "Auto Clear");

                    ui.separator();

                    egui::scroll_area::ScrollArea::vertical().auto_shrink([false,false]).show(ui, |ui|{
                        ui.label(std::format!("{}",self.console_log))
                    });
                });
            };

            let is_roblox_active = !egui_context.input(|i| i.pointer.latest_pos()).is_none();

            if cheat_config.lua_script && focus && !cheat_config.interface_enable && is_roblox_active == true {
                if cheat_config.lua_console_auto_clear {
                    self.console_log.clear();
                };

                self.lua_runtime.runtime.globals().set("ROBLOX_SCREEN_X", clientx).unwrap();
                self.lua_runtime.runtime.globals().set("ROBLOX_SCREEN_Y", clienty).unwrap();
                self.lua_runtime.runtime.globals().set("MOUSE_X", client_mouse_position.x).unwrap();
                self.lua_runtime.runtime.globals().set("MOUSE_Y", client_mouse_position.y).unwrap();
                
                let output = self.lua_runtime.run(&cheat_config.lua_source);

                self.console_log.push_str(&output.as_str());

                let drawingcache: mlua::Table = self.lua_runtime.runtime.globals().get("drawingcache").unwrap();

                for v in drawingcache.pairs::<mlua::Value, mlua::Value>() {
                    overlay::render_lua(&drawing, v);
                }
            }

            if (Instant::now() - self.player_refresh).as_millis() > 500 {
                self.player_refresh = Instant::now();

                self.players_chararcter_caches.clear();
                self.players_chararcter_info_caches.clear();

                println!("CLEAR PLAYER CACHE");
            }

            let current_fov = self.cheat.get_fov();
            let mut global_players = self.cheat.getplayers();
            let mut refplrs = vec![];

            for plr in global_players.clone() {
                if !self.cheat.isclient(plr) {
                    refplrs.push(
                        self.cheat.getname(plr));
                }
            };

            menu::notify(egui_context, &mut cheat_config.global_notify);

            (*cheat_config).current_fov = current_fov;
            (*cheat_config).player_whitelist_render = refplrs;

            let current_th = cheat_config.players_whitelist.clone();

            for cdx in (0..global_players.len()).rev() {
                let name = self.cheat.getname(global_players[cdx].clone());

                if current_th.contains(&name) {
                    global_players.remove(cdx);
                }
            }

            if cheat_config.watermark {
                menu::watermark(&egui_context, clientx, clienty, self.overlay_fps as f32 , self.cheat.get_ping());
            }

            //let mut players_chararcter_caches: Vec<(usize , usize)> = vec![];
            //let mut players_chararcter_info_caches: Vec<(usize , (usize , usize , f32 , f32))> = vec![];


            if cheat_config.esp_enable {
                let keybindactive = menu::is_keybind_active(
                cheat_config.esp_keybind.clone(), 
                cheat_config.esp_keybind_mode.clone()
                );

                if keybindactive == true {
                    indicator_texts.push((
                        "ESP",
                        RichText::new(format!("[{}]",cheat_config.esp_keybind)).color(menu::ACCENT_COLOR)
                    ));

                    for plr in global_players.clone() {
                        
                        let is_character_ready = self.players_chararcter_caches.iter().find_map(|e|{
                            if e.0 == plr {
                                return Some(e);
                            }

                            None
                        });


                        let character = if !is_character_ready.is_none() {
                            is_character_ready.unwrap().1
                        } else {
                            let result = self.cheat.getcharacter(plr);

                            self.players_chararcter_caches.push((plr , result));

                            result
                        };

                        if character > 0 && !self.cheat.isclient(plr) {
                            let is_char_info_ready = self.players_chararcter_info_caches.iter().find_map(|e|{
                                if e.0 == plr {
                                    return Some(e);
                                }

                                None
                            });
                            
                            let (head , humanoidrootpart , health , maxhealth) = if is_char_info_ready.is_none() {
                                let boat = self.cheat.getmodelinfo(character);

                                self.players_chararcter_info_caches.push((plr , boat));

                                boat
                            } else {
                                is_char_info_ready.unwrap().1
                            };
                            
                            if humanoidrootpart > 0 && head > 0 {
                                if (cheat_config.esp_healthcheck && health > cheat_config.minhealthcheck) || !cheat_config.esp_healthcheck {
                                    
                                    if cheat_config.esp_teamcheck && self.cheat.sameteam(plr) {
                                        continue;
                                    };

                                    let box_size = glam::vec2(2.75, 5.0);

                                    let root_pos = self.cheat.read_instance_position(humanoidrootpart) + glam::vec3(0.0, -0.5,0.0);
                                    let head_pos = self.cheat.read_instance_position(head);

                                    let (root_world_pos , onscreen) = self.cheat.worldtoviewport(root_pos, clientx, clienty);
                                    let cframe = self.cheat.read_instance_cframe(humanoidrootpart);
                                    let xdiff = cframe * CFrame::new(glam::vec3(box_size.x, 0.0, 0.0));

                                    let root_world_left = self.cheat.worldtoviewport(
                                        xdiff.position(), 
                                        clientx, clienty);

                                    let root_world_top = self.cheat.worldtoviewport(
                                        glam::vec3(root_pos.x, head_pos.y,root_pos.z),
                                        clientx, clienty);

                                    let root_world_bottom = self.cheat.worldtoviewport(
                                        glam::vec3(root_pos.x, head_pos.y - 5.5,root_pos.z),
                                        clientx, clienty);
                                        
                                    let diff = (root_world_left.0.x - root_world_top.0.x).abs().max(box_size.x * 2.0);
                                    let ydiff = (root_world_bottom.0.y - root_world_top.0.y).abs();
                                    let distance = self.cheat.getdistance(root_pos);

                                    if distance > cheat_config.max_distance {
                                        continue;
                                    };

                                    if onscreen == true {
                                        let mut stroke = Stroke::new(1.0, cheat_config.esp_color);
                                        let mut is_behindwall = false;

                                        if cheat_config.esp_wallcheck {
                                            let start = self.cheat.getmyposition();

                                            let ray = self.raycast.ray(start, root_pos);

                                            if ray == true {
                                                is_behindwall = true;

                                                
                                                stroke = Stroke::new(1.0, cheat_config.esp_colorbehind);
                                            }

                                            raycast_cache.push((plr, ray));
                                        };

                                        if cheat_config.esp_name {
                                            let texts = if cheat_config.esp_name_type == "Name" {
                                                self.cheat.getname(plr)
                                            } else if cheat_config.esp_name_type == "Display Name" {
                                                self.cheat.readstring(
                                                    plr + offset::PLAYER::DISPLAYNAME
                                                )
                                            } else {
                                                self.cheat.readint(plr + offset::PLAYER::USERID).to_string()
                                            };

                                            drawing.text(
                                                Pos2::new(root_world_pos.x - (diff / 2.0) - 1.5, root_world_pos.y - (ydiff / 2.0) - 8.15)
                                            ,Align2::LEFT_CENTER , texts, FontId::monospace(12.0), cheat_config.esp_name_color);
                                        };

                                        if cheat_config.esp_health {
                                            drawing.text(
                                                Pos2::new(root_world_pos.x + (diff / 2.0) + 1.5, root_world_pos.y - (ydiff / 2.0) + 2.25)
                                            ,Align2::LEFT_CENTER , health.clone().to_string(), FontId::monospace(12.0), cheat_config.esp_health_color);
                                        }

                                        if cheat_config.esp_health_bar {
                                            let topb = Stroke::new(3.0,cheat_config.esp_health_bar_color_top);
                                            let bottomb = Stroke::new(3.0,cheat_config.esp_health_bar_color_bottom);
                                
                                            let toppos = Pos2::new(
                                                root_world_pos.x - (diff / 2.0) - 5.0
                                                , root_world_pos.y - (ydiff / 2.0));

                                            let bottompos = Pos2::new(
                                                root_world_pos.x - (diff / 2.0) - 5.0
                                                , root_world_pos.y + (ydiff / 2.0));

                                            
                                            let percent = health / maxhealth;
                                            let plst = bottompos.y - toppos.y;
                                            let sizey = plst * (percent);

                                            drawing.line_segment(
                                                [toppos, Pos2::new(toppos.x, toppos.y + sizey)],
                                                topb,
                                            );

                                            drawing.line_segment(
                                                [bottompos, Pos2::new(bottompos.x, bottompos.y - sizey)],
                                                bottomb,
                                            );
                                        }

                                        if cheat_config.esp_distance {
                                            
                                            drawing.text(
                                                Pos2::new(root_world_pos.x - (diff / 2.0) - 2.65, root_world_pos.y - (ydiff / 2.0) - 8.15)
                                            ,Align2::RIGHT_CENTER , format!("{:.2}",distance), FontId::monospace(10.0), cheat_config.esp_distance_color);
                                        }

                                        if cheat_config.esp_tracer {
                                            let stroke = Stroke::new(1.0, cheat_config.esp_tracer_color);

                                            let tracer_point = if cheat_config.esp_tracer_point == "Bottom".to_string() {
                                                Pos2::new(clientx / 2.0, clienty)
                                            } else if cheat_config.esp_tracer_point == "Center".to_string() {
                                                Pos2::new(clientx / 2.0, clienty / 2.0)
                                            } else if cheat_config.esp_tracer_point == "Top".to_string() {
                                                Pos2::new(clientx / 2.0, 0.0)
                                            } else {
                                                client_mouse_position
                                            };

                                            drawing.line_segment([
                                                Pos2::new(root_world_pos.x, root_world_pos.y),
                                                tracer_point
                                            ], stroke);
                                        }

                                        if cheat_config.esp_skeleton {
                                            let strke_data = if is_behindwall {
                                                Stroke::new(1.0, cheat_config.esp_skeleton_color_behindwall)
                                            } else {
                                                Stroke::new(1.0, cheat_config.esp_skeleton_color)
                                            };

                                            for part in self.cheat.getchildren(character) {
                                                if self.cheat.getclass(part) == "Part" || self.cheat.getclass(part) == "MeshPart" {
                                                    let cframe = self.cheat.read_instance_cframe(part);
                                                    let size = self.cheat.read_instance_size(part);

                                                    let top = self.cheat.worldtoviewport(
                                                        (
                                                            cframe * CFrame::new(
                                                                glam::vec3(0.0, size.y / 2.2, 0.0)
                                                            )
                                                        ).position(),
                                                        clientx,
                                                        clienty
                                                    );

                                                    let bottom = self.cheat.worldtoviewport(
                                                        (
                                                            cframe * CFrame::new(
                                                                glam::vec3(0.0, -(size.y / 2.2), 0.0)
                                                            )
                                                        ).position(),
                                                        clientx,
                                                        clienty
                                                    );

                                                    if bottom.1 == true {
                                                        drawing.line_segment([
                                                            Pos2::new(top.0.x, top.0.y),
                                                            Pos2::new(bottom.0.x, bottom.0.y)
                                                        ], strke_data);
                                                    }
                                                }
                                            }
                                        };

                                        if cheat_config.esp_type == "Box" {
                                            drawing.rect_stroke(
                                                Rect::from_center_size(
                                                    Pos2::new(root_world_pos.x, root_world_pos.y),
                                                    Vec2::new(diff, ydiff)
                                                )
                                            , 0.0, stroke);
                                        } else if cheat_config.esp_type == "Corner" {
                                            let cw: f32 = diff * 0.25; 
                                            let ch: f32 = ydiff * 0.25;
                                            let (x,y) = (root_world_pos.x - (diff / 2.0), root_world_pos.y - (ydiff / 2.0));

                                            drawing.line_segment(
                                                [Pos2::new(x, y), Pos2::new(x + cw, y)],
                                                stroke,
                                            );
                                            drawing.line_segment(
                                                [Pos2::new(x, y), Pos2::new(x, y + ch)],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [Pos2::new(x + diff - cw, y), Pos2::new(x + diff, y)],
                                                stroke,
                                            );
                                            drawing.line_segment(
                                                [Pos2::new(x + diff, y), Pos2::new(x + diff, y + ch)],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [Pos2::new(x, y + ydiff - ch), Pos2::new(x, y + ydiff)],
                                                stroke,
                                            );
                                            drawing.line_segment(
                                                [Pos2::new(x, y + ydiff), Pos2::new(x + cw, y + ydiff)],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(x + diff - cw, y + ydiff),
                                                    Pos2::new(x + diff, y + ydiff),
                                                ],
                                                stroke,
                                            );
                                            drawing.line_segment(
                                                [
                                                    Pos2::new(x + diff, y + ydiff - ch),
                                                    Pos2::new(x + diff, y + ydiff),
                                                ],
                                                stroke,
                                            );
                                        } else if cheat_config.esp_type == "3D Box" {
                                            let root_cf = self.cheat.read_instance_cframe(humanoidrootpart);
                                            let diff = 1.5;
                                            let ydiff = 2.5;

                                            let lefttop = self.cheat.worldtoviewport(
                                                (root_cf * CFrame::new(
                                                glam::vec3(diff,ydiff,-diff)
                                            )).position()
                                            , clientx, clienty);

                                            let leftbottom = self.cheat.worldtoviewport(
                                                (root_cf * CFrame::new(
                                                glam::vec3(diff,-ydiff,-diff)
                                            )).position()
                                            , clientx, clienty);

                                            let righttop = self.cheat.worldtoviewport(
                                                (root_cf * CFrame::new(
                                                glam::vec3(-diff,ydiff,-diff)
                                            )).position()
                                            , clientx, clienty);

                                            let rightbottom = self.cheat.worldtoviewport(
                                                (root_cf * CFrame::new(
                                                glam::vec3(-diff,-ydiff,-diff)
                                            )).position()
                                            , clientx, clienty);

                                            let backrightbottom = self.cheat.worldtoviewport(
                                                (root_cf * CFrame::new(
                                                glam::vec3(-diff,-ydiff,diff)
                                            )).position()
                                            , clientx, clienty);

                                            let backrighttop = self.cheat.worldtoviewport(
                                                (root_cf * CFrame::new(
                                                glam::vec3(-diff,ydiff,diff)
                                            )).position()
                                            , clientx, clienty);

                                            let backlefttop = self.cheat.worldtoviewport(
                                                (root_cf * CFrame::new(
                                                glam::vec3(diff,ydiff,diff)
                                            )).position()
                                            , clientx, clienty);

                                            let backleftbottom = self.cheat.worldtoviewport(
                                                (root_cf * CFrame::new(
                                                glam::vec3(diff,-ydiff,diff)
                                            )).position()
                                            , clientx, clienty);

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(lefttop.0.x,lefttop.0.y),
                                                    Pos2::new(leftbottom.0.x,leftbottom.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(righttop.0.x,righttop.0.y),
                                                    Pos2::new(rightbottom.0.x,rightbottom.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(backrightbottom.0.x,backrightbottom.0.y),
                                                    Pos2::new(backrighttop.0.x,backrighttop.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(backlefttop.0.x,backlefttop.0.y),
                                                    Pos2::new(backleftbottom.0.x,backleftbottom.0.y),
                                                ],
                                                stroke,
                                            );

                                            //
                                            drawing.line_segment(
                                                [
                                                    Pos2::new(lefttop.0.x,lefttop.0.y),
                                                    Pos2::new(righttop.0.x,righttop.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(righttop.0.x,righttop.0.y),
                                                    Pos2::new(backrighttop.0.x,backrighttop.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(backrighttop.0.x,backrighttop.0.y),
                                                    Pos2::new(backlefttop.0.x,backlefttop.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(lefttop.0.x,lefttop.0.y),
                                                    Pos2::new(backlefttop.0.x,backlefttop.0.y),
                                                ],
                                                stroke,
                                            );
                                            //
                                            drawing.line_segment(
                                                [
                                                    Pos2::new(leftbottom.0.x,leftbottom.0.y),
                                                    Pos2::new(rightbottom.0.x,rightbottom.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(rightbottom.0.x,rightbottom.0.y),
                                                    Pos2::new(backrightbottom.0.x,backrightbottom.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(backrightbottom.0.x,backrightbottom.0.y),
                                                    Pos2::new(backleftbottom.0.x,backleftbottom.0.y),
                                                ],
                                                stroke,
                                            );

                                            drawing.line_segment(
                                                [
                                                    Pos2::new(leftbottom.0.x,leftbottom.0.y),
                                                    Pos2::new(backleftbottom.0.x,backleftbottom.0.y),
                                                ],
                                                stroke,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    indicator_texts.push((
                        "ESP",
                        RichText::new(format!("[{}]",cheat_config.esp_keybind)).color(Color32::RED)
                    ));
                }
            };

            if cheat_config.aimbot {
                let keybindactive = menu::is_keybind_active(
                cheat_config.aimbot_key.clone(), 
                cheat_config.aimbot_keymode.clone()
                );

                let (mut base_fov, mut base_distance) = (360.0 , 10000.0);
                let mut locked_target: usize = 0;
                let mut locked_world_point: glam::Vec3 = glam::Vec3::default();
                let mut locked_screen_point: glam::Vec2 = glam::Vec2::default();
                let mut locked_root: usize = 0;
                
                let mut bigfov: f32 = 360.0;

                for plr in global_players.clone() {
                    let is_character_ready = self.players_chararcter_caches.iter().find_map(|e|{
                        if e.0 == plr {
                            return Some(e);
                        }

                        None
                    });


                    let character = if !is_character_ready.is_none() {
                        is_character_ready.unwrap().1
                    } else {
                        let result = self.cheat.getcharacter(plr);

                        self.players_chararcter_caches.push((plr , result));

                        result
                    };

                    if character > 0 && !self.cheat.isclient(plr) {
                        let is_char_info_ready = self.players_chararcter_info_caches.iter().find_map(|e|{
                            if e.0 == plr {
                                return Some(e);
                            }

                            None
                        });
                        
                        let (head , humanoidrootpart , health , maxhealth) = if is_char_info_ready.is_none() {
                            let boat = self.cheat.getmodelinfo(character);

                            self.players_chararcter_info_caches.push((plr , boat));

                            boat
                        } else {
                            is_char_info_ready.unwrap().1
                        };

                        if humanoidrootpart > 0 && head > 0 {
                            if (cheat_config.aimbot_healthcheck && health > cheat_config.minhealthcheck) || !cheat_config.aimbot_healthcheck {
                                if cheat_config.ragdollcheck {
                                    if self.cheat.is_ragdoll(head, humanoidrootpart, cheat_config.ragdoll_distance) {
                                        continue;
                                    }
                                };

                                if cheat_config.ragdollcheck {
                                    if self.cheat.is_ragdoll(head, humanoidrootpart, cheat_config.ragdoll_distance) {
                                        continue;
                                    }
                                };

                                if cheat_config.aimbot_teamcheck && self.cheat.sameteam(plr) {
                                    continue;
                                };

                                let base_part = if cheat_config.aimbot_part == "Head".to_string() {
                                    head
                                } else {
                                    humanoidrootpart
                                };

                                if base_part < 1 {
                                    continue;
                                };

                                let root_pos = self.cheat.read_instance_position(base_part);
                                let (root_world_pos , onscreen) = self.cheat.worldtoviewport(root_pos, clientx, clienty);
                                
                                if onscreen == true {
                                    let distance = self.cheat.getdistance(root_pos);

                                    if distance > cheat_config.max_distance {
                                        continue;
                                    };

                                    if cheat_config.aimbot_wallcheck {
                                        let start = self.cheat.getmyposition();

                                        let dts: Option<&(usize,bool)> = raycast_cache.iter().find_map(|e|{
                                            if e.0 == plr {
                                                return Some(e);
                                            }

                                            None
                                        });

                                        if dts.is_none() {
                                            let ray = self.raycast.ray(start, root_pos);

                                            if ray == true {
                                                continue;
                                            }

                                            raycast_cache.push((plr, ray));
                                        } else {
                                            if dts.unwrap().1 == true {
                                                continue;
                                            }
                                        }
                                    };

                                    let distance_mouse = (root_world_pos - glam::vec2(client_mouse_position.x, client_mouse_position.y)).length();

                                    let fov_bool = if cheat_config.aimbot_fov_type == "Static".to_string() {
                                        cheat_config.aimbot_fov
                                    } else {
                                        let simple = (360.0 / distance) * (cheat_config.aimbot_fov as f32 / 2.0);

                                        let r = simple.clamp(0.0, 360.0);
                                        r
                                    };

                                    if distance_mouse <= fov_bool {
                                        
                                        let accept = if cheat_config.aimbot_focus == "Default".to_string() {
                                            true
                                        } else if cheat_config.aimbot_focus == "Nearest Mouse".to_string() {
                                            distance_mouse <= bigfov
                                        } else {
                                            distance <= base_distance
                                        };

                                        if accept == true {
                                            base_fov = fov_bool;

                                            locked_screen_point = root_world_pos;
                                            base_distance = distance;
                                            locked_target = plr;
                                            locked_world_point = root_pos;
                                            locked_root = humanoidrootpart;

                                            //bigdistance = distance;
                                            bigfov = distance_mouse;
                                        }
                                    };
                                }
                            }
                        }
                    }
                };

                if locked_target > 0 && locked_root > 0 {
                    (*cheat_config).current_player_fov = base_fov;

                    if cheat_config.aimbot_visualise {
                        drawing.line_segment([
                            client_mouse_position,
                            Pos2::new(locked_screen_point.x , locked_screen_point.y),
                            
                        ], Stroke::new(1.0, cheat_config.aimbot_visualise_color));
                    }
                } else {
                    (*cheat_config).current_player_fov = cheat_config.aimbot_fov;
                };

                if cheat_config.aimbot_fov_draw {
                    drawing.circle_stroke(
                        client_mouse_position
                    , cheat_config.current_player_fov.clone(), Stroke::new(1.0, cheat_config.aimbot_fov_draw_color));
                }

                if keybindactive && is_roblox_active == true && !cheat_config.interface_enable && focus == true && ((cheat_config.aimbot_scope && current_fov <= cheat_config.scope_fov) || !cheat_config.aimbot_scope) {
                    indicator_texts.push((
                        "AIMBOT",
                        RichText::new(format!("[{}]",cheat_config.aimbot_key)).color(menu::ACCENT_COLOR)
                    ));

                    if locked_target > 0 && locked_root > 0 {
                        if cheat_config.aimbot_prediction {
                            let velocity = self.cheat.read_instance_velocity(locked_root);

                            let power = velocity.normalize();

                            let xz = if power.x > 1.0 || power.z > 0.0 {glam::vec3(power.x, 0.0, power.z) * cheat_config.aimbot_prediction_x} else {glam::Vec3::default()};
                            let y = if power.y > 1.0 { glam::vec3(0.0, power.y, 0.0) * cheat_config.aimbot_prediction_y } else { glam::Vec3::default() };
                            
                            locked_world_point = locked_world_point + (xz + y);
                        };

                        let pos = self.cheat.worldtoviewport(locked_world_point, clientx, clienty);
                        
                        let detectx = (pos.0.x.round() - client_mouse_position.x) / cheat_config.aimbot_smooth_x;
                        let detecty = (pos.0.y.round() - client_mouse_position.y) / cheat_config.aimbot_smooth_y;

                        let x_offset = if cheat_config.aimbot_randimization {
                            rand::random_range(-cheat_config.aimbot_random_power_x..cheat_config.aimbot_random_power_x)
                        } else {
                            0.0
                        };

                        let y_offset = if cheat_config.aimbot_randimization {
                            rand::random_range(-cheat_config.aimbot_random_power_x..cheat_config.aimbot_random_power_x)
                        } else {
                            0.0
                        };

                        input::move_mouse_rel((detectx + x_offset) as f64,(detecty + y_offset) as f64);
                    };
                } else {
                    indicator_texts.push((
                        "AIMBOT",
                        RichText::new(format!("[{}]",cheat_config.aimbot_key)).color(Color32::RED)
                    ));
                }
            };

            if cheat_config.spread {
                let clock = self.cheat.get_local();

                if clock.0 > 0 {
                    let mut velocity = std::sync::Arc::make_mut(&mut self.cheat).self_velocity(clock.0);

                    if self.cheat.gameid == 7633926880 {
                        velocity = velocity / deltatime;
                    };

                    let spread = velocity.length() * cheat_config.spread_power;

                    if cheat_config.spread_visualise {
                        drawing.circle_filled(client_mouse_position, spread, cheat_config.spread_visualise_color);
                    }

                    (*cheat_config).spread_value = spread; 
                };
            }

            if cheat_config.triggerbot {
                let keybindactive = menu::is_keybind_active(
                cheat_config.triggerbot_key.clone(), 
                cheat_config.triggerbot_keymode.clone()
                );

                if keybindactive && !cheat_config.interface_enable {
                    indicator_texts.push((
                        "TRIGGERBOT",
                        RichText::new(format!("[{}]",cheat_config.triggerbot_key)).color(menu::ACCENT_COLOR)
                    ));

                    let mut is_actived = false;

                    for plr in global_players.clone() {
                        let is_character_ready = self.players_chararcter_caches.iter().find_map(|e|{
                            if e.0 == plr {
                                return Some(e);
                            }

                            None
                        });


                        let character = if !is_character_ready.is_none() {
                            is_character_ready.unwrap().1
                        } else {
                            let result = self.cheat.getcharacter(plr);

                            self.players_chararcter_caches.push((plr , result));

                            result
                        };

                        if character > 0 && !self.cheat.isclient(plr) {
                            let is_char_info_ready = self.players_chararcter_info_caches.iter().find_map(|e|{
                                if e.0 == plr {
                                    return Some(e);
                                }

                                None
                            });
                            
                            let (head , humanoidrootpart , health , maxhealth) = if is_char_info_ready.is_none() {
                                let boat = self.cheat.getmodelinfo(character);

                                self.players_chararcter_info_caches.push((plr , boat));

                                boat
                            } else {
                                is_char_info_ready.unwrap().1
                            };

                            if humanoidrootpart > 0 && head > 0 {
                                if (cheat_config.triggerbot_healthcheck && health > cheat_config.minhealthcheck) || !cheat_config.triggerbot_healthcheck {
                                    if cheat_config.ragdollcheck {
                                        if self.cheat.is_ragdoll(head, humanoidrootpart, cheat_config.ragdoll_distance) {
                                            continue;
                                        }
                                    };

                                    if cheat_config.triggerbot_teamcheck && self.cheat.sameteam(plr) {
                                        continue;
                                    };

                                    let root_pos = self.cheat.read_instance_position(humanoidrootpart);
                                    let origin_wh = self.cheat.worldtoviewport(root_pos, clientx, clienty);
                                    let distance = self.cheat.getdistance(root_pos);

                                    if distance > cheat_config.max_distance {
                                        continue;
                                    };

                                    if !origin_wh.1 {
                                        continue;
                                    };

                                    if cheat_config.triggerbot_wallcheck {
                                        let start = self.cheat.getmyposition();

                                        let dts: Option<&(usize,bool)> = raycast_cache.iter().find_map(|e|{
                                            if e.0 == plr {
                                                return Some(e);
                                            }

                                            None
                                        });

                                        if dts.is_none() {
                                            let ray = self.raycast.ray(start, root_pos);

                                            if ray == true {
                                                continue;
                                            }

                                            raycast_cache.push((plr, ray));
                                        } else {
                                            if dts.unwrap().1 == true {
                                                continue;
                                            }
                                        }
                                    };

                                    let base_part = if cheat_config.triggerbot_part == "Head".to_string() {
                                        vec![head]
                                    } else if cheat_config.triggerbot_part == "Body".to_string() {
                                        vec![humanoidrootpart]
                                    } else {
                                        vec![head , humanoidrootpart]
                                    };

                                    if humanoidrootpart < 1 {
                                        continue;
                                    };

                                    for target in base_part {
                                        if target < 1 {
                                            continue;
                                        };

                                        let head_pos = self.cheat.read_instance_position(target);

                                        let size = self.cheat.read_instance_size(target) / 2.0;

                                        let world_vote = self.cheat.worldtoviewport(head_pos, clientx, clienty);

                                        let world_vote_top = self.cheat.worldtoviewport(head_pos + glam::vec3(0.0, size.y / 2.0, 0.0), clientx, clienty);
                                        let world_vote_bottom = self.cheat.worldtoviewport(head_pos + glam::vec3(0.0, -(size.y / 2.0), 0.0), clientx, clienty);
                                       
                                        if world_vote.1 == true && world_vote_top.1 == true && world_vote_bottom.1 == true {
                                            let diffsize = (world_vote_top.0.y - world_vote_bottom.0.y).abs() * cheat_config.triggerbot_multipoints;
                                        
                                            let distance_mouse = (world_vote.0 - glam::vec2(client_mouse_position.x, client_mouse_position.y)).length();

                                            if cheat_config.triggerbot_visualise {
                                                drawing.circle_stroke(Pos2::new(world_vote.0.x, world_vote.0.y), diffsize, Stroke::new(1.0, cheat_config.triggerbot_visualise_color));
                                            };

                                            let can_activate = if cheat_config.spread {
                                                /*
                                                let dist = mousepos - pos2;
                                                let atan = hbradis / dist.length();
                                                let spread_atan = (atan / self.hitchance_visual).clamp(0.0, 1.0);
                                                let percent = (spread_atan * 1000.0).clamp(0.0, 100.0);

                                                if percent >= (cheat_cfg.triggerbot_spread_hitchance as f32) {
                                                    true
                                                } else {
                                                    false
                                                }
                                                 */
                                                let atan = diffsize / distance_mouse;
                                                let spread_atan = (atan / cheat_config.spread_value).clamp(0.0, 1.0);
                                                let percent = (spread_atan * 1000.0).clamp(0.0, 100.0);

                                                percent >= cheat_config.spread_hitchance && distance_mouse <= cheat_config.spread_value.max(diffsize)
                                            } else {
                                                distance_mouse < diffsize
                                            };

                                            if can_activate == true {
                                                is_actived = true;
                                            }

                                            if is_actived == true {
                                                break;
                                            }
                                        };
                                    }
                                }
                            }
                        }
                    }

                    if is_actived == true && is_roblox_active == true && ((cheat_config.triggerbot_scope && current_fov <= cheat_config.scope_fov) || !cheat_config.triggerbot_scope) {
                        if !self.trigger_bot_activate {
                            self.trigger_bot_activate = true;
                            self.trigger_bot_reaction = Instant::now();
                        }

                        if (Instant::now() - self.trigger_bot_reaction).as_millis() >= cheat_config.triggerbot_reactiontime as u128 {
                            if !cheat_config.triggerbot_repeat {
                                if !self.triggerbot_shoot_activated {
                                    input::set_m1_down();
                                };

                                self.triggerbot_shoot_activated = true;
                            } else {
                                if !self.triggerbot_shoot_activated {
                                    input::set_m1_down();
                                    self.triggerbot_shoot_activated = true;
                                } else {
                                    input::set_m1_up();
                                    self.triggerbot_shoot_activated = false;
                                };
                            };
                        } else {
                            if self.triggerbot_shoot_activated {
                                input::set_m1_up();
                            };

                            self.triggerbot_shoot_activated = false;
                        };
                    } else {
                        if self.triggerbot_shoot_activated {
                            input::set_m1_up();
                        };

                        self.triggerbot_shoot_activated = false;
                        self.trigger_bot_activate = false;
                    }

                } else {
                    if self.triggerbot_shoot_activated {
                        input::set_m1_up();
                    };

                    self.triggerbot_shoot_activated = false;
                    self.trigger_bot_activate = false;

                    indicator_texts.push((
                        "TRIGGERBOT",
                        RichText::new(format!("[{}]",cheat_config.triggerbot_key)).color(Color32::RED)
                    ));
                }
            } else {
                if self.triggerbot_shoot_activated {
                    input::set_m1_up();
                };

                self.trigger_bot_activate = false;
                self.triggerbot_shoot_activated = false;
            };

            /*if cheat_config.auto_jump {
                let keybindactive = menu::is_keybind_active(
                cheat_config.auto_jump_key.clone(), 
                cheat_config.auto_jump_keymode.clone()
                );

                if keybindactive == true {
                    indicator_texts.push((
                        "AUTO JUMP",
                        RichText::new(format!("[{}]",cheat_config.auto_jump_key)).color(menu::ACCENT_COLOR)
                    ));

                    let client_character = self.cheat.getcharacter(self.cheat.localplayer);

                    if client_character > 0 {
                        let humanoid = self.cheat.find(client_character, "Humanoid".to_string());

                        if humanoid > 0 {
                            let air_status = self.cheat.process.read_mem::<i32>(humanoid + offset::HUMANOID::FLOORMATERIAL).unwrap_or(0);

                            if air_status > 0 && air_status != 1792 {
                                input::set_keyup(1792);
                                input::set_keydown(1792);

                                self.jump_bool_cache = true;
                            } else {
                                if self.jump_bool_cache {
                                    input::set_keyup(1792);
                                }

                                self.jump_bool_cache = false;
                            }
                        }
                    }
                } else {
                    indicator_texts.push((
                        "AUTO JUMP",
                        RichText::new(format!("[{}]",cheat_config.auto_jump_key)).color(Color32::RED)
                    ));

                    if self.jump_bool_cache {
                        input::set_keyup(1792);
                    }
                    
                    self.jump_bool_cache = false;
                }
            } else {
                if self.jump_bool_cache {
                    input::set_keyup(1792);
                }
                
                self.jump_bool_cache = false;
            }; */

            if cheat_config.indicator {
                menu::indicator(egui_context, clientx, clienty, indicator_texts);
            }
        } else {
            if self.triggerbot_shoot_activated {
                input::set_m1_up();
                self.triggerbot_shoot_activated = false;
            };

            glfw_backend.set_passthrough(true);
        }

        self.delta_time = Instant::now();
        egui_context.request_repaint();
    }
}