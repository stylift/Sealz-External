// Phantom forces, blox strike and more support.

use proc_mem::Process;
use crate::core::offset;
use crate::core::memory;
use crate::core::roblox::CFrame;
use glam;
use std::sync::Arc;

pub fn phantom_forces_name_tag(cheat: &memory::RblxMem, character: usize) -> usize {
    for d in cheat.getchildren(character) {
        let nametag = cheat.find(d, "NameTagGui".to_string());

        if nametag > 0 {
            return nametag;
        }
    }
    0
}

pub fn internal_sameteam(cheat: &memory::RblxMem , player: usize) -> Option<bool> {

    match cheat.gameid {
        6035872082 => {
            let target_char = cheat.getcharacter(player);
            if target_char < 1 {
                return Some(false);
            };

            let root = cheat.find(target_char, "HumanoidRootPart".to_string());

            if root == 0 {
                return Some(false);
            };

            let teammalte_label = cheat.find(root, "TeammateLabel".to_string());

            if teammalte_label > 0 {
                let bool = cheat.readbool(teammalte_label + offset::GUIOBJECT::SCREENGUI_ENABLED);

                if bool == true {
                    return Some(true);
                }
            };

            return Some(false);
        },
        10765841403 => { // steal or die
            let my_hms = cheat.getcharacter(cheat.localplayer);

            if my_hms < 1 {
                return None;
            }

            let target_hm = cheat.getcharacter(player);
            
            if target_hm < 1 {
                return None;
            }

            let my_health = cheat.find(my_hms, "Humanoid".to_string());
            let target_health = cheat.find(target_hm, "Humanoid".to_string());

            if target_health > 0 && target_health > 0 {
                let hl = cheat.readfloat(my_health + offset::HUMANOID::HEALTH);
                let hl2 = cheat.readfloat(target_health + offset::HUMANOID::HEALTH);

                if hl > 1000.0 { // killer
                    let reuslt = hl2 > 1000.0;

                    return Some(reuslt);
                } else { // survivor
                    let reuslt = hl2 < 1000.0;

                    return Some(reuslt);
                }
            }

            return  None;
        },
        7264587281 => { // sniper duels
            let my_char = cheat.getcharacter(cheat.localplayer);
            let target_char = cheat.getcharacter(player);

            if my_char > 0 && target_char > 0 {
                let charpar = cheat.get_parent(my_char);
                let tpar = cheat.get_parent(target_char);

                return Some(charpar == tpar);
            }

            None
        },
        113491250 => { // phantom forces
            let chara = cheat.getcharacter(player);

            if chara < 1 {
                return None;
            };

            let tag = phantom_forces_name_tag(&cheat,chara);
            if tag > 0 {
                let ptag = cheat.find(tag, "PlayerTag".to_string());

                if ptag > 0 {
                    let rgb = cheat.readcolor3(ptag + offset::GUIOBJECT::TEXTCOLOR3);

                    if rgb.r < 0.5 {
                        return Some(true);
                    }
                }
            }

            Some(false)
        },
        5995470825 => {
            let char = cheat.getcharacter(player);

            let enemy = cheat.find(char, "EnemyHighlight".to_string());

            if enemy > 0 {
                return Some(false);
            }

            Some(true)
        },
        _ => None
    }
}

pub fn get_model_info(cheat: &memory::RblxMem, character: usize) -> Option<(usize , usize , f32 , f32)> {
    match cheat.gameid {
        7633926880 => { // blox strike
            //Workspace.Characters

            let head = cheat.find(character, "Head".to_string());

            if head < 1 {
                return None;
            }

            let humanoidrootpart = cheat.find(character, "HumanoidRootPart".to_string());
            
            if humanoidrootpart < 1 {
                return None;
            }

            return Some((head , humanoidrootpart , 100.0 , 100.0));
        },
        113491250 => { // phantom forces
            let childs = cheat.getchildren(character);
            let mut head : usize = 0;
            let mut root: usize = 0;

            for part in childs {
                if head <= 0 {
                    let nametag = cheat.find(part, "NameTagGui".to_string());

                    if nametag > 0 {
                        head = part;
                    }
                };

                if root <= 0 {
                    let sporli = cheat.findclass(part, "SpotLight".to_string());

                    if sporli > 0 {
                        root = part;
                    }
                }
            };

            if head > 0 && root > 0 {
                return Some((head , root , 100.0 , 100.0));
            }

            None
        },

        10769574323 => { // pig shooters
            //Root
            //HeadCol

            let childs = cheat.getchildren(character);
            let mut head : usize = 0;
            let mut root: usize = 0;

            for part in childs {
                let name = cheat.getname(part);

                if head <= 0 {
                    if name == "HeadCol".to_string() {
                        head = part;
                    }
                };

                if root <= 0 {
                    if name == "Root".to_string() {
                        root = part;
                    }
                }
            };

            if head > 0 && root > 0 {
                return Some((head , root , 100.0 , 100.0));
            }

            None
        }, 
        3647333358=>{ //evade
            //Workspace.Rigs.XxSomeone_296X

            let head = cheat.find(character, "Head".to_string());

            if head < 1 {
                return  Some((0,0,0.0,0.0));
            }

            let humanoid = cheat.find(character, "Humanoid".to_string());
            
            if humanoid < 1 {
                return Some((0,0,0.0,0.0));
            }

            let humanoidrootpart = cheat.find(character, "TorsoRot".to_string());
            
            if humanoidrootpart < 1 {
                return  Some((0,0,0.0,0.0));
            }

            let currenthealth = cheat.readfloat(humanoid + offset::HUMANOID::HEALTH);
            let maxhealth = cheat.readfloat(humanoid + offset::HUMANOID::MAXHEALTH);

            Some((head , humanoidrootpart , currenthealth , maxhealth))
        },
        _ => None
    }
}

pub fn getcharacter(cheat: &memory::RblxMem , player: usize) -> Option<usize> {
    match cheat.gameid {
        7633926880 => { // blox strike
            //Workspace.Characters

            let chars = cheat.find(cheat.workspace, "Characters".to_string());
            let plrname = cheat.getname(player);

            return Some(cheat.find(chars, plrname));
        },
        113491250 => { // phantom forces
            let chars = cheat.find(cheat.workspace, "Players".to_string());

            let teams = cheat.getchildren(chars);
            
            let name = cheat.getname(player);

            /*for folder in teams {
                for chatacter in cheat.getchildren(folder) {
                    let name_tag = phantom_forces_name_tag(&cheat,chatacter);

                    if name_tag > 0 {
                        let tag = cheat.find(name_tag, "PlayerTag".to_string());
                        let player_name = cheat.readstring(tag + offset::GuiObject::Text);

                        let plr_instance = cheat.find(players, player_name);

                        plrss.push((plr_instance , chatacter));
                    }
                }
            } */

           for folder in teams {
                for chatacter in cheat.getchildren(folder) {
                    let name_tag = phantom_forces_name_tag(&cheat,chatacter);

                    if name_tag > 0 {
                        let tag = cheat.find(name_tag, "PlayerTag".to_string());
                        let player_name = cheat.readstring(tag + offset::GUIOBJECT::TEXT);

                        if player_name == name {
                            return Some(chatacter);
                        }
                    }
                }
            }

            None
        },
        5995470825=> { // hyprshot
            //Workspace.Entities
            let entit = cheat.find(cheat.workspace, "Entities".to_string());

            Some(cheat.find(entit, cheat.getname(player)))
        },
        10769574323 => { // pig shoot
            //Workspace.Pigs.Pig_Oooogaaabooo

            let pigs: usize = cheat.find(cheat.workspace, "Pigs".to_string());

            Some(cheat.find(pigs, format!("Pig_{}",cheat.getname(player))))
        },
        3647333358=>{ //evade
            //Workspace.Rigs.XxSomeone_296X

            let rigs: usize = cheat.find(cheat.workspace, "Rigs".to_string());

            Some(cheat.find(rigs, cheat.getname(player)))
        },
        _ => None
    }
}

pub fn self_velocity(cheat: &mut memory::RblxMem, instance: usize) -> Option<glam::Vec3> {
    match cheat.gameid {
        7633926880 => {
            let old = cheat.self_velocity_value;
            let newpos = cheat.getmyposition();

            let dist = newpos - old;

            (*cheat).self_velocity_value = newpos;

            return Some(dist);
        }
        _ => None
    }
}
