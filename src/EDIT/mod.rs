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
// 2 = Blitzgewitter (Extra Projektile / größere Hitboxen / Einmal-Hit)
static mut GOD_ELEMENT: [i32; 8] = [0; 8];
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];
static mut RNG_TICK: [u32; 8] = [0; 8];

// Up Smash: Tabuu-Schockwelle (expandierender Ring bis 50% Schaden!)
static mut USMASH_CHARGE: [i32; 8] = [0; 8];
static mut USMASH_TIMER: [i32; 8] = [0; 8];
static mut USMASH_TRIGGERED: [bool; 8] = [false; 8];
static mut TABUU_WAVE_ACTIVE: [bool; 8] = [false; 8];
static mut TABUU_WAVE_TIMER: [i32; 8] = [0; 8];
static mut TABUU_WAVE_RADIUS: [f32; 8] = [0.0; 8];
static mut TABUU_WAVE_POWER: [f32; 8] = [0.0; 8];

// Down Smash: Riesige Element-Explosion (+ Blitz-Nach-Explosion am Gegner!)
static mut DSMASH_CHARGE: [i32; 8] = [0; 8];
static mut DSMASH_TIMER: [i32; 8] = [0; 8];
static mut DSMASH_TRIGGERED: [bool; 8] = [false; 8];
static mut BLITZ_AFTERSHOCK_TIMER: [i32; 8] = [0; 8];
static mut BLITZ_AFTERSHOCK_X: [f32; 8] = [0.0; 8];
static mut BLITZ_AFTERSHOCK_Y: [f32; 8] = [0.0; 8];

// Forward Smash: Aufladbarer 360°-steuerbarer Strahl (Eis = Meteor | Blitz = Einmal-Hit)
static mut FSMASH_CHARGE: [i32; 8] = [0; 8];
static mut FSMASH_TIMER: [i32; 8] = [0; 8];
static mut FSMASH_TRIGGERED: [bool; 8] = [false; 8];
static mut BEAM_360_TIMER: [i32; 8] = [0; 8];
static mut BEAM_360_ANGLE: [f32; 8] = [0.0; 8];
static mut BEAM_360_POWER: [f32; 8] = [0.0; 8];
static mut BEAM_360_SINGLE_DONE: [bool; 8] = [false; 8];

// Neutral B: Durchdringungsstrahl (Boden geradeaus / Luft 45° Meteor-Spike)
static mut NB_CHARGE_TIMER: [i32; 8] = [0; 8];
static mut NB_BEAM_ACTIVE: [bool; 8] = [false; 8];
static mut NB_BEAM_TIMER: [i32; 8] = [0; 8];
static mut NB_BEAM_X: [f32; 8] = [0.0; 8];
static mut NB_BEAM_Y: [f32; 8] = [0.0; 8];
static mut NB_BEAM_VX: [f32; 8] = [0.0; 8];
static mut NB_BEAM_VY: [f32; 8] = [0.0; 8];
static mut NB_BEAM_AIR: [bool; 8] = [false; 8];

// Side B: Hinter Gegner / Mitte teleportieren -> Anime-Freeze -> 30% Krit-Schlag!
static mut SB_STATE: [i32; 8] = [0; 8];
static mut SB_TIMER: [i32; 8] = [0; 8];
static mut SB_TARGET: [u32; 8] = [999; 8];
static mut SB_HIT_DIR: [f32; 8] = [1.0; 8];

// Extra Blitz-Projektile (für Side B Blitz, Up B Blitz, Jab Blitz, Nair Blitz, Utilt Blitz)
static mut BOLT_ACTIVE: [[bool; 3]; 8] = [[false; 3]; 8];
static mut BOLT_TIMER: [[i32; 3]; 8] = [[0; 3]; 8];
static mut BOLT_X: [[f32; 3]; 8] = [[0.0; 3]; 8];
static mut BOLT_Y: [[f32; 3]; 8] = [[0.0; 3]; 8];
static mut BOLT_VX: [[f32; 3]; 8] = [[0.0; 3]; 8];
static mut BOLT_VY: [[f32; 3]; 8] = [[0.0; 3]; 8];
static mut BOLT_HOMING: [[bool; 3]; 8] = [[false; 3]; 8];

// Up B: 7 Sekunden (420 Frames) freier Schwertrausch-Flug
static mut UPB_FLYING: [bool; 8] = [false; 8];
static mut UPB_TIMER: [i32; 8] = [0; 8];
static mut UPB_BOLTS_FOLLOW: [bool; 8] = [false; 8];

// Luftangriffe (Nair Reverse-Wave, Up Air Global-Meteor, Fair/Bair 3-Wege, Dair Kegel)
static mut CURRENT_AERIAL: [i32; 8] = [0; 8];
static mut AERIAL_TIMER: [i32; 8] = [0; 8];
static mut AERIAL_CHARGE: [i32; 8] = [0; 8];
static mut AERIAL_TRIGGERED: [bool; 8] = [false; 8];

static mut AIR_PROJ_ACTIVE: [[bool; 3]; 8] = [[false; 3]; 8];
static mut AIR_PROJ_TIMER: [[i32; 3]; 8] = [[0; 3]; 8];
static mut AIR_PROJ_X: [[f32; 3]; 8] = [[0.0; 3]; 8];
static mut AIR_PROJ_Y: [[f32; 3]; 8] = [[0.0; 3]; 8];
static mut AIR_PROJ_VX: [[f32; 3]; 8] = [[0.0; 3]; 8];
static mut AIR_PROJ_VY: [[f32; 3]; 8] = [[0.0; 3]; 8];

static mut DAIR_CONE_TIMER: [i32; 8] = [0; 8];
static mut DAIR_CONE_STEP: [f32; 8] = [0.0; 8];
static mut DAIR_CONE_POWER: [f32; 8] = [0.0; 8];

// Boden-Attacken: Jab, Ftilt (Global Cape), Utilt (Himmelssalve), Dtilt (Schatten-Auflösen), Dash (50% Krit)
static mut GROUND_A_TIMER: [i32; 8] = [0; 8];
static mut GROUND_A_TRIGGERED: [bool; 8] = [false; 8];
static mut SHADOW_CLOAK_ACTIVE: [bool; 8] = [false; 8];
static mut SHADOW_CLOAK_TIMER: [i32; 8] = [0; 8];
static mut UTILT_SALVO_TIMER: [i32; 8] = [0; 8];
static mut UTILT_SALVO_Y: [f32; 8] = [0.0; 8];

// Klebe-Griff & Final Smash (Stock-Abzug ohne Respawn + Götter-Transformation!)
static mut STICKY_GRAB_TIMER: [i32; 8] = [0; 8];
static mut STICKY_GRAB_TARGET: [u32; 8] = [999; 8];
static mut FINAL_TRIGGERED: [bool; 8] = [false; 8];
static mut FINAL_TIMER: [i32; 8] = [0; 8];
static mut GOD_FORM_TIMER: [i32; 8] = [0; 8];

unsafe extern "C" fn edge_smashgod_frame(fighter: &mut L2CFighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id >= 8 {
            return;
        }
        RNG_TICK[entry_id] = RNG_TICK[entry_id].wrapping_add(17);
        let status_kind = StatusModule::status_kind(fighter.module_accessor);
        let motion_kind = MotionModule::motion_kind(fighter.module_accessor);
        let is_air = StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_AIR;
        let is_holding_a = ControlModule::check_button_on(fighter.module_accessor, *CONTROL_PAD_BUTTON_ATTACK);
        let my_pos = PostureModule::pos(fighter.module_accessor);
        let lr = PostureModule::lr(fighter.module_accessor);
        let elem = GOD_ELEMENT[entry_id];

        let form_mult = if GOD_FORM_TIMER[entry_id] > 0 { 1.15 } else { 1.0 };
        let dmg_mult = (if elem == 0 { 1.10 } else { 1.0 }) * form_mult;
        let kbg_mult = (if elem == 0 { 1.05 } else { 1.0 }) * form_mult;

        if SPECIAL_COOLDOWN[entry_id] > 0 {
            SPECIAL_COOLDOWN[entry_id] -= 1;
        }

        // --- PASSIVE ELEMENT-AURA & EISZEIT-VERTEIDIGUNG ---
        if elem == 1 {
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

        if GOD_FORM_TIMER[entry_id] > 0 {
            GOD_FORM_TIMER[entry_id] -= 1;
            if GOD_FORM_TIMER[entry_id] % 6 == 0 {
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 12, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
            }
        } else if (RNG_TICK[entry_id] % 18) == 0 {
            if elem == 0 {
                macros::EFFECT(fighter, Hash40::new("sys_flame"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
            } else if elem == 1 {
                macros::EFFECT(fighter, Hash40::new("sys_ice"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
            } else {
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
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
if TABUU_WAVE_ACTIVE[entry_id] {
TABUU_WAVE_TIMER[entry_id] -= 1;
TABUU_WAVE_RADIUS[entry_id] += 3.3;
let r = TABUU_WAVE_RADIUS[entry_id];
let p = TABUU_WAVE_POWER[entry_id];
if TABUU_WAVE_TIMER[entry_id] % 2 == 0 {
for seg in 0..16 {
let ang = (seg as f32) * 0.3927;
let oz = ang.cos() * r;
let oy = 10.0 + ang.sin() * r;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, oy, oz, 0.0, 0.0, 0.0, 1.5 + p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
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
// --- 3. DOWN SMASH: AUFLADBARE RIESIGE EXPLOSION (+ Blitz-Nach-Explosion am Gegner!) ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD {
if DSMASH_CHARGE[entry_id] < 75 {
DSMASH_CHARGE[entry_id] += 1;
}
if DSMASH_CHARGE[entry_id] % 6 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.0 + (DSMASH_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
}
}
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4 {
DSMASH_TIMER[entry_id] += 1;
AttackModule::clear(fighter.module_accessor, 0, false);
AttackModule::clear(fighter.module_accessor, 1, false);
if DSMASH_TIMER[entry_id] >= 10 && !DSMASH_TRIGGERED[entry_id] {
DSMASH_TRIGGERED[entry_id] = true;
let p = (DSMASH_CHARGE[entry_id] as f32 / 75.0).min(1.0);
DSMASH_CHARGE[entry_id] = 0;
let dmg = (18.0 + p * 18.0) * dmg_mult;
let rad = 16.0 + p * 12.0;
let kbg = ((88.0 + p * 25.0) * kbg_mult) as i32;
let bkb = ((42.0 + p * 20.0) * kbg_mult) as i32;
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 2.6 + p * 1.4, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 3.2 + p * 1.4, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));
let attr = if elem == 1 {
Hash40::new("collision_attr_ice")
} else if elem == 0 {
Hash40::new("collision_attr_fire")
} else {
Hash40::new("collision_attr_elec")
};
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), dmg, 50, kbg, 0, bkb, rad, 0.0, 8.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
}
if elem == 2 && DSMASH_TIMER[entry_id] >= 10 && DSMASH_TIMER[entry_id] <= 18 && BLITZ_AFTERSHOCK_TIMER[entry_id] == 0 {
if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
let t_pos = PostureModule::pos(t_boma);
BLITZ_AFTERSHOCK_TIMER[entry_id] = 14;
BLITZ_AFTERSHOCK_X[entry_id] = (*t_pos).x;
BLITZ_AFTERSHOCK_Y[entry_id] = (*t_pos).y + 8.0;
break;
}
}
}
}
if DSMASH_TIMER[entry_id] == 18 {
AttackModule::clear(fighter.module_accessor, 4, false);
}
if DSMASH_TIMER[entry_id] >= 26 {
DSMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
DSMASH_TRIGGERED[entry_id] = false;
DSMASH_TIMER[entry_id] = 0;
if status_kind != *FIGHTER_STATUS_KIND_ATTACK_LW4_START && status_kind != *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD {
DSMASH_CHARGE[entry_id] = 0;
}
}
if BLITZ_AFTERSHOCK_TIMER[entry_id] > 0 {
BLITZ_AFTERSHOCK_TIMER[entry_id] -= 1;
if BLITZ_AFTERSHOCK_TIMER[entry_id] == 10 {
let rel_z = (BLITZ_AFTERSHOCK_X[entry_id] - (*my_pos).x) * lr;
let rel_y = BLITZ_AFTERSHOCK_Y[entry_id] - (*my_pos).y;
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 2.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), 14.0, 75, 95, 0, 48, 12.0, 0.0, rel_y, rel_z, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if BLITZ_AFTERSHOCK_TIMER[entry_id] == 4 {
AttackModule::clear(fighter.module_accessor, 4, false);
}
}
// --- 4. FORWARD SMASH: AUFLADBARER 360°-STEUERBARER STRAHL (Eis = Meteor | Blitz = Einmal-Hit) ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD {
if FSMASH_CHARGE[entry_id] < 75 {
FSMASH_CHARGE[entry_id] += 1;
}
if FSMASH_CHARGE[entry_id] % 6 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 10, 0, 0, 0, 1.1 + (FSMASH_CHARGE[entry_id] as f32 * 0.02), 0, 0, 0, 0, 0, 0, true);
}
}
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4 {
FSMASH_TIMER[entry_id] += 1;
AttackModule::clear(fighter.module_accessor, 0, false);
AttackModule::clear(fighter.module_accessor, 1, false);
if FSMASH_TIMER[entry_id] >= 10 && !FSMASH_TRIGGERED[entry_id] {
FSMASH_TRIGGERED[entry_id] = true;
let p = (FSMASH_CHARGE[entry_id] as f32 / 75.0).min(1.0);
FSMASH_CHARGE[entry_id] = 0;
BEAM_360_TIMER[entry_id] = 75;
BEAM_360_ANGLE[entry_id] = 0.0;
BEAM_360_POWER[entry_id] = p;
BEAM_360_SINGLE_DONE[entry_id] = false;
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));
}
if FSMASH_TIMER[entry_id] >= 22 {
FSMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
FSMASH_TRIGGERED[entry_id] = false;
FSMASH_TIMER[entry_id] = 0;
if status_kind != *FIGHTER_STATUS_KIND_ATTACK_S4_START && status_kind != *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD {
FSMASH_CHARGE[entry_id] = 0;
}
}
if BEAM_360_TIMER[entry_id] > 0 {
BEAM_360_TIMER[entry_id] -= 1;
KineticModule::clear_speed_all(fighter.module_accessor);
let sx = ControlModule::get_stick_x(fighter.module_accessor);
let sy = ControlModule::get_stick_y(fighter.module_accessor);
if (sx * sx + sy * sy).sqrt() > 0.2 {
let local_x = sx * lr;
BEAM_360_ANGLE[entry_id] = sy.atan2(local_x);
}
let ang = BEAM_360_ANGLE[entry_id];
let p = BEAM_360_POWER[entry_id];
let max_len = 56.0 + (p * 24.0);
let end_z = ang.cos() * max_len;
let end_y = 10.0 + ang.sin() * max_len;
if BEAM_360_TIMER[entry_id] % 2 == 0 {
for step in 1..7 {
let d = (step as f32 / 6.0) * max_len;
let pz = ang.cos() * d;
let py = 10.0 + ang.sin() * d;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, py, pz, 0.0, 0.0, 0.0, 1.4 + p * 0.7, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
if elem == 2 {
if !BEAM_360_SINGLE_DONE[entry_id] {
BEAM_360_SINGLE_DONE[entry_id] = true;
let dmg = 34.0 + p * 18.0;
macros::ATTACK(fighter, 3, 0, Hash40::new("top"), dmg, 45, 102, 0, 52, 8.5, 0.0, 10.0, 0.0, Some(0.0), Some(end_y), Some(end_z), 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if BEAM_360_TIMER[entry_id] == 65 {
AttackModule::clear(fighter.module_accessor, 3, false);
}
} else {
let is_last = BEAM_360_TIMER[entry_id] <= 3;
let angle = if elem == 1 { 270 } else if is_last { 45 } else { 361 };
let tick_dmg = (2.4 + p * 1.8) * dmg_mult;
let kbg = if elem == 1 { 85 } else if is_last { (95.0 * kbg_mult) as i32 } else { 15 };
let bkb = if elem == 1 { 40 } else if is_last { (45.0 * kbg_mult) as i32 } else { 14 };
let attr = if elem == 0 { Hash40::new("collision_attr_fire") } else { Hash40::new("collision_attr_purple") };
if BEAM_360_TIMER[entry_id] % 4 == 0 {
macros::ATTACK(fighter, 3, 0, Hash40::new("top"), tick_dmg, angle, kbg, 0, bkb, 7.5, 0.0, 10.0, 0.0, Some(0.0), Some(end_y), Some(end_z), 0.4, 0.6, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
} else if BEAM_360_TIMER[entry_id] % 4 == 2 {
AttackModule::clear(fighter.module_accessor, 3, false);
}
}
if BEAM_360_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 3, false);
}
}
// --- 5. NEUTRAL B: DURCHDRINGUNGSSTRAHL (Boden = geradeaus | Luft = 45° Meteor-Spike!) ---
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
if NB_BEAM_ACTIVE[entry_id] {
NB_BEAM_TIMER[entry_id] -= 1;
NB_BEAM_X[entry_id] += NB_BEAM_VX[entry_id];
NB_BEAM_Y[entry_id] += NB_BEAM_VY[entry_id];
let rel_z = (NB_BEAM_X[entry_id] - (*my_pos).x) * lr;
let rel_y = NB_BEAM_Y[entry_id] - (*my_pos).y;
let size = if elem == 2 { 11.5 } else { 7.8 };
let eff_scale = if elem == 2 { 2.6 } else { 1.9 };
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, eff_scale, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
let dmg = 22.0 * dmg_mult;
let angle = if NB_BEAM_AIR[entry_id] { 270 } else { 42 };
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
// --- 6. SIDE B: SCHATTEN-TELEPORT -> ANIME-FREEZE -> 30% KRIT-SCHLAG! ---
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
PostureModule::set_pos(fighter.module_accessor, &Vector3f {
x: (*t_pos).x - (t_lr * 11.0),
y: (*t_pos).y,
z: (*t_pos).z
});
PostureModule::set_lr(fighter.module_accessor, t_lr);
PostureModule::update_rot_y_lr(fighter.module_accessor);
SB_STATE[entry_id] = 1;
SB_TIMER[entry_id] = 18;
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
macros::EFFECT(fighter, Hash40::new("sys_bg_criticalhit"), Hash40::new("top"), 0, 10, 10, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 10, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_criticalhit"));
let dmg = 30.0 * dmg_mult;
if elem == 1 {
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 40, (82.0 * kbg_mult) as i32, 0, 38, 11.0, 0.0, 10.0, 10.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_MAGIC);
} else if elem == 2 {
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 38, (88.0 * kbg_mult) as i32, 0, 42, 11.0, 0.0, 10.0, 10.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
let dir = SB_HIT_DIR[entry_id];
for b in 0..2 {
BOLT_ACTIVE[entry_id][b] = true;
BOLT_TIMER[entry_id][b] = 45;
BOLT_X[entry_id][b] = (*my_pos).x + (dir * 12.0);
BOLT_Y[entry_id][b] = (*my_pos).y + 8.0 + (b as f32 * 5.0);
BOLT_VX[entry_id][b] = dir * 3.4;
BOLT_VY[entry_id][b] = 1.6;
BOLT_HOMING[entry_id][b] = false;
}
} else {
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
// --- 7. UP B: 7 SEKUNDEN (420 FRAMES) FREIER SCHWERTRAUSCH-FLUG ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI && SPECIAL_COOLDOWN[entry_id] == 0 && !UPB_FLYING[entry_id] {
SPECIAL_COOLDOWN[entry_id] = 25;
AttackModule::clear(fighter.module_accessor, 0, false);
UPB_FLYING[entry_id] = true;
UPB_TIMER[entry_id] = 420;
UPB_BOLTS_FOLLOW[entry_id] = elem == 2;
if elem == 2 {
for b in 0..2 {
let side = if b == 0 { -12.0 } else { 12.0 };
BOLT_ACTIVE[entry_id][b] = true;
BOLT_TIMER[entry_id][b] = 420;
BOLT_X[entry_id][b] = (*my_pos).x + side;
BOLT_Y[entry_id][b] = (*my_pos).y + 16.0;
BOLT_VX[entry_id][b] = 0.0;
BOLT_VY[entry_id][b] = 0.0;
BOLT_HOMING[entry_id][b] = false;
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
let dmg = 16.0 * dmg_mult;
let attr = if elem == 1 {
Hash40::new("collision_attr_ice")
} else if elem == 0 {
Hash40::new("collision_attr_fire")
} else {
Hash40::new("collision_attr_elec")
};
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 52, (88.0 * kbg_mult) as i32, 0, 40, 9.0, 0.0, 10.0, 4.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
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
// --- 8. BODEN-ATTACKEN: JAB, FTILT (Global-Cape), UTILT (Himmelssalve), DTILT (Schatten-Auflösen), DASH (50% Krit!) ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK || status_kind == *FIGHTER_STATUS_KIND_ATTACK_100 {
GROUND_A_TIMER[entry_id] += 1;
AttackModule::clear(fighter.module_accessor, 0, false);
if GROUND_A_TIMER[entry_id] == 4 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
let dmg = 9.0 * dmg_mult;
let attr = if elem == 1 { Hash40::new("collision_attr_ice") } else if elem == 0 { Hash40::new("collision_attr_fire") } else { Hash40::new("collision_attr_elec") };
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 10, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 45, (75.0 * kbg_mult) as i32, 0, 32, 7.5, 0.0, 10.0, 10.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
// Bei Blitz (elem == 2): Projektil kommt zusätzlich von oben herab!
if elem == 2 {
BOLT_ACTIVE[entry_id][0] = true;
BOLT_TIMER[entry_id][0] = 28;
BOLT_X[entry_id][0] = (*my_pos).x + (lr * 11.0);
BOLT_Y[entry_id][0] = (*my_pos).y + 48.0;
BOLT_VX[entry_id][0] = 0.0;
BOLT_VY[entry_id][0] = -3.6;
BOLT_HOMING[entry_id][0] = false;
}
}
if GROUND_A_TIMER[entry_id] == 10 { AttackModule::clear(fighter.module_accessor, 7, false); }
if GROUND_A_TIMER[entry_id] >= 16 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S3 {
// FORWARD TILT: Globaler Reality-Flip / Mario Cape über die gesamte Stage!
GROUND_A_TIMER[entry_id] += 1;
AttackModule::clear(fighter.module_accessor, 0, false);
if GROUND_A_TIMER[entry_id] == 5 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 3.8, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_swing_05"));
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
PostureModule::reverse_lr(t_boma);
PostureModule::update_rot_y_lr(t_boma);
let vx = KineticModule::get_sum_speed_x(t_boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
let vy = KineticModule::get_sum_speed_y(t_boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
KineticModule::clear_speed_all(t_boma);
KineticModule::add_speed(t_boma, &Vector3f { x: -vx, y: vy, z: 0.0 });
}
}
}
if GROUND_A_TIMER[entry_id] >= 16 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI3 {
// UP TILT: Große Salve nach oben (Blitz = größer + extra Salven links & rechts!)
GROUND_A_TIMER[entry_id] += 1;
AttackModule::clear(fighter.module_accessor, 0, false);
if GROUND_A_TIMER[entry_id] == 5 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
UTILT_SALVO_TIMER[entry_id] = 28;
UTILT_SALVO_Y[entry_id] = 14.0;
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_m"));
}
if GROUND_A_TIMER[entry_id] >= 18 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW3 && !SHADOW_CLOAK_ACTIVE[entry_id] {
// DOWN TILT: Schatten-Auflösen (schnell + Super-Sprung + Explosion bei Tastendruck!)
SHADOW_CLOAK_ACTIVE[entry_id] = true;
SHADOW_CLOAK_TIMER[entry_id] = 240;
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, true);
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_DASH {
// DASH ATTACK: Blitzschneller Sprint -> 50% Krit-Treffer bei Berührung!
GROUND_A_TIMER[entry_id] += 1;
AttackModule::clear(fighter.module_accessor, 0, false);
if GROUND_A_TIMER[entry_id] >= 3 && GROUND_A_TIMER[entry_id] <= 14 {
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: lr * 3.8, y: 0.0, z: 0.0 });
if GROUND_A_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 6, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
}
if !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
let dmg = 50.0 * dmg_mult;
if elem == 1 {
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 45, (85.0 * kbg_mult) as i32, 0, 40, 9.5, 0.0, 10.0, 6.0, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_MAGIC);
} else if elem == 2 {
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 40, (105.0 * kbg_mult) as i32, 0, 50, 9.5, 0.0, 10.0, 6.0, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else {
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 361, 10, 0, 10, 9.5, 0.0, 10.0, 6.0, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
}
if GROUND_A_TIMER[entry_id] >= 3 && GROUND_A_TIMER[entry_id] <= 14 && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
macros::EFFECT(fighter, Hash40::new("sys_bg_criticalhit"), Hash40::new("top"), 0, 10, 8, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_criticalhit"));
}
if GROUND_A_TIMER[entry_id] == 15 { AttackModule::clear(fighter.module_accessor, 7, false); }
if GROUND_A_TIMER[entry_id] >= 22 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
GROUND_A_TRIGGERED[entry_id] = false;
GROUND_A_TIMER[entry_id] = 0;
}
// --- AKTIVE UP-TILT HIMMELSSALVE (IDs 7, 8, 9) ---
if UTILT_SALVO_TIMER[entry_id] > 0 {
UTILT_SALVO_TIMER[entry_id] -= 1;
UTILT_SALVO_Y[entry_id] += 2.6;
let sy = UTILT_SALVO_Y[entry_id];
let main_rad = if elem == 2 { 10.5 } else { 7.0 };
let main_scale = if elem == 2 { 2.2 } else { 1.5 };
let dmg = 14.0 * dmg_mult;
let kbg = (88.0 * kbg_mult) as i32;
let bkb = (40.0 * kbg_mult) as i32;
let attr = if elem == 1 { Hash40::new("collision_attr_ice") } else if elem == 0 { Hash40::new("collision_attr_fire") } else { Hash40::new("collision_attr_elec") };
if UTILT_SALVO_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, sy, 0.0, 0.0, 0.0, 0.0, main_scale, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
if elem == 2 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, sy, 14.0, 0.0, 0.0, 0.0, 1.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, sy, -14.0, 0.0, 0.0, 0.0, 1.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 88, kbg, 0, bkb, main_rad, 0.0, sy, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
if elem == 2 {
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), 10.0, 88, 84, 0, 36, 6.5, 0.0, sy, 14.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 10.0, 88, 84, 0, 36, 6.5, 0.0, sy, -14.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
}
if UTILT_SALVO_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 7, false);
AttackModule::clear(fighter.module_accessor, 8, false);
AttackModule::clear(fighter.module_accessor, 9, false);
}
}
// --- AKTIVES DOWN-TILT SCHATTEN-AUFLÖSEN ---
if SHADOW_CLOAK_ACTIVE[entry_id] {
SHADOW_CLOAK_TIMER[entry_id] -= 1;
HitModule::set_whole(fighter.module_accessor, HitStatus(*HIT_STATUS_XLU), 0);
VisibilityModule::set_whole(fighter.module_accessor, false);
let sx = ControlModule::get_stick_x(fighter.module_accessor);
if sx.abs() > 0.15 {
PostureModule::set_pos(fighter.module_accessor, &Vector3f {
x: (*my_pos).x + (sx * 2.8),
y: (*my_pos).y,
z: (*my_pos).z
});
}
if ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_JUMP) {
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: 0.0, y: 3.4, z: 0.0 });
}
let action_pressed = ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_ATTACK)
|| ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL)
|| ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_GUARD)
|| ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_CATCH);
if action_pressed || SHADOW_CLOAK_TIMER[entry_id] <= 0 {
SHADOW_CLOAK_ACTIVE[entry_id] = false;
HitModule::set_whole(fighter.module_accessor, HitStatus(*HIT_STATUS_NORMAL), 0);
VisibilityModule::set_whole(fighter.module_accessor, true);
let rad = if elem == 2 { 17.0 } else { 10.5 };
let scale = if elem == 2 { 2.8 } else { 1.8 };
let dmg = 14.0 * dmg_mult;
let attr = if elem == 1 { Hash40::new("collision_attr_ice") } else if elem == 0 { Hash40::new("collision_attr_fire") } else { Hash40::new("collision_attr_elec") };
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, scale, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_m"));
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 65, (85.0 * kbg_mult) as i32, 0, 38, rad, 0.0, 10.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
SPECIAL_COOLDOWN[entry_id] = 12;
}
} else if SPECIAL_COOLDOWN[entry_id] == 6 {
AttackModule::clear(fighter.module_accessor, 7, false);
}
// --- 9. LUFTANGRIFFE: UP AIR, FAIR/BAIR, DAIR, NEUTRAL AIR (Reverse-Schockwelle!) ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR {
if CURRENT_AERIAL[entry_id] == 0 {
if motion_kind == hash40("attack_air_hi") { CURRENT_AERIAL[entry_id] = 1; }
else if motion_kind == hash40("attack_air_lw") { CURRENT_AERIAL[entry_id] = 2; }
else if motion_kind == hash40("attack_air_f") { CURRENT_AERIAL[entry_id] = 3; }
else if motion_kind == hash40("attack_air_b") { CURRENT_AERIAL[entry_id] = 4; }
else if motion_kind == hash40("attack_air_n") { CURRENT_AERIAL[entry_id] = 5; }
}
if CURRENT_AERIAL[entry_id] != 0 {
AttackModule::clear(fighter.module_accessor, 0, false);
AttackModule::clear(fighter.module_accessor, 1, false);
AERIAL_TIMER[entry_id] += 1;
// NEUTRAL AIR (5): Sofortige Reverse-Schockwelle (zieht Gegner rein / Eis friert ein / Blitz verfolgt!)
if CURRENT_AERIAL[entry_id] == 5 && AERIAL_TIMER[entry_id] == 4 && !AERIAL_TRIGGERED[entry_id] {
AERIAL_TRIGGERED[entry_id] = true;
let dmg = 12.0 * dmg_mult;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
if elem == 1 {
// Eiszeit: Friert ein!
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), dmg, 150, 75, 0, 35, 16.0, 0.0, 10.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_MAGIC);
} else if elem == 2 {
// Blitzgewitter: Schleudert weg + zielsuchendes Blitz-Projektil verfolgt den Gegner!
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), dmg, 45, (88.0 * kbg_mult) as i32, 0, 42, 16.0, 0.0, 10.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
BOLT_ACTIVE[entry_id][0] = true;
BOLT_TIMER[entry_id][0] = 75;
BOLT_X[entry_id][0] = (*my_pos).x + (lr * 8.0);
BOLT_Y[entry_id][0] = (*my_pos).y + 12.0;
BOLT_VX[entry_id][0] = lr * 2.5;
BOLT_VY[entry_id][0] = 0.0;
BOLT_HOMING[entry_id][0] = true;
} else {
// Reverse-Winkel (150°): Schleudert Gegner in die entgegengesetzte Richtung (zu dir hin)!
let attr = if elem == 0 { Hash40::new("collision_attr_fire") } else { Hash40::new("collision_attr_purple") };
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), dmg, 150, (82.0 * kbg_mult) as i32, 0, 38, 16.0, 0.0, 10.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
if CURRENT_AERIAL[entry_id] == 5 && AERIAL_TIMER[entry_id] >= 12 {
AttackModule::clear(fighter.module_accessor, 2, false);
CURRENT_AERIAL[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
// UP AIR (1): Aufladbarer Stage-weiter Gravitations-Meteor (0.1% Schaden!)
if CURRENT_AERIAL[entry_id] == 1 {
if is_holding_a && AERIAL_CHARGE[entry_id] < 60 {
AERIAL_CHARGE[entry_id] += 1;
if AERIAL_CHARGE[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 18, 0, 0, 0, 0, 1.2 + (AERIAL_CHARGE[entry_id] as f32 * 0.025), 0, 0, 0, 0, 0, 0, true);
}
} else if !AERIAL_TRIGGERED[entry_id] {
AERIAL_TRIGGERED[entry_id] = true;
let p = (AERIAL_CHARGE[entry_id] as f32 / 60.0).min(1.0);
AERIAL_CHARGE[entry_id] = 0;
let kbg = (45.0 + p * 85.0) as i32;
let bkb = (25.0 + p * 55.0) as i32;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 20, 0, 0, 0, 0, 4.5, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_m"));
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 0.1, 270, kbg, 0, bkb, 220.0, 0.0, 10.0, 0.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
if AERIAL_TRIGGERED[entry_id] && AERIAL_TIMER[entry_id] >= 12 {
AttackModule::clear(fighter.module_accessor, 2, false);
CURRENT_AERIAL[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
}
// DOWN AIR (2): Aufladbare fokussierte Kegel-Schockwelle nach unten (Feuer = Extra-Boost!)
if CURRENT_AERIAL[entry_id] == 2 {
if is_holding_a && AERIAL_CHARGE[entry_id] < 60 {
AERIAL_CHARGE[entry_id] += 1;
KineticModule::clear_speed_all(fighter.module_accessor);
if AERIAL_CHARGE[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 2, 0, 0, 0, 0, 1.2 + (AERIAL_CHARGE[entry_id] as f32 * 0.02), 0, 0, 0, 0, 0, 0, true);
}
} else if !AERIAL_TRIGGERED[entry_id] {
AERIAL_TRIGGERED[entry_id] = true;
let p = (AERIAL_CHARGE[entry_id] as f32 / 60.0).min(1.0);
AERIAL_CHARGE[entry_id] = 0;
DAIR_CONE_TIMER[entry_id] = 24;
DAIR_CONE_STEP[entry_id] = 6.0;
DAIR_CONE_POWER[entry_id] = p;
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));
}
if AERIAL_TRIGGERED[entry_id] && AERIAL_TIMER[entry_id] >= 14 {
CURRENT_AERIAL[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
}
// FORWARD AIR (3) & BACK AIR (4): 3-Wege-Salve
if (CURRENT_AERIAL[entry_id] == 3 || CURRENT_AERIAL[entry_id] == 4) && AERIAL_TIMER[entry_id] == 6 && !AERIAL_TRIGGERED[entry_id] {
AERIAL_TRIGGERED[entry_id] = true;
let mut dir = lr;
if CURRENT_AERIAL[entry_id] == 4 {
PostureModule::reverse_lr(fighter.module_accessor);
PostureModule::update_rot_y_lr(fighter.module_accessor);
dir = -lr;
}
let spd = 3.2;
AIR_PROJ_ACTIVE[entry_id][0] = true;
AIR_PROJ_TIMER[entry_id][0] = 42;
AIR_PROJ_X[entry_id][0] = (*my_pos).x + (dir * 10.0);
AIR_PROJ_Y[entry_id][0] = (*my_pos).y + 10.0;
AIR_PROJ_VX[entry_id][0] = dir * spd;
AIR_PROJ_VY[entry_id][0] = 0.0;
AIR_PROJ_ACTIVE[entry_id][1] = true;
AIR_PROJ_TIMER[entry_id][1] = 42;
AIR_PROJ_X[entry_id][1] = (*my_pos).x + (dir * 6.0);
AIR_PROJ_Y[entry_id][1] = (*my_pos).y + 14.0;
AIR_PROJ_VX[entry_id][1] = 0.0;
AIR_PROJ_VY[entry_id][1] = spd;
AIR_PROJ_ACTIVE[entry_id][2] = true;
AIR_PROJ_TIMER[entry_id][2] = 42;
AIR_PROJ_X[entry_id][2] = (*my_pos).x + (dir * 6.0);
AIR_PROJ_Y[entry_id][2] = (*my_pos).y + 4.0;
AIR_PROJ_VX[entry_id][2] = 0.0;
AIR_PROJ_VY[entry_id][2] = -spd;
}
if (CURRENT_AERIAL[entry_id] == 3 || CURRENT_AERIAL[entry_id] == 4) && AERIAL_TIMER[entry_id] >= 18 {
CURRENT_AERIAL[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
}
} else {
CURRENT_AERIAL[entry_id] = 0;
AERIAL_TIMER[entry_id] = 0;
AERIAL_TRIGGERED[entry_id] = false;
AERIAL_CHARGE[entry_id] = 0;
}
// --- AKTIVE EXTRA BLITZ-PROJEKTILE (inkl. Zielsuche für Nair-Blitz!) ---
for b in 0..3 {
if BOLT_ACTIVE[entry_id][b] {
BOLT_TIMER[entry_id][b] -= 1;
if BOLT_HOMING[entry_id][b] {
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
let t_pos = PostureModule::pos(t_boma);
let dx = (*t_pos).x - BOLT_X[entry_id][b];
let dy = ((*t_pos).y + 8.0) - BOLT_Y[entry_id][b];
let dist = (dx * dx + dy * dy).sqrt().max(1.0);
BOLT_VX[entry_id][b] = (dx / dist) * 3.1;
BOLT_VY[entry_id][b] = (dy / dist) * 3.1;
break;
}
}
}
if !UPB_BOLTS_FOLLOW[entry_id] {
BOLT_X[entry_id][b] += BOLT_VX[entry_id][b];
BOLT_Y[entry_id][b] += BOLT_VY[entry_id][b];
}
let rel_z = (BOLT_X[entry_id][b] - (*my_pos).x) * lr;
let rel_y = BOLT_Y[entry_id][b] - (*my_pos).y;
if BOLT_TIMER[entry_id][b] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
let attack_id = (7 + b) as u64;
macros::ATTACK(fighter, attack_id, 0, Hash40::new("top"), 8.5, 55, 82, 0, 34, 5.8, 0.0, rel_y, rel_z, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
if BOLT_TIMER[entry_id][b] <= 0 {
BOLT_ACTIVE[entry_id][b] = false;
BOLT_HOMING[entry_id][b] = false;
AttackModule::clear(fighter.module_accessor, attack_id as i32, false);
}
}
}
// --- AKTIVE 3-WEGE-PROJEKTILE FÜR FAIR & BAIR ---
for p_idx in 0..3 {
if AIR_PROJ_ACTIVE[entry_id][p_idx] {
AIR_PROJ_TIMER[entry_id][p_idx] -= 1;
AIR_PROJ_X[entry_id][p_idx] += AIR_PROJ_VX[entry_id][p_idx];
AIR_PROJ_Y[entry_id][p_idx] += AIR_PROJ_VY[entry_id][p_idx];
let rel_z = (AIR_PROJ_X[entry_id][p_idx] - (*my_pos).x) * lr;
let rel_y = AIR_PROJ_Y[entry_id][p_idx] - (*my_pos).y;
let rad = if elem == 2 { 7.5 } else { 4.8 };
let scale = if elem == 2 { 1.8 } else { 1.2 };
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, scale, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
let dmg = 11.0 * dmg_mult;
let kbg = (82.0 * kbg_mult) as i32;
let bkb = (36.0 * kbg_mult) as i32;
let attr = if elem == 1 {
Hash40::new("collision_attr_ice")
} else if elem == 0 {
Hash40::new("collision_attr_fire")
} else {
Hash40::new("collision_attr_elec")
};
macros::ATTACK(fighter, p_idx as u64, 0, Hash40::new("top"), dmg, 48, kbg, 0, bkb, rad, 0.0, rel_y, rel_z, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
if AIR_PROJ_TIMER[entry_id][p_idx] <= 0 {
AIR_PROJ_ACTIVE[entry_id][p_idx] = false;
AttackModule::clear(fighter.module_accessor, p_idx as i32, false);
}
}
}
// --- AKTIVE DOWN-AIR KEGEL-SCHOCKWELLE NACH UNTEN ---
if DAIR_CONE_TIMER[entry_id] > 0 {
DAIR_CONE_TIMER[entry_id] -= 1;
DAIR_CONE_STEP[entry_id] += 2.6;
let dist = DAIR_CONE_STEP[entry_id];
let p = DAIR_CONE_POWER[entry_id];
let cone_rad = 6.0 + (dist * 0.16) + (p * 3.0);
if DAIR_CONE_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, -dist, 0.0, 0.0, 0.0, 0.0, 1.5 + (dist * 0.025), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
let fire_bonus_dmg = if elem == 0 { 1.20 } else { 1.0 };
let fire_bonus_kb = if elem == 0 { 1.18 } else { 1.0 };
let dmg = (17.0 + p * 16.0) * fire_bonus_dmg;
let kbg = ((95.0 + p * 35.0) * fire_bonus_kb) as i32;
let bkb = ((48.0 + p * 25.0) * fire_bonus_kb) as i32;
let attr = if elem == 0 { Hash40::new("collision_attr_fire") } else { Hash40::new("collision_attr_purple") };
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), dmg, 270, kbg, 0, bkb, cone_rad, 0.0, -dist, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
if DAIR_CONE_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 2, false);
}
}
// --- 10. KLEBE-GRIFF (Reproduzierter Dark-Star-Bug: Gegner klebt an dir, während du frei angreifen kannst!) ---
if status_kind == *FIGHTER_STATUS_KIND_THROW && STICKY_GRAB_TIMER[entry_id] == 0 {
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
STICKY_GRAB_TIMER[entry_id] = 150;
STICKY_GRAB_TARGET[entry_id] = obj_id;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
break;
}
}
}
if STICKY_GRAB_TIMER[entry_id] > 0 {
STICKY_GRAB_TIMER[entry_id] -= 1;
let t_boma = sv_battle_object::module_accessor(STICKY_GRAB_TARGET[entry_id]);
if !t_boma.is_null() {
KineticModule::clear_speed_all(t_boma);
PostureModule::set_pos(t_boma, &Vector3f {
x: (*my_pos).x - (lr * 6.0),
y: (*my_pos).y + 10.0,
z: (*my_pos).z
});
}
}
// --- 11. FINAL SMASH (Zieht Gegner 1 Stock ab, behält aber seine alten Prozente & Position!) ---
        if status_kind == *FIGHTER_STATUS_KIND_FINAL {
            FINAL_TIMER[entry_id] += 1;
            KineticModule::clear_speed_all(fighter.module_accessor);
            if !FINAL_TRIGGERED[entry_id] {
                FINAL_TRIGGERED[entry_id] = true;
                GOD_FORM_TIMER[entry_id] = 900; // 15 Sekunden Götter-Aura!
                macros::EFFECT(fighter, Hash40::new("sys_bg_criticalhit"), Hash40::new("top"), 0, 12, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 12, 0, 0, 0, 0, 3.2, 0, 0, 0, 0, 0, 0, true);
                macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));

                let my_id = (*fighter.module_accessor).battle_object_id;
                for obj_id in 0..8 {
                    let t_boma = sv_battle_object::module_accessor(obj_id);
                    if !t_boma.is_null() && obj_id != my_id {
                        let saved_dmg = DamageModule::damage(t_boma, 0);
                        let saved_pos = *PostureModule::pos(t_boma);
                        // Offiziellen Stock-Abzug auslösen und alte Prozente + Position sofort wiederherstellen!
                        StatusModule::change_status_request_from_script(t_boma, *FIGHTER_STATUS_KIND_DEAD, true);
                        DamageModule::add_damage(t_boma, saved_dmg, 0);
                        PostureModule::set_pos(t_boma, &saved_pos);
                    }
                }
            }
            if FINAL_TIMER[entry_id] >= 25 {
                FINAL_TIMER[entry_id] = 0;
                let next_st = if is_air { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
                StatusModule::change_status_request_from_script(fighter.module_accessor, next_st, true);
            }
        } else {
            FINAL_TRIGGERED[entry_id] = false;
            FINAL_TIMER[entry_id] = 0;
        }
    }
}
pub fn install() {
Agent::new("edge")
.on_line(Main, edge_smashgod_frame)
.install();
}
