//! Byte offsets from rebuild/symbols.txt and the packed room record layouts.
//! WORDS gives a record stride in 16-bit words, including its type tag.
pub(super) mod ds {
    pub(crate) const CLIP_BOTTOM: i32 = 132;
    pub(crate) const TRACK_COUNT: i32 = 6834;
    pub(crate) const AUDIBLE: i32 = 6838;
    pub(crate) const TIMER_ACTIVE: i32 = 6840;
    pub(crate) const RESTART_SONG: i32 = 6841;
    pub(crate) const SEQUENCE_TIME: i32 = 6842;
    pub(crate) const TRACK: i32 = 6846;
    pub(crate) const MIDI_NOTES: i32 = 6848;
    pub(crate) const MIDI_CHANNELS: i32 = 6864;
    pub(crate) const MIDI_READY: i32 = 6880;
    pub(crate) const DRUM_NOTES: i32 = 6881;
    pub(crate) const EVENT_BYTES: i32 = 6886;
    pub(crate) const DRUM_BITS: i32 = 6900;
    pub(crate) const DEFAULT_MOD: i32 = 6905;
    pub(crate) const DEFAULT_CARRIER: i32 = 6919;
    pub(crate) const BASS_MOD: i32 = 6933;
    pub(crate) const BASS_CARRIER: i32 = 6947;
    pub(crate) const SNARE: i32 = 6961;
    pub(crate) const TOM: i32 = 6975;
    pub(crate) const CYMBAL: i32 = 6989;
    pub(crate) const HI_HAT: i32 = 7003;
    pub(crate) const MELODIC_OPS: i32 = 7017;
    pub(crate) const RHYTHM_OPS: i32 = 7035;
    pub(crate) const OPERATOR_OFFSET: i32 = 7057;
    pub(crate) const IS_CARRIER: i32 = 7075;
    pub(crate) const MELODIC_CHANNEL: i32 = 7093;
    pub(crate) const DRUM_CHANNEL: i32 = 7111;
    pub(crate) const NOTE_FREQUENCIES: i32 = 7130;
    pub(crate) const CHARSET_NAME: i32 = 7370;
    pub(crate) const ROOM_CLIP_BOTTOM1: i32 = 7384;
    pub(crate) const BACKGROUND_NAME1: i32 = 7424;
    pub(crate) const SPRITE_FILE1: i32 = 7434;
    pub(crate) const TILE_FILE1: i32 = 7444;
    pub(crate) const CAVE_FILE1: i32 = 7455;
    pub(crate) const TERRAIN_FILE1: i32 = 7465;
    pub(crate) const SHAFT_BLINK: i32 = 7476;
    pub(crate) const ROOM_CLIP_BOTTOM5: i32 = 7478;
    pub(crate) const SPRITE_FILE3: i32 = 7518;
    pub(crate) const TILE_FILE3: i32 = 7528;
    pub(crate) const ALTERNATE_TILE_FILE3: i32 = 7539;
    pub(crate) const CAVE_FILE3: i32 = 7551;
    pub(crate) const TERRAIN_FILE3: i32 = 7561;
    pub(crate) const ROOM_CLIP_BOTTOM3: i32 = 7592;
    pub(crate) const BACKGROUND_NAME5: i32 = 7630;
    pub(crate) const SPRITE_FILE5: i32 = 7640;
    pub(crate) const TILE_FILE5: i32 = 7650;
    pub(crate) const CAVE_FILE5: i32 = 7661;
    pub(crate) const TERRAIN_FILE5: i32 = 7671;
    pub(crate) const DEATH_FRAMES: i32 = 7682;
    pub(crate) const WALK_FRAMES: i32 = 7698;
    pub(crate) const STEPS: i32 = 7710;
    pub(crate) const WALK_OFFSETS: i32 = 7722;
    pub(crate) const SWING_FRAMES: i32 = 7734;
    pub(crate) const BOSS_PARTS: i32 = 7774;
    pub(crate) const ENEMY_FRAMES: i32 = 7834;
    pub(crate) const FIRST_ARENA_NAME: i32 = 7842;
    pub(crate) const SPRITE_FILE2: i32 = 7851;
    pub(crate) const TILE_FILE2: i32 = 7861;
    pub(crate) const FACING_RIGHT: i32 = 7872;
    pub(crate) const FACING_LEFT: i32 = 7992;
    pub(crate) const JUMP_FRAMES: i32 = 8112;
    pub(crate) const SECOND_ARENA_NAME: i32 = 8128;
    pub(crate) const SPRITE_FILE4: i32 = 8137;
    pub(crate) const SPRING_FRAMES: i32 = 8148;
    pub(crate) const BOSS_FRAMES: i32 = 8164;
    pub(crate) const THIRD_ARENA_NAME: i32 = 8174;
    pub(crate) const SPRITE_FILE6: i32 = 8183;
    pub(crate) const BOSS_PART_FILE1: i32 = 8193;
    pub(crate) const BOSS_PART_FILE2: i32 = 8200;
    pub(crate) const BOSS_PART_FILE3: i32 = 8207;
    pub(crate) const BOSS_PART_FILE4: i32 = 8214;
    pub(crate) const ROOM_CLIP_BOTTOM7: i32 = 8222;
    pub(crate) const BACKGROUND_NAME7: i32 = 8260;
    pub(crate) const SPRITE_FILE7: i32 = 8270;
    pub(crate) const TILE_FILE7: i32 = 8280;
    pub(crate) const TERRAIN_FILE7: i32 = 8291;
    pub(crate) const QUEUED: i32 = 8302;
    pub(crate) const LAST_TILE_INDEX1: i32 = 8310;
    pub(crate) const TILES1: i32 = 8350;
    pub(crate) const STAGE_ONE_PATROL_SPEC: i32 = 10384;
    pub(crate) const SHOOTER_SPEC: i32 = 10432;
    pub(crate) const HEAVY_PATROL_SPEC: i32 = 10480;
    pub(crate) const WIDE_PATROL_SPEC: i32 = 10528;
    pub(crate) const CAVE_OBJECTS: i32 = 10576;
    pub(crate) const EXTRA_OBJECTS: i32 = 10722;
    pub(crate) const OBJECTS1: i32 = 13250;
    pub(crate) const LAST_TILE_INDEX5: i32 = 14762;
    pub(crate) const TILES5: i32 = 14802;
    pub(crate) const ACTIVE_PATROL_SPEC: i32 = 18270;
    pub(crate) const RESTING_PATROL_SPEC: i32 = 18318;
    pub(crate) const CONTACT_PATROL_SPEC: i32 = 18366;
    pub(crate) const OBJECTS5: i32 = 18414;
    pub(crate) const LAST_TILE_INDEX3: i32 = 20010;
    pub(crate) const TILES3: i32 = 20048;
    pub(crate) const STAGE_THREE_PATROL_SPEC: i32 = 22496;
    pub(crate) const STAGE_THREE_HEAVY_SPEC: i32 = 22544;
    pub(crate) const OBJECTS3: i32 = 22592;
    pub(crate) const LAST_TILE_INDEX7: i32 = 24118;
    pub(crate) const TILES7: i32 = 24158;
    pub(crate) const SLEEPER_SPEC: i32 = 29852;
    pub(crate) const FINAL_PATROL_SPEC: i32 = 29900;
    pub(crate) const OBJECTS7: i32 = 29948;
    pub(crate) const BONUS_LINES: i32 = 31792;
    pub(crate) const TALLY_SONG: i32 = 31918;
    pub(crate) const TALLY_BUZ: i32 = 31928;
    pub(crate) const ENDS1: i32 = 31976;
    pub(crate) const ENDS5: i32 = 32020;
    pub(crate) const ENDS7: i32 = 32046;
    pub(crate) const COLORS0: i32 = 32074;
    pub(crate) const COLORS1: i32 = 32122;
    pub(crate) const COLORS2: i32 = 32170;
    pub(crate) const COLORS3: i32 = 32218;
    pub(crate) const COLORS4: i32 = 32266;
    pub(crate) const COLORS5: i32 = 32314;
    pub(crate) const BONUS_TILES: i32 = 32362;
    pub(crate) const ANIMATION_TICK: i32 = 32766;
    pub(crate) const PATROL_CYCLE: i32 = 32768;
    pub(crate) const POINT_VALUES: i32 = 32770;
    pub(crate) const DEATH_CYCLE: i32 = 32780;
    pub(crate) const WALKING: i32 = 32796;
    pub(crate) const STRIDE: i32 = 32808;
    pub(crate) const SHIFTS: i32 = 32820;
    pub(crate) const SWING: i32 = 32832;
    pub(crate) const HEALTH_LABEL: i32 = 32896;
    pub(crate) const POWER_FRAMES: i32 = 32904;
    pub(crate) const FOOD_POINTS: i32 = 32916;
    pub(crate) const FLIGHT_FRAMES: i32 = 32936;
    pub(crate) const SPIKE_FRAMES: i32 = 32952;
    pub(crate) const SEEN_INTRO: i32 = 32960;
    pub(crate) const BONUS_MIDI: i32 = 32961;
    pub(crate) const BONUS_OPL: i32 = 32972;
    pub(crate) const SPRING_MIDI: i32 = 33028;
    pub(crate) const SPRING_OPL: i32 = 33034;
    pub(crate) const CLUB_MIDI: i32 = 33090;
    pub(crate) const CLUB_OPL: i32 = 33096;
    pub(crate) const ENDING: i32 = 33152;
    pub(crate) const ENDING_BUZ: i32 = 33160;
    pub(crate) const COOL2: i32 = 33171;
    pub(crate) const COOL3: i32 = 33181;
    pub(crate) const DEATH: i32 = 33191;
    pub(crate) const DEATH_BUZ: i32 = 33200;
    pub(crate) const THE_END: i32 = 33212;
    pub(crate) const INTRO: i32 = 33223;
    pub(crate) const INTRO_BUZ: i32 = 33233;
    pub(crate) const TITUS: i32 = 33246;
    pub(crate) const TITLE1: i32 = 33256;
    pub(crate) const TITLE2: i32 = 33267;
    pub(crate) const BUBBLE: i32 = 33278;
    pub(crate) const CLUB_VOC: i32 = 33288;
    pub(crate) const SPRING_VOC: i32 = 33300;
    pub(crate) const BONUS_VOC: i32 = 33312;
    pub(crate) const RIK1: i32 = 33322;
    pub(crate) const RIK1_BUZ: i32 = 33331;
    pub(crate) const ROCKY1: i32 = 33343;
    pub(crate) const ROCKY1_BUZ: i32 = 33353;
    pub(crate) const RIK6: i32 = 33366;
    pub(crate) const RIK6_BUZ: i32 = 33375;
    pub(crate) const ROCKY2: i32 = 33387;
    pub(crate) const ROCKY2_BUZ: i32 = 33397;
    pub(crate) const BOY16: i32 = 33410;
    pub(crate) const BOY16_BUZ: i32 = 33420;
    pub(crate) const ROCKY3: i32 = 33433;
    pub(crate) const ROCKY3_BUZ: i32 = 33443;
    pub(crate) const RIK8: i32 = 33456;
    pub(crate) const RIK8_BUZ: i32 = 33465;
    pub(crate) const RECENTER: i32 = 34789;
    pub(crate) const CURRENT_TRACK: i32 = 34848;
    pub(crate) const STATUS_BYTES: i32 = 34852;
    pub(crate) const TRACKS: i32 = 34868;
    pub(crate) const DIVISION: i32 = 34932;
    pub(crate) const PLAYING: i32 = 34934;
    pub(crate) const DELAYS: i32 = 34936;
    pub(crate) const CURRENT_STATUS: i32 = 35000;
    pub(crate) const SONG_BASE: i32 = 35004;
    pub(crate) const VOLUMES: i32 = 35008;
    pub(crate) const MASTER_VOLUME: i32 = 35030;
    pub(crate) const SEQUENCE_FINISHED: i32 = 35032;
    pub(crate) const KEY_SPLIT: i32 = 35034;
    pub(crate) const WAVE_ENABLE: i32 = 35036;
    pub(crate) const PATCHES: i32 = 35038;
    pub(crate) const LEVEL: i32 = 35290;
    pub(crate) const BEND_RANGE: i32 = 35302;
    pub(crate) const BEND: i32 = 35304;
    pub(crate) const DRUMS: i32 = 35322;
    pub(crate) const VOICE_COUNT: i32 = 35324;
    pub(crate) const NOTE: i32 = 35326;
    pub(crate) const DEEP_TREMOLO: i32 = 35338;
    pub(crate) const RHYTHM: i32 = 35339;
    pub(crate) const KEY_ON: i32 = 35340;
    pub(crate) const DEEP_VIBRATO: i32 = 35349;
    pub(crate) const HIGH_FREQ: i32 = 35350;
    pub(crate) const CGA: i32 = 35372;
    pub(crate) const SAVED_GREEN: i32 = 35434;
    pub(crate) const ARENA_PALETTE_GREEN: i32 = 35439;
    pub(crate) const PAGE1: i32 = 35696;
    pub(crate) const INPUT_LEFT: i32 = 35759;
    pub(crate) const PAGE4: i32 = 35770;
    pub(crate) const CHARSET_INDEX: i32 = 35798;
    pub(crate) const PAGE0: i32 = 35834;
    pub(crate) const HERCULES: i32 = 35928;
    pub(crate) const SHAPES: i32 = 36258;
    pub(crate) const INPUT_RIGHT: i32 = 36262;
    pub(crate) const MOUSE_ACTIVE: i32 = 36263;
    pub(crate) const INPUT_UP: i32 = 36276;
    pub(crate) const SOUND_MODE: i32 = 36277;
    pub(crate) const TICKS: i32 = 36312;
    pub(crate) const PALETTE_INDEX: i32 = 36326;
    pub(crate) const VOICES: i32 = 36342;
    pub(crate) const PAGE2: i32 = 36384;
    pub(crate) const SAVED_BLUE: i32 = 36414;
    pub(crate) const ARENA_PALETTE_BLUE: i32 = 36419;
    pub(crate) const SONGS: i32 = 36670;
    pub(crate) const VGA: i32 = 36711;
    pub(crate) const MIDI_PORT: i32 = 36732;
    pub(crate) const MUSIC_ENABLED: i32 = 37009;
    pub(crate) const PLANAR: i32 = 37277;
    pub(crate) const SOUND_ENABLED: i32 = 37278;
    pub(crate) const SAVED_RED: i32 = 37300;
    pub(crate) const ARENA_PALETTE_RED: i32 = 37305;
    pub(crate) const PRIMARY: i32 = 37557;
    pub(crate) const INPUT_DOWN: i32 = 37558;
    pub(crate) const PAGE3: i32 = 37576;
    pub(crate) const ENEMIES: i32 = 37616;
    pub(crate) const SPAWN_DELAY2: i32 = 37672;
    pub(crate) const BOSS_BAR2: i32 = 37674;
    pub(crate) const DAMAGE_PHASE2: i32 = 37676;
    pub(crate) const BOSS_BLINK_TIMER: i32 = 37678;
    pub(crate) const ATTACK_PHASE2: i32 = 37680;
    pub(crate) const BOSS_Y4: i32 = 37682;
    pub(crate) const WALK_PHASE4: i32 = 37684;
    pub(crate) const TURN_PHASE4: i32 = 37686;
    pub(crate) const BOSS_BAR4: i32 = 37688;
    pub(crate) const BOSS_X: i32 = 37692;
    pub(crate) const DAMAGE_PHASE4: i32 = 37694;
    pub(crate) const SPRING_PHASE4: i32 = 37696;
    pub(crate) const BOSS_FACES_LEFT4: i32 = 37698;
    pub(crate) const BOSS_START_Y6: i32 = 37700;
    pub(crate) const WALK_PHASE6: i32 = 37702;
    pub(crate) const ATTACK_PHASE6: i32 = 37704;
    pub(crate) const BOSS_BAR6: i32 = 37706;
    pub(crate) const BOSS_START_X6: i32 = 37710;
    pub(crate) const DAMAGE_PHASE6: i32 = 37712;
    pub(crate) const SPRING_PHASE6: i32 = 37714;
    pub(crate) const SPRITE_ACTIVE: i32 = 37716;
    pub(crate) const DIRTY_RECTS: i32 = 37756;
    pub(crate) const SPRITE_ID: i32 = 38156;
    pub(crate) const MIRRORED: i32 = 38196;
    pub(crate) const SPRITE_Y: i32 = 38452;
    pub(crate) const SPRITE_X: i32 = 38492;
    pub(crate) const MIRROR_COUNT: i32 = 38532;
    pub(crate) const SPRITE_FLIP: i32 = 38534;
    pub(crate) const MIRROR_INDEX: i32 = 38574;
    pub(crate) const PALETTE_BACKUP: i32 = 38830;
    pub(crate) const GHOST_Y: i32 = 38878;
    pub(crate) const BLINK_TIME: i32 = 38880;
    pub(crate) const CLIMBING: i32 = 38882;
    pub(crate) const PROJECTILE_DIRECTION: i32 = 38884;
    pub(crate) const ON_PLATFORM: i32 = 38886;
    pub(crate) const RIDE_OR_ENTRY_TIMER: i32 = 38888;
    pub(crate) const RESPAWN_RESET_FIRST: i32 = 38890;
    pub(crate) const PRESSED: i32 = 38892;
    pub(crate) const NEXT_LIFE: i32 = 38894;
    pub(crate) const PLAYER_Y: i32 = 38898;
    pub(crate) const JUMP_POWER: i32 = 38900;
    pub(crate) const PROJECTILE_X: i32 = 38902;
    pub(crate) const STRONG_CLUB: i32 = 38904;
    pub(crate) const GHOST_PHASE: i32 = 38906;
    pub(crate) const SAVED_Y: i32 = 38908;
    pub(crate) const RETURN_X: i32 = 38910;
    pub(crate) const PLAYER_FACES_LEFT: i32 = 38912;
    pub(crate) const MOVE_DOWN: i32 = 38914;
    pub(crate) const MOUNT_EXIT_Y: i32 = 38916;
    pub(crate) const EFFECTS: i32 = 38918;
    pub(crate) const ROOM_OBJECTS: i32 = 38998;
    pub(crate) const CLOCK_FRAMES: i32 = 39002;
    pub(crate) const LIMIT_X: i32 = 39004;
    pub(crate) const DY_PLAYER: i32 = 39006;
    pub(crate) const ROOM_CLEARED: i32 = 39008;
    pub(crate) const ATTACK_FRAMES: i32 = 39010;
    pub(crate) const RETURN_Y: i32 = 39012;
    pub(crate) const SAVED_ROOM: i32 = 39014;
    pub(crate) const LAUNCHED: i32 = 39016;
    pub(crate) const MOVE_LEFT: i32 = 39018;
    pub(crate) const LIMIT_Y: i32 = 39020;
    pub(crate) const DX_PLAYER: i32 = 39022;
    pub(crate) const DEATH_PHASE: i32 = 39024;
    pub(crate) const CHANGE_ROOM: i32 = 39026;
    pub(crate) const SHIELD_TICKS: i32 = 39028;
    pub(crate) const MOUNT_EXIT_X: i32 = 39030;
    pub(crate) const NEXT_SPRITE: i32 = 39032;
    pub(crate) const COLLISION: i32 = 39034;
    pub(crate) const BONUS_ENTRY: i32 = 39038;
    pub(crate) const FOOD_COUNT: i32 = 39040;
    pub(crate) const CAVE_BASE: i32 = 39042;
    pub(crate) const PROJECTILE_Y: i32 = 39044;
    pub(crate) const SCORE: i32 = 39046;
    pub(crate) const SPRITE_BASE: i32 = 39050;
    pub(crate) const MOVE_RIGHT: i32 = 39052;
    pub(crate) const PLAYER_X: i32 = 39054;
    pub(crate) const FIRE_PRESSED: i32 = 39056;
    pub(crate) const WALK_PHASE: i32 = 39058;
    pub(crate) const CLEAR_ENEMIES: i32 = 39060;
    pub(crate) const ELEMENT_BASE: i32 = 39062;
    pub(crate) const MOVE_UP: i32 = 39064;
    pub(crate) const HEALTH: i32 = 39066;
    pub(crate) const RIDING_PAIR: i32 = 39068;
    pub(crate) const RUNS: i32 = 39070;
    pub(crate) const LIVES: i32 = 40030;
    pub(crate) const GHOST_X: i32 = 40032;
    pub(crate) const RESPAWN_RESET_SECOND: i32 = 40034;
    pub(crate) const SAVED_X: i32 = 40036;
    pub(crate) const REMAINING: i32 = 40038;
    pub(crate) const ROOM_NUMBER: i32 = 40040;
    pub(crate) const SHIELD_PHASE: i32 = 40042;
    pub(crate) const LEVEL_DATA_NUMBER: i32 = 40044;
    pub(crate) const STAGE_RESET_WORD: i32 = 40046;
    pub(crate) const SAVED_POWER: i32 = 40048;
    pub(crate) const DROP_X: i32 = 40050;
    pub(crate) const DROP_SPEED: i32 = 40052;
    pub(crate) const DROP_Y: i32 = 40054;
}
pub(super) mod aimed_trap {
    pub(crate) const DIRECTION: i32 = 2;
    pub(crate) const X: i32 = 4;
    pub(crate) const Y: i32 = 6;
    pub(crate) const WORDS: i32 = 6;
    pub(crate) const SHOT_X: i32 = 8;
    pub(crate) const SHOT_Y: i32 = 10;
}
pub(super) mod animated_hazard {
    pub(crate) const X: i32 = 2;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const FRAME: i32 = 4;
    pub(crate) const Y: i32 = 6;
}
pub(super) mod bonus_door {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const DESTINATION: i32 = 6;
}
pub(super) mod breakable_food {
    pub(crate) const X: i32 = 2;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const Y: i32 = 4;
    pub(crate) const HITS: i32 = 6;
}
pub(super) mod breakable_hazard {
    pub(crate) const X: i32 = 2;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const Y: i32 = 4;
    pub(crate) const HITS: i32 = 6;
}
pub(super) mod ceiling_trap {
    pub(crate) const X: i32 = 2;
    pub(crate) const PHASE: i32 = 4;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const Y: i32 = 6;
}
pub(super) mod contact_hazard {
    pub(crate) const X: i32 = 2;
    pub(crate) const WORDS: i32 = 3;
    pub(crate) const Y: i32 = 4;
}
pub(super) mod decoration {
    pub(crate) const X: i32 = 2;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const Y: i32 = 4;
    pub(crate) const SPRITE: i32 = 6;
}
pub(super) mod diagonal_hazard {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 6;
    pub(crate) const SPEED: i32 = 6;
    pub(crate) const FALLING: i32 = 8;
    pub(crate) const RIGHT: i32 = 10;
}
pub(super) mod effect {
    pub(crate) const ACTIVE: i32 = 0;
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const FRAME: i32 = 6;
}
pub(super) mod enemy {
    pub(crate) const INITIAL: i32 = 0;
    pub(crate) const INITIAL_LIVES: i32 = 2;
    pub(crate) const START_X: i32 = 4;
    pub(crate) const START_Y: i32 = 6;
    pub(crate) const STATE: i32 = 8;
    pub(crate) const RESPAWNS: i32 = 10;
    pub(crate) const X: i32 = 12;
    pub(crate) const Y: i32 = 14;
    pub(crate) const FACING: i32 = 16;
    pub(crate) const FRAME: i32 = 18;
    pub(crate) const HITS_OR_TIME: i32 = 20;
    pub(crate) const TIMER: i32 = 22;
}
pub(super) mod extending_trap {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const PHASE: i32 = 6;
}
pub(super) mod floor_spikes {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 5;
    pub(crate) const FRAME: i32 = 6;
    pub(crate) const TIMER: i32 = 8;
}
pub(super) mod flyer {
    pub(crate) const STATE: i32 = 2;
    pub(crate) const X: i32 = 4;
    pub(crate) const FRAME: i32 = 6;
    pub(crate) const LANE: i32 = 8;
    pub(crate) const WORDS: i32 = 9;
}
pub(super) mod food {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 5;
    pub(crate) const KIND: i32 = 6;
    pub(crate) const ACTIVE: i32 = 8;
}
pub(super) mod hidden_food {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 5;
    pub(crate) const KIND: i32 = 6;
    pub(crate) const STATE: i32 = 8;
}
pub(super) mod ladder {
    pub(crate) const X: i32 = 2;
    pub(crate) const BOTTOM: i32 = 4;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const TOP: i32 = 6;
}
pub(super) mod large_food {
    pub(crate) const X: i32 = 2;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const Y: i32 = 4;
    pub(crate) const HITS: i32 = 6;
}
pub(super) mod left_shooter {
    pub(crate) const PHASE: i32 = 2;
    pub(crate) const X: i32 = 4;
    pub(crate) const Y: i32 = 6;
    pub(crate) const WORDS: i32 = 7;
    pub(crate) const FIRING: i32 = 8;
    pub(crate) const SHOT_X: i32 = 10;
    pub(crate) const SHOT_Y: i32 = 12;
}
pub(super) mod lift {
    pub(crate) const X: i32 = 2;
    pub(crate) const START_Y: i32 = 4;
    pub(crate) const Y: i32 = 6;
    pub(crate) const WORDS: i32 = 8;
    pub(crate) const TOP: i32 = 8;
    pub(crate) const BOTTOM: i32 = 10;
    pub(crate) const DESCENDING: i32 = 12;
    pub(crate) const SPEED: i32 = 14;
}
pub(super) mod offset_ladder {
    pub(crate) const X: i32 = 2;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const BOTTOM: i32 = 4;
    pub(crate) const TOP: i32 = 6;
}
pub(super) mod page {
    pub(crate) const INK: i32 = 21;
    pub(crate) const TRANSPARENT: i32 = 23;
    pub(crate) const PIXELS: i32 = 0;
    pub(crate) const NUMBER: i32 = 4;
}
pub(super) mod paired_animation {
    pub(crate) const RIGHT: i32 = 2;
    pub(crate) const LEFT: i32 = 4;
    pub(crate) const FIRST_X: i32 = 6;
    pub(crate) const SECOND_X: i32 = 8;
    pub(crate) const WORDS: i32 = 9;
    pub(crate) const FIRST_FRAME: i32 = 10;
    pub(crate) const SECOND_FRAME: i32 = 12;
    pub(crate) const FIRST_TICK: i32 = 14;
    pub(crate) const SECOND_TICK: i32 = 16;
}
pub(super) mod patrol {
    pub(crate) const BODY: i32 = 2;
}
pub(super) mod power_item {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 5;
    pub(crate) const KIND: i32 = 6;
    pub(crate) const ACTIVE: i32 = 8;
}
pub(super) mod prize_box {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 6;
    pub(crate) const INITIAL_TIMER: i32 = 6;
    pub(crate) const TIMER: i32 = 8;
    pub(crate) const PRIZE: i32 = 10;
}
pub(super) mod random_hazard {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const SPEED: i32 = 6;
    pub(crate) const WORDS: i32 = 7;
    pub(crate) const FALLING: i32 = 8;
    pub(crate) const RIGHT: i32 = 10;
    pub(crate) const LEFT: i32 = 12;
}
pub(super) mod right_exit {
    pub(crate) const DESTINATION: i32 = 2;
    pub(crate) const WORDS: i32 = 4;
    pub(crate) const ARRIVAL_X: i32 = 4;
    pub(crate) const ARRIVAL_Y: i32 = 6;
}
pub(super) mod shape {
    pub(crate) const HEIGHT: i32 = 2;
    pub(crate) const STRIDE: i32 = 14;
}
pub(super) mod slow_shooter {
    pub(crate) const PHASE: i32 = 2;
    pub(crate) const X: i32 = 4;
    pub(crate) const Y: i32 = 6;
    pub(crate) const WORDS: i32 = 7;
    pub(crate) const FIRING: i32 = 8;
    pub(crate) const SHOT_X: i32 = 10;
    pub(crate) const SHOT_Y: i32 = 12;
}
pub(super) mod spring {
    pub(crate) const X: i32 = 2;
    pub(crate) const WORDS: i32 = 3;
    pub(crate) const Y: i32 = 4;
}
pub(super) mod travel_sprites {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const SPRITE: i32 = 6;
    pub(crate) const WORDS: i32 = 7;
    pub(crate) const OTHER_X: i32 = 8;
    pub(crate) const OTHER_Y: i32 = 10;
    pub(crate) const OTHER_SPRITE: i32 = 12;
}
pub(super) mod vertical_hazard {
    pub(crate) const X: i32 = 2;
    pub(crate) const Y: i32 = 4;
    pub(crate) const WORDS: i32 = 5;
    pub(crate) const SPEED: i32 = 6;
    pub(crate) const FALLING: i32 = 8;
}
pub(super) mod wanderer {
    pub(crate) const START_X: i32 = 2;
    pub(crate) const START_Y: i32 = 4;
    pub(crate) const FLAGS: i32 = 6;
    pub(crate) const WORDS: i32 = 6;
    pub(crate) const X: i32 = 8;
    pub(crate) const Y: i32 = 10;
}
