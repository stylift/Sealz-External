use egui_overlay::egui_render_three_d::three_d::Vec3;
use proc_mem::Process;
use winapi::um::gl;
use crate::core::offset;
use crate::core::internal;
use crate::core::{roblox , roblox::CFrame};
use glam;
use std::fmt::format;
use std::sync::Arc;

#[derive(Debug, Clone)] 
pub struct RblxMem {
    pub process: Process,
    pub base_address: usize,
    pub pid: u32,
    
    pub gameid: usize,
    pub datamodel: usize,
    pub workspace: usize,
    players: usize,
    pub camera: usize,
    pub localplayer: usize,
    pub viewclient: Matrix4,
    pub self_velocity_value: glam::Vec3,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Color3 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Matrix4 {
    pub data: [f32; 16],
}

impl RblxMem {
    pub fn new(pid: u32) -> Arc<Self> {
        let rblx = Process::with_pid(pid).unwrap();
        let module = rblx.module("RobloxPlayerBeta.exe").unwrap();

        let test = Arc::new(Self {
            base_address: module.base_address(),
            process: rblx,
            pid: pid,
            datamodel: 0,
            workspace: 0,
            localplayer: 0,
            players: 0,
            camera: 0,
            gameid: 0,
            viewclient: Matrix4::default(),
            self_velocity_value: glam::Vec3::default(),
        });

        test
    }

    pub fn get_datamodel(&self) -> usize {
        let datamodel = match self.process.read_mem::<usize>(self.base_address + offset::FAKEDATAMODEL::POINTER) {
            Ok(addr) => addr,
            Err(_) => return 0
        };

        let real_datamodel = self.process.read_mem::<usize>(datamodel + offset::FAKEDATAMODEL::REALDATAMODEL).unwrap_or(0);

        real_datamodel
    }

    pub fn get_workspace(&self) -> usize {
        let real_datamodel = self.get_datamodel();

        self.readuint(real_datamodel + offset::DATAMODEL::WORKSPACE)
    }

    pub fn get_localplayer(&self) -> usize {
        let real_datamodel = self.get_datamodel();
        let players = self.findclass(real_datamodel, "Players".to_string());

        self.readuint(players + offset::PLAYER::LOCALPLAYER)
    }

    pub fn update(&mut self) {
        let datamodel = match self.process.read_mem::<usize>(self.base_address + offset::FAKEDATAMODEL::POINTER) {
            Ok(addr) => addr,
            Err(_) => return
        };

        let real_datamodel = self.process.read_mem::<usize>(datamodel + offset::FAKEDATAMODEL::REALDATAMODEL).unwrap_or(0);
        
        let gameid = self.readuint(real_datamodel + offset::DATAMODEL::GAMEID);
        let workspace = self.readuint(real_datamodel + offset::DATAMODEL::WORKSPACE);
        let players = self.findclass(real_datamodel, "Players".to_string());
        let localplayer = self.readuint(players + offset::PLAYER::LOCALPLAYER);
        let currentcamera = self.readuint(workspace + offset::WORKSPACE::CURRENTCAMERA);
        let view = self.getclientview();
        
        self.viewclient = view;
        self.gameid = gameid as usize;
        self.camera = currentcamera;
        self.datamodel = real_datamodel;
        self.workspace = workspace;
        self.players = players;
        self.localplayer = localplayer;
    }

    pub fn verify(&self) -> bool {
        let datamodel = match self.process.read_mem::<usize>(self.base_address + offset::FAKEDATAMODEL::POINTER) {
            Ok(addr) => addr,
            Err(_) => return false
        };

        let real_datamodel = self.process.read_mem::<usize>(datamodel + offset::FAKEDATAMODEL::REALDATAMODEL).unwrap_or(0);
        println!("datamodel: {}",real_datamodel);
        
        real_datamodel > 0
    }

    pub fn isready(&self) -> bool {
        if self.datamodel > 0 && self.localplayer > 0 {
            let placeid = self.readint(self.datamodel + offset::DATAMODEL::PLACEID);

            if placeid > 1 {
                return true;
            };
        };

        false
    }

    pub fn get_fov(&self) -> f32 {
        if self.camera > 0 {
            return self.readfloat(self.camera + offset::CAMERA::FIELDOFVIEW) * 57.2957738;
        }

        0.0
    }

    pub fn set_fov(&self,target: f32) {
        if self.camera > 0 {
            self.process.write_mem::<f32>(self.camera + offset::CAMERA::FIELDOFVIEW, target / 57.2957738);
        }
    }

    pub fn get_parent(&self,parent: usize) -> usize {
        self.readuint(parent + offset::INSTANCE::PARENT)
    }

    pub fn generate_path(&self,instance: usize) -> String {
        let mut current_parent = instance;
        let mut table_concat: Vec<String> = vec![];

        while current_parent != 0 && current_parent != self.datamodel {
            let name = self.getname(current_parent);

            table_concat.push(name);

            current_parent = self.readuint(current_parent + offset::INSTANCE::PARENT);
        };
        
        table_concat.reverse();

        table_concat.join(".")
    }

    pub fn generate_path_code(&self,instance: usize) -> String {
        let mut current_parent = instance;
        let mut table_concat: Vec<usize> = vec![instance];
        let mut old = "Engine.game".to_string();

        while current_parent != 0 && current_parent != self.datamodel {
            let name = self.getname(current_parent);
            let up_parent = self.readuint(current_parent + offset::INSTANCE::PARENT);

            current_parent = up_parent;

            table_concat.push(current_parent);
        };

        table_concat.reverse();

        for tf in table_concat {
            if tf != self.datamodel {
                let name = self.getname(tf);

                if tf == self.workspace {
                    old="Engine.workspace".to_string();
                    continue;
                }

                old = format!(
                    "Engine.Find({},\"{}\")",
                    old, //self.getname(up_parent).replace("\"", "\\\"").replace("\n", "\\n"),
                    name.replace("\"", "\\\"").replace("\n", "\\n")
                );
            }
        }

        old
    }

    pub fn parse_map(&self,scan: usize) -> Vec<(CFrame,glam::Vec3)> {
        let mut data = Vec::with_capacity(4000);
            
        for part in self.getchildren(scan) {
            let class = self.getclass(part);

            if class == "Camera".to_string() || class == "Terrain".to_string() || class == "Attachment".to_string() || class == "Motor6D".to_string() || class == "Bone".to_string() || class == "LocalScript".to_string() || class == "Accessory".to_string() || class == "Humanoid".to_string() || class == "ModuleScript".to_string() || class == "Script".to_string() {
                continue;
            };

            let allow_part = if self.gameid == 7633926880 {
                class == "Part".to_string()
            } else {
                class == "Part".to_string() || class == "UnionOperation".to_string()
            };

            if class == "Humanoid".to_string() || class == "AnimationController".to_string() {
                return vec![];
            } else if allow_part {
                let primitive = self.readuint(part + offset::BASEPART::PRIMITIVE);
                
                if primitive > 0 {
                    let is_anchored = self.read_instance_flag(part , offset::PRIMITIVEFLAGS::ANCHORED);
                    let is_collide = self.read_instance_flag(part , offset::PRIMITIVEFLAGS::ANCHORED);
                    let trans = self.readfloat(part + offset::BASEPART::TRANSPARENCY);
                    
                    if trans > 0.65 {
                        continue;
                    };

                    if is_anchored == true && is_collide == true {
                        let mut inner_data = self.parse_map(part);
                        let size = self.process.read_mem::<glam::Vec3>(
                            primitive + offset::PRIMITIVE::SIZE
                        ).unwrap_or(glam::Vec3::default());

                        let pos = self.process.read_mem::<glam::Vec3>(
                            primitive + offset::PRIMITIVE::POSITION
                        ).unwrap_or(
                            glam::Vec3::default()
                        );

                        let rot = self.process.read_mem::<glam::Mat3>(
                            primitive + offset::PRIMITIVE::ROTATION
                        ).unwrap_or(
                            glam::Mat3::default()
                        ).transpose();

                        data.push((
                            CFrame::from_matrix(
                                pos,
                            rot.x_axis,
                            rot.y_axis,
                            rot.z_axis,
                            ),
                            size
                        ));
                        
                        data.append(&mut inner_data);
                    }
                }
            } else {
                let mut inner_data = self.parse_map(part);
                data.append(&mut inner_data);
            }
        }

        data
    }

    pub fn visualengine(&self) -> usize {
        let engine = self.process.read_mem::<usize>(self.base_address + offset::VISUALENGINE::POINTER).unwrap_or(0);

        engine
    }

    pub fn read_instance_flag(&self , instance: usize , offset: usize) -> bool {
        let primitive = self.readuint(instance + offset::BASEPART::PRIMITIVE);

        let cold = (self.process.read_mem::<u8>(
            primitive + offset::PRIMITIVE::FLAGS
        ).unwrap_or(0) & offset as u8) != 0;

        cold
    }

    pub fn getclientview(&self) -> Matrix4 {
        let engine = self.visualengine();
        let viewmatix = self.process.read_mem::<Matrix4>(engine + offset::VISUALENGINE::VIEWMATRIX).unwrap_or(Matrix4::default());

        viewmatix
    }

    pub fn getmyposition(&self) -> glam::Vec3 {
        let mypos = self.process.read_mem::<glam::Vec3>(self.camera + offset::CAMERA::POSITION).unwrap_or(glam::Vec3::default());

        mypos
    }

    pub fn getdistance(&self,position: glam::Vec3) -> f32 {
        let mypos = self.process.read_mem::<glam::Vec3>(self.camera + offset::CAMERA::POSITION).unwrap_or(glam::Vec3::default());

        (position - mypos).length()
    }

    pub fn readstring(&self, addr: usize) -> String {
        if addr >= usize::MAX {
            return "".to_string();
        }

        let len: i32 = self.process.read_mem::<i32>(addr + 0x10).unwrap_or(0);

        if len == 0 {
            return "".to_string();
        }

        let mut str_addr = 0;

        if len >= 16 {
            str_addr = self.process.read_mem::<usize>(addr).unwrap_or(0);
            
            if str_addr == 0 {
                return "".to_string();
            }
        } else {
            str_addr = addr;
        }

        if len <0 || len > 255 {
            return "".to_string();
        }

        let mut bytes_buffer = vec![0u8;len as usize];
        
        if bytes_buffer.len() == 0 || bytes_buffer.len() > 4096 {
            return "".to_string();
        }

        if self.process.read_bytes(
            str_addr,
            bytes_buffer.as_mut_ptr(),
            bytes_buffer.len(),
        ) {
            return String::from_utf8_lossy(&bytes_buffer[..len as usize]).into_owned();
        }

        "".to_string()
    }

    pub fn getname(&self,instance: usize) -> String {
        let ptb = self.process.read_mem::<usize>(instance + offset::INSTANCE::NAMECONTAINER).unwrap_or(0);
        if ptb == 0 {
            return "".to_string();
        };

        let offse = ptb + offset::INSTANCE::NAME;

        self.readstring(offse)
    }

    pub fn getclass(&self, instance: usize) -> String {
        let data_name = self.readuint(instance + offset::INSTANCE::CLASSDESCRIPTOR);

        if data_name == 0 {
            return "".to_string();
        }

        let clname = self.readuint(data_name + offset::INSTANCE::CLASSNAME);

        self.readstring(clname)
    }

    pub fn find(&self, instance: usize , name: String) -> usize {
        let data = self.getchildren(instance);

        for id in data {
            if id == 0 || id >= usize::MAX {
                continue;
            };
            
            let cname = self.getname(id);

            if cname == name {
                return id;
            }
        }

        return 0;
    }

    pub fn get_ping(&self) -> f32 {
        if self.isready() {
            let statsservice = self.findclass(self.datamodel, "Stats".to_string());
            if statsservice > 0 {
                let network = self.find(statsservice, "PerformanceStats".to_string());
                if network > 0 {
                    let dataping = self.find(network, "Ping".to_string());

                    if dataping > 0 {
                        let ping = self.readfloat64(dataping + offset::STATSITEM::VALUE);

                        return ping as f32;
                    }
                }
            }
        }

        -1.0
    }

    pub fn get_game_instance_count(&self) -> i32 {
        self.readint32(self.datamodel + offset::DATAMODEL::PRIMITIVECOUNT)
    }

    pub fn get_properties(&self , target: usize) -> Vec<(&str , String)> {
        let mut d = vec![];
        let name = self.getclass(target);

        d.push(("Name",self.getname(target)));
        d.push(("ClassName",name.clone()));

        match name.as_str() {
            "Workspace" => {
                d.push((
                    "Gravity",
                    self.readfloat(target + offset::WORKSPACE::READONLYGRAVITY).to_string()
                ));
            },
            "DataModel" => {
                d.push((
                    "CreatorId",
                    self.readint(target + offset::DATAMODEL::CREATORID).to_string()
                ));
                d.push((
                    "GameId",
                    self.readint(target + offset::DATAMODEL::GAMEID).to_string()
                ));
                d.push((
                    "JobId",
                    self.readstring(target + offset::DATAMODEL::JOBID).to_string()
                ));
                d.push((
                    "PlaceId",
                    self.readint(target + offset::DATAMODEL::PLACEID).to_string()
                ));
                d.push((
                    "PlaceVersion",
                    self.readstring(target + offset::DATAMODEL::PLACEVERSION).to_string()
                ));
                d.push((
                    "ServerIP",
                    self.readstring(target + offset::DATAMODEL::SERVERIP).to_string()
                ));
                d.push((
                    "PrimitiveCount",
                    self.readint32(target + offset::DATAMODEL::PRIMITIVECOUNT).to_string()
                ));
            },
            "Camera" => {
                let sub_ject_name = self.readuint(target + offset::CAMERA::CAMERASUBJECT);

                d.push((
                    "Position",
                    self.readvector3(target + offset::CAMERA::POSITION).to_string()
                ));

                d.push((
                    "FieldOfView",
                    self.get_fov().to_string()
                ));

                d.push((
                    "Rotation",
                    self.readmat3(target + offset::CAMERA::ROTATION).transpose().to_string()
                ));

                d.push((
                    "CameraSubject",
                    self.getname(sub_ject_name).to_string()
                ));
            },
            "Frame" | "TextLabel" | "ImageLabel" | "ViewportFrame" | "TextButton" | "ScrollingFrame" | "ImageButton" | "TextBox" => {
                d.push((
                    "AbsolutePosition",
                    self.readvector2(target + offset::GUIBASE2D::ABSOLUTEPOSITION).to_string()
                ));

                d.push((
                    "AbsoluteSize",
                    self.readvector2(target + offset::GUIBASE2D::ABSOLUTESIZE).to_string()
                ));

                d.push((
                    "AbsoluteRotation",
                    self.readvector2(target + offset::GUIBASE2D::ABSOLUTEROTATION).to_string()
                ));

                d.push((
                    "BackgroundTransparency",
                    self.readint32(target + offset::GUIOBJECT::BACKGROUNDTRANSPARENCY).to_string()
                ));

                d.push((
                    "BackgroundColor3",
                    format!("{:?}",self.readcolor3(target + offset::GUIOBJECT::BACKGROUNDCOLOR3))
                ));

                d.push((
                    "ZIndex",
                    self.readint32(target + offset::GUIOBJECT::ZINDEX).to_string()
                ));

                d.push((
                    "Visible",
                    self.readbool(target + offset::GUIOBJECT::VISIBLE).to_string()
                ));
            },
            "ScreenGui" | "BillboardGui" | "SurfaceGui" => {
                d.push((
                    "Enabled",
                    self.readbool(target + offset::GUIOBJECT::SCREENGUI_ENABLED).to_string()
                ));
            },
            "Humanoid" => {
                d.push((
                    "AutoJumpEnabled",
                    self.readbool(target + offset::HUMANOID::AUTOJUMPENABLED).to_string()
                ));
                d.push((
                    "AutoRotate",
                    self.readbool(target + offset::HUMANOID::AUTOROTATE).to_string()
                ));
                d.push((
                    "Health",
                    self.readfloat(target + offset::HUMANOID::HEALTH).to_string()
                ));
                d.push((
                    "MaxHealth",
                    self.readfloat(target + offset::HUMANOID::MAXHEALTH).to_string()
                ));
                d.push((
                    "MoveDirection",
                    self.readvector3(target + offset::HUMANOID::MOVEDIRECTION).to_string()
                ));
                d.push((
                    "CameraOffset",
                    self.readvector3(target + offset::HUMANOID::CAMERAOFFSET).to_string()
                ));
                d.push((
                    "WalkSpeed",
                    self.readfloat(target + offset::HUMANOID::WALKSPEED).to_string()
                ));
            },
            "Animation" => {
                d.push((
                    "AnimationId",
                    self.readstring(target + offset::MISC::ANIMATIONID).to_string()
                ));
            },
            "Player" => {
                d.push((
                    "DisplayName",
                    self.readstring(target + offset::PLAYER::DISPLAYNAME).to_string()
                ));
                d.push((
                    "UserId",
                    self.readint(target + offset::PLAYER::USERID).to_string()
                ));
            },
            "Part" | "MeshPart" | "UnionOperation" => {
                let cf = self.read_instance_cframe(target);

                d.push((
                    "CFrame",
                    format!("{}, {}",cf.position().to_string() , cf.rotation().to_string())
                ));
                d.push((
                    "Position",
                    self.read_instance_position(target).to_string()
                ));
                d.push((
                    "Velocity",
                    self.read_instance_velocity(target).to_string()
                ));
                d.push((
                    "Anchored",
                    self.read_instance_flag(target , offset::PRIMITIVEFLAGS::ANCHORED).to_string()
                ));
                d.push((
                    "CanCollide",
                    self.read_instance_flag(target , offset::PRIMITIVEFLAGS::CANCOLLIDE).to_string()
                ));
                d.push((
                    "CanQuery",
                    self.read_instance_flag(target , offset::PRIMITIVEFLAGS::CANQUERY).to_string()
                ));
                d.push((
                    "CanTouch",
                    self.read_instance_flag(target , offset::PRIMITIVEFLAGS::CANTOUCH).to_string()
                ));
            },
            "BoolValue" => {
                d.push((
                    "Value",
                    self.readbool(target + offset::MISC::VALUE).to_string()
                ));
            },

            "NumberValue" => {
                d.push((
                    "Value",
                    self.readfloat(target + offset::MISC::VALUE).to_string()
                ));
            },

            "IntValue" => {
                d.push((
                    "Value",
                    self.readint(target + offset::MISC::VALUE).to_string()
                ));
            },

            _ => {
                d.push(("Address",target.to_string()));
            }
        }

        d
    }

    /*--Stats.FrameRateManager.AverageFPS

local runservice = Engine.FindFirstChildOfClass(Engine.game,"Stats");
local FrameRateManager = Engine.FindFirstChild(runservice,"FrameRateManager");
local RenderAverage = Engine.FindFirstChild(FrameRateManager,"RenderAverage");

local renderval = Memory.read(Memory.Type.f64 , RenderAverage + 0x98)

print(1000 / renderval) */
    pub fn get_process_fps(&self) -> f64 {
        let rnserv = self.findclass(self.datamodel, "Stats".to_string());

        if rnserv > 0 {
            let frame = self.find(rnserv, "FrameRateManager".to_string());

            let render = self.find(frame, "RenderAverage".to_string());

            let val = self.readfloat64(render + offset::STATSITEM::VALUE);

            if val != 0.0 {
                return 1000.0 / val;
            }
        }

        -1.0
    }

    pub fn get_process_heartbeat(&self) -> f64 {
        let rnserv = self.findclass(self.datamodel, "RunService".to_string());

        if rnserv > 0 {
            let pointer = self.readuint(rnserv + offset::RUNSERVICE::HEARTBEATTASK);

            if pointer > 0 {
                return 1.0 / self.readfloat64(pointer + offset::RUNSERVICE::HEARTBEATFPS);
            }
        }

        -1.0
    }

    pub fn get_local(&self) -> (usize , usize) {
        if self.localplayer > 0 {
            let character = self.getcharacter(self.localplayer);
            if character > 0 {
                let root = self.find(character, "HumanoidRootPart".to_string());
                let humanoid = self.find(character, "Humanoid".to_string());
                
                return (root , humanoid);
            }
        }

        (0,0)
    }

    pub fn get_process_fps_original(&self) -> f64 {
        let rnserv = self.findclass(self.datamodel, "RunService".to_string());

        if rnserv > 0 {
            let pointer = self.readuint(rnserv + offset::RUNSERVICE::HEARTBEATTASK);

            return self.readfloat64(pointer + offset::RUNSERVICE::HEARTBEATFPS);
        }

        -1.0
    }

    pub fn getplayers(&self) -> Vec<usize> {

        // normal getplayers
        let mut plrs: Vec<usize> = vec![];

        for plr in self.getchildren(self.players) {
            if self.getclass(plr) == "Player".to_string() {
                plrs.push(plr);
            }
        }

        plrs
    }

    pub fn getcharacter(&self , player: usize) -> usize {
        let internas = internal::getcharacter(&self, player);

        if !internas.is_none() {
            return internas.unwrap();
        };

        // normal character
        self.readuint(player + offset::PLAYER::MODELINSTANCE)
    }

    pub fn isclient(&self , plr: usize) -> bool {
        plr == self.localplayer
    }

    pub fn read_instance_position(&self , instance: usize) -> glam::Vec3 {
        let primitive = self.readuint(instance + offset::BASEPART::PRIMITIVE);

        let pos = self.process.read_mem::<glam::Vec3>(primitive + offset::PRIMITIVE::POSITION).unwrap_or(glam::Vec3::default());

        pos
    }

    pub fn read_instance_velocity(&self , instance: usize) -> glam::Vec3 {
        let primitive = self.readuint(instance + offset::BASEPART::PRIMITIVE);

        let pos = self.process.read_mem::<glam::Vec3>(primitive + offset::PRIMITIVE::ASSEMBLYLINEARVELOCITY).unwrap_or(glam::Vec3::default());

        pos
    }

    pub fn self_velocity(&mut self , instance: usize) -> glam::Vec3 {
        let read = internal::self_velocity(self, instance);

        if !read.is_none() {
            return read.unwrap();
        }

        let primitive = self.readuint(instance + offset::BASEPART::PRIMITIVE);

        let pos = self.process.read_mem::<glam::Vec3>(primitive + offset::PRIMITIVE::ASSEMBLYLINEARVELOCITY).unwrap_or(glam::Vec3::default());

        pos
    }

    pub fn read_instance_rotation(&self , instance: usize) -> glam::Mat3 {
        let primitive = self.readuint(instance + offset::BASEPART::PRIMITIVE);

        let pos = self.process.read_mem::<glam::Mat3>(primitive + offset::PRIMITIVE::ROTATION).unwrap_or(glam::Mat3::default());

        pos
    }

    pub fn read_instance_size(&self , instance: usize) -> glam::Vec3 {
        let primitive = self.readuint(instance + offset::BASEPART::PRIMITIVE);

        let pos = self.process.read_mem::<glam::Vec3>(primitive + offset::PRIMITIVE::SIZE).unwrap_or(glam::Vec3::default());

        pos
    }

    pub fn read_instance_rotation_vec3(&self , instance: usize) -> glam::Vec3 {
        let primitive = self.readuint(instance + offset::BASEPART::PRIMITIVE);

        let pos = self.process.read_mem::<glam::Vec3>(primitive + offset::PRIMITIVE::ROTATION).unwrap_or(glam::Vec3::default());

        pos
    }

    pub fn read_instance_rotation_color3(&self , instance: usize) -> Color3 {
        let primitive = self.process.read_mem::<Color3> (instance + offset::BASEPART::COLOR3).unwrap_or(Color3::default());

        primitive
    }

    pub fn read_instance_cframe(&self , instance: usize) -> roblox::CFrame {
        let pos = self.read_instance_position(instance);
        let rot = self.read_instance_rotation(instance).transpose();

        roblox::CFrame::from_matrix(
            pos,
            rot.x_axis,
            rot.y_axis,
            rot.z_axis,
        )
        //let rad = rot * (std::f32::consts::PI / 180.0);

        //roblox::CFrame::new(pos) * roblox::CFrame::from_euler_angles_xyz(rot.x, rot.y, rot.z)
    }

    pub fn is_ragdoll(&self , root1: usize , root2: usize , maxdistance: f32) -> bool {
        let pos1 = self.read_instance_position(root1);
        let pos2 = self.read_instance_position(root2);
    
        let dis = (pos1 - pos2).length();

        dis > maxdistance
    }

    pub fn gethealth(&self,humanoid: usize) -> (f32 , f32) {
        let currenthealth = self.readfloat(humanoid + offset::HUMANOID::HEALTH);
        let maxhealth = self.readfloat(humanoid + offset::HUMANOID::MAXHEALTH);
        
        (currenthealth , maxhealth)
    } 

    pub fn getmodelinfo(&self , character: usize) -> (usize , usize , f32 , f32) {
        let hook = internal::get_model_info(&self, character);

        if !hook.is_none() {
            return hook.unwrap();
        }

        // normal info
        let head = self.find(character, "Head".to_string());

        if head < 1 {
            return  (0,0,0.0,0.0);
        }

        let humanoid = self.find(character, "Humanoid".to_string());
        
        if humanoid < 1 {
            return  (0,0,0.0,0.0);
        }

        let humanoidrootpart = self.find(character, "HumanoidRootPart".to_string());
        
        if humanoidrootpart < 1 {
            return  (0,0,0.0,0.0);
        }

        let currenthealth = self.readfloat(humanoid + offset::HUMANOID::HEALTH);
        let maxhealth = self.readfloat(humanoid + offset::HUMANOID::MAXHEALTH);

        (head , humanoidrootpart , currenthealth , maxhealth)
    }

    pub fn sameteam(&self , player: usize) -> bool {
        let int_check = internal::internal_sameteam(&self, player);

        if !int_check.is_none() {
            return int_check.unwrap();
        }

        // normal team check
        let t = self.readuint(self.localplayer + offset::PLAYER::TEAM);
        let c = self.readuint(player + offset::PLAYER::TEAM);
        t == c
    }

    pub fn findclass(&self, instance: usize , name: String) -> usize {
        let data = self.getchildren(instance);

        for id in data {
            if id == 0 || id >= usize::MAX {
                continue;
            };

            let cname = self.getclass(id);
     
            if cname == name {
                return id;
            }
        }

        return 0;
    }

    pub fn readuint(&self , address: usize) -> usize {
        self.process.read_mem::<usize>(address).unwrap_or(0)
    }

    pub fn readcolor3(&self , address: usize) -> Color3 {
        self.process.read_mem::<Color3>(address).unwrap_or(Color3::default())
    }

    pub fn readint(&self , address: usize) -> i64 {
        self.process.read_mem::<i64>(address).unwrap_or(0)
    }
    pub fn readint32(&self , address: usize) -> i32 {
        self.process.read_mem::<i32>(address).unwrap_or(0)
    }

    pub fn readbool(&self , address: usize) -> bool {
        self.process.read_mem::<bool>(address).unwrap_or(false)
    }

    pub fn readfloat(&self , address: usize) -> f32 {
        self.process.read_mem::<f32>(address).unwrap_or(0.0)
    }

    pub fn readfloat64(&self , address: usize) -> f64 {
        self.process.read_mem::<f64>(address).unwrap_or(0.0)
    }

    pub fn readvector3(&self , address: usize) -> glam::Vec3 {
        self.process.read_mem::<glam::Vec3>(address).unwrap_or(glam::Vec3::default())
    }
    pub fn readvector2(&self , address: usize) -> glam::Vec2 {
        self.process.read_mem::<glam::Vec2>(address).unwrap_or(glam::Vec2::default())
    }

    pub fn readmat3(&self , address: usize) -> glam::Mat3 {
        self.process.read_mem::<glam::Mat3>(address).unwrap_or(glam::Mat3::default())
    }

    pub fn getchildren(&self, addr: usize) -> Vec<usize> {
        let start = self.process.read_mem::<usize>(addr + offset::INSTANCE::CHILDRENSTART).unwrap_or(0);

        if start == 0 {
            return vec![];
        }

        let c_size = self.process.read_mem::<usize>(start + offset::INSTANCE::CHILDRENEND).unwrap_or(0);

        if c_size == 0 {
            return vec![];
        }

        let mut vd: Vec<usize> = vec![];

        let mut childcount = 0;
        let max = 4096;

        if start == 0 {
            return vd
        }

        let mut current: usize = self.process.read_mem::<usize>(start).unwrap_or(0);
        let mut ptr = current;

        while childcount < max && ptr < c_size {
            let child_address = self.process.read_mem::<usize>(ptr).unwrap_or(0);

            if child_address == 0 {
                break;
            } else {
                vd.push(child_address);
            }

            ptr += 0x10;
            childcount += 1;
        }

        vd
    }

    pub fn worldtoviewport(&self , position: glam::Vec3 , clientx: f32, clienty: f32) -> (glam::Vec2 , bool) {
        let qx = (position.x * self.viewclient.data[0]) + (position.y * self.viewclient.data[1]) + (position.z * self.viewclient.data[2]) + self.viewclient.data[3];
        let qy = (position.x * self.viewclient.data[4]) + (position.y * self.viewclient.data[5]) + (position.z * self.viewclient.data[6]) + self.viewclient.data[7];
        let qz = (position.x * self.viewclient.data[8]) + (position.y * self.viewclient.data[9]) + (position.z * self.viewclient.data[10]) + self.viewclient.data[11];
        let qw = (position.x * self.viewclient.data[12]) + (position.y * self.viewclient.data[13]) + (position.z * self.viewclient.data[14]) + self.viewclient.data[15];
        
        let ndc = glam::vec3(qx / qw, qy / qw, qz / qw);
        let result = glam::vec2((clientx / 2.0 * ndc.x) + (clientx / 2.0) , -(clienty / 2.0 * ndc.y) + (clienty / 2.0));

        let on_screen = if (result.x > clientx || result.x <= 0.0) || (result.y > clienty || result.y <= 0.0) || qw < 0.1 {
            false
        } else {
            true
        };

        (result , on_screen)
    }
}