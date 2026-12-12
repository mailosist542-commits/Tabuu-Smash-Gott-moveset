use {
    smash::{
        lua2cpp::*,
        phx::*,
        app::{sv_animcmd::*, lua_bind::*, *},
        lib::{lua_const::*, L2CValue, L2CAgent},
        hash40
    },
    smash_script::*,
    smashline::{*, Priority::*}
};

// 0 = Höllenfeuer (+10% DMG, +5% Knockback)
// 1 = Eiszeit (Einfrieren + Super Armor Verteidigung)
// 2 = Blitzgewitter (Extra Projektile & größere Strahlen)
static mut GOD_ELEMENT: [i32; 8] = [0; 8];
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];

// Up Smash: Tabuu-Schockwelle (expandierender Ring bis 50% Schaden!)
static mut USMASH_CHARGE: [i32; 8] = [0; 8];
static mut USMASH_TIMER: [i32; 8] = [0; 8];
static mut USMASH_TRIGGERED: [bool; 8] = [false; 8];
static mut TABUU_WAVE_ACTIVE: [bool; 8] = [false; 8];
static mut TABUU_WAVE_TIMER: [i32; 8] = [0; 8];
static mut TABUU_WAVE_RADIUS: [f32; 8] = [0.0; 8];
static mut TABUU_WAVE_POWER: [f32; 8] = [0.0; 8];

// Neutral B: Durchdringungsstrahl (Boden geradeaus / Luft 45° Meteor-Spike)
static mut NB_CHARGE_TIMER: [i32; 8] = [0; 8];
static mut NB_BEAM_ACTIVE: [bool; 8] = [false; 8];
static mut NB_BEAM_TIMER: [i32; 8] = [0; 8];
static mut NB_BEAM_X: [f32; 8] = [0.0; 8];
static mut NB_BEAM_Y: [f32; 8] = [0.0; 8];
static mut NB_BEAM_VX: [f32; 8] = [0.0; 8];
static mut NB_BEAM_VY: [f32; 8] = [0.0; 8];
static mut NB_BEAM_AIR: [bool; 8] = [false; 8];

// Side B: Hinter Gegner teleportieren -> Anime-Freeze -> 30% Krit-Schlag!
static mut SB_STATE: [i32; 8] = [0; 8]; // 0 = aus, 1 = Freeze vor Schlag, 2 = Zuschlag
static mut SB_TIMER: [i32; 8] = [0; 8];
static mut SB_TARGET: [u32; 8] = [999; 8];
static mut SB_HIT_DIR: [f32; 8] = [1.0; 8];

// Extra Blitz-Projektile (für Side B Blitz & Up B Blitz)
static mut BOLT_ACTIVE: [[bool; 2]; 8] = [[false; 2]; 8];
static mut BOLT_TIMER: [[i32; 2]; 8] = [[0; 2]; 8];
static mut BOLT_X: [[f32; 2]; 8] = [[0.0; 2]; 8];
static mut BOLT_Y: [[f32; 2]; 8] = [[0.0; 2]; 8];
static mut BOLT_VX: [[f32; 2]; 8] = [[0.0; 2]; 8];
static mut BOLT_VY: [[f32; 2]; 8] = [[0.0; 2]; 8];

// Up B: 7 Sekunden (420 Frames) freier Schwertrausch-Flug
static mut UPB_FLYING: [bool; 8] = [false; 8];
static mut UPB_TIMER: [i32; 8] = [0; 8];
static mut UPB_BOLTS_FOLLOW: [bool; 8] = [false; 8];

unsafe extern "C" fn edge_smashgod_frame(fighter: &mut L2CFighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id >= 8 {
            return;
        }
        let status_kind = StatusModule::status_kind(fighter.module_accessor);
        let is_air = StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_AIR;
        let my_pos = PostureModule::pos(fighter.module_accessor);
        let lr = PostureModule::lr(fighter.module_accessor);
        let elem = GOD_ELEMENT[entry_id];

        // Element-Multiplikatoren (Höllenfeuer = +10% DMG, +5% Knockback)
        let dmg_mult = if elem == 0 { 1.10 } else { 1.0 };
        let kbg_mult = if elem == 0 { 1.05 } else { 1.0 };

        if SPECIAL_COOLDOWN[entry_id] > 0 {
            SPECIAL_COOLDOWN[entry_id] -= 1;
        }

        // --- PASSIVE ELEMENT-AURA & EISZEIT-VERTEIDIGUNG ---
        if elem == 1 {
            // Eiszeit: Verstärkte Verteidigung (Super Armor gegen schwache/mittlere Treffer)
            DamageModule::set_no_reaction_mode_status(
                fighter.module_accessor,
                DamageNoReactionMode { _address: *DAMAGE_NO_REACTION_MODE_DAMAGE_POWER as u8 },
                14.0,
                -1.0,
                -1
            );
        } else {
            DamageModule::reset_no_reaction_mode_status(fighter.module_accessor);
        }

        if WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) >= 0 {
            let tick = (SPECIAL_COOLDOWN[entry_id] + UPB_TIMER[entry_id] + TABUU_WAVE_TIMER[entry_id]) % 18;
            if tick == 0 {
                if elem == 0 {
                    macros::EFFECT(fighter, Hash40::new("sys_flame"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
                } else if elem == 1 {
                    macros::EFFECT(fighter, Hash40::new("sys_ice"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
                } else {
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
                }
            }
        }

        // --- 1. DOWN B: ELEMENT-WECHSEL (Höllenflammen -> Eiszeit -> Blitzgewitter) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW && SPECIAL_COOLDOWN[entry_id] == 0 {
            SPECIAL_COOLDOWN[entry_id] = 22;
            GOD_ELEMENT[entry_id] = (GOD_ELEMENT[entry_id] + 1) % 3;
            let new_elem = GOD_ELEMENT[entry_id];
            if new_elem == 0 {
                macros::EFFECT(fighter, Hash40::new("sys_flame"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
                macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_m"));
            } else if new_elem == 1 {
                macros::EFFECT(fighter, Hash40::new("sys_ice"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
                macros::PLAY_SE(fighter, Hash40::new("se_common_ice_crash"));
            } else {
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 2.8, 0, 0, 0, 0, 0, 0, true);
                macros::PLAY_SE(fighter, Hash40::new("se_common_elec_l"));
            }
            let next_st = if is_air { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
            StatusModule::change_status_request_from_script(fighter.module_accessor, next_st, true);
        }

        // --- 2. UP SMASH: RIESIGE TABUU-SCHOCKWELLE (bis 50% Schaden & 90% tödlicher Rückstoß!) ---
        if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD {
            if USMASH_CHARGE[entry_id] < 90 {
                USMASH_CHARGE[entry_id] += 1;
            }
            if USMASH_CHARGE[entry_id] % 8 == 0 {
                let s = 1.0 + (USMASH_CHARGE[entry_id] as f32 * 0.02);
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 12, 0, 0, 0, 0, s, 0, 0, 0, 0, 0, 0, true);
            }
        }

        if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4 {
            USMASH_TIMER[entry_id] += 1;
            // Originale Sephiroth-UpSmash-Hitboxen unterdrücken
            AttackModule::clear(fighter.module_accessor, 0, false);
            AttackModule::clear(fighter.module_accessor, 1, false);
            if USMASH_TIMER[entry_id] >= 12 && !USMASH_TRIGGERED[entry_id] {
                USMASH_TRIGGERED[entry_id] = true;
                let p = (USMASH_CHARGE[entry_id] as f32 / 90.0).min(1.0);
                USMASH_CHARGE[entry_id] = 0;
                TABUU_WAVE_ACTIVE[entry_id] = true;
                TABUU_WAVE_TIMER[entry_id] = 42;
                TABUU_WAVE_RADIUS[entry_id] = 10.0;
                TABUU_WAVE_POWER[entry_id] = p;
                macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));
            }
        } else {
            USMASH_TRIGGERED[entry_id] = false;
            USMASH_TIMER[entry_id] = 0;
            if status_kind != *FIGHTER_STATUS_KIND_ATTACK_HI4_START && status_kind != *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD {
                USMASH_CHARGE[entry_id] = 0;
            }
        }

        // --- AKTIVE TABUU-SCHOCKWELLE (Expandierender 360°-Ring über die gesamte Stage!) ---
        if TABUU_WAVE_ACTIVE[entry_id] {
            TABUU_WAVE_TIMER[entry_id] -= 1;
            TABUU_WAVE_RADIUS[entry_id] += 3.3; // Wächst bis ~148 Einheiten über die ganze Stage!
            let r = TABUU_WAVE_RADIUS[entry_id];
            let p = TABUU_WAVE_POWER[entry_id];

            // 16 sichtbare Schockwellen-Punkte im großen Kreis zeichnen
            if TABUU_WAVE_TIMER[entry_id] % 2 == 0 {
                for seg in 0..16 {
                    let ang = (seg as f32) * 0.3927;
                    let oz = ang.cos() * r;
                    let oy = 10.0 + ang.sin() * r;
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, oy, oz, 0.0, 0.0, 0.0, 1.5 + p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
                }
            }

            // Schaden: 16% unaufgeladen -> 50% voll aufgeladen! Rückstoß: extrem hoch (90% tödlich!)
            let dmg = (16.0 + p * 34.0) * dmg_mult;
            let kbg = ((85.0 + p * 55.0) * kbg_mult) as i32;
            let bkb = ((45.0 + p * 35.0) * kbg_mult) as i32;
            let attr = if elem == 1 {
                Hash40::new("collision_attr_ice")
            } else if elem == 0 {
                Hash40::new("collision_attr_fire")
            } else {
                Hash40::new("collision_attr_elec")
            };

            macros::ATTACK(fighter, 5, 0, Hash40::new("top"), dmg, 55, kbg, 0, bkb, r, 0.0, 10.0, 0.0, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);

            if TABUU_WAVE_TIMER[entry_id] <= 0 {
                TABUU_WAVE_ACTIVE[entry_id] = false;
                AttackModule::clear(fighter.module_accessor, 5, false);
            }
        }

        // --- 3. NEUTRAL B: DURCHDRINGUNGSSTRAHL (Boden = geradeaus | Luft = 45° Meteor-Spike!) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N {
            KineticModule::clear_speed_all(fighter.module_accessor);
            AttackModule::clear(fighter.module_accessor, 0, false);
            AttackModule::clear(fighter.module_accessor, 1, false);
            NB_CHARGE_TIMER[entry_id] += 1;
if NB_CHARGE_TIMER[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 10, 0, 0, 0, 1.2 + (NB_CHARGE_TIMER[entry_id] as f32 * 0.03), 0, 0, 0, 0, 0, 0, true);
}
if NB_CHARGE_TIMER[entry_id] >= 22 {
NB_CHARGE_TIMER[entry_id] = 0;
NB_BEAM_ACTIVE[entry_id] = true;
NB_BEAM_TIMER[entry_id] = 48;
NB_BEAM_X[entry_id] = (*my_pos).x + (lr * 12.0);
NB_BEAM_Y[entry_id] = (*my_pos).y + 10.0;
NB_BEAM_AIR[entry_id] = is_air;
let spd = 3.2;
if is_air {
NB_BEAM_VX[entry_id] = lr * spd * 0.707;
NB_BEAM_VY[entry_id] = -spd * 0.707;
} else {
NB_BEAM_VX[entry_id] = lr * spd;
NB_BEAM_VY[entry_id] = 0.0;
}
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));
let next_st = if is_air { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
StatusModule::change_status_request_from_script(fighter.module_accessor, next_st, true);
}
} else {
NB_CHARGE_TIMER[entry_id] = 0;
}
// --- AKTIVES NEUTRAL-B DURCHDRINGUNGS-PROJEKTIL ---
if NB_BEAM_ACTIVE[entry_id] {
NB_BEAM_TIMER[entry_id] -= 1;
NB_BEAM_X[entry_id] += NB_BEAM_VX[entry_id];
NB_BEAM_Y[entry_id] += NB_BEAM_VY[entry_id];
let rel_z = (NB_BEAM_X[entry_id] - (*my_pos).x) * lr;
let rel_y = NB_BEAM_Y[entry_id] - (*my_pos).y;
// Bei Blitz (elem == 2) wird das Projektil noch größer!
let size = if elem == 2 { 11.5 } else { 7.8 };
let eff_scale = if elem == 2 { 2.6 } else { 1.9 };
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, eff_scale, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
let dmg = 22.0 * dmg_mult;
let angle = if NB_BEAM_AIR[entry_id] { 270 } else { 42 }; // Luft = 270° Meteor-Spike!
let kbg = (96.0 * kbg_mult) as i32;
let bkb = (45.0 * kbg_mult) as i32;
let attr = if elem == 1 {
Hash40::new("collision_attr_ice")
} else if elem == 0 {
Hash40::new("collision_attr_fire")
} else {
Hash40::new("collision_attr_elec")
};
macros::ATTACK(fighter, 6, 0, Hash40::new("top"), dmg, angle, kbg, 0, bkb, size, 0.0, rel_y, rel_z, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
if NB_BEAM_TIMER[entry_id] <= 0 {
NB_BEAM_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 6, false);
}
}
// --- 4. SIDE B: SCHATTEN-TELEPORT HINTER GEGNER -> ANIME-FREEZE -> 30% KRIT-SCHLAG! ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S && SPECIAL_COOLDOWN[entry_id] == 0 && SB_STATE[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 45;
AttackModule::clear(fighter.module_accessor, 0, false);
let my_id = (*fighter.module_accessor).battle_object_id;
let mut found_id = 999;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
found_id = obj_id;
break;
}
}
if found_id != 999 {
let t_boma = sv_battle_object::module_accessor(found_id);
let t_pos = PostureModule::pos(t_boma);
let t_lr = PostureModule::lr(t_boma);
// Hinter den Gegner teleportieren und zu ihm umdrehen
PostureModule::set_pos(fighter.module_accessor, &Vector3f {
x: (*t_pos).x - (t_lr * 11.0),
y: (*t_pos).y,
z: (*t_pos).z
});
PostureModule::set_lr(fighter.module_accessor, t_lr);
PostureModule::update_rot_y_lr(fighter.module_accessor);
SB_STATE[entry_id] = 1;
SB_TIMER[entry_id] = 18; // Beide frieren kurz ein!
SB_TARGET[entry_id] = found_id;
SB_HIT_DIR[entry_id] = t_lr;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
}
let next_st = if is_air { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
StatusModule::change_status_request_from_script(fighter.module_accessor, next_st, true);
}
if SB_STATE[entry_id] == 1 {
SB_TIMER[entry_id] -= 1;
KineticModule::clear_speed_all(fighter.module_accessor);
let t_boma = sv_battle_object::module_accessor(SB_TARGET[entry_id]);
if !t_boma.is_null() {
KineticModule::clear_speed_all(t_boma);
}
if SB_TIMER[entry_id] <= 0 {
SB_STATE[entry_id] = 2;
SB_TIMER[entry_id] = 12;
// Blauer/Lila Krit-Effekt + 30% Schaden!
macros::EFFECT(fighter, Hash40::new("sys_bg_criticalhit"), Hash40::new("top"), 0, 10, 10, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 10, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_criticalhit"));
let dmg = 30.0 * dmg_mult;
if elem == 1 {
// Eiszeit: Gegner einfrieren und weghauen!
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 40, (82.0 * kbg_mult) as i32, 0, 38, 11.0, 0.0, 10.0, 10.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_MAGIC);
} else if elem == 2 {
// Blitzgewitter: Weghauen + 2 Projektile schießen in Flugrichtung hinterher!
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 38, (88.0 * kbg_mult) as i32, 0, 42, 11.0, 0.0, 10.0, 10.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
let dir = SB_HIT_DIR[entry_id];
for b in 0..2 {
BOLT_ACTIVE[entry_id][b] = true;
BOLT_TIMER[entry_id][b] = 45;
BOLT_X[entry_id][b] = (*my_pos).x + (dir * 12.0);
BOLT_Y[entry_id][b] = (*my_pos).y + 8.0 + (b as f32 * 5.0);
BOLT_VX[entry_id][b] = dir * 3.4;
BOLT_VY[entry_id][b] = 1.6;
}
} else {
// Normal / Höllenfeuer: 30% (bzw. 33%) Schaden + Gegner sackt benommen zusammen!
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 361, 10, 0, 10, 11.0, 0.0, 10.0, 10.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
} else if SB_STATE[entry_id] == 2 {
SB_TIMER[entry_id] -= 1;
if SB_TIMER[entry_id] == 6 {
AttackModule::clear(fighter.module_accessor, 7, false);
}
if SB_TIMER[entry_id] <= 0 {
SB_STATE[entry_id] = 0;
}
}
// --- 5. UP B: 7 SEKUNDEN (420 FRAMES) FREIER SCHWERTRAUSCH-FLUG ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI && SPECIAL_COOLDOWN[entry_id] == 0 && !UPB_FLYING[entry_id] {
SPECIAL_COOLDOWN[entry_id] = 25;
AttackModule::clear(fighter.module_accessor, 0, false);
UPB_FLYING[entry_id] = true;
UPB_TIMER[entry_id] = 420; // 7 Sekunden!
UPB_BOLTS_FOLLOW[entry_id] = elem == 2; // Bei Blitz fliegen 2 Blitze links & rechts mit!
if elem == 2 {
for b in 0..2 {
let side = if b == 0 { -12.0 } else { 12.0 };
BOLT_ACTIVE[entry_id][b] = true;
BOLT_TIMER[entry_id][b] = 420;
BOLT_X[entry_id][b] = (*my_pos).x + side;
BOLT_Y[entry_id][b] = (*my_pos).y + 16.0;
BOLT_VX[entry_id][b] = 0.0;
BOLT_VY[entry_id][b] = 0.0;
}
}
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
if UPB_FLYING[entry_id] {
UPB_TIMER[entry_id] -= 1;
let sx = ControlModule::get_stick_x(fighter.module_accessor);
let sy = ControlModule::get_stick_y(fighter.module_accessor);
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: sx * 2.1, y: sy * 2.1, z: 0.0 });
if UPB_TIMER[entry_id] % 3 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 6, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
}
// Wenn du ihn in den Gegner steuerst -> Schwert-Angriff!
let dmg = 16.0 * dmg_mult;
let attr = if elem == 1 {
Hash40::new("collision_attr_ice") // Eiszeit: Friert Gegner ein!
} else if elem == 0 {
Hash40::new("collision_attr_fire")
} else {
Hash40::new("collision_attr_elec")
};
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 52, (88.0 * kbg_mult) as i32, 0, 40, 9.0, 0.0, 10.0, 4.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
// Mitlenkende Blitze links & rechts neben ihm bei Blitzgewitter!
if UPB_BOLTS_FOLLOW[entry_id] {
for b in 0..2 {
let side = if b == 0 { -14.0 } else { 14.0 };
BOLT_X[entry_id][b] = (*my_pos).x + side;
BOLT_Y[entry_id][b] = (*my_pos).y + 18.0;
}
}
if UPB_TIMER[entry_id] <= 0 || (!is_air && UPB_TIMER[entry_id] < 400) {
UPB_FLYING[entry_id] = false;
UPB_BOLTS_FOLLOW[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 7, false);
BOLT_ACTIVE[entry_id][0] = false;
BOLT_ACTIVE[entry_id][1] = false;
AttackModule::clear(fighter.module_accessor, 8, false);
AttackModule::clear(fighter.module_accessor, 9, false);
}
}
// --- AKTIVE EXTRA BLITZ-PROJEKTILE (IDs 8 & 9) ---
for b in 0..2 {
if BOLT_ACTIVE[entry_id][b] {
BOLT_TIMER[entry_id][b] -= 1;
if !UPB_BOLTS_FOLLOW[entry_id] {
BOLT_X[entry_id][b] += BOLT_VX[entry_id][b];
BOLT_Y[entry_id][b] += BOLT_VY[entry_id][b];
}
let rel_z = (BOLT_X[entry_id][b] - (*my_pos).x) * lr;
let rel_y = BOLT_Y[entry_id][b] - (*my_pos).y;
if BOLT_TIMER[entry_id][b] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
let attack_id = (8 + b) as u64;
macros::ATTACK(fighter, attack_id, 0, Hash40::new("top"), 8.0, 55, 80, 0, 32, 5.5, 0.0, rel_y, rel_z, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
if BOLT_TIMER[entry_id][b] <= 0 {
BOLT_ACTIVE[entry_id][b] = false;
AttackModule::clear(fighter.module_accessor, attack_id as i32, false);
}
}
}
}
}
pub fn install() {
Agent::new("edge")
.on_line(Main, edge_smashgod_frame)
.install();
}
