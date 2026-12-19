//! Offline snapshots for the asset explorer. Use the same loading, drawing and
//! object routines as the game, with a fresh copy of the mutable DOS tables.
use super::*;
use std::future::Future;
use std::task::{Context, Waker};

const MAIN: u8 = 0;
const CAVE: u8 = 1;
const BONUS: u8 = 2;
const BOSS: u8 = 3;

impl Game {
    // Each entry contains stage, kind, internal room ID and entrance room.
    // The real door records determine the bonus mapping, including levels 3/5.
    pub(crate) fn rooms(&self) -> Vec<[u8; 4]> {
        let mut scenes = Vec::new();
        let extras = self.index_rooms(ds::EXTRA_OBJECTS).len();
        for (stage, list) in [
            (1, ds::OBJECTS1),
            (3, ds::OBJECTS3),
            (5, ds::OBJECTS5),
            (7, ds::OBJECTS7),
        ] {
            if stage > 1 {
                scenes.push([stage - 1, BOSS, 0, 0]);
            }
            let rooms = self.index_rooms(list);
            for id in 0..rooms.len() {
                scenes.push([stage, MAIN, id as u8, id as u8]);
            }
            if stage == 1 {
                for (id, from) in [FIRST_DROP, level1::SECOND_DROP].into_iter().enumerate() {
                    scenes.push([stage, CAVE, FIRST_CAVE as u8 + id as u8, from as u8]);
                }
            }
            for (from, doors) in rooms.iter().enumerate() {
                for &id in doors {
                    if (id as usize) < extras {
                        scenes.push([stage, BONUS, id as u8, from as u8]);
                    }
                }
            }
        }
        scenes
    }

    pub(crate) fn snapshot(&self, scene: [u8; 4]) -> Option<Vec<u8>> {
        let game = Game::new();
        game.ram.replace(self.ram.borrow().clone());
        game.archive.replace(self.archive.borrow().clone());
        game.initialize(i32::from(b'N'));
        game.set_clip_bottom(LAST_Y);
        game.put_word(ds::LIVES, campaign::STARTING_LIVES);
        game.elapsed.set(1);
        let mut render = Box::pin(game.draw_scene(scene));
        let mut context = Context::from_waker(Waker::noop());
        // Loading fades and the shaft landing yield at retraces. For a boss,
        // take the first gameplay page flip after the introduction.
        for _ in 0..2048 {
            let ready = render.as_mut().poll(&mut context).is_ready();
            if ready || (scene[1] == BOSS && game.phase.get() == platform::PAGE_FLIP) {
                let v = game.video.borrow();
                let mut bytes = v.scene_layers();
                let start = TERRAIN_BITS as usize;
                bytes.extend_from_slice(&game.ram.borrow()[start..start + PLANE_BYTES as usize]);
                return Some(bytes);
            }
        }
        None
    }

    async fn draw_scene(&self, [stage, kind, id, from]: [u8; 4]) {
        match stage {
            1 => self.load_stage1().await,
            2 => return self.level2().await,
            3 => self.load_stage3().await,
            4 => return self.level4().await,
            5 => self.load_stage5().await,
            6 => return self.level6().await,
            7 => self.load_stage7().await,
            _ => unreachable!(),
        }
        // Recreate the backdrop on a forward traversal. Boarding the mount
        // advances the room without scrolling the stage-one mountains.
        if stage == 1 || stage == 3 {
            for previous in 0..i32::from(from) {
                if stage != 1 || previous != MOUNT_START {
                    self.scroll_page(0);
                }
            }
        }
        if stage == 5 && matches!(i32::from(id), level5::LOWER_SHAFT | level5::UPPER_SHAFT) {
            self.load_preset(ds::COLORS2);
        }
        if kind == BONUS {
            let resource = self.word(ds::LEVEL_DATA_NUMBER);
            self.put_word(ds::ROOM_NUMBER, from.into());
            self.bonus_palette(resource);
            self.build_bonus(resource, id.into()).await;
        } else {
            self.put_word(ds::ROOM_NUMBER, id.into());
            match stage {
                1 => self.build_room1().await,
                3 => self.build_room3().await,
                5 => self.build_room5().await,
                7 => self.build_room7().await,
                _ => unreachable!(),
            }
        }
        // Keep the static page and the object layer separate. No input,
        // player animation, score changes or Ready/Go overlay in the atlas.
        self.copy_page(ds::PAGE2, ds::PAGE1, COPY_PLAIN).await;
        self.update_objects().await;
        if kind == CAVE {
            self.cave_spring();
        } else if kind == MAIN {
            if stage == 5 {
                self.queue_gate(level5::PLATFORM_ROOM);
                self.shaft_marker();
            } else {
                self.queue_gate(LAST_ROOM);
            }
        }
        self.paint_sprites(ds::PAGE1);
        self.set_colors(ds::SAVED_RED, ds::SAVED_GREEN, ds::SAVED_BLUE);
        self.video.borrow_mut().start = self.long(ds::PAGE1 + page::PIXELS) as usize * 8;
    }
}
