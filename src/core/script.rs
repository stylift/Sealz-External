use mlua::{ FromLua, Function, Lua, MetaMethod, MultiValue, Number, ObjectLike, Result, Table, UserData, UserDataFields, UserDataMethods, UserDataRef, Value::{self, Nil}};
use egui::{Pos2 , Align2 ,Color32,Stroke};
use serde_json::value;
use std::sync::{Arc,Mutex};
use crate::core::{input , offset , memory , userdata , roblox};

pub struct LuaVM {
    pub runtime: Lua,
    pub output: Arc<std::sync::Mutex<Vec<String>>>,
}

pub struct LuaVMData {
    pub memory: Arc<memory::RblxMem>,
    pub paints: Mutex<Vec<egui::Shape>>,
}

impl LuaVM {

    pub fn new(mem: Arc<memory::RblxMem>) -> Self {
        let lua_option = mlua::LuaOptions::new().catch_rust_panics(true);
        let app = Lua::new_with(mlua::StdLib::ALL, lua_option).unwrap();
        let hooking_lib = app.create_table().unwrap();
        let memory_lib = app.create_table().unwrap();
        let engine_lib = app.create_table().unwrap();
        let input_lib = app.create_table().unwrap();
        let drawing_lib = app.create_table().unwrap();
        let output_buf = Arc::new(std::sync::Mutex::new(Vec::new()));

        let output_clone = Arc::clone(&output_buf);

        userdata::register_math_types(&app).unwrap();

        app.set_app_data(LuaVMData {
            memory: mem,
            paints: Mutex::new(Vec::new()),
        });

        /*
        local runservice = Engine.FindFirstChildOfClass(Engine.game,"RunService");

local addr = Memory.read(Memory.Type.usize,runservice + 0xc0);
local result = Memory.read(Memory.Type.f64,addr + 0x8a08);
print(result == 0)
 */
        {
            let memory_types = app.create_table().unwrap();

            memory_types.set("usize", 1).unwrap();
            memory_types.set("size_t", 1).unwrap();
            memory_types.set("uintptr_t", 1).unwrap();

            memory_types.set("isize", 2).unwrap();
            memory_types.set("ptrdiff_t", 2).unwrap();
            memory_types.set("ssize_t", 2).unwrap();

            memory_types.set("u128", 3).unwrap();
            memory_types.set("__int128", 3).unwrap();

            memory_types.set("u64", 4).unwrap();
            memory_types.set("uint64_t", 4).unwrap();

            memory_types.set("u32", 5).unwrap();
            memory_types.set("uint32_t", 5).unwrap();

            memory_types.set("u16", 6).unwrap();
            memory_types.set("uint16_t", 6).unwrap();

            memory_types.set("u8", 7).unwrap();
            memory_types.set("uint8_t", 7).unwrap();

            memory_types.set("i128", 8).unwrap();
            memory_types.set("int128", 8).unwrap();

            memory_types.set("i64", 9).unwrap();
            memory_types.set("int64_t", 9).unwrap();

            memory_types.set("i32", 10).unwrap();
            memory_types.set("int32_t", 10).unwrap();

            memory_types.set("i16", 11).unwrap();
            memory_types.set("int16_t", 11).unwrap();

            memory_types.set("i8", 12).unwrap();
            memory_types.set("int8_t", 12).unwrap();

            memory_types.set("f64", 13).unwrap();
            memory_types.set("double", 13).unwrap();

            memory_types.set("f32", 14).unwrap();
            memory_types.set("float", 14).unwrap();

            memory_types.set("vector3", 15).unwrap();
            memory_types.set("vector2", 16).unwrap();
            memory_types.set("color3", 17).unwrap();

            memory_types.set("bool", 18).unwrap();
            memory_types.set("string", 19).unwrap();
            memory_lib.set("Type", memory_types).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
               
            let read = app.create_function(move |lua, (memory_type , address): (mlua::Integer , usize) | {
                let fallback = Value::Nil;

                match memory_type {
                    1 => {
                        let read = memory_service.readint(address);

                        return Ok(Value::Number(read as f64));
                    },
                    2 => {
                        let read = memory_service.process.read_mem::<isize>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    3 => {
                        let read = memory_service.process.read_mem::<u128>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    4 => {
                        let read = memory_service.process.read_mem::<u64>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    5 => {
                        let read = memory_service.process.read_mem::<u32>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    6 => {
                        let read = memory_service.process.read_mem::<u16>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    7 => {
                        let read = memory_service.process.read_mem::<u8>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    8 => {
                        let read = memory_service.process.read_mem::<i128>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    9 => {
                        let read = memory_service.process.read_mem::<i64>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    10 => {
                        let read = memory_service.process.read_mem::<i32>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    11 => {
                        let read = memory_service.process.read_mem::<i16>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    12 => {
                        let read = memory_service.process.read_mem::<i8>(address).unwrap_or(0);
                        
                        return Ok(Value::Integer(read as i64));
                    },
                    13 => {
                        let read = memory_service.process.read_mem::<f64>(address).unwrap_or(0.0);
                        
                        return Ok(Value::Number(read));
                    },
                    14 => {
                        let read = memory_service.process.read_mem::<f32>(address).unwrap_or(0.0);
                        
                        return Ok(Value::Number(read as f64));
                    },
                    15 => {
                        let read = memory_service.process.read_mem::<glam::Vec3>(address).unwrap_or(glam::Vec3::default());
                        let userdata = lua.create_userdata(
                            userdata::Vector3::new(read.x, read.y, read.z)
                        )?;

                        return Ok(Value::UserData(userdata));
                    },
                    16 => {
                        let read = memory_service.process.read_mem::<glam::Vec2>(address).unwrap_or(glam::Vec2::default());
                        let userdata = lua.create_userdata(
                            userdata::Vector2::new(read.x, read.y)
                        )?;

                        return Ok(Value::UserData(userdata));
                    },
                    17 => {
                        let read = memory_service.process.read_mem::<memory::Color3>(address).unwrap_or(memory::Color3::default());
                        let userdata = lua.create_userdata(
                            userdata::Color3::new(read.r,read.g,read.b)
                        )?;

                        return Ok(Value::UserData(userdata));
                    },
                    18 => {
                        let read = memory_service.process.read_mem::<bool>(address).unwrap_or(false);

                        return Ok(Value::Boolean(read));
                    },
                    19 => {
                        let read = memory_service.readstring(address);

                        return Ok(Value::String(lua.create_string(read).unwrap()));
                    },
                    _ => return Ok(fallback)
                }
            }).unwrap();

            memory_lib.set("read", read).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
               
            let readbyte = app.create_function(move |lua, (size , address): (usize , usize) | {
                let mut buffer = vec![0u8; size];
                if buffer.len() < 1 || buffer.len() > 4096 {
                    return Ok(Value::Nil);
                };

                if memory_service.process.read_bytes(address, buffer.as_mut_ptr(), buffer.len()) {

                    let data = String::from_utf8_lossy(&buffer).to_string();

                    return Ok(Value::String(lua.create_string(data).unwrap()));
                }

                Ok(Value::Nil)
            }).unwrap();

            memory_lib.set("readbyte", readbyte).unwrap();
        }

        {
            let meta = app.create_table().unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            
            meta.set("__index", app.create_function(move |lua,(s,i,v): (Value,Value,Value)|{
                if i.is_string() == true {
                    let key = i.as_string().unwrap();

                    match key.to_str().unwrap().trim() {
                        "game" | "DataModel" => {
                            return Ok(Value::Integer(memory_service.get_datamodel() as i64));
                        },
                        "workspace" | "Workspace" => {
                            return Ok(Value::Integer(memory_service.get_workspace() as i64));
                        },
                        "LocalPlayer" | "Local" | "Client" => {
                            return Ok(Value::Integer(memory_service.get_localplayer() as i64));
                        },
                        _ => return Ok(Value::Nil)
                    }
                };

                Ok(Value::Nil)
            }).unwrap()).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            
            let read_position = app.create_function(move |lua,(instance): (Value)|{
                if instance.is_integer() {
                    let addres = instance.as_integer().unwrap_or(0) as usize;

                    if addres > 0 {
                        let class = memory_service.getclass(addres);

                        match class.as_str() {
                            "Part" | "MeshPart" | "UnionOperation" => {
                                let primitive = memory_service.readuint(addres + offset::BASEPART::PRIMITIVE);
                                let pos = memory_service.process.read_mem::<glam::Vec3>(
                                    primitive + offset::PRIMITIVE::POSITION
                                ).unwrap_or(
                                    glam::Vec3::default()
                                );

                                let udata = lua.create_userdata(userdata::Vector3::new(pos.x, pos.y, pos.z)).unwrap();

                                return Ok(Value::UserData(udata));
                            },
                            "Camera" => {
                                let pos = memory_service.process.read_mem::<glam::Vec3>(addres + offset::CAMERA::POSITION).unwrap_or(glam::Vec3::default());
                                
                                let udata = lua.create_userdata(userdata::Vector3::new(pos.x, pos.y, pos.z)).unwrap();

                                return Ok(Value::UserData(udata));
                            },
                            "Frame" | "TextLabel" | "ViewportFrame" | "VideoFrame" | "ScrollingFrame" | "ImageLabel" | "TextButton" | "ImageButton" => {
                                let pos = memory_service.process.read_mem::<glam::Vec2>(
                                    addres + offset::GUIBASE2D::ABSOLUTEPOSITION
                                ).unwrap_or(
                                    glam::Vec2::default()
                                );

                                let udata = lua.create_userdata(userdata::Vector2::new(pos.x, pos.y)).unwrap();

                                return Ok(Value::UserData(udata));
                            },
                            _ => return Ok(Value::Nil)
                        }
                    };
                };

                Ok(Value::Nil)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            
            let read_rotation = app.create_function(move |lua,(instance): (Value)|{
                if instance.is_integer() {
                    let addres = instance.as_integer().unwrap_or(0) as usize;

                    if addres > 0 {
                        let class = memory_service.getclass(addres);

                        match class.as_str() {
                            "Part" | "MeshPart" | "UnionOperation" => {
                                let primitive = memory_service.readuint(addres + offset::BASEPART::PRIMITIVE);
                                let pos = memory_service.process.read_mem::<glam::Mat3>(primitive + offset::PRIMITIVE::ROTATION).unwrap_or(glam::Mat3::default()).transpose();

                                let data = lua.create_userdata(userdata::CFrame::from_components(&[
                                    0.0,0.0,0.0,
                                    pos.x_axis.x,pos.x_axis.y,pos.x_axis.z,
                                    pos.y_axis.x,pos.y_axis.y,pos.y_axis.z,
                                    pos.z_axis.x,pos.z_axis.y,pos.z_axis.z
                                ])).unwrap();

                                return Ok(Value::UserData(data));
                            },
                            "Camera" => {
                                let pos = memory_service.process.read_mem::<glam::Mat3>(addres + offset::CAMERA::ROTATION).unwrap_or(glam::Mat3::default()).transpose();

                                let data = lua.create_userdata(userdata::CFrame::from_components(&[
                                    0.0,0.0,0.0,
                                    pos.x_axis.x,pos.x_axis.y,pos.x_axis.z,
                                    pos.y_axis.x,pos.y_axis.y,pos.y_axis.z,
                                    pos.z_axis.x,pos.z_axis.y,pos.z_axis.z
                                ])).unwrap();

                                return Ok(Value::UserData(data));
                            },
                            "Frame" | "TextLabel" | "ViewportFrame" | "VideoFrame" | "ScrollingFrame" | "ImageLabel" | "TextButton" | "ImageButton" => {
                                let pos = memory_service.process.read_mem::<f32>(
                                    addres + offset::GUIBASE2D::ABSOLUTEROTATION
                                ).unwrap_or(
                                    0.0
                                );

                                return Ok(Value::Number(pos as f64));
                            },
                            _ => return Ok(Value::Nil)
                        }
                    };
                };

                Ok(Value::Nil)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            
            let read_cframe = app.create_function(move |lua,(instance): (Value)|{
                if instance.is_integer() {
                    let addres = instance.as_integer().unwrap_or(0) as usize;

                    if addres > 0 {
                        let class = memory_service.getclass(addres);

                        match class.as_str() {
                            "Part" | "MeshPart" | "UnionOperation" => {
                                let primitive = memory_service.readuint(addres + offset::BASEPART::PRIMITIVE);
                                let pos = memory_service.process.read_mem::<glam::Mat3>(primitive + offset::PRIMITIVE::ROTATION).unwrap_or(glam::Mat3::default()).transpose();
                                let rd = memory_service.process.read_mem::<glam::Vec3>(primitive + offset::PRIMITIVE::POSITION).unwrap_or(glam::Vec3::default());

                                let data = lua.create_userdata(userdata::CFrame::from_components(&[
                                    rd.x,rd.y,rd.z,
                                    pos.x_axis.x,pos.x_axis.y,pos.x_axis.z,
                                    pos.y_axis.x,pos.y_axis.y,pos.y_axis.z,
                                    pos.z_axis.x,pos.z_axis.y,pos.z_axis.z
                                ])).unwrap();

                                return Ok(Value::UserData(data));
                            },
                            "Camera" => {
                                let pos = memory_service.process.read_mem::<glam::Mat3>(addres + offset::CAMERA::ROTATION).unwrap_or(glam::Mat3::default()).transpose();
                                let campos = memory_service.process.read_mem::<glam::Vec3>(addres + offset::CAMERA::POSITION).unwrap_or(glam::Vec3::default());
                                
                                let data = lua.create_userdata(userdata::CFrame::from_components(&[
                                    campos.x,campos.y,campos.z,
                                    pos.x_axis.x,pos.x_axis.y,pos.x_axis.z,
                                    pos.y_axis.x,pos.y_axis.y,pos.y_axis.z,
                                    pos.z_axis.x,pos.z_axis.y,pos.z_axis.z
                                ])).unwrap();

                                return Ok(Value::UserData(data));
                            },
                            _ => return Ok(Value::Nil)
                        }
                    };
                };

                Ok(Value::Nil)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let findfirstchild = app.create_function(move |lua,(instance , target): (Value , Value)|{
                if instance.is_integer() && target.is_string() {
                    let addres = instance.as_integer().unwrap_or(0) as usize;

                    if addres > 0 {
                        let targetname = target.as_string().unwrap();

                        let secret = memory_service.find(addres, targetname.to_string_lossy());

                        if secret > 0 {
                            return Ok(Value::Integer(secret as i64));
                        }
                    };
                };

                Ok(Value::Nil)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let findfirstchildofclass = app.create_function(move |lua,(instance , target): (Value , Value)|{
                if instance.is_integer() && target.is_string() {
                    let addres = instance.as_integer().unwrap_or(0) as usize;

                    if addres > 0 {
                        let targetname = target.as_string().unwrap();

                        let secret = memory_service.findclass(addres, targetname.to_string_lossy());

                        if secret > 0 {
                            return Ok(Value::Integer(secret as i64));
                        }
                    };
                };

                Ok(Value::Nil)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            
            let read_size = app.create_function(move |lua,(instance): (Value)|{
                if instance.is_integer() {
                    let addres = instance.as_integer().unwrap_or(0) as usize;

                    if addres > 0 {
                        let class = memory_service.getclass(addres);

                        match class.as_str() {
                            "Part" | "MeshPart" | "UnionOperation" => {
                                let primitive = memory_service.readuint(addres + offset::BASEPART::PRIMITIVE);
                                let pos = memory_service.process.read_mem::<glam::Vec3>(
                                    primitive + offset::PRIMITIVE::SIZE
                                ).unwrap_or(
                                    glam::Vec3::default()
                                );

                                let udata = lua.create_userdata(userdata::Vector3::new(pos.x, pos.y, pos.z)).unwrap();

                                return Ok(Value::UserData(udata));
                            },
                            "Frame" | "TextLabel" | "ViewportFrame" | "VideoFrame" | "ScrollingFrame" | "ImageLabel" | "TextButton" | "ImageButton" => {
                                let pos = memory_service.process.read_mem::<glam::Vec2>(
                                    addres + offset::GUIBASE2D::ABSOLUTESIZE
                                ).unwrap_or(
                                    glam::Vec2::default()
                                );

                                let vec2d = lua.create_userdata(userdata::Vector2::new(pos.x, pos.y)).unwrap();

                                return Ok(Value::UserData(vec2d));
                            },
                            _ => return Ok(Value::Nil)
                        }
                    };
                };

                Ok(Value::Nil)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);

            let read_color3 = app.create_function(move |lua,(instance): (Value)|{
                if instance.is_integer() {
                    let addres = instance.as_integer().unwrap_or(0) as usize;

                    if addres > 0 {
                        let class = memory_service.getclass(addres);

                        match class.as_str() {
                            "Part" | "MeshPart" | "UnionOperation" => {
                                let primitive = memory_service.process.read_mem::<memory::Color3> (addres + offset::BASEPART::COLOR3).unwrap_or(memory::Color3::default());
                                
                                let udata = lua.create_userdata(userdata::Color3::new(primitive.r, primitive.g, primitive.b))?;

                                return Ok((Value::UserData(udata) , Value::Nil));
                            },
                            "Frame" | "ViewportFrame" | "VideoFrame" | "ScrollingFrame" | "ImageLabel" | "ImageButton" => {
                                let pos = memory_service.process.read_mem::<memory::Color3>(
                                    addres + offset::GUIOBJECT::BACKGROUNDCOLOR3
                                ).unwrap_or(
                                    memory::Color3::default()
                                );

                                let udata = lua.create_userdata(userdata::Color3::new(pos.r, pos.g, pos.b))?;

                                return Ok((Value::UserData(udata) , Value::Nil));
                            },
                            "TextLabel" | "TextButton" => {
                                let pos = memory_service.process.read_mem::<memory::Color3>(
                                    addres + offset::GUIOBJECT::TEXTCOLOR3
                                ).unwrap_or(
                                    memory::Color3::default()
                                );

                                let background = memory_service.process.read_mem::<memory::Color3>(
                                    addres + offset::GUIOBJECT::BACKGROUNDCOLOR3
                                ).unwrap_or(
                                    memory::Color3::default()
                                );

                                let udata = lua.create_userdata(userdata::Color3::new(pos.r, pos.g, pos.b))?;
                                let vds = lua.create_userdata(userdata::Color3::new(background.r, background.g,background.b))?;

                                return Ok((Value::UserData(udata) , Value::UserData(vds)));
                            }
                            _ => return Ok((Value::Nil , Value::Nil))
                        }
                    };
                };

                Ok((Value::Nil , Value::Nil))
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            
            let worldviewport = app.create_function(move |lua,
                target: mlua::Value
            | {
                let target = match target {
                    mlua::Value::UserData(v) => {
                        v.borrow::<userdata::Vector3>()?
                    }
                    _ => return Err(mlua::Error::runtime(
                        "WorldToViewport: Target must be Vector3"
                    )),
                };

                let clientx: f32 = lua.globals().get("ROBLOX_SCREEN_X")?;
                let clienty: f32 = lua.globals().get("ROBLOX_SCREEN_Y")?;
                let currentvec = *target;

                let vec3 = glam::vec3(currentvec.x, currentvec.y, currentvec.z);

                let (result , screen) = memory_service.worldtoviewport(vec3, clientx, clienty);

                Ok((
                    lua.create_userdata(
                        userdata::Vector2::new(result.x, result.y)
                    )?,
                    screen
                ))
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let getchilds = app.create_function(move |lua,
                target: usize
            | {
                let list = memory_service.getchildren(target);
                let table = lua.create_table()?;

                for i in list {
                    table.push(i)?;
                };

                Ok(table)
            }).unwrap();


            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let getname = app.create_function(move |lua,
                target: usize
            | {
                let list = memory_service.getname(target);
                Ok(lua.create_string(list)?)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let getclass = app.create_function(move |lua,
                target: usize
            | {
                let list = memory_service.getclass(target);
                Ok(lua.create_string(list)?)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let getcharacter = app.create_function(move |lua,
                target: usize
            | {
                let list = memory_service.getcharacter(target);
                Ok(list)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let gethealth = app.create_function(move |lua,
                target: usize
            | {
                let list = memory_service.gethealth(target);
                Ok((list.0,list.1))
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let getparent = app.create_function(move |lua,
                target: usize
            | {
                let list = memory_service.process.read_mem::<usize>(target + offset::INSTANCE::PARENT).unwrap_or(0);
                Ok(list)
            }).unwrap();

            let memory_service = Arc::clone(&app.app_data_ref::<LuaVMData>().ok_or_else(|| mlua::Error::external("Memory VM Error")).unwrap().memory);
            let isvisible = app.create_function(move |lua,
                target: usize
            | {
                let list = memory_service.readbool(target + offset::GUIOBJECT::VISIBLE);
                Ok(list)
            }).unwrap();

            engine_lib.set("Character", getcharacter).unwrap();
            engine_lib.set("Health", gethealth).unwrap();

            engine_lib.set("Parent", getparent).unwrap();
            engine_lib.set("IsVisible", isvisible).unwrap();

            engine_lib.set("Position", read_position).unwrap();
            engine_lib.set("Rotation", read_rotation).unwrap();
            engine_lib.set("Color", read_color3).unwrap();
            engine_lib.set("CFrame", read_cframe).unwrap();
            engine_lib.set("Size", read_size).unwrap();

            engine_lib.set("Find", findfirstchild.clone()).unwrap();
            engine_lib.set("FindClass", findfirstchildofclass.clone()).unwrap();

            engine_lib.set("FindFirstChild", findfirstchild).unwrap();
            engine_lib.set("FindFirstChildOfClass", findfirstchildofclass).unwrap();
            engine_lib.set("WorldToViewport", worldviewport).unwrap();
            engine_lib.set("List", getchilds.clone()).unwrap();
            engine_lib.set("Children", getchilds).unwrap();
            engine_lib.set("Name", getname).unwrap();
            engine_lib.set("Class", getclass).unwrap();
            
            engine_lib.set_metatable(Some(meta)).unwrap();
        }

        let print_fn = app.create_function(move |_, args: MultiValue| {
            let mut ve: Vec<String> = Vec::new();

            for v in args.iter() {
                let str = v.to_string()?;

                ve.push(std::format!("{} ",str.to_owned()));
            }
            
            ve.push("\n".to_string());

            output_clone.lock().unwrap().push(ve.concat());
            Ok(())
        }).unwrap();

        app.globals().set("drawingcache", 
            app.create_table().unwrap()
        ).unwrap();
        {
            let text = app.create_function(
                move |_lua,
                    (text, size, position,color, center): (
                        mlua::Value,
                        mlua::Value,
                        mlua::Value,
                        mlua::Value,
                        mlua::Value,
                    )| {

                    let text = match text {
                        mlua::Value::String(v) => v.to_string_lossy(),
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Text: text must be a string (arg: 1)"
                        )),
                    };

                    let size = match size {
                        mlua::Value::Integer(v) => v as f64,
                        mlua::Value::Number(v) => v,
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Text: size must be a number (arg: 2)"
                        )),
                    };

                    let position = match position {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Text: position must be a Vector2 (arg: 3)"
                        )),
                    };

                    let color = match color {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Color3>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Text: color must be a Color3 (arg: 3)"
                        )),
                    };

                    let text = text.to_string();
                    let size = size as f32;
                    let position = position;
                    let color = color;

                    let center = match center {
                        mlua::Value::Nil => false,
                        mlua::Value::Boolean(value) => value,
                        _ => {
                            return Err(mlua::Error::external(
                                "center must be a boolean or nil  (arg: 4)",
                            ));
                        }
                    };

                    let metadata = _lua.create_table()?;

                    metadata.set("Type", 
                        _lua.create_string("Text")?
                    )?;

                    metadata.set("Text", 
                        _lua.create_string(text)?
                    )?;

                    metadata.set("Size", 
                        size
                    )?;

                    metadata.set("Center", 
                        center
                    )?;

                    metadata.set("Position", 
                        position.clone()
                    )?;

                    metadata.set("Color", 
                        color.clone()
                    )?;

                    let drawingcache: mlua::Table = _lua.globals().get("drawingcache")?;

                    drawingcache.raw_set(
                        drawingcache.raw_len() + 1,
                        metadata
                    )?;

                    Ok(())
                },
            ).unwrap();

            /*
                Drawing.Text("Say hi to sealz" , 14,Vector2.new(200,200) , Color3.new(1,1,1) , false);
            */

            /*
                local players = Engine.List(
                    Engine.FindFirstChildOfClass(Engine.game , "Players")
                );

                for i,v in next , players do
                    let character = Memory.read(Memory.usize , v + 0x290);

                    if character > 0 then
                        local humanoidrootpart = Engine.FindFirstChild(character , "HumanoidRootPart");

                        if humanoidrootpart then
                            local Position = Engine.Position(humanoidrootpart);
                            local Screen , Visible = Engine.WorldToViewport(Position);

                            if Visible then
                                Drawing.Text("Player" , 14, Screen , Color3.new(1,1,1) , true);
                            end;
                        end;
                    end
                end;
             */
            drawing_lib.set("Text", text).unwrap();

            let line = app.create_function(
                move |_lua,
                    (
                        from,
                        to,
                        thickness,
                        color,
                    ): (
                        mlua::Value,//mlua::UserDataRef<userdata::Vector2>,
                        mlua::Value, //UserDataRef<userdata::Vector2>,
                        mlua::Value,//Number,
                        mlua::Value//UserDataRef<userdata::Color3>,
                    )| {
                    
                    let color = match color {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Color3>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Line: Color must be Color3 (arg: 4)"
                        )),
                    };

                    let thickness = match thickness {
                        mlua::Value::Integer(v) => v as f64,
                        mlua::Value::Number(v) => v,
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Line: Thickness must be number (arg: 3)"
                        )),
                    };

                    let to = match to {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Line: To must be Vector2 (arg: 2)"
                        )),
                    };

                    let from = match from {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Line: From must be Vector2 (arg: 1)"
                        )),
                    };

                    let metadata = _lua.create_table()?;

                    metadata.set("Type", 
                        _lua.create_string("Line")?
                    )?;

                    metadata.set("From", 
                        from.clone()
                    )?;

                    metadata.set("To", 
                        to.clone()
                    )?;

                    metadata.set("Thickness", 
                        thickness
                    )?;

                    metadata.set("Color", 
                        color.clone()
                    )?;

                    let drawingcache: mlua::Table = _lua.globals().get("drawingcache")?;

                    drawingcache.raw_set(
                        drawingcache.raw_len() + 1,
                        metadata
                    )?;

                    Ok(())
                },
            ).unwrap();

            /*
                Drawing.Line(Vector2.new(100,100),Vector2.new(700,700),1.0,Color3.new(1,1,1));
             */

            drawing_lib.set("Line", line).unwrap();

            let circle = app.create_function(
                move |_lua,
                    (
                        radius,
                        position,
                        thickness,
                        color,
                        filled
                    ): (
                        mlua::Value,//Number,
                        mlua::Value,//UserDataRef<userdata::Vector2>,
                        mlua::Value,//Number,
                        mlua::Value,//UserDataRef<userdata::Color3>,
                        mlua::Value
                    )| {

                    let color = match color {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Color3>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Circle: Color must be Color3 (arg: 4)"
                        )),
                    };

                    let thickness = match thickness {
                        mlua::Value::Integer(v) => v as f64,
                        mlua::Value::Number(v) => v,
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Circle: Thickness must be number (arg: 3)"
                        )),
                    };

                    let radius = match radius {
                        mlua::Value::Integer(v) => v as f64,
                        mlua::Value::Number(v) => v,
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Circle: Radius must be a number (arg: 1)"
                        )),
                    };

                    let position = match position {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Circle: position must be a Vector2 (arg: 2)"
                        )),
                    };

                    let filled = match filled {
                        mlua::Value::Nil => false,
                        mlua::Value::Boolean(value) => value,
                        _ => {
                            return Err(mlua::Error::external(
                                "Drawing.Circle: center must be a boolean or nil (arg: 5)",
                            ));
                        }
                    };

                    let metadata = _lua.create_table()?;

                    metadata.set("Type", 
                        _lua.create_string("Circle")?
                    )?;

                    metadata.set("Radius", 
                        radius
                    )?;

                    metadata.set("Position", 
                        position.clone()
                    )?;

                    metadata.set("Thickness", 
                        thickness
                    )?;

                    metadata.set("Color", 
                        color.clone()
                    )?;

                    metadata.set("Filled", 
                        filled
                    )?;

                    let drawingcache: mlua::Table = _lua.globals().get("drawingcache")?;

                    drawingcache.raw_set(
                        drawingcache.raw_len() + 1,
                        metadata
                    )?;

                    Ok(())
                },
            ).unwrap();

            /*
                Drawing.Circle(100,Vector2.new(300,300),1,Color3.new(1,1,1),false);
            */

            drawing_lib.set("Circle", circle).unwrap();

            let square = app.create_function(
                move |_lua,
                    (
                        size,
                        position,
                        thickness,
                        color,
                        filled
                    ): (
                        mlua::Value,//UserDataRef<userdata::Vector2>,
                        mlua::Value,//UserDataRef<userdata::Vector2>,
                        mlua::Value,//Number,
                        mlua::Value,//UserDataRef<userdata::Color3>,
                        mlua::Value
                    )| {

                    let color = match color {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Color3>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Square: Color must be Color3 (arg: 4)"
                        )),
                    };

                    let thickness = match thickness {
                        mlua::Value::Integer(v) => v as f64,
                        mlua::Value::Number(v) => v,
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Square: Thickness must be number (arg: 3)"
                        )),
                    };

                    let size = match size {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Square: size must be a Vector2 (arg: 1)"
                        )),
                    };

                    let position = match position {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Square: position must be a Vector2 (arg: 2)"
                        )),
                    };

                    let filled = match filled {
                        mlua::Value::Nil => false,
                        mlua::Value::Boolean(value) => value,
                        _ => {
                            return Err(mlua::Error::external(
                                "Drawing.Square: Filled must be a boolean or nil (arg: 5)",
                            ));
                        }
                    };

                    let metadata = _lua.create_table()?;

                    metadata.set("Type", 
                        _lua.create_string("Square")?
                    )?;

                    metadata.set("Size", 
                        size.clone()
                    )?;

                    metadata.set("Position", 
                        position.clone()
                    )?;

                    metadata.set("Thickness", 
                        thickness
                    )?;

                    metadata.set("Color", 
                        color.clone()
                    )?;

                    metadata.set("Filled", 
                        filled
                    )?;

                    let drawingcache: mlua::Table = _lua.globals().get("drawingcache")?;

                    drawingcache.raw_set(
                        drawingcache.raw_len() + 1,
                        metadata
                    )?;

                    Ok(())
                },
            ).unwrap();

             /*
                Drawing.Square(Vector2.new(100,100),Vector2.new(300,300),1,Color3.new(1,0,0),false);
            */

            drawing_lib.set("Square", square).unwrap();

            let quad = app.create_function(
                move |_lua,
                    (
                        a,
                        b,
                        d,
                        c,
                        thickness,
                        color,
                        filled
                    ): (
                        mlua::Value,//UserDataRef<userdata::Vector2>,
                        mlua::Value,//UserDataRef<userdata::Vector2>,
                        mlua::Value,//UserDataRef<userdata::Vector2>,
                        mlua::Value,//UserDataRef<userdata::Vector2>,
                        mlua::Value,//Number,
                        mlua::Value,//UserDataRef<userdata::Color3>,
                        mlua::Value
                    )| {

                    let color = match color {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Color3>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Quad: Color must be Color3 (arg: 6)"
                        )),
                    };

                    let thickness = match thickness {
                        mlua::Value::Integer(v) => v as f64,
                        mlua::Value::Number(v) => v,
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Quad: Thickness must be number (arg: 5)"
                        )),
                    };

                    let a: UserDataRef<userdata::Vector2> = match a {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Quad: A must be a Vector2 (arg: 1)"
                        )),
                    };

                    let b: UserDataRef<userdata::Vector2> = match b {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Quad: B must be a Vector2 (arg: 2)"
                        )),
                    };

                    let c: UserDataRef<userdata::Vector2> = match c {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Quad: C must be a Vector2 (arg: 3)"
                        )),
                    };

                    let d: UserDataRef<userdata::Vector2> = match d {
                        mlua::Value::UserData(v) => {
                            v.borrow::<userdata::Vector2>()?
                        }
                        _ => return Err(mlua::Error::runtime(
                            "Drawing.Quad: D must be a Vector2 (arg: 4)"
                        )),
                    };

                    let filled = match filled {
                        mlua::Value::Nil => false,
                        mlua::Value::Boolean(value) => value,
                        _ => {
                            return Err(mlua::Error::external(
                                "Drawing.Quad Filled must be a boolean or nil (arg: 7)",
                            ));
                        }
                    };

                    let metadata = _lua.create_table()?;

                    metadata.set("Type", 
                        _lua.create_string("Quad")?
                    )?;

                    metadata.set("A", 
                        a.clone()
                    )?;

                    metadata.set("B", 
                        b.clone()
                    )?;

                    metadata.set("C", 
                        c.clone()
                    )?;

                    metadata.set("D", 
                        d.clone()
                    )?;

                    metadata.set("Thickness", 
                        thickness
                    )?;

                    metadata.set("Color", 
                        color.clone()
                    )?;

                    metadata.set("Filled", 
                        filled
                    )?;

                    let drawingcache: mlua::Table = _lua.globals().get("drawingcache")?;

                    drawingcache.raw_set(
                        drawingcache.raw_len() + 1,
                        metadata
                    )?;

                    Ok(())
                },
            ).unwrap();

            /*
            Drawing.Quad(
                Vector2.new(700,100),
                Vector2.new(600,100),
                Vector2.new(650,350),
                Vector2.new(800,250),
                1,
                Color3.new(1,1,0),
                false
            ); */

            /*
            Drawing.Square(Vector2.new(100,100),Vector2.new(300,300),1,Color3.new(1,0,0),false);
            
            Drawing.Circle(100,Vector2.new(300,300),1,Color3.new(1,1,1),false);
            
            Drawing.Line(Vector2.new(100,100),Vector2.new(700,700),1.0,Color3.new(1,1,1));
             
            Drawing.Text("Say hi to sealz" , 14,Vector2.new(200,200) , Color3.new(1,1,1) , false);
            
            Drawing.Quad(
                Vector2.new(700,100),
                Vector2.new(600,100),
                Vector2.new(650,350),
                Vector2.new(800,250),
                1,
                Color3.new(1,1,0),
                false
            ); */

            drawing_lib.set("Quad", quad).unwrap();

        }

        {
            let mouse_type = app.create_table().unwrap();

            mouse_type.set("M1", 1).unwrap();
            mouse_type.set("M2", 2).unwrap();
            mouse_type.set("M3", 3).unwrap();
            mouse_type.set("M4", 4).unwrap();
            mouse_type.set("M5", 5).unwrap();

            let is_mouse_down = app.create_function(move |lua,(mouse): (mlua::Integer)| {
                match mouse {
                    1 => {
                        return Ok(input::is_mouse_pressed(input::MouseButton::M1));
                    },
                    2 => {
                        return Ok(input::is_mouse_pressed(input::MouseButton::M2));
                    },
                    3 => {
                        return Ok(input::is_mouse_pressed(input::MouseButton::M3));
                    },
                    4 => {
                        return Ok(input::is_mouse_pressed(input::MouseButton::M4));
                    },
                    5 => {
                        return Ok(input::is_mouse_pressed(input::MouseButton::M5));
                    },
                    _=> return Ok(false)
                };
            }).unwrap();

            input_lib.set("Mouse", mouse_type).unwrap();

            input_lib.set("IsMouseDown", is_mouse_down).unwrap();

            let mouse_press = app.create_function(move |lua,(mouse): (mlua::Integer)| {
                match mouse {
                    1 => {
                        input::set_mouse_down(input::MouseButton::M1);

                        return Ok(true);
                    },
                    2 => {
                        input::set_mouse_down(input::MouseButton::M2);
                        
                        return Ok(true);
                    },
                    3 => {
                        input::set_mouse_down(input::MouseButton::M3);
                        
                        return Ok(true);
                    },
                    4 => {
                        input::set_mouse_down(input::MouseButton::M4);
                        
                        return Ok(true);
                    },
                    5 => {
                        input::set_mouse_down(input::MouseButton::M5);
                        
                        return Ok(true);
                    },
                    _=> return Ok(false)
                };
            }).unwrap();    

            let mouse_release = app.create_function(move |lua,(mouse): (mlua::Integer)| {
                match mouse {
                    1 => {
                        input::set_mouse_up(input::MouseButton::M1);

                        return Ok(true);
                    },
                    2 => {
                        input::set_mouse_up(input::MouseButton::M2);
                        
                        return Ok(true);
                    },
                    3 => {
                        input::set_mouse_up(input::MouseButton::M3);
                        
                        return Ok(true);
                    },
                    4 => {
                        input::set_mouse_up(input::MouseButton::M4);
                        
                        return Ok(true);
                    },
                    5 => {
                        input::set_mouse_up(input::MouseButton::M5);
                        
                        return Ok(true);
                    },
                    _=> return Ok(false)
                };
            }).unwrap();

            /*
                Input.MouseDown(1)
                Input.MouseUp(1)
            */

            let mouse_position = app.create_function(move |lua,()| {
                let x_env: f32 = lua.globals().get("MOUSE_X")?;
                let y_env: f32 = lua.globals().get("MOUSE_Y")?;
                let code = userdata::Vector2::new(x_env,y_env);
                let udata = lua.create_userdata(code);
                Ok(udata)
            }).unwrap();

            let mouse_aim = app.create_function(move |lua,(target , smooth): (mlua::Value , mlua::Value)| {
                let target: UserDataRef<userdata::Vector2> = match target {
                    mlua::Value::UserData(v) => {
                        v.borrow::<userdata::Vector2>()?
                    }
                    _ => return Err(mlua::Error::runtime(
                        "Input.MouseAim: Target must be Vector2"
                    )),
                };

                let smooth = match smooth {
                    mlua::Value::Integer(v) => v as f64,
                    mlua::Value::Number(v) => v,
                    _ => 5.0
                };

                let x_env: f32 = lua.globals().get("MOUSE_X")?;
                let y_env: f32 = lua.globals().get("MOUSE_Y")?;
                let code = userdata::Vector2::new(x_env,y_env);
                
                let directx = (target.x - code.x.round()) / smooth as f32;
                let directy = (target.y - code.y.round()) / smooth as f32;

                input::move_mouse_rel(directx as f64, directy as f64);
                Ok(())
            }).unwrap();

            input_lib.set("MouseDown", mouse_press).unwrap();
            input_lib.set("MouseUp", mouse_release).unwrap();
            input_lib.set("MousePosition", mouse_position).unwrap();

            input_lib.set("MouseAim", mouse_aim).unwrap();

            let iskeydown = app.create_function(move |lua,(key): (mlua::String)| {
                let resolve = input::string_to_vk(&key.to_string_lossy().as_str());

                if !resolve.is_none() {
                    let result = input::is_key_pressed(resolve.unwrap());

                    return Ok(result);
                }
                Ok(false)
            }).unwrap();

            let keyenum = app.create_table().unwrap();
            let key_enum = [
                "M1",
                "M2",
                "M3",
                "M4",
                "M5",
                "BACKSPACE",
                "TAB",
                "ENTER",
                "SHIFT",
                "CTRL",
                "ALT",
                "PAUSE",
                "CAPSLOCK",
                "ESP",
                "SPACE",
                "PAGEUP",
                "PAGEDOWN",
                "END",
                "HOME",
                "LEFT",
                "UP",
                "RIGHT",
                "DOWN",
                "PRINTSCREEN",
                "INSERT",
                "DELETE",
                "LWIN",
                "RWIN",
                "APPS",
                "SLEEP",
                "NUMPADMULTIPLY",
                "NUMPADADD",
                "NUMPADSEPARATOR",
                "NUMPADSUBTRACT",
                "NUMPADDECIMAL",
                "NUMPADDIVIDE",

                "NUMLOCK",
                "SCROLLLOCK",
                
                "LSHIFT",
                "RSHIFT",
                "LCTRL",
                "RCTRL",
                "LALT",
                "RALT",

                "BROWSERBACK",
                "BROWSERFORWARD",
                "BROWSERREFRESH",
                "BROWSERSTOP",
                "BROWSERSEARCH",
                "BROWSERFAVORITES",
                "BROWSERHOME",
                "VOLUMEMUTE",
                "VOLUMEDOWN",
                "VOLUMEUP",
                "MEDIANEXT",
                "MEDIAPREV",
                "MEDIASTOP",
                "MEDIAPLAYPAUSE",

                "SEMICOLON",
                "EQUALS",
                "COMMA",
                "MINUS",
                "PERIOD",
                "SLASH",
                "GRAVE",
                "LBRACKET",
                "BACKSLASH",
                "RBRACKET",
                "QUOTE",
                "OEM102",
                
                "Q",
                "W",
                "E",
                "R",
                "T",
                "Y",
                "U",
                "I",
                "O",
                "P",
                "A",
                "S","D",
                "F","G","H","J","K","K","L","Z","X","C","V","B","N","M",

                "0","1","2","3","4","5","6","7","8","9"
            ];

            for k in key_enum {
                keyenum.set(k, app.create_string(k.clone()).unwrap()).unwrap();
            };

            input_lib.set("KeyCode", key_enum).unwrap();
            input_lib.set("IsKeyDown", iskeydown).unwrap();

            /*
            for i,v in next , Input.KeyCode do
                print(i)
            end
             */
            let iskeydown_vk = app.create_function(move |lua,(key): (mlua::Integer)| {
                let vk = key as u16;

                let result = input::is_key_pressed(vk);

                Ok(result)
            }).unwrap();

            input_lib.set("IsKeyDownFromVK", iskeydown_vk).unwrap();

            let setkeydown = app.create_function(move |lua,(key): (mlua::String)| {
                let proc = input::string_to_vk(&key.to_string_lossy().as_str());

                if !proc.is_none() {
                    input::set_keydown(proc.unwrap());

                    return Ok(true);
                };

                Ok(false)
            }).unwrap();

            let setkeyup = app.create_function(move |lua,(key): (mlua::String)| {
                let proc = input::string_to_vk(&key.to_string_lossy().as_str());

                if !proc.is_none() {
                    input::set_keyup(proc.unwrap());

                    return Ok(true);
                };

                Ok(false)
            }).unwrap();

            /*
                Input.KeyDown("SPACE");
                Input.KeyUp("SPACE")
            */
            input_lib.set("KeyDown", setkeydown).unwrap();
            input_lib.set("KeyUp", setkeyup).unwrap();
        }

        // some stupid shit

        app.globals().set("getexecutorname", app.create_function(|l,()|{
            
            Ok(("Sealz" , "v67"))
        }).unwrap()).unwrap();

        app.globals().set("hookmetamethod", app.create_function(|l,()|{
            let prints: mlua::Function = l.globals().get("print").unwrap();
            
            prints.call::<()>("failed to hook due to external LoL").unwrap();
            Ok(())
        }).unwrap()).unwrap();

        let clear_clone = Arc::clone(&output_buf);
        let clear_fn = app.create_function(move |_, ()| {
            clear_clone.lock().unwrap().clear();
            Ok(())
        }).unwrap();

        app.globals().set("print", print_fn).unwrap();
        app.globals().set("clear", clear_fn).unwrap();

        app.globals().set("Memory", memory_lib).unwrap();
        app.globals().set("Hook", hooking_lib).unwrap();
        app.globals().set("Engine", engine_lib).unwrap();
        app.globals().set("Drawing", drawing_lib).unwrap();
        app.globals().set("Input", input_lib).unwrap();
        app.globals().set("IS_SEALZ_EXTERNAL", true).unwrap();

        app.globals().set("tick", app.create_function(|lua,()|{

            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);

            match t {
                Ok(e) => Ok(Value::Number(e.as_secs_f64())),
                Err(_) => Ok(Value::Number(0.0))
            }
        }).unwrap()).unwrap();

        Self {
            runtime: app,
            output: output_buf
        }
    }

    pub fn run(&mut self, source: &str) -> String {
        let clearfn: mlua::Function = self.runtime.globals().get("clear").unwrap();
        let drawingcache: mlua::Table = self.runtime.globals().get("drawingcache").unwrap();

        drawingcache.clear().unwrap();
        clearfn.call::<()>(()).unwrap();

        let vm = self.runtime.load(source).set_name("External");

        match vm.exec() {
            Ok(()) => {
                let tuff = self.output.lock().unwrap();
                return tuff.concat();
            },
            Err(e) => e.to_string()
        }
    }
}