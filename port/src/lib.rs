//! A Bevy update resumes the campaign once, scans the display and runs
//! the sound timer for that refresh. Only the browser boundary uses FFI.
mod audio;
mod game;
mod video;

use bevy_app::{App, Update};
use bevy_ecs::prelude::*;
use game::Game;
use std::{
    cell::RefCell,
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Waker},
};

#[cfg(target_arch = "wasm32")]
mod host {
    #[link(wasm_import_module = "env")]
    extern "C" {
        pub fn present(pixels: *const u8, pcm: *const f32, samples: usize, bytes: usize);
        pub fn report(ptr: *const u8, len: usize);
        pub fn midi(byte: u8);
    }
}
fn send_midi(_byte: u8) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        host::midi(_byte)
    }
}

struct Campaign {
    game: Rc<Game>,
    task: Option<Pin<Box<dyn Future<Output = ()>>>>,
}

thread_local! {
    static APP: RefCell<App> = RefCell::new(create_app());
    static UPLOAD: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn create_app() -> App {
    let mut app = App::new();
    app.insert_non_send_resource(Campaign {
        game: Rc::new(Game::new()),
        task: None,
    })
    .init_resource::<audio::Mixer>()
    .add_systems(
        Update,
        (advance, video::scanout, audio::mix, output).chain(),
    );
    app
}

fn advance(mut session: NonSendMut<Campaign>) {
    let mut context = Context::from_waker(Waker::noop());
    let future = session.task.as_mut().expect("game not started");
    assert!(
        future.as_mut().poll(&mut context).is_pending(),
        "campaign exited"
    );
}

fn output(session: NonSend<Campaign>, audio: Res<audio::Mixer>) {
    session.game.elapsed.set(audio.bios_ticks as i32);
    #[cfg(target_arch = "wasm32")]
    {
        let v = session.game.video.borrow();
        unsafe {
            host::present(
                v.rgba.as_ptr(),
                audio.samples.as_ptr(),
                audio.samples.len(),
                v.rgba.len(),
            );
        }
    }
}

#[no_mangle]
pub extern "C" fn prepare() -> bool {
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(|info| {
        let msg = info.to_string();
        unsafe { host::report(msg.as_ptr(), msg.len()) };
    }));
    APP.with_borrow(|app| {
        let game = &app.world().non_send_resource::<Campaign>().game;
        UPLOAD.with_borrow(|exe| game.load_tables(exe).is_ok())
    })
}

// Song loading can grow the data vector. The JS inspection view asks
// for the current address afresh on each read.
#[no_mangle]
pub extern "C" fn state_ptr() -> *mut u8 {
    APP.with_borrow(|app| {
        app.world()
            .non_send_resource::<Campaign>()
            .game
            .ram
            .borrow_mut()
            .as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn reserve(len: usize) -> *mut u8 {
    assert!(len <= 16 * 1024 * 1024);
    UPLOAD.with_borrow_mut(|v| {
        v.resize(len, 0);
        v.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn load_archive() -> bool {
    APP.with_borrow(|app| {
        let game = &app.world().non_send_resource::<Campaign>().game;
        UPLOAD.with_borrow(|data| game.load_archive(data).is_ok())
    })
}

#[no_mangle]
pub extern "C" fn run(mode: i32, input: i32) -> i32 {
    APP.with_borrow_mut(|app| {
        {
            let mut session = app.world_mut().non_send_resource_mut::<Campaign>();
            session.game.input.set(input);
            if session.task.is_none() {
                let game = session.game.clone();
                session.task = Some(Box::pin(async move { game.boot(mode).await }));
            }
        }
        app.update();
        app.world().non_send_resource::<Campaign>().game.phase.get()
    })
}
// Browsers on a private HTTP address do not expose Web Crypto. The
// WebAssembly fallback hashes the same bytes before parsing the release.
#[no_mangle]
pub extern "C" fn checksum() -> *const u8 {
    use sha2::{Digest, Sha256};
    UPLOAD.with_borrow_mut(|bytes| {
        let hash = Sha256::digest(&*bytes);
        bytes.clear();
        bytes.extend_from_slice(&hash);
        bytes.as_ptr()
    })
}

// Viewer exports use a separate Wasm instance, initialized from the same
// verified inputs. The caller copies the result before the next request.
#[no_mangle]
pub extern "C" fn room_index() -> *const u8 {
    APP.with_borrow(|app| {
        let game = &app.world().non_send_resource::<Campaign>().game;
        let rooms = game.rooms();
        UPLOAD.with_borrow_mut(|bytes| {
            bytes.clear();
            bytes.extend_from_slice(&(rooms.len() as u32).to_le_bytes());
            bytes.extend_from_slice(rooms.as_flattened());
            bytes.as_ptr()
        })
    })
}

#[no_mangle]
pub extern "C" fn room_preview(index: usize) -> *const u8 {
    APP.with_borrow(|app| {
        let game = &app.world().non_send_resource::<Campaign>().game;
        let Some(scene) = game.rooms().get(index).copied() else {
            return std::ptr::null();
        };
        let Some(data) = game.snapshot(scene) else {
            return std::ptr::null();
        };
        UPLOAD.with_borrow_mut(|bytes| {
            *bytes = data;
            bytes.as_ptr()
        })
    })
}
