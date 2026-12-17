// braindead idk what im doin

use std::sync::{LazyLock, Mutex};
use egui::Color32;
use std::time::Instant;
use obfstr::{obfstr , obfstring};

#[derive(Default, Clone , Debug)]
pub struct SoftwareConfig {
    // unsafe settings
    pub interface_enable: bool,
    pub tab_selection: i32,
    pub configlist: Vec<String>,
    pub config_selected: String,
    pub config_edit: String,
    pub force_rescan: bool,
    pub parts_resources: usize,
    pub current_fov: f32,
    pub spread_value: f32,
    pub lua_console: bool,
    pub lua_console_auto_clear: bool,
    pub current_player_fov: f32,
    pub global_notify: Vec<(String , u64 , Instant)>,

    pub players_whitelist: Vec<String>,
    pub player_whitelist_selected: String,
    pub player_alr_selected: String,
    pub player_whitelist_render: Vec<String>,

    pub gpu_name: String,
    pub gpu_vendor: String,

    // aimbot
    pub aimbot: bool,
    pub aimbot_key: String,
    pub aimbot_keymode: String,
    pub aimbot_teamcheck: bool,
    pub aimbot_healthcheck: bool,
    pub aimbot_wallcheck: bool,

    pub aimbot_part: String, // Head , Body
    pub aimbot_fov_type: String, // Static / Dynamic
    pub aimbot_focus: String, // Nearest Player , Default
    pub aimbot_fov: f32,
    pub aimbot_fov_draw: bool,
    pub aimbot_fov_draw_color: Color32,
    pub aimbot_visualise: bool,
    pub aimbot_visualise_color: Color32,
    pub aimbot_smooth_x: f32,
    pub aimbot_smooth_y: f32,

    pub aimbot_randimization: bool,
    pub aimbot_random_power_x: f32,
    pub aimbot_random_power_y: f32,

    pub aimbot_prediction: bool,
    pub aimbot_prediction_x: f32,
    pub aimbot_prediction_y: f32,

    // triggerbot
    pub triggerbot: bool,
    pub triggerbot_key: String,
    pub triggerbot_keymode: String,
    pub triggerbot_teamcheck: bool,
    pub triggerbot_healthcheck: bool,
    pub triggerbot_wallcheck: bool,

    pub triggerbot_part: String, // Head , Body , All
    pub triggerbot_repeat: bool,
    pub triggerbot_visualise: bool,
    pub triggerbot_visualise_color: Color32,
    pub triggerbot_multipoints: f32,
    pub triggerbot_reactiontime: f32,

    // spread
    pub spread: bool,
    pub spread_visualise: bool,
    pub spread_visualise_color: Color32,
    pub spread_hitchance: f32,
    pub spread_power: f32,

    // basic wh
    pub esp_enable: bool,
    pub esp_type: String, // Box , Corner , 3D Box , Chams
    pub esp_wallcheck: bool,
    pub esp_teamcheck: bool,
    pub esp_healthcheck: bool,
    pub esp_color: Color32,
    pub esp_colorbehind: Color32,

    pub esp_keybind: String,
    pub esp_keybind_mode: String,

    pub esp_health: bool,
    pub esp_health_color: Color32,

    pub esp_health_bar: bool,
    pub esp_health_bar_color_top: Color32,
    pub esp_health_bar_color_bottom: Color32,

    pub esp_name: bool,
    pub esp_name_color: Color32,
    pub esp_name_type: String, // Name , Display Name , UserId

    pub esp_skeleton: bool,
    pub esp_skeleton_color: Color32,
    pub esp_skeleton_color_behindwall: Color32,

    pub esp_distance: bool,
    pub esp_distance_color: Color32,

    pub esp_tracer: bool,
    pub esp_tracer_color: Color32,
    pub esp_tracer_point: String, // Bottom , Center , Top , Cursor

    // misc visuals
    pub field_of_view: bool,
    pub field_of_view_value: f32,
    pub indicator: bool,
    pub explorer: bool,

    // misc override
    pub minhealthcheck: f32,
    pub ragdollcheck: bool,
    pub ragdoll_distance: f32,

    pub scope_fov: f32,

    // override bool
    pub aimbot_scope: bool,
    pub triggerbot_scope: bool,

    // lua
    pub lua_script: bool,
    pub lua_source: String,

    // misc
    pub auto_rescan: bool,
    pub debug_wallcheck: bool,

    // auto jump
    pub auto_jump: bool,
    pub auto_jump_key: String,
    pub auto_jump_keymode: String,

    // cheat settings
    pub fallback_fps: f32,
    pub streamproof: bool,
    pub max_distance: f32,
    pub watermark: bool,
}

fn color_convert(c: Color32) -> String {
    c.to_hex()
}

pub fn to_json(current_data: SoftwareConfig) -> serde_json::Value {
    let dtsd: serde_json::Value = serde_json::json!({
        "triggerbot": current_data.triggerbot,
        "triggerbot_key": current_data.triggerbot_key,
        "triggerbot_keymode": current_data.triggerbot_keymode,
        "triggerbot_teamcheck": current_data.triggerbot_teamcheck,
        "triggerbot_healthcheck": current_data.triggerbot_healthcheck,
        "triggerbot_wallcheck": current_data.triggerbot_wallcheck,

        "triggerbot_part": current_data.triggerbot_part, // Head , Body , All
        "triggerbot_visualise": current_data.triggerbot_visualise,
        "triggerbot_repeat": current_data.triggerbot_repeat,
        "triggerbot_visualise_color": color_convert(current_data.triggerbot_visualise_color),
        "triggerbot_multipoints": current_data.triggerbot_multipoints,
        "triggerbot_reactiontime": current_data.triggerbot_reactiontime,

        "spread": current_data.spread,
        "spread_visualise": current_data.spread_visualise,
        "spread_visualise_color": color_convert(current_data.spread_visualise_color),
        "spread_hitchance": current_data.spread_hitchance,
        "spread_power": current_data.spread_power,

        "aimbot_teamcheck": current_data.aimbot_teamcheck,
        "aimbot_healthcheck": current_data.aimbot_healthcheck,
        "aimbot_wallcheck": current_data.aimbot_wallcheck,
        
        "aimbot": current_data.aimbot,
        "aimbot_key": current_data.aimbot_key,
        "aimbot_keymode": current_data.aimbot_keymode,
        "aimbot_part": current_data.aimbot_part, // Head , Body
        "aimbot_fov": current_data.aimbot_fov,
        "aimbot_focus": current_data.aimbot_focus,
        "aimbot_fov_type": current_data.aimbot_fov_type,
        "aimbot_fov_draw": current_data.aimbot_fov_draw,
        "aimbot_fov_draw_color": color_convert(current_data.aimbot_fov_draw_color),
        "aimbot_visualise": current_data.aimbot_visualise,
        "aimbot_visualise_color": color_convert(current_data.aimbot_visualise_color),
        "aimbot_smooth_x": current_data.aimbot_smooth_x,
        "aimbot_smooth_y": current_data.aimbot_smooth_y,

        "aimbot_prediction": current_data.aimbot_prediction,
        "aimbot_prediction_x": current_data.aimbot_prediction_x,
        "aimbot_prediction_y": current_data.aimbot_prediction_y,

        "aimbot_randimization": current_data.aimbot_randimization,
        "aimbot_random_power_x": current_data.aimbot_random_power_x,
        "aimbot_random_power_y": current_data.aimbot_random_power_y,

        "esp_enable": current_data.esp_enable,
        "esp_type": current_data.esp_type,
        "esp_wallcheck": current_data.esp_wallcheck,
        "esp_teamcheck": current_data.esp_teamcheck,
        "esp_color": color_convert(current_data.esp_color),
        "esp_keybind": current_data.esp_keybind,
        "esp_keybind_mode": current_data.esp_keybind_mode,
        "esp_healthcheck": current_data.esp_healthcheck,
        "esp_health": current_data.esp_health,
        "esp_health_color": color_convert(current_data.esp_health_color),
        "esp_health_bar": current_data.esp_health_bar,
        "esp_health_bar_color_top": color_convert(current_data.esp_health_bar_color_top),
        "esp_health_bar_color_bottom": color_convert(current_data.esp_health_bar_color_bottom),
        "esp_name": current_data.esp_name,
        "esp_colorbehind": color_convert(current_data.esp_colorbehind),
        "esp_name_color": color_convert(current_data.esp_name_color),
        "esp_name_type": current_data.esp_name_type,
        "esp_skeleton": current_data.esp_skeleton,
        "esp_skeleton_color": color_convert(current_data.esp_skeleton_color),
        "esp_skeleton_color_behindwall": color_convert(current_data.esp_skeleton_color_behindwall),
        "esp_distance": current_data.esp_distance,
        "esp_distance_color": color_convert(current_data.esp_distance_color),
        "esp_tracer": current_data.esp_tracer,
        "esp_tracer_color": color_convert(current_data.esp_tracer_color),
        "esp_tracer_point": current_data.esp_tracer_point,

        "field_of_view": current_data.field_of_view,
        "field_of_view_value": current_data.field_of_view_value,
        "indicator": current_data.indicator,

        "lua_script": current_data.lua_script,
        "lua_source": current_data.lua_source,

        "auto_rescan": current_data.auto_rescan,

        "fallback_fps": current_data.fallback_fps,
        "streamproof": current_data.streamproof,

        "minhealthcheck": current_data.minhealthcheck,
        "ragdollcheck": current_data.ragdollcheck,
        "ragdoll_distance": current_data.ragdoll_distance,

        "scope_fov": current_data.scope_fov,
        "aimbot_scope": current_data.aimbot_scope,
        "triggerbot_scope": current_data.triggerbot_scope,

        "watermark": current_data.watermark,

        "auto_jump": current_data.auto_jump,
        "auto_jump_key": current_data.auto_jump_key,
        "auto_jump_keymode": current_data.auto_jump_key,
    });

    dtsd
}

pub fn hex_to_color(hex: String) -> Color32 {
    egui::Color32::from_hex(&hex).unwrap()
}

pub fn read_bool(data: &serde_json::Value, t: &str , default: bool) -> bool {
    let since = data.get(t);

    if since.is_none() {
        return default;
    };

    return since.unwrap().as_bool().unwrap();
}

pub fn readf32(data: &serde_json::Value, t: &str , default: f32) -> f32 {
    let since = data.get(t);

    if since.is_none() {
        return default;
    };

    return since.unwrap().as_f64().unwrap() as f32;
}

pub fn readstring(data: &serde_json::Value, t: &str , default: &str) -> String {
    let since = data.get(t);

    if since.is_none() {
        return default.to_string();
    };

    return since.unwrap().as_str().unwrap().to_string();
}

pub fn readcolor(data: &serde_json::Value, t: &str , default: Color32) -> Color32 {
    let since = data.get(t);

    if since.is_none() {
        return default;
    };

    return hex_to_color(since.unwrap().as_str().unwrap().to_string());
}

pub fn load_from_js(config: &mut std::sync::MutexGuard<'_, SoftwareConfig>, data: &serde_json::Value) {
    // bool
    (*config).esp_enable = read_bool(data,"esp_enable",false);
    (*config).esp_wallcheck = read_bool(data,"esp_wallcheck",false);
    (*config).esp_teamcheck = read_bool(data,"esp_teamcheck",false);
    (*config).esp_healthcheck = read_bool(data,"esp_healthcheck",false);
    (*config).esp_health = read_bool(data,"esp_health",false);
    (*config).esp_health_bar = read_bool(data,"esp_health_bar",false);
    (*config).esp_name = read_bool(data,"esp_name",false);
    (*config).esp_skeleton = read_bool(data,"esp_skeleton",false);
    (*config).esp_distance = read_bool(data,"esp_distance",false);
    (*config).esp_tracer = read_bool(data,"esp_tracer",false);
    (*config).field_of_view = read_bool(data,"field_of_view",false);
    (*config).indicator = read_bool(data,"indicator",false);
    (*config).auto_rescan = read_bool(data,"auto_rescan",true);
    (*config).triggerbot_repeat = read_bool(data, "triggerbot_repeat", false);
    (*config).watermark = read_bool(data, "watermark", false);

    (*config).aimbot_randimization = read_bool(data, "aimbot_randimization", false);

    (*config).spread = read_bool(data,"spread",false);
    (*config).spread_visualise = read_bool(data,"spread_visualise",false);
    (*config).lua_script = read_bool(data,"lua_script",false);

    (*config).triggerbot = read_bool(data,"triggerbot",false);
    (*config).triggerbot_teamcheck = read_bool(data,"triggerbot_teamcheck",false);
    (*config).triggerbot_healthcheck = read_bool(data,"triggerbot_healthcheck",false);
    (*config).triggerbot_wallcheck = read_bool(data,"triggerbot_wallcheck",false);
    (*config).triggerbot_visualise = read_bool(data,"triggerbot_visualise",false);

    (*config).auto_jump = read_bool(data,"auto_jump",false);


    (*config).aimbot_prediction = read_bool(data,"aimbot_prediction",false);

    (*config).aimbot_teamcheck = read_bool(data,"aimbot_teamcheck",false);
    (*config).aimbot_healthcheck = read_bool(data,"aimbot_healthcheck",false);
    (*config).aimbot_wallcheck = read_bool(data,"aimbot_wallcheck",false);

    (*config).aimbot = read_bool(data,"aimbot",false);
    (*config).aimbot_fov_draw = read_bool(data,"aimbot_fov_draw",false);
    (*config).aimbot_visualise = read_bool(data,"aimbot_visualise",false);
    (*config).streamproof = read_bool(data,"streamproof",false);
    (*config).triggerbot_scope = read_bool(data,"triggerbot_scope",false);
    (*config).aimbot_scope = read_bool(data,"aimbot_scope",false);
    
    (*config).ragdollcheck = read_bool(data,"ragdollcheck",false);
    // number f32
    (*config).field_of_view_value = readf32(data,"field_of_view_value",70.0);
    (*config).aimbot_fov = readf32(data,"aimbot_fov",120.0);
    (*config).aimbot_smooth_x = readf32(data,"aimbot_smooth_x",5.0);
    (*config).aimbot_smooth_y = readf32(data,"aimbot_smooth_y",5.0);
    (*config).spread_hitchance = readf32(data,"spread_hitchance",90.0);
    (*config).spread_power = readf32(data,"spread_power",3.0);
    (*config).triggerbot_reactiontime = readf32(data,"triggerbot_reactiontime",100.0);
    (*config).fallback_fps = readf32(data,"fallback_fps",60.0);
    (*config).scope_fov = readf32(data,"scope_fov",60.0);
    
    (*config).aimbot_random_power_x = readf32(data,"aimbot_random_power_x",5.0);
    (*config).aimbot_random_power_y = readf32(data,"aimbot_random_power_y",5.0);

    (*config).aimbot_prediction_x = readf32(data,"aimbot_prediction_x",1.0);
    (*config).aimbot_prediction_y = readf32(data,"aimbot_prediction_y",1.0);
    (*config).triggerbot_multipoints = readf32(data,"triggerbot_multipoints",1.0);
    (*config).max_distance = readf32(data,"max_distance",1000.0);
    (*config).minhealthcheck = readf32(data,"minhealthcheck",0.0);
    (*config).ragdoll_distance = readf32(data,"ragdoll_distance",5.0);
    
    // string
    (*config).lua_source = readstring(data , "lua_source" , "-- LuaU Runtime");

    (*config).auto_jump_key = readstring(data , "auto_jump_key" , "SPACE");
    (*config).auto_jump_keymode = readstring(data , "auto_jump_keymode" , "Hold");

    (*config).aimbot_key = readstring(data , "aimbot_key" , "M1");
    (*config).aimbot_keymode = readstring(data , "aimbot_keymode" , "Hold");
    (*config).aimbot_part = readstring(data , "aimbot_part" , "Head");
    (*config).triggerbot_key = readstring(data , "triggerbot_key" , "C");
    (*config).triggerbot_keymode = readstring(data , "triggerbot_keymode" , "Hold");
    (*config).triggerbot_part = readstring(data , "triggerbot_part" , "Head");
    (*config).aimbot_focus = readstring(data, "aimbot_focus", "Default");

    (*config).aimbot_fov_type = readstring(data, "aimbot_fov_type", "Static");
    (*config).esp_type = readstring(data , "esp_type" , "Corner");
    (*config).esp_name_type = readstring(data , "esp_name_type" , "Name");
    (*config).esp_tracer_point = readstring(data , "esp_tracer_point" , "Bottom");
    (*config).esp_keybind = readstring(data , "esp_keybind" , "V");
    (*config).esp_keybind_mode = readstring(data , "esp_keybind_mode" , "Always-On");
    // color
    (*config).aimbot_fov_draw_color = readcolor(data , "aimbot_fov_draw_color" , Color32::WHITE);
    (*config).aimbot_visualise_color = readcolor(data , "aimbot_visualise_color" , Color32::RED);
    (*config).triggerbot_visualise_color = readcolor(data , "triggerbot_visualise_color" , Color32::RED);
    (*config).spread_visualise_color = readcolor(data , "spread_visualise_color" , Color32::BLACK);

    (*config).esp_color = readcolor(data , "esp_color" , Color32::WHITE);
    (*config).esp_colorbehind = readcolor(data , "esp_colorbehind" , Color32::RED);
    (*config).esp_health_color = readcolor(data , "esp_health_color" , Color32::YELLOW);
    (*config).esp_health_bar_color_top = readcolor(data , "esp_health_bar_color_top" , Color32::RED);
    (*config).esp_health_bar_color_bottom = readcolor(data , "esp_health_bar_color_bottom" , Color32::GREEN);
    (*config).esp_name_color = readcolor(data , "esp_name_color" , Color32::WHITE);
    (*config).esp_skeleton_color = readcolor(data , "esp_skeleton_color" , Color32::WHITE);
    (*config).esp_skeleton_color_behindwall = readcolor(data , "esp_skeleton_color_behindwall" , Color32::RED);
    (*config).esp_distance_color = readcolor(data , "esp_distance_color" , Color32::WHITE);
    (*config).esp_tracer_color = readcolor(data , "esp_tracer_color" , Color32::WHITE);
}

pub static CHEAT_CONFIG: LazyLock<Mutex<SoftwareConfig>> = LazyLock::new(||{
    Mutex::new(SoftwareConfig {
        tab_selection: 1,
        interface_enable: false,
        configlist: vec![],
        config_selected: "None".into(),
        config_edit: "".into(),
        force_rescan: false,
        parts_resources: 0,
        gpu_name: "UNKNOWN".into(),
        gpu_vendor: "UNKNOWN".into(),
        current_fov: 90.0,
        spread_value: 0.0,
        lua_console: false,
        lua_console_auto_clear: true,
        players_whitelist: vec![],
        player_whitelist_render: vec![],
        player_whitelist_selected: "".into(),
        player_alr_selected: "".into(),
        current_player_fov: 70.0,
        global_notify: vec![],

         spread: false,
         spread_visualise: false,
         spread_visualise_color: Color32::from_black_alpha(25),
         spread_hitchance: 90.0,
         spread_power: 3.0,

         triggerbot: false,
         triggerbot_key: "C".into(),
         triggerbot_keymode: "Hold".into(),
         triggerbot_teamcheck: false,
         triggerbot_healthcheck: false,
         triggerbot_wallcheck: false,

         triggerbot_part: "Head".into(), // Head , Body , All
         triggerbot_repeat: false,
         triggerbot_visualise: false,
         triggerbot_visualise_color: Color32::RED,
         triggerbot_multipoints: 1.0,
         triggerbot_reactiontime: 100.0,
        

         aimbot_prediction: false,
         aimbot_prediction_x: 1.0,
         aimbot_prediction_y: 1.0,

         aimbot_randimization: false,
         aimbot_random_power_x: 5.0,
         aimbot_random_power_y: 5.0,

         aimbot_teamcheck: false,
         aimbot_healthcheck: false,
         aimbot_wallcheck: false,
        
         aimbot: false,
         aimbot_key: "M1".into(),
         aimbot_keymode: "Hold".into(),
         aimbot_part: "Head".into(), // Head , Body
         aimbot_fov: 120.0,
         aimbot_focus: "Nearest Mouse".into(),
         aimbot_fov_type: "Static".into(),
         aimbot_fov_draw: false,
         aimbot_fov_draw_color: Color32::WHITE,
         aimbot_visualise: false,
         aimbot_visualise_color: Color32::WHITE,
         aimbot_smooth_x: 5.0,
         aimbot_smooth_y: 5.0,

        esp_enable: false,
        esp_type: "Box".into(),
        esp_wallcheck: false,
        esp_healthcheck: false,
        esp_teamcheck: false,
        esp_color: Color32::WHITE,
        esp_colorbehind: Color32::RED,

        esp_keybind: "V".into(),
        esp_keybind_mode: "Always-On".into(),

        esp_health: false,
        esp_health_color: Color32::BROWN,

        esp_health_bar: false,
        esp_health_bar_color_top: Color32::RED,
        esp_health_bar_color_bottom: Color32::GREEN,

        esp_name: false,
        esp_name_color: Color32::WHITE,
        esp_name_type: "Name".into(), // Name , Display Name , UserId

        esp_skeleton: false,
        esp_skeleton_color: Color32::GRAY,
        esp_skeleton_color_behindwall: Color32::BLACK,

        esp_distance: false,
        esp_distance_color: Color32::YELLOW,

        esp_tracer: false,
        esp_tracer_color: Color32::WHITE,
        esp_tracer_point: "Bottom".into(), // Bottom , Center , Top , Cursor

        field_of_view: false,
        field_of_view_value: 70.0,

        indicator: false,
        explorer: false,

        lua_script: false,
        lua_source: "-- Lua script\n--print(\"Hello, World!\")".into(),

        auto_rescan: true,
        debug_wallcheck: false,

        fallback_fps: 60.0,
        streamproof: false,
        max_distance: 1000.0,

        minhealthcheck: 0.0,
        ragdollcheck: false,
        ragdoll_distance: 0.0,

        scope_fov: 60.0,
        aimbot_scope: false,
        triggerbot_scope: false,
        watermark: false,

        auto_jump: false,
        auto_jump_key: "SPACE".into(),
        auto_jump_keymode: "Hold".into(),
    })
});